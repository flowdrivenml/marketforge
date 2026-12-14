//! One physical connection, one statically typed venue and one consumer.
//! The caller owns the generation. Replacing the socket needs fresh state.
// Specialize the common protocol against this composition's Error.
mod session {
    include!("session.rs");
}
pub(crate) use session::*;
use std::{net::SocketAddr, time::Duration};

use marketforge_exchanges::{Catalog, Encoding, Market};
use marketforge_heartbeat::{self as hb, Input};
use marketforge_sdk::{
    Transmission,
    heartbeat::Heartbeat,
    subscription::{Acknowledgments, Requests},
    websocket::{SendError, WebSocket},
};
use marketforge_subscription::{self as sub, Plan, Selection, State};
use marketforge_trades::{
    Feed,
    normalize::{self, Details, Field, Output, Packet, Quantity, Settings},
};
use marketforge_websocket::{self as ws, Connection, Message};
use tokio::{sync::watch, time::Instant};

#[derive(Debug)]
pub struct Config {
    pub peer: Option<SocketAddr>,
    pub encoding: Encoding,
    pub transport: ws::Config,
    pub ack_timeout: Duration,
    pub generation: u64,
    pub active: Option<watch::Receiver<u64>>,
    pub frame_limit: Option<usize>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            peer: None,
            encoding: Encoding::Json,
            transport: ws::Config::default(),
            ack_timeout: Duration::from_secs(10),
            generation: 0,
            active: None,
            frame_limit: None,
        }
    }
}

