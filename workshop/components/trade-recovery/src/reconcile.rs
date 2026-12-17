use super::*;
use acquisition::check_time;
use tokio::time::Instant;

impl<O: OrderPolicy> Recovery<'_, O> {
    pub(super) fn begin(&mut self) -> Result<Attempt> {
        let evidence = self.suspension().ok_or(Error::State)?;
        if evidence.interrupted {
            return Err(Error::Interrupted);
        }
        if matches!(evidence.cause, Discontinuity::Admission(d) if d.action != Action::RequestRecovery)
        {
            return Err(Error::State);
        }
        self.attempt.number = self.attempt.number.checked_add(1).ok_or(Error::Bounds)?;
        Ok(self.attempt)
    }

    pub(super) fn finish(
        &mut self,
        attempt: Attempt,
        history: Vec<Observation>,
        deadline: Instant,
        deliver: impl FnOnce(&[Observation]) -> bool,
    ) -> Result<()> {
        if attempt != self.attempt {
            return Err(Error::Stale);
        }
        let pending = self.pending.as_ref().ok_or(Error::State)?;
        if pending.evidence.interrupted {
            return Err(Error::Interrupted);
        }
        check_time(deadline)?;
        // Only the unit-test binding supplies a common consecutive sequence.
        // Never compare REST and WS IDs on the native path.
        if !self.domains.joinable() {
            return Err(Error::Unproven);
        }
        let baseline = self.baseline.ok_or(Error::State)?;
        let rows = reconcile(baseline.id, history, pending)?;
        let mut staged = self.gate.clone();
        staged.resume(attempt.generation)?;
        let decisions = staged.admit(
            &self.route,
            attempt.generation,
            rows.iter().copied().map(Observation::candidate::<O>),
        )?;
        if decisions.iter().any(|d| d.action != Action::Accept) {
            return Err(Error::Coverage);
        }
        check_time(deadline)?;
        if !deliver(&rows) {
            return Err(Error::Delivery);
        }
        // No await or fallible work between atomic delivery and commit.
        self.gate = staged;
        self.baseline = rows.last().copied();
        self.pending = None;
        Ok(())
    }
}

fn reconcile(
    baseline: u64,
    history: Vec<Observation>,
    pending: &Pending,
) -> Result<Vec<Observation>> {
    let first = baseline.checked_add(1).ok_or(Error::Bounds)?;
    let mut rows = Vec::new();
    for row in history {
        append(first, &mut rows, row)?;
    }
    let trigger = pending.evidence.trigger;
    if rows.last().is_none_or(|last| last.id < trigger.id) {
        return Err(Error::Coverage);
    }
    // Preserve the first observation and its receipt on exact overlap.
    // Later live rows may extend the sequence only in their original order.
    let mut previous = trigger.id;
    for &row in std::iter::once(&trigger).chain(&pending.tail) {
        if row.id < previous {
            return Err(Error::Coverage);
        }
        append(first, &mut rows, row)?;
        previous = row.id;
    }
    Ok(rows)
}

fn append(first: u64, rows: &mut Vec<Observation>, row: Observation) -> Result<()> {
    let index = row
        .id
        .checked_sub(first)
        .and_then(|i| usize::try_from(i).ok())
        .ok_or(Error::Coverage)?;
    if index == rows.len() {
        rows.push(row);
    } else {
        let original = rows.get(index).ok_or(Error::Coverage)?;
        if original.fill != row.fill {
            return Err(Error::Conflict(row.id));
        }
    }
    Ok(())
}
