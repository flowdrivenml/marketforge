use super::*;
pub type Row<'a> = Fill<'a, &'a str, &'a str, &'a str>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub owner: Owner,
    pub revision: u64,
    pub ordinal: u64,
    pub snapshot: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Execution {
    pub time_ms: u64,
    pub price: Decimal,
    pub incremental: Quantity<Decimal>,
    pub side: Side,
    pub fee: Option<(Text, Decimal)>,
    pub stamp: Stamp,
    pub fee_stamp: Option<Stamp>,
    /// Earliest proven membership, including a history overlap received later.
    pub known_by: u64,
    /// Last complete boundary that excluded this execution.
    pub absent_through: Option<u64>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderState {
    pub status: Status,
    pub cumulative: Quantity<Decimal>,
    pub time_ms: u64,
    pub reason: Option<Text>,
    pub stamp: Stamp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub status: Option<Status>,
    pub cumulative: Option<Quantity<Decimal>>,
    pub identified: Decimal,
    pub fills: usize,
    pub execution_gap: Option<Fault>,
    pub order_gap: Option<Fault>,
    pub total: Option<Quantity<Decimal>>,
    pub price: Option<Decimal>,
    pub unfilled: Option<Decimal>,
    pub executable: Option<Decimal>,
    pub coverage: Option<Stamp>,
    pub association: Option<u64>,
}
fn terminal(s: Status) -> bool {
    !matches!(s, Status::Live | Status::PartiallyFilled)
}
// Reject scale reduction even when Decimal would round to a representable value.
fn plus(a: Decimal, b: Decimal) -> Result<Decimal> {
    let scale = a.scale().max(b.scale());
    let scaled = |x: Decimal| {
        x.mantissa()
            .checked_mul(10i128.pow(scale - x.scale()))
            .ok_or(Fault::Overflow)
    };
    let sum = scaled(a)?.checked_add(scaled(b)?).ok_or(Fault::Overflow)?;
    Decimal::try_from_i128_with_scale(sum, scale).map_err(|_| Fault::Overflow)
}
pub(super) struct Ledger {
    rows: HashMap<Text, Entry>,
    // Deterministic join order, including for checked signed fee addition.
    keys: Vec<Text>,
    pub(super) latest: u64,
    fees: HashMap<Text, Decimal>,
    pub(super) sum: Decimal,
    coverage: Option<Stamp>,
}
impl Execution {
    fn conflicts(&self, other: &Self) -> bool {
        !self.same_trade(other)
            || (self.fee.is_some() && other.fee.is_some() && self.fee != other.fee)
    }
    fn same_trade(&self, other: &Self) -> bool {
        (self.price, self.incremental, self.side, self.time_ms)
            == (other.price, other.incremental, other.side, other.time_ms)
    }
}
impl Ledger {
    pub(super) fn new(limit: usize) -> Result<Self> {
        let mut keys = Vec::new();
        keys.try_reserve_exact(limit).map_err(|_| Fault::Capacity)?;
        let mut rows = HashMap::new();
        let mut fees = HashMap::new();
        rows.try_reserve(limit).map_err(|_| Fault::Capacity)?;
        fees.try_reserve(limit).map_err(|_| Fault::Capacity)?;
        Ok(Self {
            rows,
            keys,
            latest: 0,
            fees,
            sum: Decimal::ZERO,
            coverage: None,
        })
    }
    fn get(&self, key: &Text) -> Option<&Execution> {
        self.rows.get(key).map(|entry| &entry.row)
    }

    fn insert(
        &mut self,
        key: Text,
        mut row: Execution,
        limit: usize,
        allow_change: bool,
        supplied_client: bool,
    ) -> Result<bool> {
        let mut sum = self.sum;
        let mut forms = Forms::default();
        if let Some(entry) = self.rows.get_mut(&key) {
            let old = &mut entry.row;
            if !old.same_trade(&row) {
                return Err(Fault::Conflict);
            }
            if row.fee.is_none() || row.fee == old.fee {
                // Earlier evidence constrains snapshot membership even when
                // the quantity and fees have already been counted.
                entry.forms.observe(&row, supplied_client);
                old.known_by = old.known_by.min(row.known_by);
                return Ok(false);
            }
            if old.fee.is_some() {
                return Err(Fault::Conflict);
            }
            forms = entry.forms;
            row.absent_through = old.absent_through;
            row.stamp = old.stamp;
            row.known_by = old.known_by.min(row.known_by);
        } else {
            if self.rows.len() >= limit {
                return Err(Fault::Capacity);
            }
            sum = plus(sum, row.incremental.value)?;
        }
        if !allow_change {
            return Err(Fault::Capacity);
        }
        if let Some((asset, value)) = row.fee {
            let amount = plus(self.fees.get(&asset).copied().unwrap_or_default(), value)?;
            self.fees.insert(asset, amount);
        }
        self.sum = sum;
        self.latest = self.latest.max(row.stamp.revision);
        if let Some(fee) = row.fee_stamp {
            self.latest = self.latest.max(fee.revision);
        }
        forms.observe(&row, supplied_client);
        if self.rows.insert(key, Entry { row, forms }).is_none() {
            self.keys.push(key);
        }
        Ok(true)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScanToken {
    placement: Attempt,
    ordinal: u64,
}
// Enrichment folds compatible observations into one economic row.
// Keep only the presence bits needed to reconstruct observed variants.
#[derive(Default, Copy, Clone)]
struct Forms {
    bare: bool,
    bare_client: bool,
    fee_client: bool,
}
impl Forms {
    fn observe(&mut self, row: &Execution, supplied_client: bool) {
        if row.fee.is_none() {
            self.bare = true;
            self.bare_client |= supplied_client;
        } else {
            self.fee_client |= supplied_client;
        }
    }
}

struct Entry {
    row: Execution,
    forms: Forms,
}

pub(super) struct Scan {
    token: ScanToken,
    stamp: Stamp,
    cursor: u64,
    staged: Ledger,
    overlap: usize,
    client: Option<Text>,
}
impl Tracker<'_> {
    pub fn execution(&self, key: &str) -> Option<&Execution> {
        self.ledger.get(&id(key).ok()?)
    }
    pub fn fee(&self, asset: &str) -> Option<Decimal> {
        self.ledger.fees.get(&id(asset).ok()?).copied()
    }
    pub fn report_state(&self) -> Option<&OrderState> {
        self.report.as_ref()
    }
    pub fn view(&self) -> View {
        let cumulative = self.report.map(|r| r.cumulative);
        let status = self.report.map(|r| r.status);
        let mut execution_gap = self
            .execution_dispute
            .map(|_| Fault::Conflict)
            .or(self.execution_gap);
        if execution_gap.is_none()
            && cumulative.map_or(self.ledger.coverage.is_none(), |q| {
                q.value > self.ledger.sum
            })
        {
            execution_gap = Some(Fault::Incomplete)
        }
        let mut order_gap = self.order_gap.or_else(|| match self.report {
            None => Some(Fault::Missing),
            Some(r) if r.cumulative.value < self.ledger.sum => Some(Fault::Incomplete),
            _ => None,
        });
        if self.total.tied()
            || self.price.tied()
            || self.total.ambiguous()
            || self.price.ambiguous()
        {
            order_gap.get_or_insert(Fault::Conflict);
        }
        // Only placement and the proofs supplying current terms
        // authorize a residual. Superseded amendments cannot revoke it.
        let disputed = self.actions.first().is_some_and(|a| a.dispute.is_some())
            || self.price.disputed()
            || self.total.disputed();
        let unfilled = match (self.total.value, cumulative) {
            (Some(t), Some(q))
                if !disputed
                    && order_gap.is_none()
                    && execution_gap.is_none()
                    && t.unit == q.unit =>
            {
                match plus(t.value, -q.value) {
                    Ok(value) => Some(value),
                    Err(fault) => {
                        order_gap = Some(fault);
                        None
                    }
                }
            }
            _ => None,
        };
        let executable = if status.is_some_and(terminal) {
            Some(Decimal::ZERO)
        } else {
            unfilled
        };
        View {
            status,
            cumulative,
            identified: self.ledger.sum,
            fills: self.ledger.rows.len(),
            execution_gap,
            order_gap,
            total: self.total.value,
            price: self.price.value,
            unfilled,
            executable,
            coverage: self.ledger.coverage,
            association: self.association,
        }
    }
    fn stamp(&mut self, s: Source<'_>, snapshot: bool) -> Result<Stamp> {
        Ok(Stamp {
            owner: s.owner,
            revision: s.revision,
            ordinal: self.tick()?,
            snapshot,
        })
    }
    /// A report is an absolute observation. Only a complete point snapshot
    /// can close a continuity break or adjudicate an incompatible version.
    pub fn report(&mut self, s: Source<'_>, r: Report<'_, &str>) -> Result<()> {
        self.observe(s, r, false)
    }
    pub fn snapshot(&mut self, s: Source<'_>, r: Report<'_, &str>) -> Result<()> {
        self.observe(s, r, true)
    }
    fn observe(&mut self, s: Source<'_>, r: Report<'_, &str>, snapshot: bool) -> Result<()> {
        let client = self.validate(s).inspect_err(|&fault| {
            if matches!(fault, Fault::Conflict | Fault::Capacity) {
                if fault == Fault::Conflict && self.repeated_report(s, r) {
                    return;
                }
                self.order_loss(fault, s.revision)
            }
        })?;
        let stamp = self.stamp(s, snapshot)?;
        let result = (|| {
            if r.order != s.order {
                return Err(Fault::Unbound);
            }
            let r = self.binding.report(r)?;
            let next = OrderState {
                stamp,
                status: r.status,
                time_ms: r.time_ms,
                cumulative: r.cumulative,
                reason: r.reason.map(text).transpose()?,
            };
            if let Some(old) = self.report {
                if s.revision < old.stamp.revision {
                    // Reverse the progression check for delayed observations.
                    if r.cumulative.value > old.cumulative.value
                        || terminal(r.status)
                            && (r.status != old.status || r.cumulative != old.cumulative)
                    {
                        return Err(Fault::Conflict);
                    }
                    return Err(Fault::Stale);
                }
                if old.stamp.revision == s.revision && (OrderState { stamp, ..old }) != next {
                    return Err(Fault::Conflict);
                }
                if (terminal(old.status)
                    && (old.status != r.status || old.cumulative != r.cumulative))
                    || old.cumulative.value > r.cumulative.value
                {
                    return Err(Fault::Conflict);
                }
            }
            if terminal(r.status) && r.cumulative.value < self.ledger.sum {
                return Err(Fault::Conflict);
            }
            if self.total.value.is_some_and(|q| {
                q.unit == r.cumulative.unit
                    && (q.value < r.cumulative.value
                        || (r.status == Status::Filled && q != r.cumulative))
            }) {
                return Err(Fault::Conflict);
            }
            if self.order_gap.is_some() && snapshot && s.revision < self.order_floor {
                return Err(Fault::Stale);
            }
            if self.order_gap == Some(Fault::Conflict)
                && (!snapshot || s.revision <= self.order_floor)
            {
                return Err(Fault::Stale);
            }
            self.client = client;
            if self
                .report
                .is_none_or(|old| old.stamp.revision != s.revision)
                || (snapshot && self.order_gap.is_some())
            {
                self.report = Some(next)
            }
            if snapshot {
                self.order_gap = None
            }
            Ok(())
        })();
        if let Err(f) = result
            && f != Fault::Stale
        {
            if f == Fault::Conflict && self.repeated_report(s, r) {
                return result;
            }
            self.order_loss(f, s.revision);
        }
        result
    }
    fn repeated_report(&mut self, s: Source<'_>, r: Report<'_, &str>) -> bool {
        if r.order != s.order {
            return false;
        }
        let Ok(row) = self.binding.report(r) else {
            return false;
        };
        let (Ok(reason), Ok(client)) = (
            row.reason.map(text).transpose(),
            s.order.client_id.map(id).transpose(),
        ) else {
            return false;
        };
        self.replay(Rejected::Report(
            s.revision,
            row.status as u8,
            row.cumulative.value,
            row.time_ms,
            reason,
            client.filter(|candidate| self.client.is_some_and(|known| known != *candidate)),
        ))
    }
    fn order_loss(&mut self, f: Fault, revision: u64) {
        if self.order_gap != Some(Fault::Conflict) {
            self.order_gap = Some(f);
        }
        self.order_floor = self
            .order_floor
            .max(revision)
            .max(self.report.map_or(0, |r| r.stamp.revision));
    }
    fn decode(&self, r: Row<'_>, asset: &str, stamp: Stamp) -> Result<(Text, Execution)> {
        if self.order_id() != Some(r.order.order_id)
            || self
                .actions
                .first()
                .is_none_or(|a| a.kind != Kind::Place(r.side))
        {
            return Err(Fault::Unbound);
        }
        let key = id(r.execution_id)?;
        let f = self
            .binding
            .fill(r, asset, &DecimalDecoder::new(Domain::Signed))?;
        let fee = match f.fee {
            Some(f) => Some((id(f.asset)?, f.amount)),
            None => None,
        };
        Ok((
            key,
            Execution {
                stamp,
                fee_stamp: fee.map(|_| stamp),
                known_by: stamp.revision,
                // Default for a new ID. Existing members retain their own
                // exclusion boundary on direct admission or snapshot join.
                absent_through: self.ledger.coverage.map(|c| c.revision),
                fee,
                side: f.side,
                time_ms: f.time_ms,
                incremental: f.incremental,
                price: f.price,
            },
        ))
    }
    fn check_sum(&self, sum: Decimal) -> Result<()> {
        if self
            .total
            .value
            .is_some_and(|q| q.unit == self.binding.unit && sum > q.value)
            || self
                .report
                .is_some_and(|r| terminal(r.status) && sum > r.cumulative.value)
        {
            return Err(Fault::Conflict);
        }
        Ok(())
    }
    fn execution_client(
        &mut self,
        s: Source<'_>,
        input: Option<(Row<'_>, &str)>,
    ) -> Result<Option<Text>> {
        let fault = match self.validate(s) {
            Ok(client) => return Ok(client),
            Err(fault) => fault,
        };
        if fault == Fault::Conflict
            && let Some(client) = s.order.client_id.and_then(|k| id(k).ok())
        {
            match input {
                None if self.replay(Rejected::Scan(s.revision, client)) => return Err(fault),
                Some((row, asset)) if row.order == s.order => {
                    let stamp = Stamp {
                        owner: s.owner,
                        revision: s.revision,
                        ordinal: self.ordinal,
                        snapshot: false,
                    };
                    if let Ok((key, value)) = self.decode(row, asset, stamp) {
                        return Err(self.live_refusal(fault, key, value, Some(client)));
                    }
                }
                _ => {}
            }
        }
        if matches!(fault, Fault::Conflict | Fault::Capacity) {
            self.loss(fault, s.revision)
        }
        Err(fault)
    }
    // A client check can fail before the ordinary financial checks.
    // Reconstruct independent contradictions on the rejection path.
    // Existing IDs never add quantity a second time.
    fn conflicts_with_ledger(&self, key: &Text, row: &Execution) -> bool {
        if let Some(old) = self.ledger.get(key) {
            return old.conflicts(row)
                || old
                    .absent_through
                    .is_some_and(|at| row.stamp.revision <= at);
        }
        self.ledger
            .coverage
            .is_some_and(|at| row.stamp.revision <= at.revision)
            || plus(self.ledger.sum, row.incremental.value)
                .and_then(|sum| self.check_sum(sum))
                .is_err()
    }

    // A failed or interrupted join may conceal an independent quantity
    // conflict. Check the greatest observed contribution per ID against
    // the live sum, counting only the excess for overlapping executions.
    fn joined_veto(&self, scan: &Scan, incoming: Option<(Text, Decimal)>) -> bool {
        let staged = scan.staged.keys.iter().map(|&key| {
            let size = scan.staged.rows[&key].row.incremental.value;
            let larger = incoming
                .filter(|(id, _)| *id == key)
                .map_or(size, |(_, n)| size.max(n));
            (key, larger)
        });
        let extra = incoming.filter(|(key, _)| scan.staged.get(key).is_none());
        staged
            .chain(extra)
            .try_fold(self.ledger.sum, |sum, (key, size)| {
                let Some(live) = self.ledger.get(&key) else {
                    return plus(sum, size);
                };
                let old = live.incremental.value;
                if size <= old {
                    Ok(sum)
                } else {
                    plus(sum, plus(size, -old)?)
                }
            })
            .and_then(|sum| self.check_sum(sum))
            .is_err()
    }

    fn rejected_forms<'a>(
        ledger: &'a Ledger,
        scan: &'a Scan,
        veto: bool,
        conflicting: Option<Text>,
    ) -> impl Iterator<Item = Rejected> + Clone + 'a {
        scan.staged
            .keys
            .iter()
            .filter(move |key| Some(**key) == conflicting || (veto && ledger.get(key).is_none()))
            .flat_map(|&key| Self::staged_claims(scan, key, None))
    }

    // A validated live claim can disagree with staging even if it is
    // refused before insertion (client, quantity, or overlap budget).
    #[cold]
    fn live_refusal(
        &mut self,
        fault: Fault,
        key: Text,
        value: Execution,
        client: Option<Text>,
    ) -> Fault {
        let generic = Self::claim(key, value, None);
        if self.rejected.contains(&generic)
            || (client.is_some() && self.rejected.contains(&Self::claim(key, value, client)))
        {
            return fault;
        }
        let staged = self.scan.as_ref().and_then(|scan| {
            let other = scan.staged.get(&key)?;
            Some((
                other.fee,
                other.conflicts(&value),
                scan.stamp.revision,
                Self::staged_claims(scan, key, None),
            ))
        });
        let fee = staged.as_ref().and_then(|(fee, ..)| *fee);
        let revision = value.stamp.revision;
        if let Some(scan) = &self.scan
            && self.joined_veto(scan, Some((key, value.incremental.value)))
        {
            let at = scan.stamp.revision;
            let conflicting = scan
                .staged
                .get(&key)
                .is_some_and(|old| old.conflicts(&value));
            let added = Self::rejected_forms(&self.ledger, scan, true, conflicting.then_some(key));
            let claim = if !conflicting
                && self.ledger.get(&key).is_some()
                && !self.conflicts_with_ledger(&key, &value)
            {
                Self::claim(key, value, client)
            } else {
                generic
            };
            let extra = (fault == Fault::Conflict
                || conflicting
                || self.conflicts_with_ledger(&key, &value)
                || self.ledger.get(&key).is_none())
                && !added.clone().any(|r| r == claim);
            Self::remember_in(
                &mut self.rejected,
                &mut self.unindexed_fill,
                self.limits,
                added.chain(extra.then_some(claim)),
            );
            self.record_loss(Fault::Conflict, revision.max(at));
        } else if let Some((_, true, at, claims)) = staged {
            // An economic contradiction survives omission of the client.
            self.remember(claims.chain(std::iter::once(generic)));
            self.record_loss(Fault::Conflict, revision.max(at));
        } else if fault == Fault::Conflict && Some(revision) > self.unindexed_fill {
            let claim = if client.is_some() && !self.conflicts_with_ledger(&key, &value) {
                Self::claim(key, value, client)
            } else {
                generic
            };
            self.remember(std::iter::once(claim));
        }
        let result = self.compare_fees(key, fee, value.fee);
        self.loss(fault, revision);
        result.err().unwrap_or(fault)
    }
    fn claim(key: Text, value: Execution, client: Option<Text>) -> Rejected {
        Rejected::Fill(
            value.stamp.revision,
            key,
            value.price,
            value.incremental.value,
            value.fee,
            value.time_ms,
            client,
        )
    }
    fn loss(&mut self, f: Fault, revision: u64) {
        self.retire_scan();
        self.record_loss(f, revision);
    }
    fn record_loss(&mut self, f: Fault, revision: u64) {
        if f == Fault::Conflict {
            self.execution_dispute = Some(
                self.execution_dispute
                    .unwrap_or_default()
                    .max(revision)
                    .max(self.ledger.coverage.map_or(0, |c| c.revision)),
            )
        }
        self.execution_gap = Some(f);
        self.execution_floor = self.execution_floor.max(revision);
    }
    pub fn fill(&mut self, s: Source<'_>, row: Row<'_>, asset: &str) -> Result<()> {
        let client = self.execution_client(s, Some((row, asset)))?;
        let stamp = self.stamp(s, false)?;
        let (key, mut value) = if row.order == s.order {
            self.decode(row, asset, stamp)
        } else {
            Err(Fault::Unbound)
        }
        .inspect_err(|&f| self.loss(f, s.revision))?;
        // A discarded row may now look like compatible fee enrichment.
        // Never let it mutate membership or consume overlap.
        if !self.rejected.is_empty()
            && (self.rejected.contains(&Self::claim(key, value, None))
                || (row.order.client_id.is_some()
                    && self.rejected.contains(&Self::claim(key, value, client))))
        {
            return Err(Fault::Conflict);
        }
        if self.unindexed_fill.is_some_and(|floor| s.revision <= floor) {
            return Err(self.live_refusal(Fault::Conflict, key, value, None));
        }
        let result = (|| {
            let previous = self.ledger.get(&key);
            if let Some(old) = previous {
                value.absent_through = old.absent_through;
            } else {
                self.check_sum(plus(self.ledger.sum, value.incremental.value)?)?;
            }
            if value
                .absent_through
                .is_some_and(|floor| s.revision <= floor)
            {
                return Err(Fault::Conflict);
            }
            // Validate duplicates and conflicts before charging a live
            // mutation against the scan's overlap allowance.
            let room = self
                .scan
                .as_ref()
                .is_none_or(|scan| scan.overlap < self.limits.overlap);
            if self
                .ledger
                .insert(key, value, self.limits.fills, room, false)?
            {
                self.high.fills = self.ledger.rows.len();
                if let Some(scan) = &mut self.scan {
                    scan.overlap += 1;
                    self.high.overlap = self.high.overlap.max(scan.overlap);
                }
            }
            self.client = client;
            Ok(())
        })();
        result.map_err(|fault| self.live_refusal(fault, key, value, None))
    }
    fn staged_claims(
        scan: &Scan,
        key: Text,
        client: Option<Text>,
    ) -> impl Iterator<Item = Rejected> + Clone + use<> {
        let forms = scan
            .staged
            .rows
            .get(&key)
            .map(|entry| entry.forms)
            .unwrap_or_default();
        let row = scan.staged.get(&key);
        let explicit = row
            .filter(|r| r.fee.is_some() && (client.is_none() || forms.fee_client))
            .map(|&r| Self::claim(key, r, client));
        let bare = row
            .filter(|_| forms.bare && (client.is_none() || forms.bare_client))
            .map(|&r| Self::claim(key, Execution { fee: None, ..r }, client));
        [explicit, bare].into_iter().flatten()
    }

    #[cold]
    fn client_conflict(
        &mut self,
        scan: &Scan,
        key: Text,
        row: Execution,
        client: Option<Text>,
        disputed_scan_client: bool,
    ) -> Result<()> {
        // A different key can have supplied the walk's client. Preserve
        // the financial rejection even for clientless forms of this key.
        let prior = scan
            .staged
            .keys
            .iter()
            .filter(|_| disputed_scan_client)
            .flat_map(|&id| Self::staged_claims(scan, id, scan.client));
        let conflicting = scan.staged.get(&key).is_some_and(|old| old.conflicts(&row));
        let veto = self.joined_veto(scan, Some((key, row.incremental.value)));
        let financial = conflicting
            || self.conflicts_with_ledger(&key, &row)
            || (veto && self.ledger.get(&key).is_none());
        let incoming = Self::claim(key, row, if financial { None } else { client });
        let claims = Self::rejected_forms(&self.ledger, scan, veto, conflicting.then_some(key));
        let extra = !claims.clone().any(|r| r == incoming);
        Self::remember_in(
            &mut self.rejected,
            &mut self.unindexed_fill,
            self.limits,
            prior.chain(claims).chain(extra.then_some(incoming)),
        );
        self.compare_history_fees(scan, key, row)?;
        // discarded_overlap handles any other concurrent live conflicts.
        Err(Fault::Conflict)
    }

    #[cold]
    fn history_refusal(
        &mut self,
        scan: &Scan,
        key: Text,
        incoming: Execution,
        fault: Fault,
    ) -> Result<()> {
        let extra = Self::claim(key, incoming, None);
        let veto = self.joined_veto(scan, Some((key, incoming.incremental.value)));
        // Preserve the actual refusal, but retain an independently
        // observed excess even when the decoded row could not be stored.
        if fault != Fault::Conflict && !veto {
            return Err(fault);
        }
        if veto {
            // Capacity is still the caller-visible refusal. Financial
            // adjudication independently needs a strictly newer revision.
            self.record_loss(Fault::Conflict, scan.stamp.revision);
        }
        let implicated = fault == Fault::Conflict || self.ledger.get(&key).is_none();
        let prior = Self::rejected_forms(&self.ledger, scan, veto, implicated.then_some(key));
        let duplicate = prior.clone().any(|claim| claim == extra);
        Self::remember_in(
            &mut self.rejected,
            &mut self.unindexed_fill,
            self.limits,
            prior.chain((implicated && !duplicate).then_some(extra)),
        );
        self.compare_history_fees(scan, key, incoming)?;
        Err(fault)
    }

    // Any of the three observations can be bare, including the row
    // triggering a quantity or client mismatch.
    fn compare_history_fees(&mut self, scan: &Scan, key: Text, incoming: Execution) -> Result<()> {
        let staged = scan.staged.get(&key).and_then(|r| r.fee);
        self.compare_fees(key, staged, incoming.fee)
    }

    fn compare_fees(
        &mut self,
        key: Text,
        staged: Option<(Text, Decimal)>,
        incoming: Option<(Text, Decimal)>,
    ) -> Result<()> {
        let live = self.ledger.get(&key).and_then(|r| r.fee);
        let mut fees = [staged, live, incoming].into_iter().flatten();
        if let Some(first) = fees.next()
            && let Some(other) = fees.find(|fee| *fee != first)
        {
            self.retain_fee_dispute(key, Some(first), Some(other))?;
        }
        Ok(())
    }
    // Never use a carried fee as the proof resolving its own dispute.
    fn retain_fee_dispute(
        &mut self,
        key: Text,
        first: Option<(Text, Decimal)>,
        second: Option<(Text, Decimal)>,
    ) -> Result<()> {
        if first.is_some() && second.is_some() && first != second {
            if !self.disputed_fees.contains(&key) {
                if self.disputed_fees.len() >= self.limits.fills
                    || self.disputed_fees.try_reserve(1).is_err()
                {
                    self.record_loss(Fault::Conflict, u64::MAX);
                    return Err(Fault::Capacity);
                }
                self.disputed_fees.insert(key);
            }
            if let Some(stamp) = self.ledger.get(&key).and_then(|row| row.fee_stamp) {
                self.record_loss(Fault::Conflict, stamp.revision);
            }
        }
        Ok(())
    }
    fn client_changed(&self, scan: &Scan) -> bool {
        self.client.is_some() && scan.client.is_some() && self.client != scan.client
    }

    // Reject a stale replacement before taking its predecessor. A fee
    // disagreement requires history beyond both observations.
    fn stale_replacement(&self, scan: &Scan, revision: u64) -> bool {
        if revision <= scan.stamp.revision
            && (self.client_changed(scan) || self.joined_veto(scan, None))
        {
            return true;
        }
        scan.overlap != 0
            && scan.staged.rows.iter().any(|(key, staged)| {
                self.ledger.get(key).is_some_and(|live| {
                    live.conflicts(&staged.row)
                        && (revision <= scan.stamp.revision
                            || (live.fee.is_some()
                                && staged.row.fee.is_some()
                                && live.fee != staged.row.fee
                                && live
                                    .fee_stamp
                                    .is_some_and(|stamp| revision <= stamp.revision)))
                })
            })
    }

    pub(super) fn retire_scan(&mut self) {
        if let Some(mut scan) = self.scan.take()
            && let Err(fault) = self.discarded_overlap(&mut scan)
        {
            self.record_loss(fault, scan.stamp.revision);
        }
    }

    // A failed join can have several disagreements, including ones
    // after a missing member or a failed arithmetic check. An aggregate
    // veto rejects new history IDs. Committed overlap is only rejected
    // on an independent contradiction.
    #[cold]
    fn discarded_overlap(&mut self, scan: &mut Scan) -> Result<()> {
        let changed = self.client_changed(scan);
        let veto = self.joined_veto(scan, None);
        if scan.overlap == 0 && !changed && !veto {
            return Ok(());
        }
        // Retiring the client does not retire the economic evidence.
        // Reserve both kinds of rejection together, including bare rows.
        let ledger = &self.ledger;
        let mismatched = |key: &Text| {
            ledger
                .get(key)
                .map_or(veto, |live| live.conflicts(&scan.staged.rows[key].row))
        };
        if !changed && !scan.staged.keys.iter().any(mismatched) {
            return Ok(());
        }
        let financial = scan
            .staged
            .keys
            .iter()
            .filter(|key| mismatched(key))
            .flat_map(|&key| Self::staged_claims(scan, key, None));
        let clients = scan
            .staged
            .keys
            .iter()
            .filter(|_| changed)
            .flat_map(|&key| Self::staged_claims(scan, key, scan.client));
        Self::remember_in(
            &mut self.rejected,
            &mut self.unindexed_fill,
            self.limits,
            financial.chain(clients),
        );
        for &key in &scan.staged.keys {
            if let Some(live) = self.ledger.get(&key) {
                self.retain_fee_dispute(key, scan.staged.rows[&key].row.fee, live.fee)?;
            }
        }
        Err(Fault::Conflict)
    }
    /// Full execution snapshot from origin through the supplied revision.
    /// The token scopes a receipt ordinal to a submission. Restart invalidates old pages.
    pub fn begin(&mut self, s: Source<'_>) -> Result<ScanToken> {
        let client = self.execution_client(s, None)?;
        if s.revision < self.execution_floor
            || self
                .ledger
                .coverage
                .is_some_and(|c| c.revision > s.revision)
            || self
                .execution_dispute
                .is_some_and(|floor| s.revision <= floor)
            || self
                .scan
                .as_ref()
                .is_some_and(|old| self.stale_replacement(old, s.revision))
        {
            return Err(Fault::Stale);
        }
        let stamp = self.stamp(s, true)?;
        self.retire_scan();
        if let Some(floor) = self.execution_dispute
            && s.revision <= floor
        {
            return Err(if floor == u64::MAX {
                Fault::Capacity
            } else {
                Fault::Stale
            });
        }
        self.execution_gap = Some(Fault::Incomplete);
        let staged = Ledger::new(self.limits.fills)?;
        let token = ScanToken {
            placement: self.actions[0].attempt,
            ordinal: stamp.ordinal,
        };
        self.scan = Some(Scan {
            token,
            stamp,
            cursor: 0,
            staged,
            overlap: 0,
            client,
        });
        Ok(token)
    }
    pub fn interrupt(&mut self, token: ScanToken) -> Result<()> {
        if self.scan.as_ref().is_none_or(|scan| scan.token != token) {
            return Err(Fault::Stale);
        }
        self.retire_scan();
        self.execution_gap = Some(Fault::Interrupted);
        Ok(())
    }
    /// Contiguous zero-based page numbers. Last certifies complete coverage.
    /// Concurrent changes remain in the live ledger. Join by execution identity
    /// before swapping, including compatible late fees and post-cutover fills.
    pub fn page(
        &mut self,
        token: ScanToken,
        cursor: u64,
        rows: &[(Row<'_>, &str)],
        last: bool,
    ) -> Result<()> {
        if self.scan.as_ref().is_none_or(|scan| scan.token != token) {
            return Err(Fault::Stale);
        }
        let mut scan = self.scan.take().expect("checked token");
        let revision = scan.stamp.revision;
        let result = (|| {
            if self.client_changed(&scan) {
                return Err(Fault::Conflict);
            }
            if cursor != scan.cursor || (!last && rows.is_empty()) {
                return Err(Fault::Incomplete);
            }
            scan.cursor = cursor.checked_add(1).ok_or(Fault::Overflow)?;
            if rows.len() > self.limits.staging {
                return Err(Fault::Capacity);
            }
            for &(r, asset) in rows {
                let ordinal = self.tick()?;
                let (key, row) = self.decode(
                    r,
                    asset,
                    Stamp {
                        ordinal,
                        ..scan.stamp
                    },
                )?;
                let client = match self.client_for(r.order) {
                    Err(Fault::Conflict) => {
                        let client = r.order.client_id.map(id).transpose()?;
                        return self.client_conflict(&scan, key, row, client, false);
                    }
                    result => result?,
                };
                if let (Some(bound), Some(other)) = (scan.client, client)
                    && bound != other
                {
                    return self.client_conflict(&scan, key, row, Some(other), true);
                }
                scan.client = scan.client.or(client);
                let live = self.ledger.get(&key);
                if self.ledger.coverage.is_some_and(|c| c.revision == revision)
                    && live.is_none_or(|v| v.known_by > revision)
                {
                    return self.history_refusal(&scan, key, row, Fault::Conflict);
                }
                if let Some(old) = live
                    && old.conflicts(&row)
                {
                    return self.history_refusal(&scan, key, row, Fault::Conflict);
                }
                if let Err(fault) = scan.staged.insert(
                    key,
                    row,
                    self.limits.staging.min(self.limits.fills),
                    true,
                    r.order.client_id.is_some(),
                ) {
                    return self.history_refusal(&scan, key, row, fault);
                }
                self.high.staging = self.high.staging.max(scan.staged.rows.len());
            }
            if !last {
                return Ok(());
            }
            if self
                .disputed_fees
                .iter()
                .any(|key| scan.staged.get(key).is_none_or(|row| row.fee.is_none()))
            {
                return Err(Fault::Incomplete);
            }
            for i in 0..self.ledger.keys.len() {
                let key = self.ledger.keys[i];
                let row = self.ledger.rows[&key].row;
                let staged = scan.staged.get(&key);
                let absent = staged.is_none();
                if absent && row.known_by <= revision {
                    return Err(Fault::Incomplete);
                }
                scan.staged
                    .insert(key, row, self.limits.fills, true, false)?;
                let merged = &mut scan.staged.rows.get_mut(&key).expect("joined").row;
                merged.known_by = merged.known_by.min(row.known_by);
                merged.absent_through = if absent {
                    Some(revision)
                } else {
                    row.absent_through
                };
                merged.stamp = row.stamp;
                if row.fee.is_some() {
                    merged.fee_stamp = row.fee_stamp
                }
            }
            self.check_sum(scan.staged.sum)
        })();
        if let Err(fault) = result {
            let fault = self.discarded_overlap(&mut scan).err().unwrap_or(fault);
            self.record_loss(fault, revision);
            return Err(fault);
        }
        if !last {
            self.scan = Some(scan);
        } else {
            scan.staged.latest = scan.staged.latest.max(self.ledger.latest);
            scan.staged.coverage = self
                .ledger
                .coverage
                .filter(|c| c.revision == revision)
                .or(Some(scan.stamp));
            self.client = self.client.or(scan.client);
            self.ledger = scan.staged;
            self.high.fills = self.ledger.rows.len();
            self.execution_gap = None;
            self.disputed_fees.clear();
            self.execution_dispute = None;
        }
        Ok(())
    }
}