#[derive(Default, Debug)]
pub struct Report {
    pub early_rows: usize,
    pub frames: usize,
    pub rows: usize,
    pub processing: Duration,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("incompatible trade connection settings")]
    Configuration,
    #[error("retired generation")]
    Retired,
    #[error("subscription {0} rejected")]
    Rejected(usize),
    #[error("subscription {0} expired")]
    Expired(usize),
    #[error("peer closed before confirmation")]
    Incomplete,
    #[error("consumer declined trade frame")]
    Backpressure,
    #[error(
        "interrupted transmission ({outcome:?}, ack due={ack}, heartbeat due={heartbeat}, retired={retired})"
    )]
    Interrupted {
        outcome: Transmission,
        ack: bool,
        heartbeat: bool,
        retired: bool,
    },
    #[error(transparent)]
    Send(#[from] SendError<ws::Error>),
    #[error(transparent)]
    Transport(#[from] ws::Error),
    #[error(transparent)]
    Protocol(#[from] sub::Error),
    #[error(transparent)]
    Heartbeat(#[from] hb::Error),
    #[error(transparent)]
    Decode(#[from] marketforge_trades::Error),
    #[error("invalid wall clock")]
    Clock,
}

type Result<T> = std::result::Result<T, Error>;
/// Consume a whole borrowed frame synchronously. Return false before any
/// effects if the consumer has no room. A failure retires the connection.
pub async fn run<V: Profile, P: Field, Q: Quantity, const N: usize>(
    mut config: Config,
    settings: [Settings<'_, P, Q>; N],
    mut consume: impl for<'a> FnMut(u64, usize, &Output<'a, P, Q, Details<'a>>) -> bool,
) -> Result<Report> {
    let market = settings.first().ok_or(Error::Configuration)?.route().market;
    if config.frame_limit == Some(0) || Instant::now().checked_add(config.ack_timeout).is_none() {
        return Err(Error::Configuration);
    }
    let mut selections = [Selection::new("", ""); N];
    for (setting, slot) in settings.iter().zip(&mut selections) {
        let route = setting.route();
        if setting.instrument().exchange != V::EXCHANGE || route.market != market {
            return Err(Error::Configuration);
        }
        use Feed::*;
        let name = match route.feed {
            BinanceTrade => "trade",
            BinanceAggregate => "aggTrade",
            BybitTrade | BitgetTrade | BitgetUsdcTrade => "publicTrade",
            OkxTrades | GateTrades => "trades",
            OkxAll => "trades-all",
            _ => return Err(Error::Configuration),
        };
        *slot = Selection {
            encoding: config.encoding,
            product: (route.feed == BitgetUsdcTrade).then_some("usdc-futures"),
            interval_ms: (route.feed == BinanceAggregate && market != Market::Spot).then_some(100),
            ..Selection::new(name, route.symbol)
        };
    }
    let catalog = Catalog::load().map_err(|_| Error::Configuration)?;
    let plan = Plan::<V, N>::new(
        &catalog,
        market,
        selections,
        sub::Config {
            ack_timeout: config.ack_timeout,
            ..Default::default()
        },
    )?;
    let first = selections[0];
    let rule = catalog
        .websocket(
            V::EXCHANGE,
            market,
            first.name,
            config.encoding,
            None,
            first.interval_ms,
        )
        .map_err(|_| Error::Configuration)?
        .endpoint
        .protocol
        .heartbeat;
    let heart = V::heartbeat(rule)?;
    let endpoint = match config.peer {
        None => plan.endpoint().to_owned(),
        Some(addr) if addr.ip().is_loopback() => {
            let path = plan
                .endpoint()
                .strip_prefix("wss://")
                .ok_or(Error::Configuration)?
                .split_once('/')
                .map_or("", |(_, p)| p);
            format!("ws://{addr}/{path}")
        }
        _ => return Err(Error::Configuration),
    };
    let generation = config.generation;
    let active = &mut config.active;
    current(active, generation)?;
    let extension = (V::EXCHANGE == marketforge_exchanges::Exchange::GateIo
        && market != Market::Spot
        && config.encoding == Encoding::Json)
        .then_some("X-Gate-Size-Decimal");
    let mut socket = tokio::select! {
        biased;
        _=retired(active)=>return Err(Error::Retired),
        s=Connection::connect_with_flag(&endpoint,config.transport,extension)=>s?,
    };
    let origin = Instant::now();
    let mut protocol = Protocol::<V, N> {
        plan,
        heart,
        origin,
    };
    for request in 0..protocol.plan.request_count() {
        current(active, generation)?;
        let now = protocol.due(&mut socket, active).await?;
        let wire = protocol
            .plan
            .begin(request, now, wall()?.as_secs())?
            .to_owned();
        let sent = protocol
            .timers()
            .send(active, socket.send(Message::text(wire)))
            .await;
        if let Err(outcome) = delivery(&sent) {
            protocol.plan.failed(request, outcome)?;
        }
        sent?;
    }
    let mut report = Report::default();
    loop {
        current(active, generation)?;
        protocol.due(&mut socket, active).await?;
        let message = tokio::select! {
            biased;
            _=retired(active)=>return Err(Error::Retired),
            _=protocol.timers().wake()=>continue,
            result=socket.receive()=>result?,
        };
        let received_ns = wall()?.as_nanos() as i128;
        let now = protocol.due(&mut socket, active).await?;
        let start = Instant::now();
        let packet = match &message {
            Message::Close(_) => {
                if protocol.plan.deadline().is_some() {
                    return Err(Error::Incomplete);
                }
                return Ok(report);
            }
            Message::Ping(_) | Message::Pong(_) => continue,
            Message::Text(t) if *t == "pong" && protocol.heart.observe(now, Input::Text(t))? => {
                continue;
            }
            Message::Text(t) => {
                normalize::text::<V, _, _, N>(&settings, t.as_bytes(), received_ns)?
            }
            Message::Binary(b) => {
                normalize::binary_selected(&protocol.plan, &settings, b, received_ns)?
            }
            _ => return Err(Error::Configuration),
        };
        // Include normalization in measured processing, exclude any peer I/O.
        let decode = start.elapsed();
        let now = protocol.due(&mut socket, active).await?;
        current(active, generation)?;
        match packet {
            Packet::Control(v) => {
                if protocol.heart.observe(now, Input::Json(&v))? {
                    continue;
                }
                protocol.plan.ack(protocol.plan.generation(), now, &v)?;
                if let Some(i) = (0..N).find(|i| protocol.plan.state(*i) == Some(State::Rejected)) {
                    return Err(Error::Rejected(i));
                }
                protocol.heart.observe(now, Input::Activity)?;
            }
            Packet::Data(index, batch) => {
                if matches!(message, Message::Text(_)) && config.encoding != Encoding::Json {
                    return Err(sub::Error::Encoding.into());
                }
                protocol.heart.observe(now, Input::Activity)?;
                let rows = batch.frame().trades.len();
                match protocol.plan.state(index) {
                    Some(State::Accepted) => (),
                    Some(State::Pending(_)) => {
                        report.early_rows += rows;
                        continue;
                    }
                    _ => return Err(Error::Incomplete),
                }
                let call = Instant::now();
                if !consume(generation, index, &batch) {
                    return Err(Error::Backpressure);
                }
                report.processing += decode + call.elapsed();
                report.frames += 1;
                report.rows += rows;
                if config.frame_limit == Some(report.frames) {
                    if protocol.plan.deadline().is_some() {
                        return Err(Error::Incomplete);
                    }
                    current(active, generation)?;
                    tokio::select! {
                        biased;
                        _=retired(active)=>return Err(Error::Retired),
                        close=socket.close()=>close?,
                    }
                    return Ok(report);
                }
            }
        }
    }
}
