use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Attempt {
    origin: Owner,
    submission: u64,
    index: usize,
    pub slot: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Intent<'a> {
    Place {
        client_id: Option<&'a str>,
        side: Side,
        total: Quantity<&'a str>,
        price: Option<&'a str>,
    },
    Amend {
        amend_id: Option<&'a str>,
        total: Option<Quantity<&'a str>>,
        price: Option<&'a str>,
        cancel_on_fail: bool,
    },
    Cancel,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Place(Side),
    Amend {
        amend_id: Option<Text>,
        cancel_on_fail: bool,
    },
    Cancel,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SendState {
    Written,
    Uncertain,
    NotSent,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Acknowledged,
    Rejected,
    Unresolved,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt<'a> {
    pub timing: ReplyTime,
    pub code: Option<&'a str>,
    pub time_ms: Option<u64>,
    pub item_code: Option<&'a str>,
    pub order_id: Option<&'a str>,
    pub decision: Decision,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Resolution {
    pub applied: bool,
    pub owner: Owner,
    pub revision: u64,
    pub ordinal: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActionState {
    pub attempt: Attempt,
    pub owner: Owner,
    pub kind: Kind,
    pub total: Option<Quantity<Decimal>>,
    pub price: Option<Decimal>,
    pub reserved: u64,
    pub request: Option<Text>,
    pub bound: Option<u64>,
    pub send: Option<SendState>,
    pub sent: Option<u64>,
    pub reply: Option<Decision>,
    pub received: Option<u64>,
    pub timing: Option<ReplyTime>,
    pub code: Option<Text>,
    pub time_ms: Option<u64>,
    pub item_code: Option<Text>,
    pub order_id: Option<Text>,
    pub resolution: Option<Resolution>,
    pub dispute: Option<Fault>,
    pub conflict_revision: Option<u64>,
}
impl ActionState {
    pub fn needs_lookup(&self) -> bool {
        self.dispute.is_some()
            || (self.resolution.is_none()
                && self.send != Some(SendState::NotSent)
                && self.reply != Some(Decision::Rejected))
    }
}
impl Tracker<'_> {
    fn set_dispute(&mut self, index: usize, fault: Option<Fault>) {
        let action = &mut self.actions[index];
        let changed = action.dispute.is_some() != fault.is_some();
        action.dispute = fault;
        if !changed {
            return;
        }
        if let Some(proof) = self.proofs[index].accepted {
            self.total.adjust(
                proof.first.revision,
                action.total.is_some(),
                fault.is_some(),
            );
            self.price.adjust(
                proof.first.revision,
                action.price.is_some(),
                fault.is_some(),
            );
        }
    }

    fn accepts_total(&self, total: Option<Quantity<Decimal>>) -> bool {
        total.is_none_or(|q| {
            self.total.value.is_none_or(|old| old.unit == q.unit)
                && (q.unit != self.binding.unit
                    || (q.value >= self.ledger.sum
                        && self.report.is_none_or(|r| {
                            q.value >= r.cumulative.value
                                && (r.status != Status::Filled || q == r.cumulative)
                        })))
        })
    }

    // A rejected backdate cannot move the action. Its timing can
    // nevertheless overlap a different winner after a later confirmation.
    fn note_possible_effect(&mut self, index: usize, revision: u64) {
        let slot = &mut self.proofs[index];
        let earliest = slot
            .possible_since
            .map_or(revision, |old| old.min(revision));
        slot.possible_since = Some(earliest);
        if let Some(proof) = slot.accepted {
            let action = &self.actions[index];
            self.total
                .note_interval(proof.first.revision, action.total, earliest);
            self.price
                .note_interval(proof.first.revision, action.price, earliest);
        }
    }

    // A validated positive can be blocked before the first effect proof
    // (for example by a refusal). There is no accepted contributor whose
    // dispute counter can fence the incumbent in this case.
    fn contest_fields(&mut self, index: usize, revision: u64) {
        self.note_possible_effect(index, revision);
        let action = &self.actions[index];
        if action.total.is_some() {
            self.total.contest(revision);
        }
        if action.price.is_some() {
            self.price.contest(revision);
        }
    }

    // Only an earlier proof of an already accepted action can move a
    // current field back in time. Rebuild both candidates before publishing
    // either. Historical losers need not cover today's cumulative fills.
    #[cold]
    fn earlier_effect(&mut self, index: usize, revision: u64) -> Result<()> {
        let mut total = Term::EMPTY;
        let mut price = Term::EMPTY;
        for (i, (action, slot)) in self.actions.iter().zip(&self.proofs).enumerate() {
            let Some(proof) = slot.accepted else { continue };
            let at = if i == index {
                revision
            } else {
                proof.first.revision
            };
            let confirmed = action.resolution.is_some_and(|last| last.revision > at);
            total.admit(
                at,
                action.total,
                action.dispute.is_some(),
                slot.possible_since,
                confirmed,
            );
            price.admit(
                at,
                action.price,
                action.dispute.is_some(),
                slot.possible_since,
                confirmed,
            );
        }
        if total.tied() || price.tied() || !self.accepts_total(total.value) {
            self.note_possible_effect(index, revision);
            return Err(Fault::Conflict);
        }
        // Backdating alone is never the newer evidence required to
        // adjudicate an outstanding field conflict.
        total.inherit_conflict(&self.total);
        price.inherit_conflict(&self.price);
        let ordinal = self.tick()?;
        let proof = self.proofs[index]
            .accepted
            .as_mut()
            .expect("previously applied");
        proof.first.revision = revision;
        proof.first.ordinal = ordinal;
        proof.first.owner = self.owner;
        self.total = total;
        self.price = price;
        Ok(())
    }
    pub fn action(&self, a: Attempt) -> Option<&ActionState> {
        self.actions.get(a.index).filter(|x| x.attempt == a)
    }
    pub fn actions(&self) -> &[ActionState] {
        &self.actions
    }
    fn active(&self, a: Attempt) -> Result<&ActionState> {
        let action = self.action(a).ok_or(Fault::Unbound)?;
        self.check_owner(action.owner)?;
        Ok(action)
    }
    /// The adapter has already validated the G03 action and matched its target
    /// to this tracker. Only one placement is ever accepted, even after refusal.
    pub fn reserve(&mut self, slot: usize, intent: Intent<'_>) -> Result<Attempt> {
        if !self.online {
            return Err(Fault::Disconnected);
        }
        let index = self.actions.len();
        if index >= self.limits.attempts {
            return Err(Fault::Capacity);
        }
        let mut client = self.client;
        let (kind, total, price) = match intent {
            Intent::Place {
                client_id,
                side,
                total,
                price,
            } if index == 0 => {
                intents::check_client(self.instrument().account.environment, client_id)?;
                client = client_id.map(id).transpose()?;
                (
                    Kind::Place(side),
                    Some(self.binding.quantity(total, true, price.is_none())?),
                    price,
                )
            }
            Intent::Amend {
                amend_id,
                total,
                price,
                cancel_on_fail,
            } if self.order.is_some() && (total.is_some() || price.is_some()) => (
                Kind::Amend {
                    amend_id: amend_id.map(id).transpose()?,
                    cancel_on_fail,
                },
                total
                    .map(|q| self.binding.quantity(q, true, false))
                    .transpose()?,
                price,
            ),
            Intent::Cancel if self.order.is_some() => (Kind::Cancel, None, None),
            _ => return Err(Fault::Unbound),
        };
        let price = price.map(|p| self.binding.price(p)).transpose()?;
        let attempt = Attempt {
            origin: self.origin,
            submission: self.serial,
            index,
            slot,
        };
        let reserved = self.tick()?;
        self.client = client;
        self.proofs.push(ProofSlot::default());
        self.actions.push(ActionState {
            attempt,
            owner: self.owner,
            kind,
            total,
            price,
            reserved,
            request: None,
            bound: None,
            send: None,
            sent: None,
            reply: None,
            received: None,
            timing: None,
            code: None,
            time_ms: None,
            item_code: None,
            order_id: None,
            resolution: None,
            dispute: None,
            conflict_revision: None,
        });
        self.high.attempts = self.actions.len();
        Ok(attempt)
    }
    pub fn bind(&mut self, a: Attempt, r: Request<'_>) -> Result<()> {
        let state = self.active(a)?;
        let key = id(r.id)?;
        if r.account != self.instrument().account
            || r.generation != self.owner.generation
            || state.request.is_some()
            || state.send == Some(SendState::NotSent)
            || state.reply.is_some()
            || self.requests.contains_key(&(self.owner, key))
        {
            return Err(Fault::Conflict);
        }
        let at = self.tick()?;
        self.requests.insert((self.owner, key), a.index);
        self.actions[a.index].request = Some(key);
        self.actions[a.index].bound = Some(at);
        Ok(())
    }
    pub fn transmit(&mut self, a: Attempt, send: SendState) -> Result<()> {
        let state = self.active(a)?;
        if state.send.is_some()
            || state.reply.is_some()
            || (send == SendState::NotSent
                && (state.resolution.is_some() || (a.index == 0 && self.order.is_some())))
        {
            return Err(Fault::Conflict);
        }
        let at = self.tick()?;
        self.actions[a.index].send = Some(send);
        self.actions[a.index].sent = Some(at);
        Ok(())
    }
    /// Correlation is by exact reserved attempt, slot, physical namespace,
    /// and any actual returned transport request ID. Missing wire IDs are
    /// allowed only for a directly awaited operation with no bound request.
    pub fn record(
        &mut self,
        a: Attempt,
        owner: Owner,
        r: Option<Request<'_>>,
        slot: usize,
        input: Receipt<'_>,
    ) -> Result<()> {
        self.check_owner(owner)?;
        let state = *self.active(a)?;
        if slot != a.slot
            || r.map(|v| v.id) != state.request.as_deref()
            || r.is_some_and(|v| {
                v.generation != owner.generation || v.account != self.instrument().account
            })
            || !matches!(state.send, Some(SendState::Written | SendState::Uncertain))
        {
            return Err(Fault::Unbound);
        }
        // Validate provenance before consuming an ordinal or recording
        // a dispute. Only a same-family unresolved item can carry malformed
        // clock diagnostics from the classifier.
        use crate::account::{TimingError, check_timing};
        let environment = self.instrument().account.environment;
        let definitive = input.decision != Decision::Unresolved;
        match check_timing(environment, input.timing, input.time_ms) {
            Ok(()) => {}
            Err(TimingError::WrongVenue) => return Err(Fault::Unbound),
            Err(TimingError::UnexpectedItemTime) if definitive => {
                return Err(Error::Identity.into());
            }
            Err(TimingError::Reversed) if definitive => return Err(Error::Status.into()),
            Err(TimingError::UnexpectedItemTime | TimingError::Reversed) => {}
        }
        if definitive {
            if environment == Environment::OkxDemo
                && input.item_code == Some("51412")
                && state.kind != Kind::Cancel
            {
                return Err(Error::Status.into());
            }
            crate::account::check_decision(
                environment,
                input.code,
                input.item_code,
                input.decision == Decision::Acknowledged,
            )?;
        }
        let at = self.tick()?;
        let result = (|| {
            let mut candidate = state;
            candidate.reply = Some(input.decision);
            candidate.code = input.code.map(text).transpose()?;
            candidate.item_code = input.item_code.map(text).transpose()?;
            candidate.time_ms = input.time_ms;
            candidate.timing = Some(input.timing);
            candidate.order_id = input.order_id.map(id).transpose()?;
            if (a.index == 0
                && state.resolution.is_some_and(|p| !p.applied)
                && input.decision == Decision::Acknowledged)
                || (candidate.order_id.is_some()
                    && self.order.is_some()
                    && candidate.order_id != self.order)
                || (a.index == 0 && self.order.is_some() && input.decision == Decision::Rejected)
                || state
                    .resolution
                    .is_some_and(|p| p.applied && input.decision == Decision::Rejected)
            {
                return Err(Fault::Conflict);
            }
            if state.reply.is_some() {
                return if candidate == state {
                    Ok(())
                } else {
                    Err(Fault::Conflict)
                };
            }
            if self.order.is_none()
                && input.decision == Decision::Acknowledged
                && candidate.order_id.is_some()
            {
                self.order = candidate.order_id;
                self.association = Some(at)
            }
            candidate.received = Some(at);
            self.actions[a.index] = candidate;
            Ok(())
        })();
        if let Err(f) = result {
            if f == Fault::Conflict {
                let (okx, start, end) = match input.timing {
                    ReplyTime::Bybit { time_ms } => (false, time_ms, None),
                    ReplyTime::Okx { in_us, out_us } => (true, in_us, out_us),
                };
                if self.replay(Rejected::Reply(
                    a.index,
                    input.decision as u8,
                    input.code.map(text).transpose()?,
                    input.item_code.map(text).transpose()?,
                    input.order_id.map(id).transpose()?,
                    input.time_ms,
                    okx,
                    start,
                    end,
                )) {
                    return result;
                }
            }
            self.set_dispute(a.index, Some(f))
        }
        result
    }
    /// A point lookup independently proving this exact submission and venue ID.
    /// Client-ID equality by itself is insufficient evidence for this call.
    pub fn associate(&mut self, owner: Owner, a: Attempt, order: Order<'_>) -> Result<()> {
        self.check_owner(owner)?;
        let action = self.action(a).ok_or(Fault::Unbound)?;
        if a.index != 0 || !matches!(action.send, Some(SendState::Written | SendState::Uncertain)) {
            return Err(Fault::Unbound);
        }
        self.binding.check(order.instrument)?;
        let result = (|| {
            self.binding.order(order)?;
            let key = id(order.order_id)?;
            let client = self.client_for(order)?;
            if action.reply == Some(Decision::Rejected)
                || action.resolution.is_some_and(|p| !p.applied)
                || self.order.is_some_and(|k| k != key)
            {
                return Err(Fault::Conflict);
            }
            Ok((key, client))
        })();
        let (key, client) = result.inspect_err(|&fault| {
            if fault == Fault::Conflict
                && let (Ok(key), Ok(client)) =
                    (id(order.order_id), order.client_id.map(id).transpose())
                && self.replay(Rejected::Association(key, client))
            {
                return;
            }
            self.set_dispute(a.index, Some(fault));
        })?;
        let at = self.tick()?;
        self.order = Some(key);
        self.client = client;
        self.association.get_or_insert(at);
        Ok(())
    }
    /// Authoritative negative decision on this exact submission, before
    /// any venue ID is known. An empty open-orders page is insufficient.
    pub fn refused(
        &mut self,
        owner: Owner,
        a: Attempt,
        instrument: Instrument<'_>,
        revision: u64,
    ) -> Result<()> {
        self.check_owner(owner)?;
        self.binding.check(instrument)?;
        let state = *self.action(a).ok_or(Fault::Unbound)?;
        if a.index != 0 || !matches!(state.send, Some(SendState::Written | SendState::Uncertain)) {
            return Err(Fault::Unbound);
        }
        if self.order.is_some() || state.resolution.is_some_and(|p| p.applied) {
            if self.replay(Rejected::Refusal(revision)) {
                return Err(Fault::Conflict);
            }
            self.set_dispute(a.index, Some(Fault::Conflict));
            self.actions[a.index].conflict_revision =
                Some(state.conflict_revision.unwrap_or_default().max(revision));
            return Err(Fault::Conflict);
        }
        if state.conflict_revision.is_some_and(|r| revision <= r)
            || (state.dispute.is_some()
                && state.resolution.is_some_and(|old| revision <= old.revision))
        {
            return Err(Fault::Stale);
        }
        if state.resolution.is_none_or(|old| revision > old.revision) {
            let ordinal = self.tick()?;
            self.actions[a.index].resolution = Some(Resolution {
                owner,
                revision,
                ordinal,
                applied: false,
            });
            self.set_dispute(a.index, None);
        }
        Ok(())
    }
    /// Explicit proof of the effect of this exact action, including all
    /// supplied amended fields. Amend quantities are always total, never leaves.
    pub fn resolve(&mut self, s: Source<'_>, a: Attempt, applied: bool) -> Result<()> {
        let action = *self.action(a).ok_or(Fault::Unbound)?;
        let rejected = |client| Rejected::Effect(a.index, s.revision, applied, client);
        let client = self.validate(s).inspect_err(|&fault| {
            if fault == Fault::Conflict
                && self.replay(rejected(s.order.client_id.and_then(|k| id(k).ok())))
            {
                return;
            }
            if matches!(fault, Fault::Conflict | Fault::Capacity) {
                self.set_dispute(a.index, Some(fault));
                self.actions[a.index].conflict_revision =
                    Some(action.conflict_revision.unwrap_or_default().max(s.revision));
            }
        })?;
        if !matches!(action.send, Some(SendState::Written | SendState::Uncertain)) {
            return Err(Fault::Unbound);
        }
        if (a.index == 0 && !applied)
            || action.resolution.is_some_and(|old| old.applied != applied)
            || (applied && action.reply == Some(Decision::Rejected))
        {
            if self.replay(rejected(None)) {
                return Err(Fault::Conflict);
            }
            if applied && self.proofs[a.index].accepted.is_none() {
                self.contest_fields(a.index, s.revision);
            }
            self.set_dispute(a.index, Some(Fault::Conflict));
            self.actions[a.index].conflict_revision =
                Some(action.conflict_revision.unwrap_or_default().max(s.revision));
            return Err(Fault::Conflict);
        }
        let earlier = self.proofs[a.index].accepted.is_some_and(|p| {
            action.dispute.is_none()
                && s.revision < p.first.revision
                && Some(s.revision) > p.rejected_through
        });
        let disputed = action.dispute.is_some()
            && action
                .resolution
                .is_some_and(|last| s.revision <= last.revision);
        if !earlier
            && (disputed
                || action
                    .conflict_revision
                    .is_some_and(|floor| s.revision <= floor))
        {
            // A valid older positive bounds possible timing even before
            // another witness arrives. It cannot settle an active denial.
            let slot = &self.proofs[a.index];
            if applied
                && slot.possible_since.is_none_or(|at| s.revision < at)
                && slot.accepted.is_none_or(|p| s.revision < p.first.revision)
            {
                if slot.accepted.is_none() {
                    self.contest_fields(a.index, s.revision);
                } else {
                    self.note_possible_effect(a.index, s.revision);
                }
            }
            return Err(Fault::Stale);
        }
        if let Some(old) = action.resolution {
            if earlier {
                if let Err(fault) = self.earlier_effect(a.index, s.revision) {
                    if fault == Fault::Conflict && !self.replay(rejected(None)) {
                        self.set_dispute(a.index, Some(fault));
                        self.actions[a.index].conflict_revision = Some(old.revision);
                        self.proofs[a.index]
                            .accepted
                            .as_mut()
                            .expect("previously applied")
                            .rejected_through = Some(s.revision);
                    }
                    return Err(fault);
                }
            } else if s.revision > old.revision {
                let ordinal = self.tick()?;
                self.set_dispute(a.index, None);
                if let Some(proof) = self.proofs[a.index].accepted {
                    self.total
                        .confirm(proof.first.revision, action.total, s.revision);
                    self.price
                        .confirm(proof.first.revision, action.price, s.revision);
                }
                self.actions[a.index].resolution = Some(Resolution {
                    owner: s.owner,
                    revision: s.revision,
                    ordinal,
                    applied,
                });
            }
            self.client = client;
            return Ok(());
        }
        let mut total = self.total;
        let mut price = self.price;
        if applied {
            let since = self.proofs[a.index].possible_since;
            let size_conflict = total.admit(s.revision, action.total, false, since, false);
            let price_conflict = price.admit(s.revision, action.price, false, since, false);
            if size_conflict || price_conflict || !self.accepts_total(total.value) {
                if !self.replay(rejected(None)) {
                    if size_conflict || price_conflict {
                        self.contest_fields(a.index, s.revision);
                    } else if action.price.is_some() {
                        // A newer price can be backdated later. Preserve a
                        // hidden price veto even while it cannot win.
                        self.note_possible_effect(a.index, s.revision);
                        let agrees = Some(s.revision) >= self.price.revision
                            && action.price == self.price.value
                            && !self.price.disputed();
                        self.price.contest(s.revision);
                        if agrees {
                            self.price.settled = true;
                        }
                    }
                    self.set_dispute(a.index, Some(Fault::Conflict));
                    self.actions[a.index].conflict_revision = Some(s.revision);
                }
                return Err(Fault::Conflict);
            }
        }
        let resolution = Resolution {
            applied,
            revision: s.revision,
            owner: s.owner,
            ordinal: self.tick()?,
        };
        self.set_dispute(a.index, None);
        self.total = total;
        self.price = price;
        if applied && (action.total.is_some() || action.price.is_some()) {
            self.proofs[a.index].accepted = Some(Proof {
                first: resolution,
                rejected_through: action.conflict_revision,
            });
        }
        self.client = client;
        self.actions[a.index].resolution = Some(resolution);
        Ok(())
    }
}
