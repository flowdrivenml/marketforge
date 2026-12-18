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
use parquet::arrow::arrow_reader::{ArrowReaderMetadata, ParquetRecordBatchReaderBuilder};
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
    /// Inclusive collector positions within this epoch. Retention can leave gaps.
    pub fn positions(&self) -> std::ops::RangeInclusive<u64> {
        self.snapshot.first..=self.snapshot.last
    }

    /// Row counts in manifest order. Flatten these iterators in selection
    /// order to pair each file with its corresponding [Pinned::paths] entry.
    pub fn file_rows(&self) -> impl ExactSizeIterator<Item = u64> + '_ {
        self.snapshot.files.iter().map(|file| file.rows)
    }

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

pub(crate) fn inventory_for(root: &Path, identity: &crate::Identity) -> io::Result<(Lease, u64)> {
    spool::directory(root)?;
    bound_inventory(root, identity, spool::inventory_lock(root)?, u64::MAX)
}

fn bound_inventory(
    root: &Path,
    identity: &crate::Identity,
    guard: Lease,
    epoch_limit: u64,
) -> io::Result<(Lease, u64)> {
    spool::check_binding(
        &spool::existing_lock(&root.join("writer.lock"))?,
        &identity.binding()?,
    )?;
    for name in ["committed", "trash", "staging"] {
        spool::directory(&root.join(name))?;
    }
    let last = spool::last_epoch_bounded(root, epoch_limit)?;
    if last == 0 {
        return Err(io::Error::other("uninitialized epoch inventory"));
    }
    Ok((guard, last))
}

pub(crate) fn ordered(items: &[Selection]) -> io::Result<()> {
    for pair in items.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if (a.epoch, a.ordinal) >= (b.epoch, b.ordinal) {
            return Err(io::Error::other("expected an ordered selection"));
        }
        if a.epoch == b.epoch {
            let distance = b.ordinal - a.ordinal;
            let gap = b.snapshot.first.checked_sub(a.snapshot.last);
            if gap.is_none_or(|n| n < distance || (distance == 1 && n != 1)) {
                return Err(io::Error::other("inconsistent segment positions"));
            }
        }
    }
    Ok(())
}

// The caller chooses the binding before reading the spool. Never infer it
// from the first manifest or fall back from one format to another.
pub(crate) enum Inventory {
    Fixed,
    #[cfg(feature = "loopback")]
    Variable(crate::Identity),
    #[cfg(feature = "loopback")]
    VariableMultiEpoch(crate::Identity),
    #[cfg(feature = "loopback")]
    Startup(crate::Identity),
}

impl Inventory {
    pub(crate) fn lock(&self, root: &Path) -> io::Result<(Lease, u64)> {
        match self {
            Self::Fixed => inventory_for(root, &source()),
            #[cfg(feature = "loopback")]
            Self::VariableMultiEpoch(identity) => inventory_for(root, identity),
            #[cfg(feature = "loopback")]
            Self::Startup(identity) => {
                spool::directory(root)?;
                bound_inventory(
                    root,
                    identity,
                    spool::try_inventory_lock(root)?,
                    crate::loopback::variable::MAX_ROWS as u64,
                )
            }
            #[cfg(feature = "loopback")]
            Self::Variable(identity) => {
                let (guard, last) = inventory_for(root, identity)?;
                if last != 1 {
                    return Err(io::Error::other("unexpected variable spool epoch"));
                }
                Ok((guard, last))
            }
        }
    }

    fn snapshot(&self, dir: &Path, epoch: u64, ordinal: u64) -> io::Result<Manifest> {
        match self {
            Self::Fixed => {
                let m = manifest::validate(dir, epoch, ordinal)?;
                if m.last > IDS.len() as u64
                    || m.first_id != IDS[m.first as usize - 1].to_string()
                    || m.last_id != IDS[m.last as usize - 1].to_string()
                {
                    return Err(io::Error::other("unexpected fixture interval"));
                }
                Ok(m)
            }
            #[cfg(feature = "loopback")]
            Self::Variable(identity)
            | Self::VariableMultiEpoch(identity)
            | Self::Startup(identity) => {
                let m = manifest::validate_for(dir, epoch, ordinal, identity)?;
                if m.last > crate::loopback::variable::MAX_ROWS as u64 {
                    return Err(io::Error::other("unexpected variable interval"));
                }
                Ok(m)
            }
        }
    }

    pub(crate) fn revalidate(&self, root: &Path, item: &Selection) -> io::Result<()> {
        let dir = item.dir(root);
        spool::directory(dir.parent().unwrap())?;
        if self.snapshot(&dir, item.epoch, item.ordinal)? != item.snapshot {
            return Err(io::Error::other("stale segment selection"));
        }
        Ok(())
    }

