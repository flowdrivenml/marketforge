//! Single-goal local spot buy model. No connectivity or credential interfaces.
use crate::lifecycle::{Attempt, Fault, Intent, Limits, Owner, Scope, SendState, Source, Tracker};
use crate::{AccountMode, Binding, BybitIntent, Product, Terms};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain};
use marketforge_sdk::execution::*;
use marketforge_sdk::numerical::Denomination::Base;
use serde::{Deserialize, Serialize};

const OWNER: Owner = Owner {
    physical: 1,
    generation: 1,
    namespace: 1,
};
pub const MAX_EVENTS: usize = 4096;
pub const MAX_ORDERS: usize = 128;

fn terms() -> Terms<'static> {
    Terms {
        instrument: Instrument {
            account: Account {
                environment: Environment::BybitDemo,
                id: "local",
            },
            category: Category::Spot,
            symbol: "BASEQUOTE",
            revision: 1,
        },
        mode: AccountMode::BybitUnified,
        base: "BASE",
        quote: "QUOTE",
        tick: Decimal::ONE,
        lot: Decimal::ONE,
        product: Product::Spot {
            quote_step: Decimal::ONE,
        },
    }
}

fn base(value: &str) -> Quantity<&str> {
    Quantity { value, unit: Base }
}

#[derive(Clone, Copy, Debug)]
pub struct Plan {
    pub goal: u32,
    pub max_position: u32,
    pub max_price: u32,
    pub latency_ms: u64,
    pub fee_bps: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Signal {
    #[default]
    Quote,
    Gap,
    Resume,
    LosePlacement,
    Stop,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub time_ms: u64,
    pub available_ms: u64,
    pub ask: u32,
    pub size: u32,
    #[serde(default, deserialize_with = "crate::workload::label")]
    pub signal: Signal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Configuration,
    Observation,
    Capacity,
    Overflow,
    Lifecycle(Fault),
    Mismatch,
}

impl From<Fault> for Error {
    fn from(value: Fault) -> Self {
        Self::Lifecycle(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Place,
    Fill,
    Cancel,
    Cancelled,
    Uncertain,
    Refused,
    Pause,
    Resume,
    Stop,
}
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Record {
    pub time_ms: u64,
    pub available_ms: u64,
    pub action: Action,
    pub order: Option<u32>,
    pub quantity: u32,
    pub price: u32,
    pub reserved: u32,
}

#[derive(Default, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    #[default]
    Waiting,
    Working,
    Paused,
    Stopped,
    Uncertain,
    Filled,
    Refused,
}

#[derive(Default, Debug, PartialEq, Eq, Serialize)]
pub struct Outcome {
    pub trace: Vec<Record>,
    pub filled: u32,
    pub reserved: u32,
    pub spent: u64,
    pub fee_1e4: u128,
    pub status: State,
}

#[derive(Clone, Copy, Debug)]
pub struct Quote {
    pub time_ms: u64,
    pub available_ms: u64,
    pub ask: u32,
    pub size: u32,
    pub remaining: u32,
}

/// A policy sees the current available quote and its own working limit.
/// Returning another price requests a cancellation before any new admission.
pub trait Policy {
    fn limit(&mut self, quote: Quote, working: Option<u32>) -> u32;
}

pub struct Direct;
impl Policy for Direct {
    fn limit(&mut self, quote: Quote, working: Option<u32>) -> u32 {
        working.unwrap_or(quote.ask)
    }
}

pub struct Reprice;
impl Policy for Reprice {
    fn limit(&mut self, quote: Quote, _: Option<u32>) -> u32 {
        quote.ask
    }
}

struct Child {
    tracker: Tracker<'static>,
    number: u32,
    limit: u32,
    eligible: u64,
    cancel: Option<(Attempt, u64)>,
    executed: u32,
    fee: u128,
}

fn source(id: &str, revision: u64) -> Source<'_> {
    Source {
        owner: OWNER,
        order: Order {
            instrument: terms().instrument,
            order_id: id,
            client_id: None,
        },
        revision,
    }
}

impl Child {
    fn report(&mut self, revision: u64, now: u64, status: Status) -> Result<(), Error> {
        let id = self.number.to_string();
        let s = source(&id, revision);
        self.tracker.report(
            s,
            Report {
                order: s.order,
                time_ms: now,
                status,
                cumulative: base(&self.executed.to_string()),
                reason: None,
            },
        )?;
        let view = self.tracker.view();
        if view.order_gap.is_some()
            || view.execution_gap.is_some()
            || view.identified != Decimal::from(self.executed)
            || self.tracker.fee("QUOTE").unwrap_or(Decimal::ZERO)
                != Decimal::from_i128_with_scale(-(self.fee as i128), 4)
        {
            return Err(Error::Mismatch);
        }
        Ok(())
    }

