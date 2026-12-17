//! Offline historical trades. A loopback HTTP peer can supply pages, never
//! authority to join identity domains. The owner retains one suspended gate.
mod acquisition;
mod reconcile;

pub use acquisition::{Budget, Cost, Coverage, NativePage, Pagination};

use marketforge_admission::{
    self as admission, Action, Candidate, ContentAwareWindow, Contract, Decision, Eviction, Gate,
    Identity, Kind, OrderPolicy, RequestRecovery, Sequence, Unordered,
};
use marketforge_numerical::{Decimal, DecimalDecoder};
use marketforge_trades::{
    Feed, Group, Id, Market, Route,
    normalize::{Details, Execution, Instrument, Native, Output, Side},
};
use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub pages: usize,
    pub page_size: u16,
    /// All returned rows, including overlap.
    pub records: usize,
    pub response_bytes: usize,
    /// Decoded observations including the trigger.
    pub events: usize,
    pub bytes: usize,
    pub elapsed: Duration,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid configuration or arithmetic overflow")]
    Bounds,
    #[error("incompatible individual trade binding")]
    Binding,
    #[error("obsolete generation or attempt")]
    Stale,
    #[error("no recoverable suspension")]
    State,
    #[error("live input interrupted")]
    Interrupted,
    #[error("live retention exhausted")]
    Buffer,
    #[error("recovery deadline elapsed")]
    Deadline,
    #[error("page or record budget exhausted")]
    Budget,
    #[error("HTTP transport failed")]
    Transport(#[from] marketforge_http::Failure),
    #[error("HTTP status {0}")]
    Status(u16),
    #[error("venue refused the request")]
    Venue,
    #[error("incomplete or inconsistent page")]
    Page,
    #[error("invalid trade data")]
    Decode(#[from] marketforge_trades::Error),
    #[error("invalid receipt clock")]
    Clock,
    #[error("historical cursor failed to advance")]
    Cursor,
    #[error("unproven historical and live identity equivalence")]
    Unproven,
    #[error("incomplete history or discontinuous live suffix")]
    Coverage,
    #[error("conflicting observation for identity {0}")]
    Conflict(u64),
    #[error("financial admission failed: {0:?}")]
    Admission(admission::Error),
    #[error("downstream declined the complete batch")]
    Delivery,
}

impl From<admission::Error> for Error {
    fn from(error: admission::Error) -> Self {
        Self::Admission(error)
    }
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fill {
    pub side: Side,
    pub event_ns: i128,
    pub price: Decimal,
    pub base: Decimal,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    pub id: u64,
    pub fill: Fill,
    pub feed: Feed,
    pub received_ns: i128,
}

impl Observation {
    fn project(
        row: &Execution<'_, Decimal, Decimal, Details<'_>>,
        feed: Feed,
        received_ns: i128,
    ) -> Result<Self> {
        let (Id::Number(id), Group::Individual) = (row.metadata.id, row.group) else {
            return Err(Error::Binding);
        };
        Ok(Self {
            id,
            fill: Fill {
                side: row.side,
                event_ns: row.event_ns,
                price: row.price,
                base: row.quantity,
            },
            feed,
            received_ns,
        })
    }

    fn candidate<O: OrderPolicy>(
        self,
    ) -> std::result::Result<Candidate<'static, Fill>, admission::Error> {
        Ok(Candidate {
            identity: Identity::Number(self.id),
            sequence: (O::REQUIRED == Sequence::Consecutive).then_some((self.id, self.id)),
            proof: self.fill,
        })
    }
}

/// An owned, fixed-size projection. The only borrow is the authoritative
/// instrument binding, independent of the lifetime of the WS message.
#[derive(Clone, Copy, Debug)]
pub struct Live<'d> {
    instrument: Instrument<'d>,
    generation: u64,
    row: Observation,
}

