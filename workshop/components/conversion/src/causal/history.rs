use super::*;

/// A validated as-of price. Immutable proof of the specific policy, source,
/// event, availability and decision used, including the instrument revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Selected<'a> {
    source: Source<'a>,
    policy: Policy,
    decision: Decision,
    event: Stamp,
    available: Availability,
    price: Decimal,
}

impl<'a> Selected<'a> {
    pub fn source(self) -> Source<'a> {
        self.source
    }
    pub fn policy(self) -> Policy {
        self.policy
    }
    pub fn decision(self) -> Decision {
        self.decision
    }
    pub fn event(self) -> Stamp {
        self.event
    }
    pub fn available(self) -> Availability {
        self.available
    }
    pub fn price(self) -> Decimal {
        self.price
    }
}

/// Single immutable source. Keep the greatest (event, availability) keys.
/// Advance the knowledge fence on decisions too, including missing prices.
pub struct History<'a> {
    source: Source<'a>,
    limit: usize,
    entries: Vec<Observation>,
    fence: Option<Availability>,
    evicted: Option<(i128, Availability)>,
}

impl<'a> History<'a> {
    pub fn new(source: Source<'a>, limit: usize) -> Result<Self> {
        source.instrument.check()?;
        if source.stream.trim().is_empty() {
            return Err(Error::Identity);
        }
        if limit == 0 {
            return Err(Error::Capacity);
        }
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(limit)
            .map_err(|_| Error::Capacity)?;
        Ok(Self {
            source,
            limit,
            entries,
            fence: None,
            evicted: None,
        })
    }

    /// Returns the discarded observation on eviction, possibly this arrival.
    pub fn observe(
        &mut self,
        source: Source<'_>,
        observation: Observation,
    ) -> Result<Option<Observation>> {
        if self.source != source {
            return Err(Error::Identity);
        }
        check_stamp(observation.event)?;
        if observation.event.precision != source.precision {
            return Err(Error::InvalidTime);
        }
        if observation.price.is_some_and(|p| p <= Decimal::ZERO) {
            return Err(Error::InvalidPrice);
        }
        if self.fence.is_some_and(|f| observation.available <= f) {
            return Err(Error::Backdated);
        }
        self.fence = Some(observation.available);
        let index = self
            .entries
            .partition_point(|p| p.event.ns <= observation.event.ns);
        if self.entries.len() < self.limit {
            self.entries.insert(index, observation);
            return Ok(None);
        }

        let discarded = if index == 0 {
            observation
        } else {
            let removed = self.entries.remove(0);
            self.entries.insert(index - 1, observation);
            removed
        };
        // Any retained eligible observation dominates every discarded one.
        // Independent minima conservatively diagnose ambiguous past queries.
        let lost = (discarded.event.ns, discarded.available);
        self.evicted = Some(
            self.evicted
                .map_or(lost, |(e, a)| (e.min(lost.0), a.min(lost.1))),
        );
        Ok(Some(discarded))
    }

    /// Select the newest eligible event and break ties by latest information
    /// available at the boundary. Never fallback past explicit unavailability.
    pub fn select(
        &mut self,
        source: Source<'_>,
        decision: Decision,
        policy: Policy,
    ) -> Result<Selected<'a>> {
        if source != self.source {
            return Err(Error::Identity);
        }
        check_stamp(decision.event)?;
        self.fence = self.fence.max(Some(decision.known));
        let eligible = |ns| match policy.boundary {
            Boundary::Before => ns < decision.event.ns,
            Boundary::Through => ns <= decision.event.ns,
        };
        let end = self.entries.partition_point(|p| eligible(p.event.ns));
        let visible = |p: &&Observation| p.available <= decision.known;
        let Some(row) = self.entries[..end].iter().rev().find(visible) else {
            if let Some((event, available)) = self.evicted
                && available <= decision.known
            {
                return Err(if eligible(event) {
                    Error::Evicted
                } else {
                    Error::Future
                });
            }
            if self.entries[end..]
                .iter()
                .any(|p| p.available <= decision.known)
            {
                return Err(Error::Future);
            }
            return Err(Error::Missing);
        };
        if decision.event.ns - row.event.ns > i128::from(policy.max_age_ns) {
            return Err(Error::Stale);
        }
        Ok(Selected {
            source: self.source,
            decision,
            policy,
            event: row.event,
            available: row.available,
            price: row.price.ok_or(Error::Unavailable)?,
        })
    }
}