    fn fill(
        &mut self,
        event: Event,
        revision: u64,
        qty: u32,
        cost: u128,
        done: bool,
    ) -> Result<(), Error> {
        let id = self.number.to_string();
        let s = source(&id, revision);
        let fee = if cost == 0 {
            String::from("0")
        } else {
            format!("-{}.{:04}", cost / 10000, cost % 10000)
        };
        self.tracker.fill(
            s,
            Fill {
                order: s.order,
                execution_id: &revision.to_string(),
                time_ms: event.time_ms,
                side: Side::Buy,
                price: &event.ask.to_string(),
                incremental: base(&qty.to_string()),
                fee: Some(Fee {
                    asset: "QUOTE",
                    amount: &fee,
                }),
            },
            "QUOTE",
        )?;
        self.executed += qty;
        self.fee += cost;
        self.report(
            revision,
            event.available_ms,
            if done {
                Status::Filled
            } else {
                Status::PartiallyFilled
            },
        )
    }
}

/// A fresh session starts flat. Errors consume the session, preventing reuse of
/// partially applied observations. No terminal fill is invented at end of input.
pub struct Paper<P> {
    policy: P,
    plan: Plan,
    scope: Scope,
    child: Option<Child>,
    closed: Vec<Child>,
    previous: Option<Event>,
    count: usize,
    outcome: Outcome,
}

impl<P: Policy> Paper<P> {
    pub fn new(plan: Plan, policy: P) -> Result<Self, Error> {
        if plan.goal == 0 || plan.max_price == 0 || plan.max_position == 0 || plan.fee_bps > 10000 {
            return Err(Error::Configuration);
        }
        Ok(Self {
            policy,
            plan,
            scope: Scope::default(),
            child: None,
            closed: Vec::new(),
            previous: None,
            count: 0,
            outcome: Outcome::default(),
        })
    }

    pub fn outcome(&self) -> &Outcome {
        &self.outcome
    }

    /// Read the evidence retained for a specific child until session shutdown.
    pub fn tracker(&self, order: u32) -> Option<&Tracker<'static>> {
        self.child
            .iter()
            .chain(&self.closed)
            .find(|c| c.number == order)
            .map(|c| &c.tracker)
    }

    fn record(&mut self, event: Event, action: Action, quantity: u32, price: u32) {
        self.outcome.trace.push(Record {
            time_ms: event.time_ms,
            available_ms: event.available_ms,
            action,
            order: self.child.as_ref().map(|x| x.number),
            quantity,
            price,
            reserved: self.outcome.reserved,
        });
    }

    fn place(&mut self, event: Event, limit: u32) -> Result<(), Error> {
        let qty = self.plan.goal - self.outcome.filled;
        if limit == 0 || limit > self.plan.max_price || self.plan.goal > self.plan.max_position {
            if event.signal == Signal::LosePlacement {
                return Err(Error::Observation);
            }
            self.outcome.status = State::Refused;
            self.record(event, Action::Refused, qty, limit);
            return Ok(());
        }
        if self.closed.len() >= MAX_ORDERS {
            return Err(Error::Capacity);
        }
        let eligible = event
            .available_ms
            .checked_add(self.plan.latency_ms)
            .ok_or(Error::Overflow)?;
        let price = limit.to_string();
        let size = qty.to_string();
        let decoder = || DecimalDecoder::new(Domain::NonNegative);
        Binding::new(terms(), decoder(), decoder())
            .map_err(Fault::from)?
            .validate(BybitIntent {
                instrument: terms().instrument,
                order_link_id: None,
                side: Side::Buy,
                pricing: Pricing::Limit {
                    price: price.as_str(),
                    policy: LimitPolicy::GoodTillCancelled,
                },
                quantity: base(&size),
                reduce_only: false,
            })
            .map_err(Fault::from)?;
        let mut tracker = self.scope.tracker(
            terms(),
            OWNER,
            Limits {
                attempts: 2,
                fills: 128,
                ..Limits::default()
            },
        )?;
        let attempt = tracker.reserve(
            0,
            Intent::Place {
                client_id: None,
                side: Side::Buy,
                total: base(&size),
                price: Some(&price),
            },
        )?;
        self.outcome.reserved = qty;
        let lost = event.signal == Signal::LosePlacement;
        tracker.transmit(
            attempt,
            if lost {
                SendState::Uncertain
            } else {
                SendState::Written
            },
        )?;
        let number = self.count as u32;
        let mut child = Child {
            tracker,
            number,
            limit,
            eligible,
            cancel: None,
            executed: 0,
            fee: 0,
        };
        if !lost {
            let id = number.to_string();
            let s = source(&id, 1);
            child.tracker.associate(OWNER, attempt, s.order)?;
            child.tracker.resolve(s, attempt, true)?;
            child.report(1, event.available_ms, Status::Live)?;
        }
        self.child = Some(child);
        self.outcome.status = if lost {
            State::Uncertain
        } else {
            State::Working
        };
        self.record(event, Action::Place, qty, limit);
        if lost {
            self.record(event, Action::Uncertain, qty, limit);
        }
        Ok(())
    }

