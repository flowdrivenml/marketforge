//! One admission gate per authoritative financial domain, across many
//! connection generations. Publication belongs after successful admission.

mod history;
#[cfg(feature = "liquidations")]
mod liquidations;
mod policy;
#[cfg(feature = "trades")]
mod trades;

pub use history::*;
#[cfg(feature = "liquidations")]
pub use liquidations::*;
pub use marketforge_sdk::admission::*;
pub use policy::*;
use std::collections::HashMap;
#[cfg(feature = "trades")]
pub use trades::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Limit,
    Incompatible,
    Domain,
    Generation,
    Identity,
    Sequence,
    Content,
    Suspended,
    Stopped { ordinal: usize, decision: Decision },
}

/// Supply evidence established by the input contract. Do not select
/// guarantees by inspecting the numerical shape of an example.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Contract {
    pub identity: Kind,
    pub sequence: Sequence,
    pub recovery: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Candidate<'a, C> {
    pub identity: Identity<&'a str>,
    pub sequence: Option<(u64, u64)>,
    pub proof: C,
}

#[derive(Clone)]
pub struct Gate<D, H, O, R> {
    domain: D,
    contract: Contract,
    generation: u64,
    limit: usize,
    history: H,
    ordering: O,
    response: R,
    suspended: bool,
}

impl<D: PartialEq, H: History, O: OrderPolicy, R: Response> Gate<D, H, O, R> {
    pub fn new(
        domain: D,
        contract: Contract,
        generation: u64,
        limit: usize,
        history: H,
        ordering: O,
        response: R,
    ) -> Result<Self, Error> {
        if limit == 0 {
            return Err(Error::Limit);
        }
        if !H::supports(contract.identity)
            || !history.is_empty()
            || !ordering.pristine()
            || (O::REQUIRED != Sequence::None && O::REQUIRED != contract.sequence)
            || (contract.identity == Kind::OrderedNumeric && H::ENABLED && history.max_bytes() < 8)
            || (contract.identity == Kind::Numeric && H::ENABLED && history.max_bytes() < 8)
        {
            return Err(Error::Incompatible);
        }
        Ok(Self {
            domain,
            contract,
            generation,
            limit,
            history,
            ordering,
            response,
            suspended: false,
        })
    }

    /// Does not clear a suspension, sequence baseline or membership.
    pub fn reconnect(&mut self, generation: u64) -> Result<(), Error> {
        if generation <= self.generation {
            return Err(Error::Generation);
        }
        self.generation = generation;
        Ok(())
    }

    /// Record external loss without manufacturing identity or order evidence.
    pub fn suspend(&mut self, generation: u64) -> Result<(), Error> {
        if generation != self.generation {
            return Err(Error::Generation);
        }
        self.suspended = true;
        Ok(())
    }

    /// Caller has explicitly resolved the reason for suspension.
    pub fn resume(&mut self, generation: u64) -> Result<(), Error> {
        if generation != self.generation {
            return Err(Error::Generation);
        }
        self.suspended = false;
        Ok(())
    }

    fn check(&self, domain: &D, generation: u64, count: usize) -> Result<(), Error> {
        if domain != &self.domain {
            return Err(Error::Domain);
        }
        if generation != self.generation {
            return Err(Error::Generation);
        }
        if self.suspended {
            return Err(Error::Suspended);
        }
        if count > self.limit {
            return Err(Error::Limit);
        }
        Ok(())
    }

    /// Atomic at the batch boundary. Retained history remains visible for
    /// the entire batch, even when a commit will evict some of that history.
    pub fn admit<'a>(
        &mut self,
        domain: &D,
        generation: u64,
        rows: impl ExactSizeIterator<Item = Result<Candidate<'a, H::Proof>, Error>>,
    ) -> Result<Vec<Decision>, Error> {
        let n = rows.len();
        self.check(domain, generation, n)?;
        let mut decisions = Vec::new();
        decisions.try_reserve_exact(n).map_err(|_| Error::Limit)?;
        let mut seen: HashMap<Key, usize> = HashMap::new();
        let mut accepted: Vec<(Key, H::Proof)> = Vec::new();
        let mut ordering = self.ordering;
        for (ordinal, row) in rows.enumerate() {
            if ordinal >= n {
                return Err(Error::Limit);
            }
            let Candidate {
                identity,
                sequence,
                proof,
            } = row?;
            let key = self.key(identity)?;
            let membership = if self.contract.identity == Kind::Anonymous {
                Membership::Unidentified
            } else if !H::ENABLED {
                Membership::Unchecked
            } else if let Some(&index) = seen.get(&key) {
                if accepted[index].1 == proof {
                    Membership::Duplicate
                } else {
                    Membership::Conflict
                }
            } else {
                self.history.lookup(&key, &proof)
            };
            let mut next = ordering;
            let order = if O::REQUIRED == Sequence::None {
                Order::Unverified
            } else {
                let (first, last) = sequence.ok_or(Error::Sequence)?;
                if first > last || (O::REQUIRED != Sequence::MarketRange && first != last) {
                    return Err(Error::Sequence);
                }
                next.observe(first, last)
            };
            let evidence = Evidence { membership, order };
            let action = match self.response.decide(evidence) {
                Action::Suppress if membership != Membership::Duplicate => {
                    return Err(Error::Incompatible);
                }
                Action::RequestRecovery
                    if !self.contract.recovery
                        || !matches!(
                            order,
                            Order::ConfirmedGap | Order::SuspectedDiscontinuity
                        ) =>
                {
                    Action::Suspend
                }
                action => action,
            };
            let decision = Decision { evidence, action };
            match action {
                Action::Accept if membership != Membership::Conflict => {
                    if membership != Membership::Duplicate {
                        ordering = next;
                    }
                    if H::ENABLED
                        && (membership != Membership::Duplicate
                            || self.history.refresh_duplicates())
                    {
                        if n > 1 {
                            seen.entry(key.clone()).or_insert(accepted.len());
                        }
                        accepted.push((key, proof));
                    }
                }
                Action::Accept | Action::Suppress => {}
                _ => {
                    self.suspended = matches!(action, Action::Suspend | Action::RequestRecovery);
                    return Err(Error::Stopped { ordinal, decision });
                }
            }
            decisions.push(decision);
        }
        if decisions.len() != n {
            return Err(Error::Limit);
        }
        for (key, proof) in accepted {
            self.history.remember(key, proof);
        }
        self.ordering = ordering;
        Ok(decisions)
    }

    fn key(&self, id: Identity<&str>) -> Result<Key, Error> {
        use Identity::*;
        let max = self.history.max_bytes();
        match id {
            Absent if self.contract.identity == Kind::Anonymous => Ok(Absent),
            Number(id) if max >= 8 && self.contract.identity != Kind::Anonymous => Ok(Number(id)),
            Text(s)
                if self.contract.identity == Kind::Arbitrary && !s.is_empty() && s.len() <= max =>
            {
                Ok(if H::ENABLED { Text(s.into()) } else { Absent })
            }
            Composite(a, b)
                if self.contract.identity == Kind::Arbitrary
                    && !a.is_empty()
                    && !b.is_empty()
                    && a.len().saturating_add(b.len()) <= max =>
            {
                Ok(if H::ENABLED {
                    Composite(a.into(), b.into())
                } else {
                    Absent
                })
            }
            _ => Err(Error::Identity),
        }
    }
}
