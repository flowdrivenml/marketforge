//! E05 private depth spool. One finite synthetic, strictly sequenced spot feed.
//! The first frame of each publication must be an authoritative full snapshot.
use crate::spool::{self, Lease, Spool, Start};
use marketforge_engine::{
    book::{
        BookLevel, BookStore, SequencePolicy, SequenceTracker,
        boundary::{
            BoundaryBookLevel, BoundaryBookState, BoundaryContinuity, BoundarySnapshot,
            DepthBoundaryManifest,
        },
    },
    canonical::{
        BookSide, DepthProcessingOutcome, DepthSourceEventMetadata, EventEnvelope, Exchange,
        L2LevelUpdate,
    },
    shared::persistence::config::ParquetResourceConfig,
    storage::parquet::{ParquetDepthWriter, read_depth_segments},
};
use marketforge_numerical::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, TryLockError},
    io::{self, Error, Read},
    path::Path,
};

const BINDING: &[u8] = b"marketforge.depth/1:fixture.spot.BTCUSDT:41:base:revision-7:consecutive";
const STREAM: &str = "fixture.spot.BTCUSDT.depth";
const MAX_EVENTS: usize = 32;
const MAX_LEVELS: usize = 128;

#[derive(Clone, Debug)]
pub struct Frame {
    pub sequence: u64,
    pub execution_ns: i64,
    pub receipt_ns: i64,
    pub snapshot: bool,
    pub levels: Vec<(BookSide, Decimal, Decimal)>,
}

fn venue() -> Exchange {
    Exchange::from_code("fixture").expect("static canonical venue")
}
fn level(base: Decimal) -> BookLevel {
    BookLevel {
        quantity_base: Some(base),
        quantity_quote: None,
        quantity_contracts: None,
        order_count: None,
    }
}

pub struct Book {
    generation: u64,
    state: BookStore,
    sequence: SequenceTracker,
    timestamp: i64,
}
impl Book {
    fn new(generation: u64) -> Self {
        Self {
            generation,
            state: BookStore::new(),
            sequence: SequenceTracker::new(SequencePolicy::Consecutive),
            timestamp: 0,
        }
    }
    fn apply(&mut self, frame: &Frame) -> io::Result<()> {
        if frame.receipt_ns < 0 {
            return Err(Error::other("invalid depth receipt"));
        }
        self.apply_levels(
            frame.snapshot,
            frame.sequence,
            frame.execution_ns,
            &frame.levels,
        )
    }

    fn apply_levels(
        &mut self,
        snapshot: bool,
        sequence: u64,
        execution_ns: i64,
        levels: &[(BookSide, Decimal, Decimal)],
    ) -> io::Result<()> {
        if execution_ns < 0 || levels.len() > MAX_LEVELS || snapshot == self.state.is_initialized()
        {
            return Err(Error::other("invalid depth boundary or frame"));
        }
        let seq = Some(sequence);
        if snapshot {
            let side = |s| {
                levels
                    .iter()
                    .filter(|(k, _, _)| *k == s)
                    .map(|(_, p, q)| (*p, level(*q)))
                    .collect()
            };
            self.state
                .replace_snapshot(side(BookSide::Bid), side(BookSide::Ask))
                .map_err(Error::other)?;
            self.sequence.initialize(seq).map_err(Error::other)?;
        } else {
            self.sequence.validate_update(seq).map_err(Error::other)?;
            for &(side, price, base) in levels {
                self.state
                    .set_level(side, price, level(base))
                    .map_err(Error::other)?;
            }
            self.sequence.commit_update(seq);
        }
        let (Some((bid, _)), Some((ask, _))) = (
            self.state.bids().last_key_value(),
            self.state.asks().first_key_value(),
        ) else {
            return Err(Error::other("incomplete fixture book"));
        };
        if bid >= ask || self.state.bids().len() + self.state.asks().len() > MAX_LEVELS {
            return Err(Error::other("crossed or oversized fixture book"));
        }
        self.timestamp = execution_ns;
        Ok(())
    }

