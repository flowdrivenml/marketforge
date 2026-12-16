//! One dedicated depth subscription and one bounded book per session.
// Specialize the common protocol against this composition's Error.
mod session {
    include!("session.rs");
}
use futures_util::{StreamExt, stream};
use marketforge_books::{Book, Change, Error as BookError};
use marketforge_depth::Level;
use marketforge_depth::{Input as FrameInput, StreamId};
use marketforge_depth_decoding::{
    Catalog, Decoder, Encoding, Exchange, Field, Market, Selection, Settings,
};
use marketforge_heartbeat::{self as hb, Input};
use marketforge_integrity::{
    Baseline, Binding, Current, Decision, Error as Integrity, Message as Batch, Observer, Policy,
    Stream,
};
#[cfg(feature = "live-depth")]
use marketforge_recovery::{self as recovery, Budget, Recovery};
use marketforge_sdk::{
    Transmission,
    depth::{Absolute, Apply, Side, Snapshot},
    heartbeat::Heartbeat,
    subscription::Requests,
    websocket::{SendError, WebSocket},
};
use marketforge_subscription::{self as sub, Plan, State};
use marketforge_websocket::{self as ws, Connection, Message};
pub(crate) use session::*;
use std::{
    cell::{Cell, RefCell},
    net::SocketAddr,
    time::Duration,
};
use tokio::time::Instant;

pub struct Config {
    pub peer: Option<SocketAddr>,
    pub id: StreamId,
    pub active: ActiveGeneration,
    pub transport: ws::Config,
    pub ack_timeout: Duration,
    pub reconnects: u16,
    pub backoff: Duration,
    pub publication_limit: Option<usize>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            peer: None,
            id: StreamId {
                subscription: 0,
                generation: 1,
            },
            active: None,
            transport: Default::default(),
            ack_timeout: Duration::from_secs(10),
            reconnects: 0,
            backoff: Duration::from_secs(1),
            publication_limit: None,
        }
    }
}

