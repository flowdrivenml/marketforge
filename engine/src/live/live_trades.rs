//! One physical connection, one statically typed venue and one consumer.
//! The caller owns the generation. Replacing the socket needs fresh state.
// Specialize the common protocol against this composition's Error.
mod session {
    include!("session.rs");
}
pub(crate) use session::*;
use std::{
    net::SocketAddr,
    sync::atomic::{AtomicU8, Ordering::Relaxed},
    time::Duration,
};

use marketforge_exchanges::{Catalog, Encoding, Market};
use marketforge_heartbeat::{self as hb, CloseDeadline, Input};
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
    run_observed::<V, P, Q, N>(config, settings, metrics, Unobserved, consume).await
}

/// A callback receives each newly accepted binding index once per connection.
pub trait Confirmations<const N: usize> {
    fn observer<V: Profile>(self) -> impl FnMut(&Plan<V, N>);
}

pub(crate) struct Unobserved;

impl<const N: usize> Confirmations<N> for Unobserved {
    fn observer<V: Profile>(self) -> impl FnMut(&Plan<V, N>) {
        |_| {}
    }
}

impl<F: FnMut(usize), const N: usize> Confirmations<N> for F {
    fn observer<V: Profile>(mut self) -> impl FnMut(&Plan<V, N>) {
        let mut observed = [false; N];
        move |plan| {
            for (index, seen) in observed.iter_mut().enumerate() {
                if !*seen && plan.state(index) == Some(State::Accepted) {
                    *seen = true;
                    self(index);
                }
            }
        }
    }
}

/// Observe confirmations synchronously, including on quiet streams. Keep
/// evidence in caller-owned state to retain it across cancellation or errors.
pub async fn run_observed<V: Profile, P: Field, Q: Quantity, const N: usize>(
    config: Config,
    settings: [Settings<'_, P, Q>; N],
    metrics: &mut impl FrameMetrics,
    confirmed: impl Confirmations<N>,
    consume: impl for<'a> FnMut(u64, usize, &Output<'a, P, Q, Details<'a>>) -> bool,
) -> Result<()> {
    run_controlled::<V, P, Q, N>(config, settings, metrics, confirmed, &mut (), consume).await
}

/// Caller-owned acquisition checks. Record the reason before returning
/// false so policy retirement can be distinguished from generation loss.
pub trait InputPolicy {
    /// Only the unbounded path skips payload measurement and charging.
    const ACCOUNT_INPUT: bool = true;

    /// Check remaining allowances and time before starting a receive.
    /// Exact exhaustion takes effect here after successful processing.
    fn before_receive(&mut self) -> bool;

    /// Check time and charge one complete non-Close payload atomically,
    /// including empty messages and controls. Reject before classification.
    fn charge(&mut self, bytes: usize) -> bool;

    /// Check time alone, including during processing of the last payload.
    fn active(&mut self) -> bool;
}

impl InputPolicy for () {
    const ACCOUNT_INPUT: bool = false;

    fn before_receive(&mut self) -> bool {
        true
    }

    fn charge(&mut self, _: usize) -> bool {
        true
    }

    fn active(&mut self) -> bool {
        true
    }
}

/// Run an observed session until completion, error or a policy check returns
/// false ([`Error::Retired`]). The caller must also race this future against
/// its deadline to interrupt pending I/O. Dropping it releases the socket.
pub async fn run_controlled<V: Profile, P: Field, Q: Quantity, const N: usize>(
    config: Config,
    settings: [Settings<'_, P, Q>; N],
    metrics: &mut impl FrameMetrics,
    confirmed: impl Confirmations<N>,
    policy: &mut impl InputPolicy,
    consume: impl for<'a> FnMut(u64, usize, &Output<'a, P, Q, Details<'a>>) -> bool,
) -> Result<()> {
    struct Session<'a, M: FrameMetrics>(&'a mut M);
    impl<M: FrameMetrics> Drop for Session<'_, M> {
        fn drop(&mut self) {
            self.0.signal(Signal::Disconnected);
        }
    }
    let session = Session(metrics);
    let result = execute::<V, P, Q, N, _>(
        config,
        settings,
        session.0,
        confirmed.observer::<V>(),
        policy,
        consume,
    )
    .await;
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

#[cfg(test)]
thread_local! {
    pub static BLOCK_PING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub static PINGS_SEEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub static BLOCK_CLOSE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub static CLOSE_DUE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub static CLOSE_SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub static RECEIPT_DELAY: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
    pub static DECODE_DELAY: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::ZERO) };
}

#[cfg(test)]
fn hold_control_write() {
    // Hold the real TCP reply at its first cooperative write.
    use tokio::task::coop::{consume_budget, has_budget_remaining};
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    while has_budget_remaining() {
        assert!(std::pin::pin!(consume_budget()).poll(&mut cx).is_ready());
    }
}

const OPEN: u8 = 0;
pub(crate) const CLOSING: u8 = 1;
const CANCEL_SCHEDULED: u8 = 2;

pub(crate) fn close_state(expiry: Option<Duration>, observed: Duration) -> u8 {
    if expiry.is_some_and(|end| observed < end) {
        CANCEL_SCHEDULED
    } else {
        CLOSING
    }
}

