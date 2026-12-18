//! Single-owner startup for the finite v2 spot fixture. Only the fixture publisher
//! knows the complete ordered population. No exchange coverage is inferred here.
use crate::{
    evidence::Source,
    loopback::variable::{MAX_ROWS, Reader},
    replay,
};
use arrow_array::{Array, Decimal256Array, Int64Array, StringArray};
use marketforge_engine::{
    canonical::{Trade, TradeSide},
    storage::parquet::{TradeBatchBuilder, i256_to_decimal},
};
use marketforge_numerical::Decimal;
use std::{
    io::{self, Error},
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    pub id: u64,
    pub execution_ns: i64,
    pub price: Decimal,
    pub base: Decimal,
    pub side: TradeSide,
}

fn decode(source: &Source, frame: &[u8], receipt: i64) -> io::Result<(Trade, Observation)> {
    if frame.len() > 4096 || receipt < 0 {
        return Err(Error::other("invalid spot frame or receipt"));
    }
    let (_, trade) = source
        .0
        .project(source.0.settings()?, frame, receipt.into())?;
    let execution_ns = trade.envelope.event_timestamp_ns;
    if !source.0.allows_event(execution_ns) {
        return Err(Error::other("execution outside terms"));
    }
    let id = trade
        .trade_id
        .as_deref()
        .ok_or_else(|| Error::other("missing ID"))?
        .parse()
        .map_err(Error::other)?;
    let base = trade
        .quantity_base
        .ok_or_else(|| Error::other("missing base"))?;
    let point = Observation {
        id,
        execution_ns,
        price: trade.price,
        base,
        side: trade.side,
    };
    Ok((trade, point))
}

/// One independent fixture publication, including every individual execution
/// required by the consumer through the intended transition. Never construct
/// this list by unioning the acquisitions being checked.
pub struct Population {
    source: Source,
    rows: Vec<(Trade, Observation)>,
}
impl Population {
    pub fn from_publisher(source: Source, frames: &[&[u8]]) -> io::Result<Self> {
        if !(3..=MAX_ROWS).contains(&frames.len()) {
            return Err(Error::other("unsupported population size"));
        }
        let mut rows = Vec::new();
        for frame in frames {
            let row = decode(&source, frame, 0)?;
            if rows
                .iter()
                .any(|(_, p): &(_, Observation)| p.id == row.1.id)
            {
                return Err(Error::other("ambiguous publisher identity"));
            }
            rows.push(row);
        }
        Ok(Self { source, rows })
    }

    fn rank(&self, id: u64) -> io::Result<usize> {
        self.rows
            .iter()
            .position(|(_, p)| p.id == id)
            .ok_or_else(|| Error::other("identity outside publication"))
    }
}