    pub fn admit(mut self, event: Event) -> Result<Self, Error> {
        if self.count >= MAX_EVENTS {
            return Err(Error::Capacity);
        }
        if event.time_ms > event.available_ms
            || event.ask == 0
            || self
                .previous
                .is_some_and(|p| event.time_ms <= p.time_ms || event.available_ms < p.available_ms)
        {
            return Err(Error::Observation);
        }
        self.count += 1;
        self.previous = Some(event);
        let revision = self.count as u64 * 2;
        if matches!(
            self.outcome.status,
            State::Stopped | State::Uncertain | State::Filled
        ) {
            return Ok(self);
        }
        match event.signal {
            Signal::Gap | Signal::Stop => {
                let stop = event.signal == Signal::Stop;
                self.outcome.status = if stop { State::Stopped } else { State::Paused };
                self.record(event, if stop { Action::Stop } else { Action::Pause }, 0, 0);
                if self.child.is_some() {
                    self.cancel(event)?;
                    self.close(event, revision)?;
                }
                return Ok(self);
            }
            Signal::Resume if self.outcome.status == State::Paused => {
                self.record(event, Action::Resume, 0, 0);
            }
            Signal::Resume => return Err(Error::Observation),
            _ if self.outcome.status == State::Paused => return Ok(self),
            Signal::LosePlacement if self.child.is_some() => return Err(Error::Observation),
            _ => {}
        }
        if let Some(child) = &mut self.child {
            let mut done = false;
            if event.time_ms >= child.eligible
                && event.ask <= child.limit
                && event.size > 0
                && child
                    .cancel
                    .is_none_or(|(_, deadline)| event.time_ms <= deadline)
            {
                let qty = self.outcome.reserved.min(event.size);
                let value = u64::from(qty) * u64::from(event.ask);
                let fee = u128::from(value) * u128::from(self.plan.fee_bps);
                done = qty == self.outcome.reserved;
                child.fill(event, revision, qty, fee, done)?;
                self.outcome.spent += value;
                self.outcome.fee_1e4 += fee;
                self.outcome.reserved -= qty;
                self.outcome.filled += qty;
                self.record(event, Action::Fill, qty, event.ask);
            }
            if done {
                if let Some(child) = &mut self.child
                    && let Some((a, _)) = child.cancel
                {
                    child.tracker.resolve(
                        source(&child.number.to_string(), revision + 1),
                        a,
                        false,
                    )?;
                }
                self.closed.push(self.child.take().ok_or(Error::Mismatch)?);
                self.outcome.status = State::Filled;
                return Ok(self);
            }
            if let Some((_, deadline)) = self.child.as_ref().and_then(|c| c.cancel) {
                if event.time_ms < deadline {
                    return Ok(self);
                }
                self.close(event, revision + 1)?;
            }
        }
        let working = self.child.as_ref().map(|c| c.limit);
        let limit = self.policy.limit(
            Quote {
                time_ms: event.time_ms,
                available_ms: event.available_ms,
                ask: event.ask,
                size: event.size,
                remaining: self.plan.goal - self.outcome.filled,
            },
            working,
        );
        if let Some(current) = working {
            if limit != current {
                self.cancel(event)?;
            }
        } else {
            self.place(event, limit)?;
        }
        Ok(self)
    }

    fn cancel(&mut self, event: Event) -> Result<(), Error> {
        let child = self.child.as_mut().ok_or(Error::Mismatch)?;
        if child.cancel.is_none() {
            let deadline = if matches!(event.signal, Signal::Gap | Signal::Stop) {
                event.available_ms
            } else {
                event
                    .available_ms
                    .checked_add(self.plan.latency_ms)
                    .ok_or(Error::Overflow)?
            };
            let attempt = child.tracker.reserve(0, Intent::Cancel)?;
            child.tracker.transmit(attempt, SendState::Written)?;
            child.cancel = Some((attempt, deadline));
            let limit = child.limit;
            self.record(event, Action::Cancel, self.outcome.reserved, limit);
        }
        Ok(())
    }

    fn close(&mut self, event: Event, revision: u64) -> Result<(), Error> {
        let child = self.child.as_mut().ok_or(Error::Mismatch)?;
        let (attempt, _) = child.cancel.ok_or(Error::Mismatch)?;
        child
            .tracker
            .resolve(source(&child.number.to_string(), revision), attempt, true)?;
        child.report(
            revision,
            event.available_ms,
            if child.executed == 0 {
                Status::Cancelled
            } else {
                Status::PartiallyFilledCancelled
            },
        )?;
        let rest = self.outcome.reserved;
        self.outcome.reserved = 0;
        self.record(event, Action::Cancelled, rest, 0);
        self.closed.push(self.child.take().ok_or(Error::Mismatch)?);
        Ok(())
    }

    pub fn finish(self) -> Result<Outcome, Error> {
        if self.count == 0 {
            return Err(Error::Observation);
        }
        Ok(self.outcome)
    }
}

pub fn replay(plan: Plan, policy: impl Policy, events: &[Event]) -> Result<Outcome, Error> {
    events
        .iter()
        .copied()
        .try_fold(Paper::new(plan, policy)?, Paper::admit)?
        .finish()
}
