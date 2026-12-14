//! One physical connection, one statically typed venue and one consumer.
//! The caller owns the generation. Replacing the socket needs fresh state.
use std::{
    borrow::Cow,
    future::pending,
    net::SocketAddr,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use marketforge_exchanges::{Catalog, Encoding, HeartbeatRule, Market};
use marketforge_heartbeat::{self as hb, Active, Disabled, Input};
use marketforge_sdk::{
    Transmission,
    heartbeat::Heartbeat,
    subscription::{Acknowledgments, Requests},
    websocket::{SendError, WebSocket},
};
use marketforge_subscription::{self as sub, Plan, Selection, State, Venue};
use marketforge_trades::{
    Feed,
    normalize::{self, Details, Field, Output, Packet, Quantity, Settings},
};
use marketforge_websocket::{self as ws, Connection, Message};
use tokio::{
    sync::watch,
    time::{Instant, sleep_until},
};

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
type ActiveGeneration = Option<watch::Receiver<u64>>;

pub trait Profile: Venue {
    const TIMING: Option<(Duration, Duration)> = None;
    type Heart: for<'a> Heartbeat<
            Time = Duration,
            Request = Cow<'static, str>,
            Input<'a> = Input<'a>,
            Error = hb::Error,
        >;
    fn heartbeat(rule: HeartbeatRule) -> Result<Self::Heart>;
}
macro_rules! active {
    ($venue:ident,$interval:literal,$budget:literal) => {
        impl Profile for sub::$venue {
            type Heart = Active<hb::$venue>;
            const TIMING: Option<(Duration, Duration)> =
                Some((Duration::from_secs($interval), Duration::from_secs($budget)));
            fn heartbeat(rule: HeartbeatRule) -> Result<Self::Heart> {
                let (interval, budget) = Self::TIMING.ok_or(Error::Configuration)?;
                Ok(Active::new(rule, Duration::ZERO, interval, budget)?)
            }
        }
    };
}
active!(Bybit, 20, 5);
active!(Bitget, 30, 5);
active!(Okx, 15, 15);

macro_rules! passive {
    ($venue:ident) => {
        impl Profile for sub::$venue {
            type Heart = Disabled;
            fn heartbeat(rule: HeartbeatRule) -> Result<Self::Heart> {
                Ok(Disabled::new(rule)?)
            }
        }
    };
}
passive!(Binance);
passive!(GateIo);

fn wall() -> Result<Duration> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Clock)
}

fn current(active: &ActiveGeneration, generation: u64) -> Result<()> {
    if active
        .as_ref()
        .is_some_and(|rx| !matches!(rx.has_changed(), Ok(false)) || *rx.borrow() != generation)
    {
        return Err(Error::Retired);
    }
    Ok(())
}

async fn retired(active: &mut ActiveGeneration) {
    match active {
        Some(rx) => {
            let _ = rx.changed().await;
        }
        None => pending().await,
    }
}

#[derive(Clone, Copy)]
pub(super) struct Deadlines {
    pub(super) origin: Instant,
    pub(super) ack: Option<Duration>,
    pub(super) heartbeat: Option<Duration>,
}
impl Deadlines {
    async fn wake(self) {
        if let Some(d) = self.ack.into_iter().chain(self.heartbeat).min() {
            if let Some(at) = self.origin.checked_add(d) {
                sleep_until(at).await;
            }
        } else {
            pending().await
        }
    }

    // Dropping a polled B01 send releases the socket. Neither a due probe nor
    // an expired acknowledgment can restart the other's budget.
    pub(super) async fn send(
        self,
        active: &mut ActiveGeneration,
        write: impl Future<Output = std::result::Result<(), SendError<ws::Error>>>,
    ) -> Result<()> {
        let mut outcome = Transmission::NotSent;
        let retired = tokio::select! {
            biased;
            _=retired(active)=>true,
            _=self.wake()=>false,
            sent=async { outcome=Transmission::Uncertain; write.await }=>return sent.map_err(Error::Send),
        };
        let now = self.origin.elapsed();
        Err(Error::Interrupted {
            outcome,
            ack: self.ack.is_some_and(|d| now >= d),
            heartbeat: self.heartbeat.is_some_and(|d| now >= d),
            retired,
        })
    }
}