/// Move this to the temporary replay worker. Its identity fences results from
/// earlier attempts even when they used the same feed and connection generation.
#[derive(Clone)]
pub struct Request(Arc<Population>);
pub struct Prefix {
    publication: Arc<Population>,
    historical: usize,
    first: usize,
    end: usize,
    epochs: usize,
    observed: Vec<Observation>,
}
impl Request {
    /// Check a complete canonical history file and all selected publications.
    /// No pin escapes the blocking reader. Poll again on None within the startup
    /// budget when the recorder has not committed the needed overlap yet.
    pub fn read(
        &self,
        history: &Path,
        historical: usize,
        spool: &Path,
        through: u64,
    ) -> io::Result<Option<Prefix>> {
        let population = &self.0;
        if historical == 0 || historical >= population.rows.len() {
            return Err(Error::other("invalid required history"));
        }
        let needed = population.rank(through)?;
        let reader = Reader::for_startup(&population.source);
        let all = reader.discover(spool)?;
        if all.is_empty() {
            return Ok(None);
        }
        if all.len() > MAX_ROWS
            || all
                .iter()
                .flat_map(crate::Selection::file_rows)
                .sum::<u64>()
                > MAX_ROWS as u64
        {
            return Err(Error::other("recorder selection exceeds fixture budget"));
        }
        let held = reader.pin(spool, &all)?;
        let mut cursor = 0;
        let mut observed = Vec::new();
        let mut read = |path: &Path, n: usize, first: bool, frontier: usize| -> io::Result<usize> {
            if !path.symlink_metadata()?.is_file() {
                return Err(Error::other("expected regular history"));
            }
            let mut start = None;
            replay::visit_file(path, n, |batch| {
                let ids = batch
                    .column(6)
                    .as_any()
                    .downcast_ref::<StringArray>()
                    .ok_or_else(|| Error::other("missing identity"))?;
                let receipts = batch
                    .column(1)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .ok_or_else(|| Error::other("missing receipts"))?;
                let int = batch
                    .column(0)
                    .as_any()
                    .downcast_ref::<Int64Array>()
                    .ok_or_else(|| Error::other("missing execution"))?;
                let sides = batch
                    .column(8)
                    .as_any()
                    .downcast_ref::<StringArray>()
                    .ok_or_else(|| Error::other("missing side"))?;
                let decimal = |col: usize, i: usize| {
                    let values = batch
                        .column(col)
                        .as_any()
                        .downcast_ref::<Decimal256Array>()
                        .ok_or_else(|| Error::other("missing value"))?;
                    if values.is_null(i) {
                        return Err(Error::other("missing value"));
                    }
                    i256_to_decimal(values.value(i)).map_err(Error::other)
                };
                let mut expected = TradeBatchBuilder::new();
                for i in 0..batch.num_rows() {
                    if ids.is_null(i) {
                        return Err(Error::other("missing trade identity"));
                    }
                    let id = ids.value(i).parse().map_err(Error::other)?;
                    let rank = population.rank(id)?;
                    if rank == observed.len() {
                        observed.push(Observation {
                            id,
                            execution_ns: int.value(i),
                            price: decimal(9, i)?,
                            base: decimal(10, i)?,
                            side: match sides.value(i) {
                                "buy" => TradeSide::Buy,
                                "sell" => TradeSide::Sell,
                                _ => return Err(Error::other("invalid trade side")),
                            },
                        });
                    }
                    if first && start.is_none() {
                        if rank >= frontier {
                            return Err(Error::other("unproven recorder join"));
                        }
                        cursor = rank;
                    }
                    if rank != cursor {
                        return Err(Error::other("missing or reordered observation"));
                    }
                    start.get_or_insert(rank);
                    cursor += 1;
                    let mut trade = population.rows[rank].0.clone();
                    // Acquisition time belongs to the individual source.
                    trade.envelope.system_timestamp_ns =
                        (!receipts.is_null(i)).then(|| receipts.value(i));
                    if trade.envelope.system_timestamp_ns.is_some_and(|t| t < 0) {
                        return Err(Error::other("invalid receipt"));
                    }
                    expected.push(trade);
                }
                if expected.finish().map_err(Error::other)?.as_ref() != Some(batch) {
                    return Err(Error::other("conflicting observation"));
                }
                Ok(())
            })?;
            start.ok_or_else(|| Error::other("empty replay"))
        };
        read(history, historical, false, 0)?;
        let mut end = historical;
        let mut first = None;
        let mut epochs = 0;
        let mut previous = None;
        let mut files = held.paths().iter();
        for segment in &all {
            let mut new_epoch = previous != Some(segment.epoch);
            if new_epoch {
                epochs += 1
            }
            for count in segment.file_rows() {
                let file = files
                    .next()
                    .ok_or_else(|| Error::other("missing publication"))?;
                let start = read(file, count as usize, new_epoch, end)?;
                first.get_or_insert(start);
                end = end.max(start + count as usize);
                new_epoch = false;
            }
            previous = Some(segment.epoch);
        }
        if end <= needed || end <= historical {
            return Ok(None);
        }
        Ok(Some(Prefix {
            publication: self.0.clone(),
            historical,
            first: first.ok_or_else(|| Error::other("missing recorder"))?,
            end,
            epochs,
            observed,
        }))
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct State {
    pub count: usize,
    pub buys: usize,
    pub high: Option<Decimal>,
}
impl State {
    fn apply(&mut self, point: Observation) {
        self.count += 1;
        self.buys += usize::from(point.side == TradeSide::Buy);
        self.high = Some(self.high.map_or(point.price, |p| p.max(point.price)));
    }
}

#[derive(Debug)]
pub struct Report {
    pub history_rows: usize,
    pub recorder_first_id: u64,
    pub recorder_epochs: usize,
    pub cut_id: u64,
    pub boundary: usize,
    pub peak_events: usize,
    pub peak_bytes: usize,
    pub duplicates: usize,
    pub elapsed: Duration,
    /// Drain rate is peak_events divided by this interval when nonzero.
    pub drain: Duration,
    pub applied: Vec<Observation>,
}

pub struct Startup {
    population: Arc<Population>,
    generation: u64,
    started: Instant,
    deadline: Instant,
    pending: Vec<Observation>,
    limit: usize,
    failed: bool,
    prefix: Option<(Prefix, usize)>,
}
impl Startup {
    pub fn new(
        population: Population,
        generation: u64,
        events: usize,
        bytes: usize,
        budget: Duration,
    ) -> io::Result<Self> {
        let limit = events.min(bytes / size_of::<Observation>());
        if generation == 0 || !(1..=MAX_ROWS).contains(&limit) || budget.is_zero() {
            return Err(Error::other("invalid startup limits"));
        }
        let started = Instant::now();
        let deadline = started
            .checked_add(budget)
            .ok_or_else(|| Error::other("invalid deadline"))?;
        Ok(Self {
            population: Arc::new(population),
            generation,
            started,
            deadline,
            pending: Vec::with_capacity(limit),
            limit,
            failed: false,
            prefix: None,
        })
    }
    fn check(&self, generation: u64) -> io::Result<()> {
        if self.failed || generation != self.generation || Instant::now() >= self.deadline {
            return Err(Error::other("expired or retired acquisition"));
        }
        Ok(())
    }
    pub fn admit(&mut self, generation: u64, frame: &[u8], receipt: i64) -> io::Result<()> {
        self.check(generation).inspect_err(|_| self.failed = true)?;
        self.failed = true;
        if self.pending.len() >= self.limit {
            return Err(Error::other("startup buffer full"));
        }
        let (_, point) = decode(&self.population.source, frame, receipt)?;
        self.pending.push(point);
        self.failed = false;
        Ok(())
    }
    pub fn request(&self) -> io::Result<(Request, u64)> {
        self.check(self.generation)?;
        let first = self
            .pending
            .first()
            .ok_or_else(|| Error::other("start acquisition before replay"))?;
        Ok((Request(self.population.clone()), first.id))
    }
    // Coverage is defined by the publisher, never by callback count.
    // The overlap and full ordered suffix are checked again at activation.
    pub(crate) fn covered(&self) -> io::Result<bool> {
        self.check(self.generation)?;
        let Some(first) = self.pending.first() else {
            return Ok(false);
        };
        let start = self.population.rank(first.id)?;
        let through = start + self.pending.len();
        if through > self.population.rows.len() {
            return Err(Error::other("live suffix exceeds publication"));
        }
        Ok(through == self.population.rows.len())
    }
    /// Submit only after joining the worker. Capture H before the final drain.
    pub fn fence(&mut self, prefix: Prefix) -> io::Result<()> {
        self.check(self.generation)?;
        if self.prefix.is_some() || !Arc::ptr_eq(&self.population, &prefix.publication) {
            return Err(Error::other("stale completion"));
        }
        self.prefix = Some((prefix, self.pending.len()));
        Ok(())
    }
    pub fn activate(self, generation: u64) -> io::Result<(Live, Report)> {
        self.check(generation)?;
        let (prefix, h) = self
            .prefix
            .as_ref()
            .ok_or_else(|| Error::other("missing replay"))?;
        // Only this owner and the accepted prefix may still possess replay
        // access. Outstanding requests would permit work after activation.
        if Arc::strong_count(&self.population) != 2 {
            return Err(Error::other("replay work still outstanding"));
        }
        let rows = &self.population.rows;
        let start = self.population.rank(self.pending[0].id)?;
        if start >= prefix.end || start < prefix.first || start + *h < prefix.end {
            return Err(Error::other("missing recorder/live overlap"));
        }
        let mut applied = Vec::with_capacity(rows.len());
        let mut state = State::default();
        for point in &prefix.observed {
            state.apply(*point);
            applied.push(*point);
        }
        let draining = Instant::now();
        for (i, &point) in self.pending.iter().enumerate() {
            let rank = start + i;
            if rows.get(rank).map(|p| p.1) != Some(point) {
                return Err(Error::other("incomplete or conflicting live suffix"));
            }
            if rank >= prefix.end {
                state.apply(point);
                applied.push(point);
            }
        }
        let drain = draining.elapsed();
        if state.count != rows.len() {
            return Err(Error::other("consumer not ready"));
        }
        self.check(generation)?;
        let mut ids = Vec::with_capacity(MAX_ROWS);
        ids.extend(applied.iter().map(|p| p.id));
        let report = Report {
            history_rows: prefix.historical,
            recorder_first_id: rows[prefix.first].1.id,
            recorder_epochs: prefix.epochs,
            cut_id: rows[prefix.end - 1].1.id,
            boundary: *h,
            peak_events: self.pending.len(),
            peak_bytes: self.pending.len() * size_of::<Observation>(),
            duplicates: prefix.end - start,
            elapsed: self.started.elapsed(),
            drain,
            applied,
        };
        Ok((
            Live {
                source: self.population.source.clone(),
                generation,
                ids,
                state,
            },
            report,
        ))
    }
}

/// Finite ordinary integrity window. Never silently evict an ID from the
/// verified interval. No readers, replay buffers or startup dispatch remain.
pub struct Live {
    source: Source,
    generation: u64,
    ids: Vec<u64>,
    state: State,
}
impl Live {
    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn next(&mut self, generation: u64, frame: &[u8], receipt: i64) -> io::Result<Observation> {
        let current = std::mem::take(&mut self.generation);
        if current == 0 || generation != current || self.ids.len() >= MAX_ROWS {
            return Err(Error::other(
                "retired generation or exhausted integrity window",
            ));
        }
        let (_, point) = decode(&self.source, frame, receipt)?;
        if self.ids.contains(&point.id) {
            return Err(Error::other("late identity after cut"));
        }
        self.ids.push(point.id);
        self.state.apply(point);
        self.generation = current;
        Ok(point)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        evidence::tests::{bound, write_epoch},
        spool::Start,
    };
    use parquet::arrow::ArrowWriter;
    use std::fs::File;

    const IDS: [u64; 7] = [1, 99, 6, 25, 50, 45, 103];
    fn message(id: u64) -> Vec<u8> {
        crate::wire(id, true)
            .replace("1700000000123", "1700000000000")
            .into_bytes()
    }
    fn attempt() -> Startup {
        let frames = IDS.map(message);
        let pop =
            Population::from_publisher(bound(), &frames.each_ref().map(Vec::as_slice)).unwrap();
        Startup::new(pop, 7, 5, 8192, Duration::from_secs(8)).unwrap()
    }
    fn history(file: &Path) {
        let mut builder = TradeBatchBuilder::new();
        for id in &IDS[..3] {
            let mut trade = decode(&bound(), &message(*id), 123).unwrap().0;
            trade.envelope.system_timestamp_ns = None;
            builder.push(trade);
        }
        let batch = builder.finish().unwrap().unwrap();
        let mut writer =
            ArrowWriter::try_new(File::create(file).unwrap(), batch.schema(), None).unwrap();
        writer.write(&batch).unwrap();
        writer.close().unwrap();
    }
    #[test]
    fn join_sparse_overlapping_epochs_and_drain_handover() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("history");
        let spool = dir.path().join("spool");
        history(&file);
        let mut owner = attempt();
        assert!(owner.request().is_err());
        owner.admit(7, &message(25), 90).unwrap();
        let (worker, first) = owner.request().unwrap();
        write_epoch(&spool, &bound(), Start::Fresh, &[&[99, 6]]);
        assert!(worker.read(&file, 3, &spool, first).unwrap().is_none());
        write_epoch(&spool, &bound(), Start::Restart, &[&[6, 25], &[50]]);
        let prefix = std::thread::scope(|scope| {
            let task = scope.spawn(|| worker.read(&file, 3, &spool, first));
            owner.admit(7, &message(50), 91).unwrap();
            task.join().unwrap().unwrap().unwrap()
        });
        drop(worker);
        let reader = Reader::for_source(&bound());
        let all = reader.discover(&spool).unwrap();
        assert_eq!(reader.retire(&spool, &all).unwrap().removed, all);
        owner.fence(prefix).unwrap();
        owner.admit(7, &message(45), 92).unwrap();
        owner.admit(7, &message(103), 93).unwrap();
        let (mut live, report) = owner.activate(7).unwrap();
        assert_eq!(report.applied.iter().map(|p| p.id).collect::<Vec<_>>(), IDS);
        assert!(report.applied.iter().all(|p| p.base == Decimal::new(1, 28)
            && p.side == TradeSide::Sell
            && p.execution_ns == 1_700_000_000_000_000_000
            && p.price == Decimal::new(1234567, 2)));
        assert_eq!(
            (
                report.history_rows,
                report.recorder_first_id,
                report.recorder_epochs,
                report.cut_id,
                report.boundary,
                report.duplicates,
                report.peak_events
            ),
            (3, 99, 2, 50, 2, 2, 4)
        );
        assert_eq!(report.peak_bytes, 4 * size_of::<Observation>());
        assert_eq!(
            live.state(),
            &State {
                count: 7,
                buys: 0,
                high: Some(Decimal::new(1234567, 2))
            }
        );
        assert_eq!(live.next(7, &message(2), 99).unwrap().id, 2);
        assert!(live.next(7, &message(25), 100).is_err());
        assert!(live.next(7, &message(3), 101).is_err());
    }
    #[test]
    fn no_activation_after_gaps_conflicts_stale_or_retired_work() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("history");
        history(&file);
        let mut current = attempt();
        current.admit(7, &message(50), 91).unwrap();
        let (request, id) = current.request().unwrap();
        for ids in [&[99, 6, 50][..], &[25, 50], &[6, 50, 25]] {
            let tmp = tempfile::tempdir().unwrap();
            write_epoch(tmp.path(), &bound(), Start::Fresh, &[ids]);
            assert!(request.read(&file, 3, tmp.path(), id).is_err());
        }
        let spool = dir.path().join("spool");
        write_epoch(&spool, &bound(), Start::Fresh, &[&[6, 25, 50]]);
        let mut fresh = attempt();
        fresh.admit(7, &message(50), 91).unwrap();
        assert!(
            fresh
                .fence(request.read(&file, 3, &spool, id).unwrap().unwrap())
                .is_err()
        );
        assert!(fresh.activate(7).is_err());
        for frames in [
            vec![message(50), message(103)],
            vec![message(50), message(45)],
            vec![
                message(50),
                message(45),
                String::from_utf8(message(103))
                    .unwrap()
                    .replace("12345.6700", "12345.6800")
                    .into_bytes(),
            ],
        ] {
            let mut owner = attempt();
            for frame in frames {
                owner.admit(7, &frame, 1).unwrap();
            }
            let (r, id) = owner.request().unwrap();
            owner
                .fence(r.read(&file, 3, &spool, id).unwrap().unwrap())
                .unwrap();
            drop(r);
            assert!(owner.activate(7).is_err());
        }
        let mut busy = attempt();
        for id in [50, 45, 103] {
            busy.admit(7, &message(id), 123).unwrap();
        }
        let (worker, through) = busy.request().unwrap();
        busy.fence(worker.read(&file, 3, &spool, through).unwrap().unwrap())
            .unwrap();
        assert_eq!(
            busy.activate(7).err().unwrap().to_string(),
            "replay work still outstanding"
        );
        current
            .fence(request.read(&file, 3, &spool, id).unwrap().unwrap())
            .unwrap();
        assert!(current.admit(8, &message(45), 95).is_err());
        assert!(current.activate(7).is_err());
    }
    #[test]
    fn capacity_and_deadline_retire_attempt() {
        let mut owner = attempt();
        for id in &IDS[..5] {
            owner.admit(7, &message(*id), 1).unwrap();
        }
        assert!(owner.admit(7, &message(45), 1).is_err());
        assert!(owner.request().is_err());
        let mut owner = attempt();
        owner.deadline = Instant::now();
        assert!(owner.admit(7, &message(1), 1).is_err());
    }
}
