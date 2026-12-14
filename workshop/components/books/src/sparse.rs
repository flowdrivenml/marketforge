use super::{Book, Error, Storage, index};
use marketforge_depth::Level;
use marketforge_sdk::depth::Side;
use std::collections::{BTreeMap, HashSet};
use std::hash::Hash;
use std::ops::{Bound, RangeInclusive};

/// Dynamically sized sparse book. The two ordered maps are independent.
pub type BTreeBook<C, P = i64, Q = i64, M = (), const EMIT: bool = false> =
    Book<C, P, Q, M, Tree<P, Q, M>, EMIT>;

/// Fixed per-side capacity. Set BINARY to choose binary rather than linear lookup.
pub type SortedVecBook<
    C,
    P = i64,
    Q = i64,
    M = (),
    const BINARY: bool = false,
    const EMIT: bool = false,
> = Book<C, P, Q, M, Vectors<P, Q, M, BINARY>, EMIT>;

pub struct Tree<P, Q, M> {
    sides: [BTreeMap<P, (Q, M)>; 2],
    seen: HashSet<(usize, P)>,
}

pub struct Vectors<P, Q, M, const BINARY: bool> {
    sides: [Vec<Level<P, Q, M>>; 2],
    seen: HashSet<(usize, P)>,
}

impl<C, P, Q, M, const E: bool> BTreeBook<C, P, Q, M, E> {
    /// Reuse the same final-occupancy guard as fixed-capacity stores.
    pub fn bounded(context: C, capacity_per_side: usize) -> Self {
        let mut book = Self::new(context);
        book.capacity = Some(capacity_per_side);
        book
    }

    pub fn new(context: C) -> Self {
        Self::bind(
            context,
            Tree {
                sides: Default::default(),
                seen: HashSet::new(),
            },
            None,
        )
    }
}

impl<C, P, Q, M, const B: bool, const E: bool> SortedVecBook<C, P, Q, M, B, E> {
    pub fn new(context: C, capacity_per_side: usize) -> Result<Self, Error> {
        let mut sides = [Vec::new(), Vec::new()];
        for side in &mut sides {
            side.try_reserve_exact(capacity_per_side)
                .map_err(|_| Error::Capacity)?;
        }
        Ok(Self::bind(
            context,
            Vectors {
                sides,
                seen: HashSet::new(),
            },
            Some(capacity_per_side),
        ))
    }

    /// Physical ascending order on both sides. Use Ordered for best-first access.
    ///
    /// The slice cannot outlive the next mutation.
    /// ```compile_fail,E0502
    /// use marketforge_books::SortedVecBook;
    /// use marketforge_sdk::depth::{Clear, Side};
    /// let mut book = SortedVecBook::<_>::new("spot/x/v1", 8).unwrap();
    /// let bids = book.ascending(Side::Bid);
    /// book.clear();
    /// assert!(bids.is_empty());
    /// ```
    pub fn ascending(&self, side: Side) -> &[Level<P, Q, M>] {
        &self.storage.sides[index(side)]
    }
}

macro_rules! sparse {
    () => {
        fn claim(&mut self, side: Side, price: P) -> Result<(), Error> {
            self.seen.try_reserve(1).map_err(|_| Error::Capacity)?;
            if self.seen.insert((index(side), price)) {
                Ok(())
            } else {
                Err(Error::Duplicate)
            }
        }
        fn claimed(&self, side: Side, price: P) -> bool {
            self.seen.contains(&(index(side), price))
        }
        fn release(&mut self, side: Side, price: P) {
            self.seen.remove(&(index(side), price));
        }
        fn len(&self, side: Side) -> usize {
            self.sides[index(side)].len()
        }
        fn clear(&mut self) {
            for side in &mut self.sides {
                side.clear();
            }
        }
    };
}

impl<P: Ord + Copy + Hash, Q: Copy, M: Copy> Storage<P, Q, M> for Tree<P, Q, M> {
    sparse!();
    fn get(&self, side: Side, price: P) -> Option<Level<P, Q, M>> {
        self.sides[index(side)]
            .get(&price)
            .map(|&(quantity, metadata)| Level {
                price,
                quantity,
                metadata,
            })
    }
    fn write(&mut self, side: Side, price: P, level: Option<Level<P, Q, M>>) {
        let map = &mut self.sides[index(side)];
        if let Some(level) = level {
            map.insert(price, (level.quantity, level.metadata));
        } else {
            map.remove(&price);
        }
    }
    fn iter(
        &self,
        side: Side,
        bounds: Option<RangeInclusive<P>>,
    ) -> impl Iterator<Item = Level<P, Q, M>> {
        let map = &self.sides[index(side)];
        // BTreeMap::range panics for reversed bounds.
        let mut iter = match bounds {
            Some(b) if b.is_empty() => None,
            Some(b) => Some(map.range(b)),
            None => Some(map.range::<P, _>((Bound::<P>::Unbounded, Bound::<P>::Unbounded))),
        };
        std::iter::from_fn(move || {
            let entries = iter.as_mut()?;
            let (&price, &(quantity, metadata)) = match side {
                Side::Bid => entries.next_back(),
                Side::Ask => entries.next(),
            }?;
            Some(Level {
                price,
                quantity,
                metadata,
            })
        })
    }
}

impl<P: Copy + Ord, Q, M, const B: bool> Vectors<P, Q, M, B> {
    fn locate(&self, side: Side, price: P) -> Result<usize, usize> {
        let rows = &self.sides[index(side)];
        if B {
            rows.binary_search_by_key(&price, |row| row.price)
        } else {
            for (i, row) in rows.iter().enumerate() {
                if row.price >= price {
                    return if row.price == price { Ok(i) } else { Err(i) };
                }
            }
            Err(rows.len())
        }
    }
}

impl<P: Ord + Copy + Hash, Q: Copy, M: Copy, const B: bool> Storage<P, Q, M>
    for Vectors<P, Q, M, B>
{
    sparse!();
    fn get(&self, side: Side, price: P) -> Option<Level<P, Q, M>> {
        self.locate(side, price)
            .ok()
            .map(|pos| self.sides[index(side)][pos])
    }
    fn write(&mut self, side: Side, price: P, level: Option<Level<P, Q, M>>) {
        let pos = self.locate(side, price);
        let rows = &mut self.sides[index(side)];
        match (pos, level) {
            (Ok(i), Some(row)) => rows[i] = row,
            (Ok(i), None) => {
                rows.remove(i);
            }
            (Err(i), Some(row)) => rows.insert(i, row),
            (Err(_), None) => {}
        }
    }
    fn iter(
        &self,
        side: Side,
        bounds: Option<RangeInclusive<P>>,
    ) -> impl Iterator<Item = Level<P, Q, M>> {
        let rows = &self.sides[index(side)];
        let slice = match bounds {
            None => &rows[..],
            Some(b) if b.is_empty() => &[],
            Some(b) => {
                let lo = self.locate(side, *b.start()).unwrap_or_else(|i| i);
                let hi = self.locate(side, *b.end()).map_or_else(|i| i, |i| i + 1);
                &rows[lo..hi]
            }
        };
        let mut it = slice.iter().copied();
        std::iter::from_fn(move || match side {
            Side::Bid => it.next_back(),
            Side::Ask => it.next(),
        })
    }
}
