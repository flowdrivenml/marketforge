//! Local readback of committed variable segments, independent of the peer.
use super::{Declaration, InstrumentCatalog, MAX_ROWS, resolve, rows};
use crate::{
    Pinned, Report, Selection,
    replay::{self, Inventory},
    retention,
};
use std::{io, path::Path};

/// Validated offline binding. The reader needs neither expected rows nor
/// receipt evidence from the original process. Only version 1 is supported.
pub struct Reader(Inventory);

impl Reader {
    /// Resolve the synthetic feed before inspecting any spool.
    pub fn new(catalog: &InstrumentCatalog, declaration: Declaration<'_>) -> io::Result<Self> {
        Ok(Self(Inventory::Variable(resolve(
            Some(catalog),
            Some(declaration),
        )?)))
    }

    /// Return discovery hints in collector order. Gaps after retention
    /// remain visible through each selection's epoch and positions.
    pub fn discover(&self, root: &Path) -> io::Result<Vec<Selection>> {
        self.0.discover(root)
    }

    /// Pin an ordered subset before reading its first payload. Validate
    /// schema, counts, route, row semantics and segment ID endpoints.
    /// Exact source equality requires the separate peer-side oracle.
    pub fn pin(&self, root: &Path, selection: &[Selection]) -> io::Result<Pinned> {
        let mut seen = Vec::with_capacity(MAX_ROWS);
        self.0.pin_with(root, selection, |manifest, paths| {
            let start = seen.len();
            for (file, path) in manifest.files.iter().zip(paths) {
                replay::visit_file(path, file.rows as usize, |batch| {
                    rows::check(batch, &mut seen)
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
    pub fn retire(&self, root: &Path, candidates: &[Selection]) -> io::Result<Report> {
        replay::ordered(candidates)?;
        retention::retire_for(&self.0, root, candidates)
    }
}