    /// Consume ownership on failure so a partially updated book cannot escape.
    pub fn advance(mut self, generation: u64, update: &Frame) -> io::Result<Self> {
        if self.generation != generation {
            return Err(Error::other("obsolete depth acquisition"));
        }
        self.apply(update)?;
        Ok(self)
    }
    pub fn snapshot(&self) -> BoundarySnapshot {
        BoundarySnapshot::new(
            self.sequence.last_sequence(),
            self.timestamp,
            BoundaryBookState::from_book(&self.state)
                .expect("only initialized states are returned"),
            None,
        )
    }
}

#[derive(Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    epoch: u64,
    ordinal: u64,
    events: u64,
    levels: u64,
    parts: u64,
    digest: [u8; 32],
}

/// Check all members before trusting the terminal boundary for restoration.
/// The spool assumes cooperating processes. This is corruption detection.
fn digest(dir: &Path, parts: u64) -> io::Result<[u8; 32]> {
    if !(1..=MAX_EVENTS as u64).contains(&parts) {
        return Err(Error::other("bad part count"));
    }
    let mut sha = Sha256::new();
    for name in ["segments.json", "events.parquet", "boundary.json"]
        .map(str::to_owned)
        .into_iter()
        .chain((0..parts).map(|i| format!("part-{i:06}.parquet")))
    {
        let path = dir.join(name);
        let meta = path.symlink_metadata()?;
        if !meta.is_file() || meta.len() > 1024 * 1024 {
            return Err(Error::other("bad depth payload"));
        }
        sha.update(meta.len().to_le_bytes());
        sha.update(fs::read(path)?);
    }
    Ok(sha.finalize().into())
}

pub struct Recorder {
    spool: Spool,
    ordinal: u64,
    resources: ParquetResourceConfig,
}
impl Recorder {
    pub fn open(root: &Path, restart: bool, resources: ParquetResourceConfig) -> io::Result<Self> {
        if resources.row_group_target_bytes == 0
            || resources.file_target_bytes < resources.row_group_target_bytes
        {
            return Err(Error::other("invalid depth storage budget"));
        }
        let start = if restart {
            Start::Restart
        } else {
            Start::Fresh
        };
        Ok(Self {
            spool: Spool::open_with(root, start, BINDING, |_| {})?,
            ordinal: 0,
            resources,
        })
    }

    /// One publication is one snapshot and a bounded prefix of absolute deltas.
    /// A failed writer must restart in a fresh epoch.
    pub fn publish(&mut self, frames: &[Frame]) -> io::Result<(u64, u64)> {
        if !(1..=MAX_EVENTS).contains(&frames.len()) {
            return Err(Error::other("invalid depth publication size"));
        }
        let ordinal = self
            .ordinal
            .checked_add(1)
            .ok_or_else(|| Error::other("depth ordinal overflow"))?;
        let epoch = self.spool.epoch;
        let dir = self.spool.stage(ordinal)?;
        let mut writer =
            ParquetDepthWriter::new(&dir, self.resources.clone()).map_err(Error::other)?;
        let mut boundary = DepthBoundaryManifest::new(venue(), 41, "BTCUSDT".into(), STREAM.into());
        let mut book = Book::new(epoch);
        for (i, frame) in frames.iter().enumerate() {
            book.apply(frame)?;
            if i == 0 {
                boundary.first_sequence = Some(frame.sequence);
                boundary.first_timestamp_ns = Some(frame.execution_ns);
                boundary.initial = Some(book.snapshot());
            }
            let rows = frame
                .levels
                .iter()
                .map(|&(side, price, base)| L2LevelUpdate {
                    envelope: EventEnvelope {
                        event_timestamp_ns: frame.execution_ns,
                        system_timestamp_ns: Some(frame.receipt_ns),
                        exchange: venue(),
                        instrument_id: 41,
                        symbol: "BTCUSDT".into(),
                        stream_id: STREAM.into(),
                    },
                    side,
                    price,
                    quantity_base: Some(base),
                    quantity_quote: None,
                    quantity_contracts: None,
                    order_count: None,
                })
                .collect();
            let outcome = if frame.snapshot {
                DepthProcessingOutcome::initialization(rows)
            } else {
                DepthProcessingOutcome::changes(rows)
            };
            writer
                .write_outcome(outcome.with_source(DepthSourceEventMetadata {
                    source_event_ordinal: Some(i as u64),
                    event_timestamp_ns: frame.execution_ns,
                    system_timestamp_ns: Some(frame.receipt_ns),
                    sequence_start: Some(frame.sequence),
                    sequence_end: Some(frame.sequence),
                }))
                .map_err(Error::other)?;
        }
        boundary.continuity = BoundaryContinuity::Verified;
        boundary.last_sequence = book.sequence.last_sequence();
        boundary.last_timestamp_ns = Some(book.timestamp);
        boundary.final_state = Some(book.snapshot());
        writer.write_boundary(boundary).map_err(Error::other)?;
        writer.finish().map_err(Error::other)?;
        let parts = writer.metrics().files_written;
        let manifest = Manifest {
            version: 1,
            epoch,
            ordinal,
            parts,
            events: writer.events_indexed(),
            levels: writer.metrics().levels_written,
            digest: digest(&dir, parts)?,
        };
        File::create_new(dir.join("pin.lock"))?;
        serde_json::to_writer(File::create_new(dir.join("manifest.json"))?, &manifest)?;
        self.spool.publish(ordinal)?;
        self.ordinal = ordinal;
        Ok((epoch, ordinal))
    }
}

