use super::*;
use marketforge_depth_decoding::{Number, Size};
use std::collections::BTreeMap;

mod sealed {
    pub trait Sealed {}
}
/// Selected once when binding a stream. Only historical OKX books carried
/// the interleaved CRC. A current zero placeholder is not a successful CRC.
pub trait Checksum: sealed::Sealed + Default {
    const HISTORICAL: bool;
    #[doc(hidden)]
    fn transaction(
        &mut self,
        frame: &Native<'_>,
        rows: &[(Side, Level<i64, i64>)],
        commit: impl FnOnce() -> Result<()>,
    ) -> Result<()>;
}

#[derive(Default)]
pub struct Current;
impl sealed::Sealed for Current {}
impl Checksum for Current {
    const HISTORICAL: bool = false;
    fn transaction(
        &mut self,
        frame: &Native<'_>,
        _: &[(Side, Level<i64, i64>)],
        commit: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        if frame.metadata.checksum.is_some_and(|n| n != 0) {
            return Err(Error::Checksum);
        }
        commit()
    }
}

#[derive(Default)]
pub struct HistoricalCrc([BTreeMap<i64, String>; 2]);
impl sealed::Sealed for HistoricalCrc {}
impl Checksum for HistoricalCrc {
    const HISTORICAL: bool = true;
    fn transaction(
        &mut self,
        frame: &Native<'_>,
        rows: &[(Side, Level<i64, i64>)],
        commit: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let expected = frame.metadata.checksum.ok_or(Error::Checksum)?;
        if frame.rows.len() != rows.len() {
            return Err(Error::Checksum);
        }
        let replace = frame.metadata.kind == Kind::Snapshot;
        let mut edits: [BTreeMap<i64, Option<String>>; 2] = Default::default();
        for (row, (side, level)) in frame.rows.iter().zip(rows) {
            let (Number::Text(p), Size::Single(Number::Text(q))) = (row.price, row.quantity) else {
                return Err(Error::Checksum);
            };
            if row.side != *side || level.price <= 0 || level.quantity < 0 {
                return Err(Error::Checksum);
            }
            let value = (level.quantity != 0).then(|| format!("{p}:{q}"));
            // Negating validated positive prices yields descending bid order.
            let (index, key) = match side {
                Side::Bid => (0, -level.price),
                Side::Ask => (1, level.price),
            };
            if edits[index].insert(key, value).is_some() {
                return Err(Error::Conflict);
            }
        }
        let top = |side: usize| {
            let pending = &edits[side];
            let mut candidates = Vec::with_capacity(50);
            if !replace {
                candidates.extend(
                    self.0[side]
                        .iter()
                        .filter(|(k, _)| !pending.contains_key(*k))
                        .take(25),
                );
            }
            candidates.extend(
                pending
                    .iter()
                    .filter_map(|(k, s)| Some((k, s.as_ref()?)))
                    .take(25),
            );
            candidates.sort_unstable_by_key(|(k, _)| **k);
            candidates
        };
        let sides = [top(0), top(1)];
        let mut hash = crc32fast::Hasher::new();
        let mut separator = false;
        for i in 0..25 {
            for side in &sides {
                if let Some((_, text)) = side.get(i) {
                    if separator {
                        hash.update(b":")
                    }
                    hash.update(text.as_bytes());
                    separator = true;
                }
            }
        }
        if hash.finalize() as i32 != expected {
            return Err(Error::Checksum);
        }
        commit()?;
        for (map, patch) in self.0.iter_mut().zip(edits) {
            if replace {
                map.clear()
            }
            for (key, value) in patch {
                if let Some(text) = value {
                    map.insert(key, text);
                } else {
                    map.remove(&key);
                }
            }
        }
        Ok(())
    }
}
