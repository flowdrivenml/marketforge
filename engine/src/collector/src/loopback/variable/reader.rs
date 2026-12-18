//! Local readback of committed variable segments, independent of the peer.
use super::{Declaration, InstrumentCatalog, MAX_ROWS, resolve, rows};
use crate::{
    Pinned, Report, Selection,
    evidence::Source,
    replay::{self, Inventory},
    retention,
};
use std::{io, path::Path};

/// Validated offline binding. The reader needs neither expected rows nor
/// receipt evidence from the original process.
pub struct Reader(Inventory);

impl Reader {
    /// Resolve the v1 synthetic feed and require a single writer epoch.
    /// Even an empty second reservation invalidates this mode.
    pub fn new(catalog: &InstrumentCatalog, declaration: Declaration<'_>) -> io::Result<Self> {
        Ok(Self(Inventory::Variable(resolve(
            Some(catalog),
            Some(declaration),
        )?)))
    }

    /// Allow v1 discovery, pinning and retirement across independent writer
    /// epochs. Each epoch has its own 32 positions and trade ID history.
    /// Repeated observations across epochs carry no continuity guarantee.
    pub fn multi_epoch(
        catalog: &InstrumentCatalog,
        declaration: Declaration<'_>,
    ) -> io::Result<Self> {
        Ok(Self(Inventory::VariableMultiEpoch(resolve(
            Some(catalog),
            Some(declaration),
        )?)))
    }

    /// Read a v2 spool across independent epochs. Resolve the expected
    /// source outside the spool. Every operation requires that binding,
    /// including the original execution window, irrespective of replay time.
    pub fn for_source(source: &Source) -> Self {
        Self(Inventory::VariableMultiEpoch(source.0.clone()))
    }

    /// Startup must be able to retire even while another process holds the inventory lock.
    pub(crate) fn for_startup(source: &Source) -> Self {
        Self(Inventory::Startup(source.0.clone()))
    }

    /// Return discovery hints in collector order. Gaps after retention
    /// remain visible through each selection's epoch and positions.
    /// Discovery scans all reservations and retains a snapshot per segment.
    pub fn discover(&self, root: &Path) -> io::Result<Vec<Selection>> {
        self.0.discover(root)
    }

    /// Pin an ordered subset before reading its first payload. Validate
    /// schema, counts, route, row semantics and segment ID endpoints.
    /// Each selected segment holds one descriptor until release. Neither
    /// this cost nor inventory size is bounded by the per-epoch row limit.
    /// Exact source equality requires the separate peer-side oracle.
    pub fn pin(&self, root: &Path, selection: &[Selection]) -> io::Result<Pinned> {
        let mut seen = Vec::with_capacity(MAX_ROWS);
        let mut epoch = None;
        self.0.pin_with(root, selection, |manifest, paths| {
            if epoch != Some(manifest.epoch) {
                seen.clear();
                epoch = Some(manifest.epoch);
            }
            let start = seen.len();
            for (file, path) in manifest.files.iter().zip(paths) {
                replay::visit_file(path, file.rows as usize, |batch| {
                    // Inventory revalidated the complete snapshot against
                    // this reader's binding before acquiring the pins.
                    rows::check(batch, &mut seen, &manifest.identity)
                })?;
            }
            let ids = &seen[start..];
            if ids.len() as u64 != manifest.rows
                || ids[0].to_string() != manifest.first_id
                || ids[ids.len() - 1].to_string() != manifest.last_id
            {
                return Err(io::Error::other("variable segment identity mismatch"));
            }
            Ok(())
        })
    }

    /// Retire candidates in discovery order, skipping every currently pinned segment.
    /// Rediscover after an I/O failure, which may leave a partial retirement.
    pub fn retire(&self, root: &Path, candidates: &[Selection]) -> io::Result<Report> {
        replay::ordered(candidates)?;
        retention::retire_for(&self.0, root, candidates)
    }
}