fn hint(dir: &Path, epoch: u64, ordinal: u64) -> io::Result<Manifest> {
    let path = dir.join("manifest.json");
    let meta = path.symlink_metadata()?;
    if !meta.is_file() || meta.len() > 4096 {
        return Err(Error::other("invalid depth manifest"));
    }
    let mut bytes = Vec::new();
    File::open(path)?.take(4097).read_to_end(&mut bytes)?;
    // Serde also accepts positional arrays for structs. The publication
    // contract requires a named record and a bounded, unchanged member.
    if bytes.len() as u64 != meta.len()
        || bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{')
    {
        return Err(Error::other("invalid depth manifest"));
    }
    let m: Manifest = serde_json::from_slice(&bytes)?;
    if (m.version, m.epoch, m.ordinal) != (1, epoch, ordinal)
        || !(1..=MAX_EVENTS as u64).contains(&m.events)
        || !(1..=m.events).contains(&m.parts)
        || !(2..=m.events * MAX_LEVELS as u64).contains(&m.levels)
    {
        return Err(Error::other("invalid depth publication"));
    }

    Ok(m)
}

// Shared pins protect replay. Retention uses its exclusive pin. Neither
// operation holds the inventory lock during payload reads.
fn check_manifest(dir: &Path, epoch: u64, ordinal: u64) -> io::Result<Manifest> {
    let m = hint(dir, epoch, ordinal)?;
    let mut entries = fs::read_dir(dir)?;
    for _ in 0..m.parts + 5 {
        entries
            .next()
            .transpose()?
            .ok_or_else(|| Error::other("missing depth member"))?;
    }
    if entries.next().transpose()?.is_some() || digest(dir, m.parts)? != m.digest {
        return Err(Error::other("invalid depth payload"));
    }
    Ok(m)
}

fn inventory(root: &Path) -> io::Result<(Lease, std::path::PathBuf)> {
    spool::directory(root)?;
    let guard = spool::try_inventory_lock(root)?;
    spool::check_binding(&spool::existing_lock(&root.join("writer.lock"))?, BINDING)?;
    let committed = root.join("committed");
    spool::directory(&committed)?;

    Ok((guard, committed))
}

/// Discover committed coordinates only. These are hints until pinned.
pub fn discover(root: &Path) -> io::Result<Vec<(u64, u64)>> {
    let (_guard, committed) = inventory(root)?;
    let mut found = Vec::new();
    for epoch in 1..=spool::last_epoch_bounded(root, MAX_EVENTS as u64)? {
        let parent = committed.join(epoch.to_string());
        for entry in fs::read_dir(parent)? {
            if found.len() == MAX_EVENTS {
                return Err(Error::other("startup depth count exceeds fixture budget"));
            }
            let entry = entry?;
            spool::directory(&entry.path())?;
            let name = entry.file_name();
            let ordinal = name
                .to_str()
                .and_then(|s| s.parse::<u64>().ok())
                .filter(|&n| n > 0 && name == n.to_string().as_str())
                .ok_or_else(|| Error::other("invalid depth coordinate"))?;
            hint(&entry.path(), epoch, ordinal)?;
            found.push((epoch, ordinal));
        }
    }
    found.sort_unstable();
    Ok(found)
}

/// Explicit retention for one immutable publication. Return false on a busy
/// reader. Detach under the exclusive pin before cleaning the private trash.
pub fn retire(root: &Path, (epoch, ordinal): (u64, u64)) -> io::Result<bool> {
    let (guard, committed) = inventory(root)?;
    let parent = committed.join(epoch.to_string());
    spool::directory(&parent)?;
    let dir = parent.join(ordinal.to_string());
    spool::directory(&dir)?;
    let file = spool::existing_lock(&dir.join("pin.lock"))?;
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(e)) => return Err(e),
    }
    let _pin = Lease(file);
    drop(guard);
    check_manifest(&dir, epoch, ordinal)?;
    // Coordinates are never reused and a cooperating remover cannot
    // detach this publication while we retain its exclusive pin.
    let (guard, _) = inventory(root)?;
    let trash = root.join("trash");
    spool::directory(&trash)?;
    let destination = trash.join(format!("depth-{epoch}-{ordinal}"));
    spool::vacant(&destination)?;
    fs::rename(dir, &destination)?;
    drop(guard);
    fs::remove_dir_all(destination)?;
    Ok(true)
}

