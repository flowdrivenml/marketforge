//! Independent capabilities for simulated execution. A transport outcome
//! ([`crate::Transmission`]) supplies neither a reply nor a financial event.

/// Account domains with disjoint identities. No production fallback.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Environment {
    BybitDemo,
    BybitTestnet,
    OkxDemo,
}

/// Non-secret account identifier, scoped to one simulated environment.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Account<'a> {
    pub environment: Environment,
    pub id: &'a str,
}

/// Correlation belongs to a session. Financial identities survive reconnects.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Request<'a> {
    pub account: Account<'a>,
    pub generation: u64,
    pub id: &'a str,
}

/// Acknowledgment means admitted for processing. Preserve explicit refusals
/// separately from unclassified results (including native timeouts).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ItemResult<'a> {
    Acknowledged { order_id: &'a str },
    Rejected { code: &'a str, reason: &'a str },
    Unresolved { code: &'a str, reason: &'a str },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Item<'a> {
    /// OKX item processing timestamp, distinct from gateway timestamps.
    pub time_ms: Option<u64>,
    pub category: Category,
    pub symbol: &'a str,
    pub client_id: Option<&'a str>,
    pub result: ItemResult<'a>,
}

/// Preserve native clocks where supplied. Never substitute local receipt time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReplyTime {
    Bybit {
        time_ms: Option<u64>,
    },
    Okx {
        in_us: Option<u64>,
        out_us: Option<u64>,
    },
}

/// Preserve native envelope code and item order, including mixed success.
/// Empty items supply no evidence about individual outcomes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reply<'a> {
    pub request: Request<'a>,
    pub timing: ReplyTime,
    pub code: &'a str,
    pub items: &'a [Item<'a>],
}

/// Only use Unchanged if the source explicitly guarantees this meaning.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change<T> {
    Absent,
    Unchanged,
    Value(T),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Update {
    Snapshot,
    Delta,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Balance<'a, M> {
    pub account: Account<'a>,
    pub time_ms: u64,
    pub kind: Update,
    pub asset: &'a str,
    pub total: Change<M>,
    pub available: Change<M>,
}

/// A venue may reuse the same symbol across several product categories.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Category {
    Spot,
    Linear,
    Inverse,
    Option,
}

/// Use a different revision whenever family, units or contract terms differ.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Instrument<'a> {
    pub account: Account<'a>,
    pub category: Category,
    pub symbol: &'a str,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Order<'a> {
    pub instrument: Instrument<'a>,
    pub order_id: &'a str,
    pub client_id: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Quantity<Q> {
    pub value: Q,
    pub unit: crate::numerical::Denomination,
}

/// The native market policy is venue-specific. Only a limit carries a price.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pricing<P> {
    Market,
    Limit { price: P, policy: LimitPolicy },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LimitPolicy {
    GoodTillCancelled,
    ImmediateOrCancel,
    FillOrKill,
    PostOnly,
}

/// Prepare one venue-specific financial intent. This operation never sends.
pub trait ValidateIntent<I> {
    type Output;
    type Error;
    fn validate(&self, intent: I) -> Result<Self::Output, Self::Error>;
}

/// One private message. Preserve order and multiplicity, even for equal rows.
/// The envelope time is independent of each row's financial event time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Message<'a, T> {
    pub id: Option<&'a str>,
    pub time_ms: Option<u64>,
    pub rows: &'a [T],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Live,
    PartiallyFilled,
    Filled,
    Cancelled,
    PartiallyFilledCancelled,
    Rejected,
}

/// Order state observed at the source. Never infer individual executions
/// from this cumulative quantity or deduplicate by status alone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Report<'a, Q> {
    pub order: Order<'a>,
    pub time_ms: u64,
    pub status: Status,
    pub cumulative: Quantity<Q>,
    pub reason: Option<&'a str>,
}

/// Native fee sign and asset. No conversion or summation across currencies.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fee<'a, M> {
    pub asset: &'a str,
    pub amount: M,
}

/// An identified trade execution. A cumulative order fee is not a fill fee.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fill<'a, P, Q, M> {
    pub order: Order<'a>,
    pub execution_id: &'a str,
    pub time_ms: u64,
    pub side: Side,
    pub price: P,
    pub incremental: Quantity<Q>,
    pub fee: Option<Fee<'a, M>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PositionSide {
    Net,
    Long,
    Short,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Position<'a, Q> {
    pub instrument: Instrument<'a>,
    pub time_ms: u64,
    pub kind: Update,
    pub side: PositionSide,
    pub size: Change<Quantity<Q>>,
}

/// Account-level requirements denominated in the source reporting currency.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Margin<'a, M> {
    pub account: Account<'a>,
    pub time_ms: u64,
    pub kind: Update,
    pub asset: &'a str,
    pub initial: Change<M>,
    pub maintenance: Change<M>,
}
