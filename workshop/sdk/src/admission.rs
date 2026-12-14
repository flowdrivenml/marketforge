//! Evidence at one financial stream boundary. Identity retention never
//! establishes complete feed coverage. A failed batch has no accepted rows.

/// A key within one already bound financial domain. Preserve textual IDs
/// exactly, including leading zeroes. A sequence is not an identity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Identity<S> {
    Number(u64),
    Text(S),
    Composite(S, S),
    Absent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Membership {
    Unchecked,
    Unidentified,
    /// Unseen since initialization with no intervening history loss.
    Unseen,
    /// Outside a retained interval, or unknown after eviction.
    Unknown,
    Duplicate,
    Conflict,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Order {
    Unverified,
    Baseline,
    Equal,
    Advanced,
    Regression,
    SuspectedDiscontinuity,
    /// Local evidence only, for an explicitly consecutive contract.
    Continuous,
    ConfirmedGap,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Evidence {
    pub membership: Membership,
    pub order: Order,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Accept,
    Suppress,
    Reject,
    Suspend,
    RequestRecovery,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Decision {
    pub evidence: Evidence,
    pub action: Action,
}

/// Pure response selection. Suppression requires verified membership and
/// a request requires an independently established recovery capability.
pub trait Response {
    fn decide(&self, evidence: Evidence) -> Action;
}

/// Sequence observations are inclusive and scoped to one stream. The
/// implementation chooses the applicable guarantee and retains its baseline.
/// Supply a validated range (first <= last), or identical endpoints for a
/// scalar contract. Stage on a copy until the batch is accepted.
pub trait Ordering: Copy {
    fn observe(&mut self, first: u64, last: u64) -> Order;
}