fn delivery(result: &Result<()>) -> std::result::Result<(), Transmission> {
    match result {
        Ok(()) => Ok(()),
        Err(Error::Send(error)) => Err(error.outcome),
        Err(Error::Interrupted { outcome, .. }) => Err(*outcome),
        Err(_) => Err(Transmission::Uncertain),
    }
}

struct Protocol<V: Profile, const N: usize> {
    plan: Plan<V, N>,
    heart: V::Heart,
    origin: Instant,
}

impl<V: Profile, const N: usize> Protocol<V, N> {
    fn timers(&self) -> Deadlines {
        Deadlines {
            origin: self.origin,
            ack: self.plan.deadline(),
            heartbeat: self.heart.deadline(),
        }
    }

    async fn due(
        &mut self,
        socket: &mut Connection,
        active: &mut ActiveGeneration,
    ) -> Result<Duration> {
        loop {
            let now = self.origin.elapsed();
            if self.plan.deadline().is_some_and(|d| now >= d) {
                self.plan.expire(now);
                if let Some(i) = (0..N).find(|i| self.plan.state(*i) == Some(State::TimedOut)) {
                    return Err(Error::Expired(i));
                }
            }
            // Gate uses transport Ping/Pong here. No selected probe has a
            // wall clock field, so the protocol operates entirely on offsets.
            let Some(probe) = self.heart.poll(now, 0)? else {
                return Ok(now);
            };
            let sent = self
                .timers()
                .send(active, socket.send(Message::text(probe.into_owned())))
                .await;
            let completion = self.heart.sent(self.origin.elapsed(), delivery(&sent));
            sent?;
            completion?;
        }
    }
}

/// Validate and bind the same static connection before any exchange I/O.
pub struct Prepared<V: Profile, const N: usize> {
    pub plan: Plan<V, N>,
    pub heart: V::Heart,
    pub endpoint: String,
    pub extension: Option<&'static str>,
}

pub fn selection(
    route: marketforge_trades::Route<'_>,
    encoding: Encoding,
) -> Result<Selection<'_>> {
    use Feed::*;
    let name = match route.feed {
        BinanceTrade => "trade",
        BinanceAggregate => "aggTrade",
        BybitTrade | BitgetTrade | BitgetUsdcTrade => "publicTrade",
        OkxTrades | GateTrades => "trades",
        OkxAll => "trades-all",
        _ => return Err(Error::Configuration),
    };
    Ok(Selection {
        encoding,
        product: (route.feed == BitgetUsdcTrade).then_some("usdc-futures"),
        interval_ms: (route.feed == BinanceAggregate && route.market != Market::Spot)
            .then_some(100),
        ..Selection::new(name, route.symbol)
    })
}

pub fn subscription_config(config: &Config) -> sub::Config {
    sub::Config {
        ack_timeout: config.ack_timeout,
        ..Default::default()
    }
}

pub fn prepare<V: Profile, P: Field, Q: Quantity, const N: usize>(
    config: &Config,
    settings: &[Settings<'_, P, Q>; N],
) -> Result<Prepared<V, N>> {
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
        *slot = selection(route, config.encoding)?;
    }
    let catalog = Catalog::load().map_err(|_| Error::Configuration)?;
    let plan = Plan::<V, N>::new(&catalog, market, selections, subscription_config(config))?;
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
    let extension = (V::EXCHANGE == marketforge_exchanges::Exchange::GateIo
        && market != Market::Spot
        && config.encoding == Encoding::Json)
        .then_some("X-Gate-Size-Decimal");
    Ok(Prepared {
        plan,
        heart,
        endpoint,
        extension,
    })
}

use marketforge_sdk::observability::{FrameMetrics, Signal};

// Explicit command diagnostics require no histogram or external collector.
impl FrameMetrics for Report {
    type Receipt = ();
    type Start = std::time::Instant;
    type Decoded = Duration;
    type Call = std::time::Instant;
    fn signal(&mut self, _: Signal) {}
    fn received(&mut self) {}
    fn begin(&mut self) -> Self::Start {
        std::time::Instant::now()
    }
    fn decoded(&self, start: Self::Start) -> Duration {
        start.elapsed()
    }
    fn early(&mut self, rows: usize) {
        self.early_rows = self.early_rows.saturating_add(rows);
    }
    fn calling(&mut self) -> Self::Call {
        std::time::Instant::now()
    }
    fn delivered(&mut self, _: (), decoded: Duration, call: Self::Call, rows: usize) {
        self.processing = self
            .processing
            .saturating_add(decoded)
            .saturating_add(call.elapsed());
        self.frames = self.frames.saturating_add(1);
        self.rows = self.rows.saturating_add(rows);
    }
}