pub enum Event<'a, B> {
    Published {
        id: StreamId,
        book: &'a B,
        recovered: bool,
        /// Only a committed, continuous absolute edit can carry a difference.
        changes: Option<&'a [Change<i64, i64>]>,
    },
    Observation {
        id: StreamId,
        baseline: &'a Baseline,
        rows: &'a [(Side, Level<i64, i64>)],
        received_ns: i128,
    },
    Unverified(StreamId),
    Invalidated(StreamId),
    Recovering(StreamId),
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("incompatible depth connection, recovery or storage settings")]
    Configuration,
    #[error("transport control reply pending at the publication boundary")]
    ControlPending,
    #[error("retired generation")]
    Retired,
    #[error("subscription {0} expired")]
    Expired(usize),
    #[error("subscription rejected, incomplete or early buffer exhausted")]
    Unconfirmed,
    #[error("consumer declined depth event")]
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
    Decode(#[from] marketforge_depth_decoding::Error),
    #[error("depth integrity {0:?}")]
    Integrity(Integrity),
    #[cfg(feature = "live-depth")]
    #[error(transparent)]
    Pair(#[from] recovery::Error),
    #[cfg(feature = "live-depth")]
    #[error("recovery failed: {0:?}")]
    Recovery(recovery::Failure),
    #[error("invalid wall clock")]
    Clock,
}
impl From<Integrity> for Error {
    fn from(error: Integrity) -> Self {
        Self::Integrity(error)
    }
}

// A private journal during replay. Swap allocations instead of copying rows.
// No consumer access to this wrapper, including through the published book.
struct Journal<B> {
    book: B,
    changes: Vec<Change<i64, i64>>,
}

impl<C, S, M, const E: bool> Apply<M> for Journal<Book<C, i64, i64, (), S, E>>
where
    Book<C, i64, i64, (), S, E>: Apply<M, Error = BookError>,
{
    type Error = BookError;
    type Changes<'a>
        = ()
    where
        Self: 'a;
    fn apply(&mut self, message: &M) -> std::result::Result<(), BookError> {
        self.book.apply(message)?;
        if E {
            self.book.exchange_changes(&mut self.changes);
        }
        Ok(())
    }
}

struct Delivery<'a, B, F: FnMut(Event<'_, B>) -> bool> {
    id: StreamId,
    callback: RefCell<&'a mut F>,
    closed: Cell<bool>,
    marker: std::marker::PhantomData<B>,
}
impl<B, F: FnMut(Event<'_, B>) -> bool> Delivery<'_, B, F> {
    // Read and publication share a single pinned owner. Never retain a
    // callback borrow across a suspension point.
    fn close(&self) {
        if !self.closed.replace(true) {
            (self.callback.borrow_mut())(Event::Invalidated(self.id));
        }
    }

    fn send(&self, event: Event<'_, B>) -> Result<()> {
        (self.callback.borrow_mut())(event)
            .then_some(())
            .ok_or(Error::Backpressure)
    }
}
impl<B, F: FnMut(Event<'_, B>) -> bool> Drop for Delivery<'_, B, F> {
    fn drop(&mut self) {
        // Mandatory, idempotent revocation also covers dropped futures.
        self.close();
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Pending {
    Read,
    Probe,
    AutomaticReply,
    Closing,
}

#[cfg(test)]
thread_local! {
    pub static BEFORE_FLUSH: Cell<Option<Box<dyn FnOnce()>>> = const { Cell::new(None) };
    pub static HOLD_CLOSE: Cell<Option<tokio::sync::oneshot::Sender<()>>> = const { Cell::new(None) };
}

struct Socket<V: Profile> {
    protocol: Protocol<V, 1>,
    connection: Connection,
    active: ActiveGeneration,
    id: StreamId,
    encoding: Encoding,
    early: Option<FrameInput>,
}

impl<V: Profile> Socket<V> {
    async fn connect(
        config: &Config,
        plan: Plan<V, 1>,
        heart: V::Heart,
        encoding: Encoding,
        market: Market,
    ) -> Result<Self> {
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
        let extension = (V::EXCHANGE == Exchange::GateIo
            && market != Market::Spot
            && encoding == Encoding::Json)
            .then_some("X-Gate-Size-Decimal");
        let mut active = config.active.clone();
        let mut connection = tokio::select! {
            biased;
            _=retired(&mut active)=>return Err(Error::Retired),
            result=Connection::connect_with_flag(&endpoint,config.transport.clone(),extension)=>result?,
        };
        let mut protocol = Protocol {
            plan,
            heart,
            origin: Instant::now(),
        };
        current(&active, config.id.generation)?;
        let now = protocol
            .due(&mut connection, &mut active, &mut false, || {})
            .await?;
        let wire = protocol.plan.begin(0, now, wall()?.as_secs())?.to_owned();
        let dispatched = connection.input_boundary();
        let sent = protocol
            .timers()
            .send(&mut active, connection.send(Message::text(wire)))
            .await;
        if let Err(outcome) = delivery(&sent) {
            protocol.plan.failed(0, outcome)?;
        }
        sent?;
        let mut socket = Self {
            protocol,
            connection,
            active,
            id: config.id,
            encoding,
            early: None,
        };
        // Gate can send an image before its confirmation. Preserve one complete message.
        socket
            .read(Some(dispatched), &Cell::new(Pending::Read), || {})
            .await?;
        Ok(socket)
    }

    async fn read(
        &mut self,
        dispatched: Option<ws::InputBoundary>,
        pending: &Cell<Pending>,
        closed: impl Fn(),
    ) -> Result<Option<FrameInput>> {
        let confirming = dispatched.is_some();
        if !confirming && self.early.is_some() {
            return Ok(self.early.take());
        }
        let close = || {
            pending.set(Pending::Closing);
            closed();
            #[cfg(test)]
            if let Some(check) = BEFORE_FLUSH.take() {
                check();
            }
        };
        let p = &mut self.protocol;
        // Bound the work for one input poll even for a control-only flood.
        for _ in 0..64 {
            current(&self.active, self.id.generation)?;
            pending.set(Pending::Probe);
            p.due(&mut self.connection, &mut self.active, &mut false, close)
                .await?;
            pending.set(Pending::Read);
            let message = tokio::select! {
                biased;
                _=retired(&mut self.active)=>return Err(Error::Retired),
                _=async {
                    p.timers().wake().await;
                    // Keep the bounded automatic reply alive once Close is observed.
                    if matches!(pending.get(), Pending::Closing) {
                        std::future::pending::<()>().await;
                    }
                }=>continue,
                result=self.connection.receive_observed(|m|if m.is_close(){close()}else{pending.set(Pending::AutomaticReply)})=>result?,
            };
            #[cfg(test)]
            if message.is_close()
                && let Some(tx) = HOLD_CLOSE.take()
            {
                let _ = tx.send(());
                std::future::pending::<()>().await;
            }
            if message.is_close() {
                return Err(ws::Error::Closed.into());
            }
            let mut earlier = self.connection.received_before_send();
            let received_ns = wall()?.as_nanos() as i128;
            pending.set(Pending::Probe);
            let now = p
                .due(&mut self.connection, &mut self.active, &mut earlier, close)
                .await?;
            pending.set(Pending::Read);
            match &message {
                Message::Ping(_) | Message::Pong(_) => continue,
                Message::Text(t) if *t == "pong" && p.control(now, Input::Text(t), earlier)? => {
                    continue;
                }
                Message::Text(t)
                    if confirming || (V::EXCHANGE == Exchange::Bybit && t.contains("\"op\"")) =>
                {
                    let value: serde_json::Value =
                        serde_json::from_slice(t.as_bytes()).map_err(|_| sub::Error::Malformed)?;
                    if confirming
                        && (value.get("data").is_some()
                            || value.get("e").is_some()
                            || value.get("lastUpdateId").is_some()
                            || V::EXCHANGE == Exchange::GateIo
                                && value.get("event").is_none_or(|e| e != "subscribe"))
                    {
                        if self.encoding != Encoding::Json || self.early.is_some() {
                            return Err(Error::Unconfirmed);
                        }
                        self.early = Some(FrameInput::Frame {
                            stream: self.id,
                            received_ns,
                            bytes: t.as_bytes().to_vec(),
                        });
                        continue;
                    }
                    if value.get("data").is_some() || value.get("topic").is_some() {
                        return Err(Error::Unconfirmed);
                    }
                    pending.set(Pending::Probe);
                    let now = p
                        .due(&mut self.connection, &mut self.active, &mut earlier, close)
                        .await?;
                    pending.set(Pending::Read);
                    if p.control(now, Input::Json(&value), earlier)? {
                        continue;
                    }
                    p.plan.ack_if(p.plan.generation(), now, &value, |_| {
                        dispatched.is_some_and(|mark| !self.connection.received_before(mark))
                    })?;
                    if p.plan.state(0) != Some(State::Accepted) {
                        return Err(Error::Unconfirmed);
                    }
                    p.heart.observe(now, Input::Activity)?;
                    return Ok(None);
                }
                Message::Text(_) if self.encoding == Encoding::Json => (),
                Message::Binary(_) if self.encoding != Encoding::Json => (),
                _ => return Err(sub::Error::Encoding.into()),
            }
            p.heart.observe(now, Input::Activity)?;
            // Detach from transport read-ahead. D09 charges actual Vec capacity.
            let frame = FrameInput::Frame {
                stream: self.id,
                received_ns,
                bytes: message.into_data().to_vec(),
            };
            if confirming {
                if self.early.replace(frame).is_some() {
                    return Err(Error::Unconfirmed);
                }
                continue;
            }
            return Ok(Some(frame));
        }
        Err(ws::Error::Backpressure.into())
    }
}

type Store<'a, P, Q, S, const E: bool> = Book<Binding<'a, P, Q>, i64, i64, (), S, E>;

/// Independent per-subscription lifetime. The shared budget is caller owned.
/// A supplied watch fences the current generation. Its owner reconnects.
pub async fn run<'a, V: Profile, P: Field<Value = i64>, Q: Field<Value = i64>, S, const E: bool>(
    mut config: Config,
    book: Store<'a, P, Q, S, E>,
    #[cfg(feature = "live-depth")] mut rest: Option<&mut Recovery>,
    #[cfg(feature = "live-depth")] budget: &mut impl Budget,
    mut consume: impl FnMut(Event<'_, Store<'a, P, Q, S, E>>) -> bool,
) -> Result<usize>
where
    Store<'a, P, Q, S, E>: Apply<Batch<'a, Snapshot, P, Q>, Error = BookError>
        + Apply<Batch<'a, Absolute, P, Q>, Error = BookError>,
{
    let context = *book.context();
    let instrument = context.instrument;
    let route = instrument.route;
    if V::EXCHANGE != route.exchange
        || config.publication_limit == Some(0)
        || config.reconnects > 0
            && (config.active.is_some()
                || config.backoff.is_zero()
                || Instant::now().checked_add(config.backoff).is_none())
        || Instant::now().checked_add(config.ack_timeout).is_none()
        || config
            .id
            .generation
            .checked_add(config.reconnects.into())
            .is_none()
        || book.capacity_per_side().is_none_or(|cap| cap == 0)
        || book.header().is_some()
    {
        return Err(Error::Configuration);
    }
    let (catalog, selection, decoder, policy, rule) = prepare::<V>(instrument)?;
    #[cfg(feature = "live-depth")]
    let has_rest = rest.is_some();
    #[cfg(not(feature = "live-depth"))]
    let has_rest = false;
    #[cfg(feature = "live-depth")]
    if let Some(owner) = rest.as_ref() {
        owner.validate(instrument, config.peer.is_some())?;
    }
    if !has_rest
        && matches!(
            policy,
            Policy::SpotRange | Policy::FuturesRange | Policy::BybitFull
        )
    {
        return Err(Error::Configuration);
    }
    let mut state = if policy == Policy::Observation {
        None
    } else {
        let mut changes = Vec::new();
        if E {
            let count = book
                .capacity_per_side()
                .and_then(|n| n.checked_mul(2))
                .ok_or(Error::Configuration)?;
            changes
                .try_reserve_exact(count)
                .map_err(|_| Error::Configuration)?;
        }
        Some(Stream::<_, _, _, Current>::new(
            Journal { book, changes },
            context,
            config.id.generation,
        )?)
    };
    let settings = Settings::new(
        instrument.revision,
        instrument.native,
        context.price,
        context.quantity,
    )
    .convert(context.denomination, instrument.contract)?;
    let mut published = 0;
    for attempt in 0..=config.reconnects {
        if attempt > 0 {
            tokio::time::sleep(config.backoff).await;
            config.id.generation += 1;
            if let Some(stream) = &mut state {
                stream.restart(config.id.generation)?;
            }
        }
        let id = config.id;
        current(&config.active, id.generation)?;
        let mut observer = if state.is_none() {
            Some(Observer::new(route, id.generation, settings)?)
        } else {
            None
        };
        let plan = Plan::<V, 1>::new(
            &catalog,
            route.market,
            [selection],
            sub::Config {
                ack_timeout: config.ack_timeout,
                ..Default::default()
            },
        )?;
        let heart = V::heartbeat(rule)?;
        let out = Delivery {
            id,
            callback: RefCell::new(&mut consume),
            closed: Cell::new(false),
            marker: std::marker::PhantomData,
        };
        if attempt > 0 && !has_rest {
            out.send(Event::Recovering(id))?;
        }
        let result = async {
            let mut socket =
                Socket::connect(&config, plan, heart, route.encoding, route.market).await?;
            let failure = Cell::new(None);
            let pending = Cell::new(Pending::Read);
            // Keep one pinned B01 receive/write chain across D09 and normal reads.
            // No channel, detached task, cloned socket or uncharged queue.
            let input = stream::unfold(&mut socket, |socket| async {
                match socket.read(None, &pending, || out.close()).await {
                    Ok(Some(input)) => Some((input, socket)),
                    Ok(None) => None,
                    Err(error) => {
                        failure.set(Some(error));
                        Some((FrameInput::Interrupt(id), socket))
                    }
                }
            });
            tokio::pin!(input);
            let mut acquiring = has_rest;
            let mut replacement = attempt > 0;
            loop {
                let recovered = acquiring;
                let decision = if acquiring {
                    #[cfg(not(feature = "live-depth"))]
                    return Err(Error::Configuration);
                    #[cfg(feature = "live-depth")]
                    {
                        let stream = state.as_mut().ok_or(Error::Configuration)?;
                        out.send(Event::Recovering(id))?;
                        let result = rest
                            .as_mut()
                            .ok_or(Error::Configuration)?
                            .run(stream, id, &mut input, budget)
                            .await;
                        if let Some(error) = failure.take() {
                            return Err(error);
                        }
                        result.map_err(Error::Recovery)?;
                        // A suspended heartbeat write can own unread B01 frames.
                        match pending.get() {
                            Pending::Read => (),
                            Pending::Closing => return Err(ws::Error::Closed.into()),
                            Pending::AutomaticReply => return Err(Error::ControlPending),
                            Pending::Probe => {
                                return Err(Error::Interrupted {
                                    outcome: Transmission::Uncertain,
                                    ack: false,
                                    heartbeat: true,
                                    retired: false,
                                });
                            }
                        }
                        acquiring = false;
                        Decision::Image
                    }
                } else {
                    let Some(FrameInput::Frame {
                        bytes, received_ns, ..
                    }) = input.next().await
                    else {
                        return Err(failure.take().unwrap_or(Error::Unconfirmed));
                    };
                    let native = decoder.decode(&bytes);
                    if let Some(observer) = &mut observer {
                        if observer.observe(id.generation, &native?)? != Decision::Image {
                            continue;
                        }
                        let (baseline, rows) = observer.latest().ok_or(Error::Configuration)?;
                        current(&config.active, id.generation)?;
                        out.send(Event::Observation {
                            id,
                            baseline: &baseline,
                            rows,
                            received_ns,
                        })?;
                        published += 1;
                        if config.publication_limit == Some(published) {
                            break;
                        }
                        continue;
                    }
                    match state.as_mut().ok_or(Error::Configuration)?.receive(
                        id.generation,
                        native,
                        received_ns,
                    ) {
                        Ok(d) => d,
                        Err(Integrity::Gap | Integrity::Reset) if has_rest => {
                            out.send(Event::Invalidated(id))?;
                            acquiring = true;
                            continue;
                        }
                        Err(e) => return Err(e.into()),
                    }
                };
                if matches!(
                    decision,
                    Decision::Stale | Decision::Duplicate | Decision::Keepalive
                ) {
                    continue;
                }
                current(&config.active, id.generation)?;
                let stream = state.as_ref().ok_or(Error::Configuration)?;
                if let Some(journal) = stream.authoritative() {
                    let changes = if E && decision != Decision::Image {
                        Some(journal.changes.as_slice())
                    } else {
                        None
                    };
                    out.send(Event::Published {
                        id,
                        book: &journal.book,
                        recovered: recovered || replacement,
                        changes,
                    })?;
                    replacement = false;
                    published += 1;
                    if config.publication_limit == Some(published) {
                        break;
                    }
                } else if stream.unverified().is_some() {
                    out.send(Event::Invalidated(id))?;
                    out.send(Event::Unverified(id))?;
                } else {
                    return Err(Error::Integrity(Integrity::Invalid));
                }
            }
            Ok(())
        }
        .await;
        match result {
            Ok(()) => return Ok(published),
            Err(
                Error::Transport(_)
                | Error::Heartbeat(_)
                | Error::Integrity(
                    Integrity::Gap
                    | Integrity::Reset
                    | Integrity::MissingImage
                    | Integrity::Checksum,
                ),
            ) if attempt < config.reconnects => continue,
            Err(error) => return Err(error),
        }
    }
    Err(Error::Configuration)
}

type Prepared<'a> = (
    Catalog,
    Selection<'a>,
    Decoder<'a>,
    Policy,
    marketforge_exchanges::HeartbeatRule,
);

fn prepare<V: Profile>(
    instrument: marketforge_depth_decoding::Instrument<'_>,
) -> Result<Prepared<'_>> {
    let route = instrument.route;
    if V::EXCHANGE != route.exchange {
        return Err(Error::Configuration);
    }
    use marketforge_depth::Denomination::*;
    let units = route.native_unit();
    if instrument.native != Native && instrument.native != units
        || instrument.contract.is_some_and(|c| {
            !matches!(
                (route.market, c.unit),
                (Market::Linear, Base) | (Market::Inverse, Quote)
            )
        })
    {
        return Err(Error::Configuration);
    }
    let catalog = Catalog::load().map_err(|_| Error::Configuration)?;
    let selection = Selection {
        name: route.name,
        symbol: route.symbol,
        depth: route.depth,
        interval_ms: route.interval_ms,
        encoding: route.encoding,
        product: route.product,
    };
    let decoder = Decoder::websocket(&catalog, V::EXCHANGE, route.market, selection)?
        .require_gate_decimal_sizes();
    if decoder.route() != route {
        return Err(Error::Configuration);
    }
    let policy = Policy::select(route)?;
    let rule = catalog
        .websocket(
            V::EXCHANGE,
            route.market,
            route.name,
            route.encoding,
            route.depth,
            route.interval_ms,
        )
        .map_err(|_| Error::Configuration)?
        .endpoint
        .protocol
        .heartbeat;

    Ok((catalog, selection, decoder, policy, rule))
}

/// Single-generation observation owner. No store or reconstruction state is constructed.
pub async fn observe<V: Profile, P: Field<Value = i64>, Q: Field<Value = i64>>(
    config: Config,
    context: Binding<'_, P, Q>,
    mut consume: impl FnMut(Event<'_, ()>) -> bool,
) -> Result<usize> {
    if config.reconnects != 0
        || config.publication_limit == Some(0)
        || Instant::now().checked_add(config.ack_timeout).is_none()
    {
        return Err(Error::Configuration);
    }
    let i = context.instrument;
    let (catalog, selection, decoder, _, rule) = prepare::<V>(i)?;
    let settings = Settings::new(i.revision, i.native, context.price, context.quantity)
        .convert(context.denomination, i.contract)?;
    let id = config.id;
    let mut observer = Observer::new(i.route, id.generation, settings)?;
    let plan = Plan::<V, 1>::new(
        &catalog,
        i.route.market,
        [selection],
        sub::Config {
            ack_timeout: config.ack_timeout,
            ..Default::default()
        },
    )?;
    let out = Delivery {
        id,
        callback: RefCell::new(&mut consume),
        closed: Cell::new(false),
        marker: std::marker::PhantomData,
    };
    current(&config.active, id.generation)?;
    let mut socket = Socket::connect(
        &config,
        plan,
        V::heartbeat(rule)?,
        i.route.encoding,
        i.route.market,
    )
    .await?;
    let pending = Cell::new(Pending::Read);
    let mut published = 0;
    loop {
        let Some(FrameInput::Frame {
            bytes, received_ns, ..
        }) = socket.read(None, &pending, || out.close()).await?
        else {
            return Err(Error::Unconfirmed);
        };
        if observer.observe(id.generation, &decoder.decode(&bytes)?)? != Decision::Image {
            continue;
        }
        let (baseline, rows) = observer.latest().ok_or(Error::Configuration)?;
        current(&config.active, id.generation)?;
        out.send(Event::Observation {
            id,
            baseline: &baseline,
            rows,
            received_ns,
        })?;
        published += 1;
        if config.publication_limit == Some(published) {
            return Ok(published);
        }
    }
}
