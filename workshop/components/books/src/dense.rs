use super::{Amount, Book, Error, Storage, index};
use marketforge_depth::Level;
use marketforge_sdk::depth::Side;
use std::ops::{Range, RangeInclusive};

// A validated grid must round-trip every integer in its span, not just
// the two input endpoints. Restrict indexing to contiguous integer domains.
pub trait Tick: Copy + Ord + Into<i128> + TryFrom<i128> {}
impl Tick for i16 {}
impl Tick for i32 {}
impl Tick for i64 {}
impl Tick for i128 {}
impl Tick for u16 {}
impl Tick for u32 {}
impl Tick for u64 {}

/// Inclusive fixed grid. BITMAP enables occupancy-assisted traversal.
pub type DenseBook<
    C,
    P = i64,
    Q = i64,
    M = (),
    const BITMAP: bool = false,
    const EMIT: bool = false,
> = Book<C, P, Q, M, Dense<Q, M, BITMAP>, EMIT>;

pub struct Dense<Q, M, const BITMAP: bool> {
    min: i128,
    max: i128,
    tick: i128,
    sides: [Slots<Q, M>; 2],
}

struct Slots<Q, M> {
    amounts: Vec<Q>,
    metadata: Vec<M>,
    count: usize,
    occupied: Vec<u64>,
    claimed: Vec<bool>,
}

fn filled<T: Copy>(count: usize, value: T) -> Result<Vec<T>, Error> {
    let mut buffer = Vec::new();
    buffer
        .try_reserve_exact(count)
        .map_err(|_| Error::Capacity)?;
    buffer.resize(count, value);
    Ok(buffer)
}

impl<C, P: Tick, Q: Amount, M: Default + Copy, const B: bool, const E: bool>
    DenseBook<C, P, Q, M, B, E>
{
    /// Prices are integer units on a zero-origin grid. Both bounds must align.
    pub fn new(context: C, min: P, max: P, tick: P) -> Result<Self, Error> {
        let (min, max, tick) = (min.into(), max.into(), tick.into());
        if min <= 0 || max < min || tick <= 0 || min % tick != 0 || max % tick != 0 {
            return Err(Error::InvalidGrid);
        }
        // Positive aligned bounds imply the difference plus one fits i128.
        let span = usize::try_from((max - min) / tick + 1).map_err(|_| Error::Capacity)?;
        let limit = span.checked_mul(2).ok_or(Error::Capacity)?;
        // Validate the largest scratch allocation before touching the slot arrays.
        let mut edits = Vec::new();
        edits
            .try_reserve_exact(limit)
            .map_err(|_| Error::Capacity)?;
        let mut changes = Vec::new();
        if E {
            changes
                .try_reserve_exact(limit)
                .map_err(|_| Error::Capacity)?;
        }
        let slots = || -> Result<_, Error> {
            Ok(Slots {
                amounts: filled(span, Q::ZERO)?,
                metadata: filled(span, M::default())?,
                count: 0,
                occupied: filled(if B { span.div_ceil(64) } else { 0 }, 0)?,
                claimed: filled(span, false)?,
            })
        };
        let mut book = Self::bind(
            context,
            Dense {
                min,
                max,
                tick,
                sides: [slots()?, slots()?],
            },
            Some(span),
        );
        book.edits = edits;
        book.changes = changes;
        Ok(book)
    }

    /// Ascending physical grid. A zero slot says nothing about financial coverage.
    pub fn quantities(&self, side: Side) -> &[Q] {
        &self.storage.sides[index(side)].amounts
    }
}

impl<Q, M, const B: bool> Dense<Q, M, B> {
    fn slot(&self, price: i128) -> Result<usize, Error> {
        if !(self.min..=self.max).contains(&price) {
            return Err(Error::OutsideSpan);
        }
        if price % self.tick != 0 {
            return Err(Error::InvalidPrice);
        }
        Ok(((price - self.min) / self.tick) as usize)
    }

    fn interval<P: Tick>(&self, bounds: Option<RangeInclusive<P>>) -> Range<usize> {
        let Some(range) = bounds else {
            return 0..self.sides[0].amounts.len();
        };
        if range.is_empty() {
            return 0..0;
        }
        let lower = (*range.start()).into().max(self.min);
        let upper = (*range.end()).into().min(self.max);
        if lower > upper {
            return 0..0;
        }
        let start = (lower - self.min) / self.tick + i128::from(lower % self.tick != 0);
        let end = (upper - self.min) / self.tick + 1;
        start as usize..end as usize
    }
}