    /// Inspect committed reservations only. Retention may leave gaps.
    pub(crate) fn discover(&self, root: &Path) -> io::Result<Vec<Selection>> {
        let (_guard, last) = self.lock(root)?;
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
                #[cfg(feature = "loopback")]
                if matches!(self, Self::Startup(_))
                    && result.len() >= crate::loopback::variable::MAX_ROWS
                {
                    return Err(io::Error::other("startup inventory exceeds fixture budget"));
                }
                result.push(Selection {
                    epoch,
                    ordinal,
                    snapshot: self.snapshot(&entry.path(), epoch, ordinal)?,
                });
            }
            let current = &mut result[start..];
            current.sort_unstable_by_key(|s| s.ordinal);
            ordered(current)?;
        }
        Ok(result)
    }

    /// Revalidate and acquire all shared locks before decoding any payload.
    /// Contention or a bad tail releases the complete selection.
    pub(crate) fn pin_with(
        &self,
        root: &Path,
        selection: &[Selection],
        mut verify: impl FnMut(&Manifest, &[PathBuf]) -> io::Result<()>,
    ) -> io::Result<Pinned> {
        if selection.is_empty() {
            return Err(io::Error::other("expected a nonempty selection"));
        }
        ordered(selection)?;
        let guard = self.lock(root)?;
        let root = root.canonicalize()?;
        let mut pins = Vec::new();
        for item in selection {
            self.revalidate(&root, item)?;
            let file = spool::existing_lock(&item.dir(&root).join("pin.lock"))?;
            file.try_lock_shared()?;
            pins.push(Lease(file));
        }
        drop(guard);
        let mut paths = Vec::new();
        for item in selection {
            let m = &item.snapshot;
            let files = m.paths(&item.dir(&root));
            verify(m, &files)?;
            paths.extend(files);
        }
        Ok(Pinned { paths, _pins: pins })
    }
}

/// Inspect committed deterministic fixture segments in discovery order.
pub fn discover(root: &Path) -> io::Result<Vec<Selection>> {
    Inventory::Fixed.discover(root)
}

/// Pin the ordered selection and verify it against the fixed trace.
pub fn pin(root: &Path, selection: &[Selection]) -> io::Result<Pinned> {
    Inventory::Fixed.pin_with(root, selection, |m, paths| {
        let mut start = m.first as usize - 1;
        for (path, file) in paths.iter().zip(&m.files) {
            verify_file(path, start, file.rows as usize)?;
            start += file.rows as usize;
        }
        Ok(())
    })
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
    let mut next = start;
    visit_file(path, rows, |batch| {
        let mut expected = TradeBatchBuilder::new();
        for _ in 0..batch.num_rows() {
            expected.push(expected_row(next)?);
            next += 1;
        }
        if expected.finish().map_err(io::Error::other)?.as_ref() != Some(batch) {
            return Err(io::Error::other("unexpected fixture contents"));
        }
        Ok(())
    })
}

pub(crate) fn visit_file(
    path: &Path,
    rows: usize,
    mut visit: impl FnMut(&arrow_array::RecordBatch) -> io::Result<()>,
) -> io::Result<()> {
    let file = File::open(path)?;
    if file.metadata()?.len() > 1024 * 1024 {
        return Err(io::Error::other("oversized fixture payload"));
    }
    let metadata =
        ArrowReaderMetadata::load(&file, Default::default()).map_err(io::Error::other)?;
    if metadata.schema() != &trade_schema()
        || metadata.metadata().file_metadata().num_rows() != rows as i64
    {
        return Err(io::Error::other("unexpected schema or row count"));
    }
    // Lab uses row-group boundaries for range reads. A correct file total
    // alone can hide a shifted boundary. Every trade column is flat.
    let mut remaining = rows;
    for (index, group) in metadata.metadata().row_groups().iter().enumerate() {
        let expected = usize::try_from(group.num_rows()).map_err(io::Error::other)?;
        if expected == 0
            || expected > remaining
            || group
                .columns()
                .iter()
                .any(|c| c.num_values() != group.num_rows())
        {
            return Err(io::Error::other("inconsistent trade row-group counts"));
        }
        let reader =
            ParquetRecordBatchReaderBuilder::new_with_metadata(file.try_clone()?, metadata.clone())
                .with_row_groups(vec![index])
                .with_batch_size(expected)
                .build()
                .map_err(io::Error::other)?;
        let mut decoded = 0;
        for batch in reader {
            let batch = batch.map_err(io::Error::other)?;
            if batch.num_rows() > expected - decoded {
                return Err(io::Error::other("extra rows in trade row group"));
            }
            visit(&batch)?;
            decoded += batch.num_rows();
        }
        if decoded != expected {
            return Err(io::Error::other("missing rows in trade row group"));
        }
        remaining -= decoded;
    }
    if remaining != 0 {
        return Err(io::Error::other("missing fixture rows"));
    }
    Ok(())
}