/// Consume a whole borrowed frame synchronously. Return false before any
/// effects if the consumer has no room. A failure retires the connection.
pub async fn run<V: Profile, P: Field, Q: Quantity, const N: usize>(
    config: Config,
    settings: [Settings<'_, P, Q>; N],
    consume: impl for<'a> FnMut(u64, usize, &Output<'a, P, Q, Details<'a>>) -> bool,
) -> Result<Report> {
    let mut report = Report::default();
    run_with::<V, P, Q, N>(config, settings, &mut report, consume).await?;
    Ok(report)
}

/// The caller retains diagnostic state across failures. Pass the SDK
/// unit policy for a session with no diagnostic work.
pub async fn run_with<V: Profile, P: Field, Q: Quantity, const N: usize>(
    config: Config,
    settings: [Settings<'_, P, Q>; N],
    metrics: &mut impl FrameMetrics,
    consume: impl for<'a> FnMut(u64, usize, &Output<'a, P, Q, Details<'a>>) -> bool,
) -> Result<()> {
    struct Session<'a, M: FrameMetrics>(&'a mut M);
    impl<M: FrameMetrics> Drop for Session<'_, M> {
        fn drop(&mut self) {
            self.0.signal(Signal::Disconnected);
        }
    }
    let session = Session(metrics);
    let result = execute::<V, P, Q, N>(config, settings, session.0, consume).await;
    if let Err(error) = &result
        && let Some(signal) = error.signal()
    {
        session.0.signal(signal);
    }
    result
}

impl Error {
    pub(crate) fn signal(&self) -> Option<Signal> {
        match self {
            Self::Retired | Self::Interrupted { retired: true, .. } => None,
            Self::Heartbeat(_)
            | Self::Expired(_)
            | Self::Interrupted { ack: true, .. }
            | Self::Interrupted {
                heartbeat: true, ..
            }
            | Self::Transport(ws::Error::Timeout(_))
            | Self::Send(SendError {
                source: ws::Error::Timeout(_),
                ..
            }) => Some(Signal::Stalled),
            _ => Some(Signal::Rejected),
        }
    }
}

async fn execute<V: Profile, P: Field, Q: Quantity, const N: usize>(
    mut config: Config,
    settings: [Settings<'_, P, Q>; N],
    metrics: &mut impl FrameMetrics,
    mut consume: impl for<'a> FnMut(u64, usize, &Output<'a, P, Q, Details<'a>>) -> bool,
) -> Result<()> {
    let Prepared {
        plan,
        heart,
        endpoint,
        extension,
    } = prepare::<V, _, _, N>(&config, &settings)?;
    let generation = config.generation;
    let active = &mut config.active;
    current(active, generation)?;
    let mut socket = tokio::select! {
        biased;
        _=retired(active)=>return Err(Error::Retired),
        s=Connection::connect_with_flag(&endpoint,config.transport,extension)=>s?,
    };
    let origin = Instant::now();
    metrics.signal(Signal::Connected);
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
    let mut remaining = config.frame_limit;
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
        let receipt = metrics.received();
        metrics.signal(Signal::Activity);
        let now = protocol.due(&mut socket, active).await?;
        let start = metrics.begin();
        let packet = match &message {
            Message::Close(_) => {
                if protocol.plan.deadline().is_some() {
                    return Err(Error::Incomplete);
                }
                return Ok(());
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
        let decode = metrics.decoded(start);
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
                        metrics.early(rows);
                        continue;
                    }
                    _ => return Err(Error::Incomplete),
                }
                let call = metrics.calling();
                if !consume(generation, index, &batch) {
                    return Err(Error::Backpressure);
                }
                metrics.delivered(receipt, decode, call, rows);
                if let Some(left) = &mut remaining {
                    *left -= 1;
                }
                if remaining == Some(0) {
                    if protocol.plan.deadline().is_some() {
                        return Err(Error::Incomplete);
                    }
                    current(active, generation)?;
                    tokio::select! {
                        biased;
                        _=retired(active)=>return Err(Error::Retired),
                        close=socket.close()=>close?,
                    }
                    return Ok(());
                }
            }
        }
    }
}