/// Restore a pinned chain of overlapping fixture snapshots and apply a
/// generation-matched buffered suffix. Never bridge a reset using wall time.
pub fn resume(
    root: &Path,
    selection: &[(u64, u64)],
    generation: u64,
    buffered: &[(u64, Frame)],
) -> io::Result<Book> {
    if generation == 0
        || buffered.is_empty()
        || buffered.len() > MAX_EVENTS
        || selection.is_empty()
        || selection.len() > MAX_EVENTS
        || selection.windows(2).any(|p| p[0] >= p[1])
    {
        return Err(Error::other("invalid depth selection"));
    }
    let (guard, committed) = inventory(root)?;
    let mut pins = Vec::new();
    for &(epoch, ordinal) in selection {
        let parent = committed.join(epoch.to_string());
        spool::directory(&parent)?;
        let dir = parent.join(ordinal.to_string());
        spool::directory(&dir)?;
        let pin = spool::existing_lock(&dir.join("pin.lock"))?;
        pin.try_lock_shared().map_err(Error::other)?;
        pins.push((dir, Lease(pin)));
    }
    drop(guard);
    let mut last = None;
    for (&(epoch, ordinal), (dir, _)) in selection.iter().zip(&pins) {
        let m = check_manifest(dir, epoch, ordinal)?;
        let segments = read_depth_segments(dir).map_err(Error::other)?;
        let boundary: DepthBoundaryManifest =
            serde_json::from_slice(&fs::read(dir.join("boundary.json"))?)?;
        let initial = boundary
            .initial
            .ok_or_else(|| Error::other("missing initial state"))?;
        let final_state = boundary
            .final_state
            .ok_or_else(|| Error::other("missing final state"))?;
        if boundary.exchange != venue()
            || boundary.instrument_id != 41
            || boundary.symbol != "BTCUSDT"
            || boundary.stream_id != STREAM
            || boundary.version != 1
            || boundary.continuity != BoundaryContinuity::Verified
            || segments.total_levels != m.levels
            || segments.segments.len() != 1
            || segments.segments[0].initial_level_count != initial.state.level_count() as u64
            || boundary.first_sequence != initial.sequence
            || boundary.last_sequence != final_state.sequence
            || boundary.first_timestamp_ns != Some(initial.timestamp_ns)
            || boundary.last_timestamp_ns != Some(final_state.timestamp_ns)
            || initial
                .sequence
                .and_then(|seq| seq.checked_add(m.events - 1))
                != final_state.sequence
            || last.as_ref().is_some_and(|p| p != &initial)
        {
            return Err(Error::other("unproven depth boundary"));
        }
        last = Some(final_state);
    }
    drop(pins);
    let last = last.ok_or_else(|| Error::other("empty replay"))?;
    let mut levels = Vec::new();
    for (side, rows) in [
        (BookSide::Bid, &last.state.bids),
        (BookSide::Ask, &last.state.asks),
    ] {
        for BoundaryBookLevel {
            price,
            quantity_base,
            ..
        } in rows
        {
            levels.push((
                side,
                *price,
                quantity_base.ok_or_else(|| Error::other("missing base quantity"))?,
            ));
        }
    }
    let mut book = Book::new(generation);
    book.apply_levels(
        true,
        last.sequence
            .ok_or_else(|| Error::other("missing sequence"))?,
        last.timestamp_ns,
        &levels,
    )?;
    if book.snapshot() != last {
        return Err(Error::other("incompatible restored state"));
    }
    for (actual, frame) in buffered {
        book = book.advance(*actual, frame)?;
    }
    Ok(book)
}

