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
    rows: HashMap<Text, Execution>,
    // Deterministic join order, including for checked signed fee addition.
    keys: Vec<Text>,
    pub(super) latest: u64,
    fees: HashMap<Text, Decimal>,
    pub(super) sum: Decimal,
    coverage: Option<Stamp>,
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
    fn insert(&mut self, key: Text, mut row: Execution, limit: usize) -> Result<bool> {
        let mut sum = self.sum;
        if let Some(old) = self.rows.get_mut(&key) {
            if (old.price, old.incremental, old.side, old.time_ms)
                != (row.price, row.incremental, row.side, row.time_ms)
            {
                return Err(Fault::Conflict);
            }
            if row.fee.is_none() || row.fee == old.fee {
                // Earlier evidence constrains snapshot membership even when
                // the quantity and fees have already been counted.
                old.known_by = old.known_by.min(row.known_by);
                return Ok(false);
            }
            if old.fee.is_some() {
                return Err(Fault::Conflict);
            }
            row.absent_through = old.absent_through;
            row.stamp = old.stamp;
            row.known_by = old.known_by.min(row.known_by);
        } else {
            if self.rows.len() >= limit {
                return Err(Fault::Capacity);
            }
            sum = plus(sum, row.incremental.value)?;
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
        if self.rows.insert(key, row).is_none() {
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
        self.ledger.rows.get(&id(key).ok()?)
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
        // Only placement and the proofs supplying current terms
        // authorize a residual. Superseded amendments cannot revoke it.
        let disputed = self.actions.first().is_some_and(|a| a.dispute.is_some())
            || self
                .price_action
                .is_some_and(|i| self.actions[i].dispute.is_some())
            || self
                .total_action
                .is_some_and(|i| self.actions[i].dispute.is_some());
        let unfilled = match (self.total, cumulative) {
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
            total: self.total,
            price: self.price,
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
                if fault == Fault::Conflict && self.repeated_report(s, r, snapshot) {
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
            if self.total.is_some_and(|q| {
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
            if f == Fault::Conflict && self.repeated_report(s, r, snapshot) {
                return result;
            }
            self.order_loss(f, s.revision);
        }
        result
    }
    fn repeated_report(&mut self, s: Source<'_>, r: Report<'_, &str>, snapshot: bool) -> bool {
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
            snapshot,
            row.status as u8,
            row.cumulative.value,
            row.time_ms,
            reason,
            client,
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
        self.validate(s).inspect_err(|&fault| {
            if fault == Fault::Conflict
                && let Some(client) = s.order.client_id.and_then(|k| id(k).ok())
            {
                match input {
                    None if self.replay(Rejected::Scan(s.revision, client)) => return,
                    Some((row, asset)) if row.order == s.order => {
                        let stamp = Stamp {
                            owner: s.owner,
                            revision: s.revision,
                            ordinal: self.ordinal,
                            snapshot: false,
                        };
                        if let Ok((key, value)) = self.decode(row, asset, stamp)
                            && self.repeated_fill(key, value, Some(client))
                        {
                            return;
                        }
                    }
                    _ => {}
                }
            }
            if matches!(fault, Fault::Conflict | Fault::Capacity) {
                self.loss(fault, s.revision)
            }
        })
    }
    fn repeated_fill(&mut self, key: Text, value: Execution, client: Option<Text>) -> bool {
        self.replay(Rejected::Fill(
            value.stamp.revision,
            key,
            value.price,
            value.incremental.value,
            value.fee,
            value.time_ms,
            client,
        ))
    }
    fn loss(&mut self, f: Fault, revision: u64) {
        self.scan = None;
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
        let result = (|| {
            let previous = self.ledger.rows.get(&key);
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
            if self
                .scan
                .as_ref()
                .is_some_and(|scan| scan.overlap >= self.limits.overlap)
                && previous.is_none_or(|old| old.fee.is_none() && value.fee.is_some())
            {
                return Err(Fault::Capacity);
            }
            if self.ledger.insert(key, value, self.limits.fills)? {
                self.high.fills = self.ledger.rows.len();
                if let Some(scan) = &mut self.scan {
                    scan.overlap += 1;
                    self.high.overlap = self.high.overlap.max(scan.overlap);
                }
            }
            self.client = client;
            Ok(())
        })();
        if let Err(f) = result {
            if f == Fault::Conflict {
                if self.repeated_fill(key, value, s.order.client_id.map(id).transpose()?) {
                    return result;
                }
                if let Some(old) = self.ledger.rows.get(&key) {
                    let fee = old.fee;
                    self.loss(f, s.revision);
                    self.fee_check(key, fee, value.fee)?;
                    return result;
                }
            }
            self.loss(f, s.revision)
        }
        result
    }
    // Never use a carried fee as the proof resolving its own dispute.
    fn fee_check(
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
                    self.loss(Fault::Conflict, u64::MAX);
                    return Err(Fault::Capacity);
                }
                self.disputed_fees.insert(key);
            }
            return Err(Fault::Conflict);
        }
        Ok(())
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
        {
            return Err(Fault::Stale);
        }
        let stamp = self.stamp(s, true)?;
        self.scan = None;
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
        self.scan = None;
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
            if cursor != scan.cursor || (!last && rows.is_empty()) {
                return Err(Fault::Incomplete);
            }
            scan.cursor = cursor.checked_add(1).ok_or(Fault::Overflow)?;
            if rows.len() > self.limits.staging {
                return Err(Fault::Capacity);
            }
            for &(r, asset) in rows {
                let client = self.client_for(r.order)?;
                if scan.client.is_some() && client.is_some() && client != scan.client {
                    return Err(Fault::Conflict);
                }
                scan.client = scan.client.or(client);
                let ordinal = self.tick()?;
                let (key, row) = self.decode(
                    r,
                    asset,
                    Stamp {
                        ordinal,
                        ..scan.stamp
                    },
                )?;
                let live = self.ledger.rows.get(&key);
                if self.ledger.coverage.is_some_and(|c| c.revision == revision)
                    && live.is_none_or(|v| v.known_by > revision)
                {
                    return Err(Fault::Conflict);
                }
                if let Some(old) = live {
                    self.fee_check(key, old.fee, row.fee)?;
                }
                if let Err(fault) =
                    scan.staged
                        .insert(key, row, self.limits.staging.min(self.limits.fills))
                {
                    // A rejected insert preserves the previous staged row.
                    if fault == Fault::Conflict
                        && let Some(old) = scan.staged.rows.get(&key)
                    {
                        self.fee_check(key, old.fee, row.fee)?;
                    }
                    return Err(fault);
                }
                self.high.staging = self.high.staging.max(scan.staged.rows.len());
            }
            if !last {
                self.scan = Some(scan);
                return Ok(());
            }
            if self.client.is_some() && scan.client.is_some() && self.client != scan.client {
                return Err(Fault::Conflict);
            }
            if self.disputed_fees.iter().any(|key| {
                scan.staged
                    .rows
                    .get(key)
                    .is_none_or(|row| row.fee.is_none())
            }) {
                return Err(Fault::Incomplete);
            }
            for i in 0..self.ledger.keys.len() {
                let key = self.ledger.keys[i];
                let row = self.ledger.rows[&key];
                let staged = scan.staged.rows.get(&key);
                if let Some(other) = staged {
                    self.fee_check(key, other.fee, row.fee)?;
                } else if row.known_by <= revision {
                    return Err(Fault::Incomplete);
                }
                let absent = staged.is_none();
                scan.staged.insert(key, row, self.limits.fills)?;
                let merged = scan.staged.rows.get_mut(&key).expect("joined");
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
            self.check_sum(scan.staged.sum)?;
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
            Ok(())
        })();
        if let Err(f) = result {
            self.loss(f, revision)
        }
        result
    }
}