impl<'d> Live<'d> {
    pub fn from_batch<'a>(
        instrument: Instrument<'d>,
        generation: u64,
        batch: &Output<'a, DecimalDecoder, Native<DecimalDecoder>, Details<'a>>,
    ) -> Result<Self> {
        let feed = batch.settings().route().feed;
        let [row] = batch.frame().trades.as_slice() else {
            return Err(Error::Binding);
        };
        if feed != Feed::BinanceTrade || batch.settings().instrument() != instrument {
            return Err(Error::Binding);
        }
        Ok(Self {
            instrument,
            generation,
            row: Observation::project(row, feed, batch.received_ns.ok_or(Error::Clock)?)?,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Discontinuity {
    Interrupted,
    Admission(Decision),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Suspension {
    pub generation: u64,
    pub cause: Discontinuity,
    pub trigger: Observation,
    /// A lost or invalid tail makes a retry unsafe.
    pub interrupted: bool,
}

struct Pending {
    evidence: Suspension,
    tail: Vec<Observation>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Accepted(Observation),
    Suppressed,
    Suspended,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Attempt {
    pub generation: u64,
    pub number: u64,
}

type Admission<'d, O> = Gate<Route<'d>, ContentAwareWindow<Fill>, O, RequestRecovery>;

// A within-source ordering guarantee alone never attests a cross-source join.
#[derive(Clone, Copy)]
enum Domains {
    Separate,
    #[cfg(test)]
    Common,
}

impl Domains {
    fn joinable(self) -> bool {
        match self {
            Self::Separate => false,
            #[cfg(test)]
            Self::Common => true,
        }
    }
}

/// Fields and policy construction are private. The public constructor always
/// uses the existing unordered, separate Binance spot identity domains.
pub struct Recovery<'d, O = Unordered> {
    instrument: Instrument<'d>,
    route: Route<'d>,
    gate: Admission<'d, O>,
    domains: Domains,
    baseline: Option<Observation>,
    pending: Option<Pending>,
    attempt: Attempt,
    failed: Option<marketforge_sdk::Transmission>,
    limits: Limits,
}

impl<'d> Recovery<'d> {
    pub fn new(instrument: Instrument<'d>, generation: u64, limits: Limits) -> Result<Self> {
        Self::bind(instrument, generation, limits, Unordered, Domains::Separate)
    }
}

impl<'d, O: OrderPolicy> Recovery<'d, O> {
    fn bind(
        instrument: Instrument<'d>,
        generation: u64,
        limits: Limits,
        order: O,
        domains: Domains,
    ) -> Result<Self> {
        use marketforge_trades::normalize::{Denomination, Exchange};
        if (domains.joinable() && O::REQUIRED != Sequence::Consecutive)
            || instrument.exchange != Exchange::Binance
            || instrument.market != Market::Spot
            || instrument.native != Denomination::Base
            || instrument.contract.is_some()
            || instrument.symbol.is_empty()
            || !instrument.symbol.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            return Err(Error::Binding);
        }
        if limits.pages == 0
            || limits.page_size == 0
            || limits.records == 0
            || limits.response_bytes == 0
            || limits.events == 0
            || limits.bytes < size_of::<Observation>()
            || limits.elapsed.is_zero()
            || tokio::time::Instant::now()
                .checked_add(limits.elapsed)
                .is_none()
        {
            return Err(Error::Bounds);
        }
        std::alloc::Layout::array::<Observation>(limits.records).map_err(|_| Error::Bounds)?;
        let route = Route {
            feed: Feed::BinanceTrade,
            market: Market::Spot,
            symbol: instrument.symbol,
        };
        let limit = limits
            .records
            .checked_add(limits.events)
            .ok_or(Error::Bounds)?;
        let gate = Gate::new(
            route,
            Contract {
                identity: Kind::Numeric,
                sequence: O::REQUIRED,
                recovery: domains.joinable(),
            },
            generation,
            limit,
            ContentAwareWindow::new(limit, 8, Eviction::Fifo)?,
            order,
            RequestRecovery,
        )?;
        Ok(Self {
            instrument,
            route,
            gate,
            domains,
            baseline: None,
            pending: None,
            failed: None,
            attempt: Attempt {
                generation,
                number: 0,
            },
            limits,
        })
    }

    pub fn baseline(&self) -> Option<Observation> {
        self.baseline
    }

    pub fn suspension(&self) -> Option<Suspension> {
        self.pending.as_ref().map(|p| p.evidence)
    }

    pub fn buffered(&self) -> usize {
        self.pending.as_ref().map_or(0, |p| 1 + p.tail.len())
    }

    pub fn reconnect(&mut self, generation: u64) -> Result<()> {
        self.gate.reconnect(generation)?;
        self.attempt.generation = generation;
        if let Some(p) = &mut self.pending {
            p.evidence.interrupted = true;
        }
        Ok(())
    }

    fn validate(&self, input: Live<'d>) -> Result<()> {
        if input.instrument != self.instrument {
            return Err(Error::Binding);
        }
        if input.generation != self.attempt.generation {
            return Err(Error::Stale);
        }
        Ok(())
    }

    /// Ordinary admission. An unresolved interruption blocks new admission.
    pub fn observe(&mut self, input: Live<'d>) -> Result<Outcome> {
        self.validate(input)?;
        let row = input.row;
        match self.gate.admit(
            &self.route,
            input.generation,
            std::iter::once(row.candidate::<O>()),
        ) {
            Ok(decisions) if decisions[0].action == Action::Accept => {
                self.baseline = Some(row);
                Ok(Outcome::Accepted(row))
            }
            Ok(_) => Ok(Outcome::Suppressed),
            Err(admission::Error::Stopped { decision, .. }) => {
                self.hold(row, Discontinuity::Admission(decision));
                Ok(Outcome::Suspended)
            }
            Err(error) => Err(error.into()),
        }
    }

    /// External loss was reported before this row. No numeric inference is
    /// made about which observations were missed.
    pub fn interrupt(&mut self, trigger: Live<'d>) -> Result<()> {
        self.validate(trigger)?;
        if self.pending.is_some() || self.baseline.is_none() {
            return Err(Error::State);
        }
        self.gate.suspend(trigger.generation)?;
        self.hold(trigger.row, Discontinuity::Interrupted);
        Ok(())
    }

    fn hold(&mut self, trigger: Observation, cause: Discontinuity) {
        self.pending = Some(Pending {
            evidence: Suspension {
                generation: self.attempt.generation,
                cause,
                trigger,
                interrupted: false,
            },
            tail: Vec::new(),
        });
    }

    /// Charge actual decoded slot capacity, including the trigger. A consumed
    /// input that cannot be retained invalidates the entire pending splice.
    pub fn retain(&mut self, input: Result<Live<'d>>) -> Result<()> {
        let checked = input.and_then(|item| self.validate(item).map(|()| item.row));
        let p = self.pending.as_mut().ok_or(Error::State)?;
        if p.evidence.interrupted {
            return Err(Error::Interrupted);
        }
        p.evidence.interrupted = true;
        let row = checked?;
        let slots = self
            .limits
            .events
            .min(self.limits.bytes / size_of::<Observation>());
        if p.tail.len() >= slots - 1 {
            return Err(Error::Buffer);
        }
        p.tail.try_reserve_exact(1).map_err(|_| Error::Buffer)?;
        if p.tail.capacity() >= slots {
            return Err(Error::Buffer);
        }
        p.tail.push(row);
        p.evidence.interrupted = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