#[cfg(test)]
mod tests {
    use super::*;
    use arrow_array::{Decimal256Array, StringArray};
    use marketforge_engine::{
        historical::merge::{CanonicalParquetReader, DepthEventCursor},
        storage::parquet::i256_to_decimal,
    };

    fn frame(sequence: u64, snapshot: bool, base: u64) -> Frame {
        let mut levels = vec![(BookSide::Bid, 10.into(), base.into())];
        if snapshot {
            levels.push((BookSide::Ask, 11.into(), Decimal::ONE))
        }
        Frame {
            snapshot,
            sequence,
            execution_ns: sequence as i64 * 1_000,
            receipt_ns: 77,
            levels,
        }
    }
    fn writer(root: &Path, restart: bool) -> Recorder {
        Recorder::open(
            root,
            restart,
            ParquetResourceConfig {
                row_group_target_bytes: 1,
                file_target_bytes: 1,
            },
        )
        .unwrap()
    }
    #[test]
    fn physical_rollover_preserves_source_index_and_state_through_restart() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let first = writer(root, false)
            .publish(&[frame(40, true, 1), frame(41, false, 3)])
            .unwrap();
        let second = writer(root, true)
            .publish(&[frame(41, true, 3), frame(42, false, 2)])
            .unwrap();
        assert_eq!((first, second), ((1, 1), (2, 1)));
        assert_eq!(discover(root).unwrap(), [first, second]);
        for (epoch, seq, initial, delta) in [(1, 40, 1, 3), (2, 41, 3, 2)] {
            let path = root.join(format!("committed/{epoch}/1"));
            let mut cursor = DepthEventCursor::open(&path.join("events.parquet")).unwrap();
            let a = cursor.next_event().unwrap().unwrap();
            let b = cursor.next_event().unwrap().unwrap();
            assert!(cursor.next_event().unwrap().is_none());
            assert_eq!(
                (
                    a.canonical_row_offset,
                    a.canonical_row_count,
                    a.sequence_end,
                    a.source_operation.is_snapshot()
                ),
                (0, 2, Some(seq), true)
            );
            assert_eq!(
                (
                    b.canonical_row_offset,
                    b.canonical_row_count,
                    b.sequence_end,
                    b.source_operation.is_snapshot()
                ),
                (2, 1, Some(seq + 1), false)
            );
            for (file, count, expected) in [(0, 2, initial), (1, 1, delta)] {
                let p = path.join(format!("part-{file:06}.parquet"));
                let batch = CanonicalParquetReader::default()
                    .read_range(&p, 0, count)
                    .unwrap()
                    .remove(0);
                assert_eq!(batch.num_rows(), count as usize);
                let text = |i: usize| {
                    batch
                        .column(i)
                        .as_any()
                        .downcast_ref::<StringArray>()
                        .unwrap()
                };
                let decimal = |i: usize, j| {
                    i256_to_decimal(
                        batch
                            .column(i)
                            .as_any()
                            .downcast_ref::<Decimal256Array>()
                            .unwrap()
                            .value(j),
                    )
                    .unwrap()
                };
                assert_eq!(
                    (
                        text(2).value(0),
                        text(5).value(0),
                        text(6).value(0),
                        decimal(7, 0),
                        decimal(8, 0)
                    ),
                    ("fixture", STREAM, "bid", 10.into(), expected.into())
                );
                if file == 0 {
                    assert_eq!(
                        (text(6).value(1), decimal(7, 1), decimal(8, 1)),
                        ("ask", 11.into(), Decimal::ONE)
                    );
                }
            }
        }
        let book = resume(root, &[first, second], 9, &[(9, frame(43, false, 7))]).unwrap();
        let mut direct = Book::new(9);
        for f in [
            frame(40, true, 1),
            frame(41, false, 3),
            frame(42, false, 2),
            frame(43, false, 7),
        ] {
            direct.apply(&f).unwrap()
        }
        assert_eq!(book.snapshot(), direct.snapshot());
        assert_eq!(book.snapshot().state.bids[0].quantity_base, Some(7.into()));
        assert!(book.advance(8, &frame(44, false, 10)).is_err());
        assert!(resume(root, &[first, second], 9, &[]).is_err());
        assert!(resume(root, &[first, second], 9, &[(8, frame(43, false, 7))]).is_err());
        assert!(resume(root, &[first, second], 9, &[(9, frame(44, false, 7))]).is_err());
    }
    #[test]
    fn incomplete_stage_invisible_conflicting_join_and_corrupt_index_refused() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let mut recorder = writer(root, false);
        assert!(
            recorder
                .publish(&[frame(40, true, 1), frame(42, false, 3)])
                .is_err()
        );
        assert!(!root.join("committed/1/1").exists());
        drop(recorder);
        let mut recorder = writer(root, true);
        let a = recorder
            .publish(&[frame(40, true, 1), frame(41, false, 3)])
            .unwrap();
        let b = recorder.publish(&[frame(41, true, 1)]).unwrap();
        let suffix = [(1, frame(42, false, 2))];
        assert!(resume(root, &[a, b], 1, &suffix).is_err());
        assert!(resume(root, &[a], 1, &suffix).is_ok());
        let lock = spool::existing_lock(&root.join("committed/2/2/pin.lock")).unwrap();
        lock.try_lock_shared().unwrap();
        assert!(!retire(root, b).unwrap());
        lock.unlock().unwrap();
        assert!(retire(root, b).unwrap());
        assert_eq!(discover(root).unwrap(), [a]);
        assert!(resume(root, &[b], 1, &suffix).is_err());
        let path = root.join("committed/2/1");
        fs::write(path.join("events.parquet"), b"damaged").unwrap();
        assert_eq!(discover(root).unwrap(), [a]);
        assert!(resume(root, &[a], 1, &suffix).is_err());
        assert!(retire(root, a).is_err());
        assert!(path.is_dir());
        spool::existing_lock(&path.join("pin.lock"))
            .unwrap()
            .try_lock()
            .unwrap();
    }

    #[test]
    fn discovery_limits_reservations_and_structural_hints_before_replay() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        writer(root, false).publish(&[frame(1, true, 1)]).unwrap();
        let parent = root.join("committed/1");
        let path = parent.join("1/manifest.json");
        let mut m: Manifest = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let positional = (
            m.version, m.epoch, m.ordinal, m.events, m.levels, m.parts, m.digest,
        );
        fs::write(&path, serde_json::to_vec(&positional).unwrap()).unwrap();
        assert!(discover(root).is_err());
        assert!(retire(root, (1, 1)).is_err());
        assert!(path.exists());
        m.parts = u64::MAX;
        fs::write(&path, serde_json::to_vec(&m).unwrap()).unwrap();
        assert!(discover(root).is_err());
        m.parts = 1;
        for ordinal in 1..=MAX_EVENTS + 1 {
            let segment = parent.join(ordinal.to_string());
            fs::create_dir_all(&segment).unwrap();
            m.ordinal = ordinal as u64;
            fs::write(
                segment.join("manifest.json"),
                serde_json::to_vec(&m).unwrap(),
            )
            .unwrap();
            if ordinal == MAX_EVENTS {
                assert_eq!(discover(root).unwrap().len(), MAX_EVENTS);
            }
        }
        assert_eq!(
            discover(root).unwrap_err().to_string(),
            "startup depth count exceeds fixture budget"
        );
        for epoch in 2..=MAX_EVENTS + 1 {
            fs::create_dir(root.join("committed").join(epoch.to_string())).unwrap();
        }
        assert_eq!(
            discover(root).unwrap_err().to_string(),
            "startup epoch count exceeds fixture budget"
        );
    }
}
