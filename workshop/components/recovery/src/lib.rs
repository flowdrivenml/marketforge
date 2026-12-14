//! Single-stream, bounded public snapshot recovery. Authority stays in D08.
mod plan;
use futures_util::{FutureExt, Stream as Updates, StreamExt};
use marketforge_books::Error as BookError;
use marketforge_depth_decoding::{Catalog, Decoder, Field, Route};
use marketforge_http::{Client, Config, Request, Response};
use marketforge_integrity::{Bridge, Checksum, Error as Integrity, Message, RestImage, Stream};
use marketforge_sdk::{
    Transmission,
    depth::{Absolute, Apply, Snapshot},
    http::HttpTransport,
};
use plan::Plan;
use std::{
    collections::VecDeque,
    net::SocketAddr,
    time::{Duration, Instant, SystemTime},
};
use tokio::time::sleep_until;

#[derive(Clone, Copy, Debug)]
pub enum Endpoint {
    Catalog,
    Loopback(SocketAddr),
}

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Actual native request size. For Bybit full use the fixed 10,000-side cap.
    pub depth: u16,
    pub frames: usize,
    /// WS slot capacity and payload allocations. HTTP uses Config::max_response_bytes.
    pub bytes: usize,
    pub attempts: u16,
    pub backoff: Duration,
    pub total: Duration,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StreamId {
    pub subscription: u64,
    pub generation: u64,
}