// Shrink the remaining interval after each selected bit. Ignore both partial
// words at the boundary, including the unused tail of the physical array.
fn next_set(words: &[u64], bounds: &mut Range<usize>, side: Side) -> Option<usize> {
    while bounds.start < bounds.end {
        let word = match side {
            Side::Bid => (bounds.end - 1) / 64,
            Side::Ask => bounds.start / 64,
        };
        let base = word * 64;
        let lo = bounds.start.saturating_sub(base);
        let hi = (bounds.end - base).min(64);
        let bits = words[word] & (u64::MAX << lo) & (u64::MAX >> (64 - hi));
        match side {
            Side::Bid => {
                if bits != 0 {
                    let i = base + 63 - bits.leading_zeros() as usize;
                    bounds.end = i;
                    return Some(i);
                }
                bounds.end = base;
            }
            Side::Ask => {
                if bits != 0 {
                    let i = base + bits.trailing_zeros() as usize;
                    bounds.start = i + 1;
                    return Some(i);
                }
                bounds.start = base + 64;
            }
        }
    }
    None
}

impl<P: Tick, Q: Amount, M: Default + Copy, const B: bool> Storage<P, Q, M> for Dense<Q, M, B> {
    fn len(&self, side: Side) -> usize {
        self.sides[index(side)].count
    }
    fn get(&self, side: Side, price: P) -> Option<Level<P, Q, M>> {
        let i = self.slot(price.into()).ok()?;
        let slots = &self.sides[index(side)];
        let quantity = slots.amounts[i];
        (quantity != Q::ZERO).then_some(Level {
            price,
            quantity,
            metadata: slots.metadata[i],
        })
    }
    fn iter(
        &self,
        side: Side,
        bounds: Option<RangeInclusive<P>>,
    ) -> impl Iterator<Item = Level<P, Q, M>> {
        let slots = &self.sides[index(side)];
        let mut indices = self.interval(bounds);
        std::iter::from_fn(move || {
            let i = if B {
                next_set(&slots.occupied, &mut indices, side)
            } else {
                match side {
                    Side::Bid => indices.rfind(|&i| slots.amounts[i] != Q::ZERO),
                    Side::Ask => indices.find(|&i| slots.amounts[i] != Q::ZERO),
                }
            }?;
            // The inclusive constructor bounds were both represented by P.
            let Ok(price) = P::try_from(self.min + i as i128 * self.tick) else {
                unreachable!("validated integer grid")
            };
            Some(Level {
                price,
                quantity: slots.amounts[i],
                metadata: slots.metadata[i],
            })
        })
    }
    fn clear(&mut self) {
        for slots in &mut self.sides {
            slots.amounts.fill(Q::ZERO);
            slots.occupied.fill(0);
            slots.count = 0;
        }
    }
    fn write(&mut self, side: Side, price: P, level: Option<Level<P, Q, M>>) {
        let i = self.slot(price.into()).expect("validated edit");
        let slots = &mut self.sides[index(side)];
        slots.count -= usize::from(slots.amounts[i] != Q::ZERO);
        if let Some(level) = level {
            slots.amounts[i] = level.quantity;
            slots.metadata[i] = level.metadata;
            slots.count += 1;
        } else {
            slots.amounts[i] = Q::ZERO;
        }
        if B {
            let mask = 1u64 << (i % 64);
            let word = &mut slots.occupied[i / 64];
            if level.is_some() {
                *word |= mask;
            } else {
                *word &= !mask;
            }
        }
    }
    fn aligned(&self, price: P) -> bool {
        price.into() % self.tick == 0
    }
    fn claim(&mut self, side: Side, price: P) -> Result<(), Error> {
        let i = self.slot(price.into())?;
        let claimed = &mut self.sides[index(side)].claimed[i];
        if *claimed {
            return Err(Error::Duplicate);
        }
        *claimed = true;
        Ok(())
    }
    fn claimed(&self, side: Side, price: P) -> bool {
        self.sides[index(side)].claimed[self.slot(price.into()).expect("stored level")]
    }
    fn release(&mut self, side: Side, price: P) {
        let i = self.slot(price.into()).expect("previously claimed");
        self.sides[index(side)].claimed[i] = false;
    }
}
