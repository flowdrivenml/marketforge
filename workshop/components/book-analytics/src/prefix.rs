use super::Store;
use super::{Binding, Error, Liquidity, Result, Sum, Valuation, Version};
use marketforge_depth::{Coverage, Level};
use marketforge_sdk::depth::{Ordered, Side, View};
use std::ops::RangeInclusive;

struct Entry {
    price: i64,
    total: Sum,
}

/// Occupied ranks only, in best-first order. No dense tick address space.
/// The two allocations are reused, even after losing publication authority.
pub struct Prefix<C> {
    binding: Binding<C>,
    high_water: Option<Version>,
    active: bool,
    bids: Vec<Entry>,
    asks: Vec<Entry>,
}

impl<C: Eq> Prefix<C> {
    pub fn new(binding: Binding<C>) -> Self {
        Self {
            binding,
            high_water: None,
            active: false,
            bids: Vec::new(),
            asks: Vec::new(),
        }
    }

    /// Last successfully processed publication since invalidation. The only
    /// query handle is the scoped return value of publish.
    pub fn last_publication(&self) -> Option<Version> {
        self.high_water.filter(|_| self.active)
    }

    /// Synchronously revoke on a gap, unverified state or session retirement.
    /// Keep the publication fence across same-generation recovery.
    pub fn invalidate(&mut self) {
        self.active = false;
        self.bids.clear();
        self.asks.clear();
    }

    /// Recompute both prefixes from the complete authoritative image, even
    /// after a missed callback. Never infer state from a partial change list.
    /// All arithmetic and allocation finish before a query handle can escape.
    ///
    /// ```compile_fail,E0502
    /// use marketforge_book_analytics::{Prefix, Version};
    /// use marketforge_books::BTreeBook;
    /// use marketforge_sdk::depth::{Clear, Side};
    ///
    /// fn stale<C: Eq>(index: &mut Prefix<C>, book: &mut BTreeBook<C>, version: Version) {
    ///     let image = index.publish(version, book).unwrap();
    ///     book.clear();
    ///     let _ = image.all(Side::Bid);
    /// }
    /// ```
    pub fn publish<'a, S, const E: bool>(
        &'a mut self,
        version: Version,
        book: &'a Store<C, S, E>,
    ) -> Result<Indexed<'a>>
    where
        Store<C, S, E>: Ordered + View<Level<'a> = Level<i64, i64>>,
    {
        self.invalidate();
        self.binding.direct(version, book)?;
        if self.high_water.is_some_and(|last| {
            (version.generation, version.ordinal) <= (last.generation, last.ordinal)
        }) {
            return Err(Error::Stale);
        }
        self.high_water = Some(version);
        let valuation = self.binding.valuation;
        for (side, entries) in [(Side::Bid, &mut self.bids), (Side::Ask, &mut self.asks)] {
            let mut total = Sum::default();
            for row in book.ordered(side).levels {
                total.push(row, valuation)?;
                entries.try_reserve(1).map_err(|_| Error::Capacity)?;
                entries.push(Entry {
                    price: row.price,
                    total,
                });
            }
        }
        let coverage = book.header().ok_or(Error::Inactive)?.coverage;
        self.active = true;
        Ok(Indexed {
            bids: &self.bids,
            asks: &self.asks,
            version,
            coverage,
            valuation,
        })
    }
}

/// Read-only handle tied to both the index and its originating publication.
pub struct Indexed<'a> {
    bids: &'a [Entry],
    asks: &'a [Entry],
    version: Version,
    coverage: Coverage<i64>,
    valuation: Valuation,
}

impl Indexed<'_> {
    fn side(&self, side: Side) -> &[Entry] {
        match side {
            Side::Bid => self.bids,
            Side::Ask => self.asks,
        }
    }

    fn sum(
        &self,
        entries: &[Entry],
        start: usize,
        end: usize,
        complete: bool,
    ) -> Result<Liquidity> {
        let prefix = |n: usize| {
            entries[..n]
                .last()
                .map_or_else(Sum::default, |entry| entry.total)
        };
        let left = prefix(start);
        let right = prefix(end);
        // Positive summands and ordered bounds guarantee nonnegative differences.
        Sum {
            quantity: right.quantity - left.quantity,
            weight: right.weight - left.weight,
        }
        .result(self.valuation, self.version, end - start, complete)
    }

    pub fn all(&self, side: Side) -> Result<Liquidity> {
        let entries = self.side(side);
        self.sum(entries, 0, entries.len(), self.coverage == Coverage::Full)
    }

    pub fn top(&self, side: Side, count: usize) -> Result<Liquidity> {
        let entries = self.side(side);
        self.sum(
            entries,
            0,
            entries.len().min(count),
            self.coverage == Coverage::Full || entries.len() >= count,
        )
    }

    pub fn range(&self, side: Side, bounds: RangeInclusive<i64>) -> Result<Liquidity> {
        let entries = self.side(side);
        if bounds.is_empty() {
            return self.sum(entries, 0, 0, true);
        }
        let (lo, hi) = bounds.into_inner();
        let (start, end, edge) = match side {
            Side::Bid => (
                entries.partition_point(|x| x.price > hi),
                entries.partition_point(|x| x.price >= lo),
                lo,
            ),
            Side::Ask => (
                entries.partition_point(|x| x.price < lo),
                entries.partition_point(|x| x.price <= hi),
                hi,
            ),
        };
        self.sum(
            entries,
            start,
            end,
            self.coverage.covers_by(side, &edge, i64::cmp),
        )
    }
}
