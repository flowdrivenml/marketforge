//! Exact analytics over authoritative D01 integer books.
//! The caller owns authority. Consume only committed publications inline.
//! A query handle cannot survive mutation of the book from which it was built.
mod prefix;
mod valuation;

pub use prefix::{Indexed, Prefix};
pub use valuation::{Instrument, Product, Quantum};

use marketforge_books::Book;
use marketforge_depth::{Context, Denomination, Level};
use marketforge_sdk::depth::{Ordered, PriceRange, Side, Top, View, Window};
use std::ops::RangeInclusive;
use valuation::Valuation;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    Inactive,
    Stale,
    Stream,
    Context,
    Units,
    Overflow,
    Inexact,
    Capacity,
}

type Store<C, S, const E: bool> = Book<C, i64, i64, (), S, E>;
type Result<T> = std::result::Result<T, Error>;

/// Authoritative publisher's monotonic commit ordinal within a connection
/// generation. Native sequence fields can restart, repeat or be absent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Version {
    pub stream: u64,
    pub generation: u64,
    pub ordinal: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Liquidity {
    pub version: Version,
    pub occupied: usize,
    /// Sum in the bound book's original integer quantity units.
    pub quantity: i128,
    pub denomination: Denomination,
    /// Quote currency units multiplied by 10^quote_scale.
    pub quote: i128,
    pub quote_scale: u32,
    /// False means the subtotal may omit liquidity outside retained coverage.
    pub complete: bool,
}

#[derive(Clone, Copy, Default)]
struct Sum {
    quantity: i128,
    weight: i128,
}

impl Sum {
    fn push(&mut self, row: Level<i64, i64>, valuation: Valuation) -> Result<()> {
        let q = i128::from(row.quantity);
        self.quantity = self.quantity.checked_add(q).ok_or(Error::Overflow)?;
        // Both factors originate as positive i64 values.
        if valuation.priced {
            self.weight = self
                .weight
                .checked_add(q * i128::from(row.price))
                .ok_or(Error::Overflow)?;
        }
        Ok(())
    }

    fn result(
        self,
        valuation: Valuation,
        version: Version,
        occupied: usize,
        complete: bool,
    ) -> Result<Liquidity> {
        Ok(Liquidity {
            version,
            occupied,
            quantity: self.quantity,
            denomination: valuation.denomination,
            quote: valuation.quote(if valuation.priced {
                self.weight
            } else {
                self.quantity
            })?,
            quote_scale: valuation.scale,
            complete,
        })
    }
}

/// One explicit instrument revision, stream and set of field settings.
#[derive(Clone, Copy, Debug)]
pub struct Binding<C> {
    context: C,
    stream: u64,
    valuation: Valuation,
}

impl<I: Instrument, P: Quantum, Q: Quantum> Binding<Context<I, P, Q>> {
    pub fn new(context: Context<I, P, Q>, stream: u64, quote_scale: u32) -> Result<Self> {
        Ok(Self {
            valuation: Valuation::new(&context, quote_scale)?,
            context,
            stream,
        })
    }
}

impl<C: Eq> Binding<C> {
    /// Borrow the published book without allocating or collecting levels.
    pub fn direct<'a, S, const E: bool>(
        &self,
        version: Version,
        book: &'a Store<C, S, E>,
    ) -> Result<Direct<'a, Store<C, S, E>>> {
        if version.stream != self.stream {
            return Err(Error::Stream);
        }
        if book.context() != &self.context {
            return Err(Error::Context);
        }
        if book.header().is_none() {
            return Err(Error::Inactive);
        }
        Ok(Direct {
            book,
            version,
            valuation: self.valuation,
        })
    }
}

pub struct Direct<'a, B> {
    book: &'a B,
    version: Version,
    valuation: Valuation,
}

impl<'a, B: View<Level<'a> = Level<i64, i64>>> Direct<'a, B> {
    fn sum(&self, window: Window<impl Iterator<Item = Level<i64, i64>>>) -> Result<Liquidity> {
        let mut total = Sum::default();
        let mut occupied = 0;
        for row in window.levels {
            total.push(row, self.valuation)?;
            occupied += 1;
        }
        total.result(self.valuation, self.version, occupied, window.complete)
    }

    pub fn all(&self, side: Side) -> Result<Liquidity>
    where
        B: Ordered,
    {
        self.sum(self.book.ordered(side))
    }

    pub fn top(&self, side: Side, count: usize) -> Result<Liquidity>
    where
        B: Top,
    {
        self.sum(self.book.top(side, count))
    }

    pub fn range(&self, side: Side, bounds: RangeInclusive<i64>) -> Result<Liquidity>
    where
        B: PriceRange<i64>,
    {
        self.sum(self.book.range(side, bounds))
    }
}