impl<V: Profile, const N: usize> Protocol<V, N> {
    pub(crate) fn check_close(&mut self, now: Duration, state: u8) -> Result<()> {
        self.check_ack(now)?;
        if state != CANCEL_SCHEDULED {
            self.heart.check_close(now)?;
        }
        Ok(())
    }

    async fn wake_read(&mut self, closing: &AtomicU8) -> Result<()> {
        self.timers().wake().await;
        let state = closing.load(Relaxed);
        if state == OPEN {
            return Ok(());
        }
        #[cfg(test)]
        CLOSE_DUE.set(true);
        // Keep the bounded automatic reply alive across a new probe deadline.
        // An existing response or ACK timeout still wins at equality.
        self.check_close(self.origin.elapsed(), state)?;
        let mut timers = self.timers();
        timers.heartbeat = None;
        timers.wake().await;
        self.check_ack(self.origin.elapsed())
    }
}

async fn execute<V: Profile, P: Field, Q: Quantity, const N: usize, T: InputPolicy>(
    mut config: Config,
    settings: [Settings<'_, P, Q>; N],
    metrics: &mut impl FrameMetrics,
    mut observe: impl FnMut(&Plan<V, N>),
    policy: &mut T,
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
    if !policy.active() {
        return Err(Error::Retired);
    }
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
    // Every request covers at least one of the N bindings. A response
    // queued by an earlier send cannot confirm a later group.
    let mut dispatched = [socket.input_boundary(); N];
    for (request, boundary) in dispatched
        .iter_mut()
        .enumerate()
        .take(protocol.plan.request_count())
    {
        current(active, generation)?;
        let now = protocol.due(&mut socket, active, &mut false, || {}).await?;
        let wire = protocol
            .plan
            .begin(request, now, wall()?.as_secs())?
            .to_owned();
        *boundary = socket.input_boundary();
        if !policy.active() {
            return Err(Error::Retired);
        }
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
        if !policy.before_receive() {
            return Err(Error::Retired);
        }
        protocol.due(&mut socket, active, &mut false, || {}).await?;
        // The two select branches share a stack flag. Relaxed access keeps
        // the future Send without synchronizing with another task.
        let closing = AtomicU8::new(OPEN);
        let expiry = protocol.heart.scheduled_expiry();
        let origin = protocol.origin;
        let message = tokio::select! {
            biased;
            _=retired(active)=>return Err(Error::Retired),
            wake=protocol.wake_read(&closing)=>{wake?;continue},
            result=socket.receive_observed(|m| {
                if m.is_close() {
                    closing.store(close_state(expiry, origin.elapsed()),Relaxed);
                    #[cfg(test)]
                    if BLOCK_CLOSE.take() {
                        hold_control_write();
                        CLOSE_SEEN.set(true);
                    }
                }
                #[cfg(test)]
                if m.is_ping() {
                    PINGS_SEEN.set(PINGS_SEEN.get() + 1);
                    if BLOCK_PING.take() {
                        hold_control_write();
                    }
                }
            })=>result?,
        };
        let mut earlier = socket.received_before_send();
        let received_ns = wall()?.as_nanos() as i128;
        #[cfg(test)]
        {
            protocol.origin -= RECEIPT_DELAY.take();
        }
        if message.is_close() {
            current(active, generation)?;
            protocol.check_close(protocol.origin.elapsed(), closing.load(Relaxed))?;
            return if protocol.plan.deadline().is_some() {
                Err(Error::Incomplete)
            } else {
                Ok(())
            };
        }
        if T::ACCOUNT_INPUT && !policy.charge(message.len()) {
            return Err(Error::Retired);
        }
        let receipt = metrics.received();
        metrics.signal(Signal::Activity);
        let now = protocol
            .due(&mut socket, active, &mut earlier, || {})
            .await?;
        if !policy.active() {
            return Err(Error::Retired);
        }
        let start = metrics.begin();
        let packet = match &message {
            Message::Ping(_) | Message::Pong(_) => continue,
            Message::Text(t)
                if *t == "pong" && protocol.control(now, Input::Text(t), earlier)? =>
            {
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
        #[cfg(test)]
        {
            protocol.origin -= DECODE_DELAY.take();
        }
        let decode = metrics.decoded(start);
        let now = protocol
            .due(&mut socket, active, &mut earlier, || {})
            .await?;
        current(active, generation)?;
        if !policy.active() {
            return Err(Error::Retired);
        }
        match packet {
            Packet::Control(v) => {
                if protocol.control(now, Input::Json(&v), earlier)? {
                    continue;
                }
                if !policy.active() {
                    return Err(Error::Retired);
                }
                protocol
                    .plan
                    .ack_if(protocol.plan.generation(), now, &v, |request| {
                        !socket.received_before(dispatched[request])
                    })?;
                if let Some(i) = (0..N).find(|i| protocol.plan.state(*i) == Some(State::Rejected)) {
                    return Err(Error::Rejected(i));
                }
                current(active, generation)?;
                observe(&protocol.plan);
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
                if !policy.active() {
                    return Err(Error::Retired);
                }
                // Instrumentation and policy hooks may have observed a retirement.
                current(active, generation)?;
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
