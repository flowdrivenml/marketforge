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
    pub symbol: &'a str,
    pub client_id: Option<&'a str>,
    pub result: ItemResult<'a>,
}

/// Preserve native envelope code and item order, including mixed success.
/// Empty items supply no evidence about individual outcomes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reply<'a> {
    pub request: Request<'a>,
    pub time_ms: u64,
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
