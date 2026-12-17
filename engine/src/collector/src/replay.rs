//! Discovery snapshots are hints. Only a complete, validated pinned
//! selection protects readers against cooperating retention processes.
use crate::{
    IDS, RECEIPT,
    manifest::{self, Manifest},
    source,
    spool::{self, Lease},
    wire,
};
use marketforge_engine::storage::parquet::{TradeBatchBuilder, trade_schema};
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

/// A discovered fixture segment. Select a subset in discovery order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Selection {
    pub epoch: u64,
    pub ordinal: u64,
    snapshot: Manifest,
}

impl Selection {
    pub(crate) fn dir(&self, root: &Path) -> PathBuf {
        root.join("committed")
            .join(self.epoch.to_string())
            .join(self.ordinal.to_string())
    }
}

/// Keep this handle alive until all Lab readers and their files are closed.
pub struct Pinned {
    pub(crate) paths: Vec<PathBuf>,
    pub(crate) _pins: Vec<Lease>,
}

impl Pinned {
    /// Physical payloads in epoch, segment and manifest order.
    pub fn paths(&self) -> &[PathBuf] {
        &self.paths
    }
}

pub(crate) fn inventory(root: &Path) -> io::Result<(Lease, u64)> {
    inventory_for(root, &source())
}

pub(crate) fn inventory_for(root: &Path, identity: &crate::Identity) -> io::Result<(Lease, u64)> {
    spool::directory(root)?;
    let guard = spool::inventory_lock(root)?;
    spool::check_binding(
        &spool::existing_lock(&root.join("writer.lock"))?,
        &identity.binding()?,
    )?;
    for name in ["committed", "trash", "staging"] {
        spool::directory(&root.join(name))?;
    }
    let last = spool::last_epoch(root)?;
    if last == 0 {
        return Err(io::Error::other("uninitialized epoch inventory"));
    }
    Ok((guard, last))
}

fn snapshot(dir: &Path, epoch: u64, ordinal: u64) -> io::Result<Manifest> {
    let m = manifest::validate(dir, epoch, ordinal)?;
    // The only admitted spool format is the finite, deterministic trace.
    // Bind native endpoints to positions, without inferring ID continuity.
    if m.last > IDS.len() as u64
        || m.first_id != IDS[m.first as usize - 1].to_string()
        || m.last_id != IDS[m.last as usize - 1].to_string()
    {
        return Err(io::Error::other("unexpected fixture interval"));
    }
    Ok(m)
}

pub(crate) fn revalidate(root: &Path, item: &Selection) -> io::Result<()> {
    let dir = item.dir(root);
    spool::directory(dir.parent().unwrap())?;
    if snapshot(&dir, item.epoch, item.ordinal)? != item.snapshot {
        return Err(io::Error::other("stale segment selection"));
    }
    Ok(())
}

/// Inspect committed reservations only. Retention may leave gaps.
pub fn discover(root: &Path) -> io::Result<Vec<Selection>> {
    let (_guard, last) = inventory(root)?;
    let mut result = Vec::new();
    for epoch in 1..=last {
        let start = result.len();
        for entry in fs::read_dir(root.join("committed").join(epoch.to_string()))? {
            let entry = entry?;
            let name = entry.file_name();
            let ordinal = name
                .to_str()
                .and_then(|s| s.parse::<u64>().ok())
                .filter(|n| name == n.to_string().as_str())
                .ok_or_else(|| io::Error::other("invalid segment name"))?;
            result.push(Selection {
                epoch,
                ordinal,
                snapshot: snapshot(&entry.path(), epoch, ordinal)?,
            });
        }
        let current = &mut result[start..];
        current.sort_unstable_by_key(|s| s.ordinal);
        for pair in current.windows(2) {
            let distance = pair[1].ordinal - pair[0].ordinal;
            let gap = pair[1].snapshot.first.checked_sub(pair[0].snapshot.last);
            if gap.is_none_or(|n| n < distance || (distance == 1 && n != 1)) {
                return Err(io::Error::other("inconsistent segment positions"));
            }
        }
    }
    Ok(result)
}

/// Revalidate and acquire all shared locks before decoding any payload.
/// Contention or a bad tail releases the complete selection.
pub fn pin(root: &Path, selection: &[Selection]) -> io::Result<Pinned> {
    if selection.is_empty()
        || selection
            .windows(2)
            .any(|p| (p[0].epoch, p[0].ordinal) >= (p[1].epoch, p[1].ordinal))
    {
        return Err(io::Error::other("expected an ordered nonempty selection"));
    }
    let guard = inventory(root)?;
    let root = root.canonicalize()?;
    let mut pins = Vec::new();
    for item in selection {
        revalidate(&root, item)?;
        let file = spool::existing_lock(&item.dir(&root).join("pin.lock"))?;
        file.try_lock_shared()?;
        pins.push(Lease(file));
    }
    drop(guard);
    let mut paths = Vec::new();
    for item in selection {
        let m = &item.snapshot;
        let mut start = m.first as usize - 1;
        for (path, file) in m.paths(&item.dir(&root)).into_iter().zip(&m.files) {
            verify_file(&path, start, file.rows as usize)?;
            start += file.rows as usize;
            paths.push(path);
        }
    }
    Ok(Pinned { paths, _pins: pins })
}

// Reconstruct the configured trace through the projection. The independent
// Lab test instead uses literal financial values and its own Arrow schema.
pub(super) fn verify_file(path: &Path, start: usize, rows: usize) -> io::Result<()> {
    let identity = source();
    verify_trace_file(path, start, rows, &identity, &IDS, |i| RECEIPT + i as i128)
}

pub(crate) fn verify_trace_file(
    path: &Path,
    start: usize,
    rows: usize,
    identity: &crate::Identity,
    ids: &[u64],
    receipt: impl Fn(usize) -> i128,
) -> io::Result<()> {
    let settings = identity.settings()?;
    verify_rows(path, start, rows, |i| {
        let raw = wire(ids[i], i.is_multiple_of(2));
        let (_, trade) = identity.project(settings, raw.as_bytes(), receipt(i))?;
        Ok(trade)
    })
}

pub(crate) fn verify_rows(
    path: &Path,
    start: usize,
    rows: usize,
    expected_row: impl Fn(usize) -> io::Result<marketforge_engine::canonical::Trade>,
) -> io::Result<()> {
    let file = File::open(path)?;
    if file.metadata()?.len() > 1024 * 1024 {
        return Err(io::Error::other("oversized fixture payload"));
    }
    let reader = ParquetRecordBatchReaderBuilder::try_new(file).map_err(io::Error::other)?;
    if reader.schema() != &trade_schema()
        || reader.metadata().file_metadata().num_rows() != rows as i64
    {
        return Err(io::Error::other("unexpected schema or row count"));
    }
    let mut count = 0;
    for batch in reader
        .with_batch_size(IDS.len())
        .build()
        .map_err(io::Error::other)?
    {
        let batch = batch.map_err(io::Error::other)?;
        if batch.num_rows() > rows - count {
            return Err(io::Error::other("extra fixture rows"));
        }
        let mut expected = TradeBatchBuilder::new();
        for _ in 0..batch.num_rows() {
            let i = start + count;
            expected.push(expected_row(i)?);
            count += 1;
        }
        if expected.finish().map_err(io::Error::other)?.as_ref() != Some(&batch) {
            return Err(io::Error::other("unexpected fixture contents"));
        }
    }
    if count != rows {
        return Err(io::Error::other("missing fixture rows"));
    }
    Ok(())
}