/// Already demultiplexed application messages in receipt order. The source
/// must preserve unread items between polls, including on cancellation.
pub enum Input {
    Frame {
        stream: StreamId,
        bytes: Vec<u8>,
        received_ns: i128,
    },
    Interrupt(StreamId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Attempt {
    pub stream: StreamId,
    /// Unique within the owner, including across recoveries.
    pub request: u64,
    pub number: u16,
}

#[derive(Clone, Copy, Debug)]
pub struct Cost<'a> {
    pub attempt: Attempt,
    pub route: Route<'a>,
    pub path: &'static str,
    pub weight: u16,
}

/// Reserve against the caller's shared venue/endpoint/IP budgets. No automatic
/// refunds on cancellation. Callbacks run inline and must not block.
pub trait Budget {
    fn reserve(&mut self, cost: Cost<'_>) -> bool;
    /// Also called for a response whose body is subsequently interrupted.
    fn status(&mut self, cost: Cost<'_>, status: u16);
    fn response(&mut self, cost: Cost<'_>, response: &Response<Vec<u8>>);
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid recovery bounds")]
    Bounds,
    #[error("unsupported snapshot or incompatible subscription")]
    Route,
    #[error("incompatible native denomination or contract")]
    Units,
    #[error("shared budget refused request")]
    Budget,
    #[error("update source interrupted")]
    Interrupted,
    #[error("snapshot deadline elapsed")]
    Expired,
    #[error("WS retention limit exceeded")]
    Overflow,
    #[error("HTTP status {0}")]
    Status(u16),
    #[error("incomplete or encoded HTTP body")]
    Framing,
    #[error("HTTP attempt failed")]
    Transport(#[from] marketforge_http::Failure),
    #[error("invalid native depth message")]
    Decode(#[from] marketforge_depth_decoding::Error),
    #[error("depth integrity {0:?}")]
    Integrity(Integrity),
}

impl From<Integrity> for Error {
    fn from(value: Integrity) -> Self {
        Self::Integrity(value)
    }
}

impl Error {
    fn retryable(&self) -> bool {
        matches!(
            self,
            Self::Integrity(Integrity::Gap | Integrity::Unmatched | Integrity::Reset)
                | Self::Transport(marketforge_http::Failure {
                    transmission: Transmission::NotSent,
                    ..
                })
        )
    }
}

#[derive(Debug)]
pub struct Failure {
    pub attempt: Attempt,
    pub error: Error,
    /// None means a complete HTTP response was received.
    pub transmission: Option<Transmission>,
}

struct Frame {
    bytes: Vec<u8>,
    received_ns: i128,
}

struct Buffer {
    slots: VecDeque<Frame>,
    payload_bytes: usize,
    id: StreamId,
    limits: marketforge_integrity::Limits,
}

const BURST: usize = 8;

async fn cooperate(ready: &mut usize) {
    *ready += 1;
    if *ready == BURST {
        tokio::task::yield_now().await;
        *ready = 0;
    }
}

impl Buffer {
    fn check(&self) -> Result<(), Error> {
        if Instant::now() >= self.limits.deadline {
            Err(Error::Expired)
        } else {
            Ok(())
        }
    }

    fn accept(&self, input: Option<Input>) -> Result<Option<Frame>, Error> {
        match input {
            Some(Input::Frame {
                stream,
                bytes,
                received_ns,
            }) if stream == self.id => {
                if bytes.capacity() > self.limits.bytes {
                    return Err(Error::Overflow);
                }
                Ok(Some(Frame { bytes, received_ns }))
            }
            Some(Input::Frame { stream, .. } | Input::Interrupt(stream))
                if stream.subscription == self.id.subscription
                    && stream.generation > self.id.generation =>
            {
                Err(Error::Interrupted)
            }
            Some(Input::Frame { .. }) => Ok(None),
            Some(Input::Interrupt(stream)) if stream != self.id => Ok(None),
            _ => Err(Error::Interrupted),
        }
    }

    fn retain(&mut self, f: Frame) -> Result<(), Error> {
        let bytes = self
            .payload_bytes
            .checked_add(f.bytes.capacity())
            .ok_or(Error::Overflow)?;
        if self.slots.len() >= self.limits.frames
            || bytes > self.limits.bytes
            || self.slots.try_reserve_exact(1).is_err()
            || self.slots.capacity() > (self.limits.bytes - bytes) / size_of::<Frame>()
        {
            return Err(Error::Overflow);
        }
        self.payload_bytes = bytes;
        self.slots.push_back(f);
        Ok(())
    }

    /// The timer and transport stay pinned as new frames arrive.
    async fn during<T>(
        &mut self,
        input: &mut (impl Updates<Item = Input> + Unpin),
        operation: impl Future<Output = T>,
    ) -> Result<T, Error> {
        let clock = sleep_until(self.limits.deadline.into());
        tokio::pin!(operation, clock);
        // A ready interrupt wins the first poll. After each accepted or
        // ignored input, give the pinned operation a poll with our waker.
        // Bound synchronous work even for streams without cooperative I/O.
        let mut ready = 0;
        loop {
            self.check()?;
            let result = tokio::select! {
                biased;
                _ = &mut clock => return Err(Error::Expired),
                item = input.next() => {
                    if let Some(frame) = self.accept(item)? {
                        self.retain(frame)?;
                    }
                    self.check()?;
                    futures_util::poll!(operation.as_mut())
                },
                result = &mut operation => std::task::Poll::Ready(result),
            };
            if let std::task::Poll::Ready(value) = result {
                self.check()?;
                return Ok(value);
            }
            cooperate(&mut ready).await;
        }
    }

    async fn next(
        &self,
        ready: &mut usize,
        input: &mut (impl Updates<Item = Input> + Unpin),
    ) -> Result<Frame, Error> {
        let clock = sleep_until(self.limits.deadline.into());
        tokio::pin!(clock);
        loop {
            cooperate(ready).await;
            self.check()?;
            tokio::select! {
                _ = &mut clock => return Err(Error::Expired),
                item = input.next() => if let Some(frame) = self.accept(item)? {
                    return Ok(frame)
                },
            }
        }
    }
}

/// No background task, implicit retry or out-of-band result delivery. Dropping
/// run() cancels the borrowed operation and invalidates its private D08 guard.
pub struct Recovery {
    catalog: Catalog,
    client: Client,
    limits: Limits,
    endpoint: Endpoint,
    counter: u64,
    polled: bool,
}

impl Recovery {
    pub fn new(endpoint: Endpoint, http: Config, limits: Limits) -> Result<Self, Error> {
        if limits.frames == 0
            || limits.bytes == 0
            || limits.attempts == 0
            || limits.total.is_zero()
            || limits.depth == 0
            || Instant::now().checked_add(limits.total).is_none()
            || (limits.attempts > 1 && (limits.backoff.is_zero() || limits.backoff >= limits.total))
        {
            return Err(Error::Bounds);
        }
        Ok(Self {
            endpoint,
            limits,
            catalog: Catalog::load().map_err(|_| Error::Route)?,
            client: Client::new(http).map_err(|_| Error::Bounds)?,
            counter: 0,
            polled: false,
        })
    }

    /// Validate the complete REST/WS pair before dialing either endpoint.
    /// Keep a loopback session from accidentally requesting a public snapshot.
    pub fn validate(
        &self,
        instrument: marketforge_depth_decoding::Instrument<'_>,
        loopback: bool,
    ) -> Result<(), Error> {
        if matches!(self.endpoint, Endpoint::Loopback(_)) != loopback {
            return Err(Error::Route);
        }
        Plan::new(&self.catalog, instrument, self.limits.depth, self.endpoint).map(|_| ())
    }

    /// Inspect after dropping a polled recovery future and before the next run.
    pub fn failed_transmission(&self) -> Option<Transmission> {
        if self.polled {
            self.client.failed_transmission()
        } else {
            Some(Transmission::NotSent)
        }
    }

    pub async fn run<'a, B, P, Q, K>(
        &mut self,
        stream: &mut Stream<'a, B, P, Q, K>,
        id: StreamId,
        input: &mut (impl Updates<Item = Input> + Unpin),
        budget: &mut impl Budget,
    ) -> Result<Attempt, Failure>
    where
        P: Field<Value = i64>,
        Q: Field<Value = i64>,
        K: Checksum,
        B: Apply<Message<'a, Snapshot, P, Q>, Error = BookError>
            + Apply<Message<'a, Absolute, P, Q>, Error = BookError>,
    {
        let start = Instant::now();
        let limits = marketforge_integrity::Limits {
            frames: self.limits.frames,
            bytes: self.limits.bytes,
            deadline: start.checked_add(self.limits.total).unwrap_or(start),
        };
        let mut number = 1;
        loop {
            self.polled = false;
            let attempt = Attempt {
                stream: id,
                request: self.counter,
                number,
            };
            let mut buffer = Buffer {
                slots: VecDeque::new(),
                payload_bytes: 0,
                id,
                limits,
            };
            let result = async {
                let mut bridge = stream.recover(id.generation, Instant::now(), limits)?;
                self.counter = self.counter.checked_add(1).ok_or(Error::Bounds)?;
                let instrument = bridge.binding().instrument;
                let plan = Plan::new(&self.catalog, instrument, self.limits.depth, self.endpoint)?;
                let cost = Cost {
                    attempt,
                    route: instrument.route,
                    path: plan.path,
                    weight: plan.weight,
                };
                if number > 1 {
                    buffer
                        .during(input, tokio::time::sleep(self.limits.backoff))
                        .await?;
                }
                let mut request = Request::get(&plan.url);
                if plan.gate_decimal_sizes {
                    request = request.header("X-Gate-Size-Decimal", "1");
                }
                let request = request.body(Vec::new()).map_err(|_| Error::Route)?;
                buffer.check()?;
                if !budget.reserve(cost) {
                    return Err(Error::Budget);
                }
                buffer.check()?;
                let response = buffer
                    .during(input, async {
                        self.polled = true;
                        self.client
                            .execute_observed_status(
                                request,
                                || {},
                                |s| budget.status(cost, s),
                                || {},
                            )
                            .await
                    })
                    .await??;
                let received_ns = SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .map_err(|_| Error::Bounds)?
                    .as_nanos() as i128;
                budget.response(cost, &response);
                validate(&response)?;
                let frame = plan.rest.decode(response.body())?;
                let mut context = bridge.binding();
                context.instrument.route = frame.metadata.route;
                let image = RestImage {
                    context,
                    limit: self.limits.depth,
                    frame,
                    received_ns,
                };
                bridge.begin_rest(id.generation, Instant::now(), image)?;
                drop(response);
                replay(&mut bridge, &plan.ws, &mut buffer, input).await
            }
            .await;
            match result {
                Ok(()) => return Ok(attempt),
                Err(e)
                    if number < self.limits.attempts
                        // An unread tail may contain a newer position, a gap or
                        // malformed input. Never discard it to start a retry.
                        && buffer.slots.is_empty()
                        && e.retryable()
                        && Instant::now() < limits.deadline =>
                {
                    number += 1
                }
                Err(error) => {
                    return Err(Failure {
                        attempt,
                        error,
                        transmission: self.failed_transmission(),
                    });
                }
            }
        }
    }
}

fn validate(response: &Response<Vec<u8>>) -> Result<(), Error> {
    let code = response.status().as_u16();
    if code != 200 {
        return Err(Error::Status(code));
    }
    let h = response.headers();
    if h.contains_key("content-range")
        || h.contains_key("content-encoding")
        || !(h.contains_key("content-length")
            || h.get("transfer-encoding")
                .is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"chunked")))
    {
        return Err(Error::Framing);
    }
    Ok(())
}

async fn replay<'a, B, P, Q, K>(
    bridge: &mut Bridge<'_, 'a, '_, B, P, Q, K>,
    decoder: &Decoder<'_>,
    buffer: &mut Buffer,
    input: &mut (impl Updates<Item = Input> + Unpin),
) -> Result<(), Error>
where
    P: Field<Value = i64>,
    Q: Field<Value = i64>,
    K: Checksum,
    B: Apply<Message<'a, Snapshot, P, Q>, Error = BookError>
        + Apply<Message<'a, Absolute, P, Q>, Error = BookError>,
{
    let generation = buffer.id.generation;
    let mut advance = |frame: Frame| {
        let native = decoder.decode(&frame.bytes)?;
        Ok::<_, Error>(bridge.advance(generation, Instant::now(), native, frame.received_ns)?)
    };
    let mut linked = false;
    let mut ready = 0;
    while let Some(frame) = buffer.slots.pop_front() {
        cooperate(&mut ready).await;
        buffer.check()?;
        linked = advance(frame)?;
    }
    // Release slot backing before admitting a separately budgeted live frame.
    buffer.slots = VecDeque::new();
    while !linked {
        linked = advance(buffer.next(&mut ready, input).await?)?;
    }
    // A link may arrive alongside further updates or an interruption,
    // including while parsing the response. Publish at the first Pending
    // boundary after the link. End of input is a loss of authority.
    loop {
        // Yield outside the readiness probe. Only input Pending ends the drain.
        cooperate(&mut ready).await;
        buffer.check()?;
        let Some(item) = input.next().now_or_never() else {
            break;
        };
        if let Some(frame) = buffer.accept(item)? {
            advance(frame)?;
        }
    }
    bridge.finish(generation, Instant::now())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, future::poll_fn, task::Poll};

    #[tokio::test]
    async fn stale_input_cannot_starve_the_operation_or_hide_an_interrupt() {
        let id = StreamId {
            subscription: 5,
            generation: 2,
        };
        let mut buffer = Buffer {
            id,
            limits: marketforge_integrity::Limits {
                frames: 1,
                bytes: 128,
                deadline: Instant::now() + Duration::from_secs(2),
            },
            slots: VecDeque::new(),
            payload_bytes: 0,
        };
        let polls = Cell::new(0);
        let operation = poll_fn(|_| {
            polls.set(polls.get() + 1);
            Poll::<()>::Pending
        });
        let mut input = futures_util::stream::iter(
            (0..32)
                .map(|i| {
                    assert_eq!(polls.get(), i);
                    Input::Interrupt(StreamId {
                        generation: 1,
                        ..id
                    })
                })
                .chain([Input::Interrupt(id)]),
        );
        assert!(matches!(
            buffer.during(&mut input, operation).await,
            Err(Error::Interrupted)
        ));
        assert_eq!(polls.get(), 32);
        assert!(buffer.slots.is_empty());
    }
}
