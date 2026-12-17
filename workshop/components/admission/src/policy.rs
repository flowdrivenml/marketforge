use super::*;

pub struct ReportAndContinue;
pub struct DiscardDuplicate;
pub struct RejectInvalid;
pub struct SuspendAdmission;
#[derive(Clone)]
pub struct RequestRecovery;

impl Response for ReportAndContinue {
    fn decide(&self, _: Evidence) -> Action {
        Action::Accept
    }
}

impl Response for DiscardDuplicate {
    fn decide(&self, evidence: Evidence) -> Action {
        match evidence.membership {
            Membership::Duplicate => Action::Suppress,
            Membership::Conflict => Action::Reject,
            _ => Action::Accept,
        }
    }
}

impl Response for RejectInvalid {
    fn decide(&self, evidence: Evidence) -> Action {
        match DiscardDuplicate.decide(evidence) {
            Action::Accept
                if matches!(
                    evidence.order,
                    Order::Regression | Order::SuspectedDiscontinuity | Order::ConfirmedGap
                ) =>
            {
                Action::Reject
            }
            action => action,
        }
    }
}

impl Response for SuspendAdmission {
    fn decide(&self, evidence: Evidence) -> Action {
        match RejectInvalid.decide(evidence) {
            Action::Reject => Action::Suspend,
            action => action,
        }
    }
}

impl Response for RequestRecovery {
    fn decide(&self, evidence: Evidence) -> Action {
        match SuspendAdmission.decide(evidence) {
            Action::Suspend
                if matches!(
                    evidence.order,
                    Order::ConfirmedGap | Order::SuspectedDiscontinuity
                ) && evidence.membership != Membership::Conflict =>
            {
                Action::RequestRecovery
            }
            action => action,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sequence {
    None,
    /// Different observations may legitimately share one sequence.
    Cross,
    /// Growing identifiers, with possible range aggregation or filtering.
    MarketRange,
    /// Only for an independently attested one-observation-per-sequence contract.
    Consecutive,
}

pub trait OrderPolicy: Ordering {
    fn pristine(&self) -> bool;
    const REQUIRED: Sequence;
}

#[derive(Clone, Copy, Default)]
pub struct Unordered;
impl OrderPolicy for Unordered {
    fn pristine(&self) -> bool {
        true
    }
    const REQUIRED: Sequence = Sequence::None;
}
impl Ordering for Unordered {
    fn observe(&mut self, _: u64, _: u64) -> Order {
        Order::Unverified
    }
}

macro_rules! policy {
    ($name:ident, $kind:ident) => {
        #[derive(Clone, Copy, Default)]
        pub struct $name(Option<u64>);
        impl OrderPolicy for $name {
            fn pristine(&self) -> bool {
                self.0.is_none()
            }
            const REQUIRED: Sequence = Sequence::$kind;
        }
        impl Ordering for $name {
            fn observe(&mut self, first: u64, last: u64) -> Order {
                let prior = self.0;
                self.0 = Some(prior.map_or(last, |n| n.max(last)));
                match prior {
                    None => Order::Baseline,
                    Some(n) if first == n && last == n && Self::REQUIRED == Sequence::Cross => {
                        Order::Equal
                    }
                    Some(n) if first <= n => Order::Regression,
                    Some(_) if Self::REQUIRED == Sequence::Cross => Order::Advanced,
                    Some(n) if Self::REQUIRED == Sequence::Consecutive => {
                        if first - n == 1 {
                            Order::Continuous
                        } else {
                            Order::ConfirmedGap
                        }
                    }
                    Some(n) if first - n > 1 => Order::SuspectedDiscontinuity,
                    _ => Order::Advanced,
                }
            }
        }
    };
}

policy!(CrossSequence, Cross);
policy!(MarketRange, MarketRange);
policy!(Consecutive, Consecutive);
