//! Independent, statically selected L2 stores over D01 batches.
//! Prices and amounts are exact units of the caller's validated context.
//! Storage has no exchange, connectivity or synchronization dependency.

mod dense;
mod mutation;
mod sparse;

use marketforge_depth::{Coverage, Header, Level, Sequence};
use marketforge_sdk::depth::{
    Best, Clear, Exact, Initialized, Liquidity, Ordered, PriceRange, Side, Top, View, Window,
};
use std::ops::RangeInclusive;

pub use dense::DenseBook;
pub use mutation::{Amount, Change};
pub use sparse::{BTreeBook, SortedVecBook};

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Error {
    Context,
    Uninitialized,
    Coverage,
    InvalidPrice,
    InvalidQuantity,
    Arithmetic,
    Duplicate,
    Capacity,
    OutsideSpan,
    InvalidGrid,
}

fn index(side: Side) -> usize {
    match side {
        Side::Bid => 0,
        Side::Ask => 1,
    }
}

/// Storage-specific addresses, containers and validation scratch stay private.
trait Storage<P, Q, M> {
    fn len(&self, side: Side) -> usize;
    fn get(&self, side: Side, price: P) -> Option<Level<P, Q, M>>;
    fn iter(
        &self,
        side: Side,
        bounds: Option<RangeInclusive<P>>,
    ) -> impl Iterator<Item = Level<P, Q, M>>;
    fn clear(&mut self);
    fn write(&mut self, side: Side, price: P, level: Option<Level<P, Q, M>>);

    // Every successful claim is released after staging, including on rejection.
    fn claim(&mut self, side: Side, price: P) -> Result<(), Error>;
    fn claimed(&self, side: Side, price: P) -> bool;
    fn release(&mut self, side: Side, price: P);
    fn aligned(&self, _price: P) -> bool {
        true
    }
}

/// Use the concrete aliases to select storage. Bind one immutable context for
/// the entire lifetime of this instance, including through clear and replacement.
pub struct Book<C, P, Q, M, S, const EMIT: bool> {
    header: Header<C, P>,
    initialized: bool,
    storage: S,
    capacity: Option<usize>,
    edits: Vec<mutation::Edit<P, Q, M>>,
    changes: Vec<Change<P, Q, M>>,
}

impl<C, P, Q, M, S, const EMIT: bool> Book<C, P, Q, M, S, EMIT> {
    fn bind(context: C, storage: S, capacity: Option<usize>) -> Self {
        Self {
            header: Header {
                context,
                coverage: Coverage::Full,
                source_ns: None,
                received_ns: None,
                sequence: Sequence::default(),
                extra: (),
            },
            initialized: false,
            storage,
            capacity,
            edits: Vec::new(),
            changes: Vec::new(),
        }
    }

    /// Check the immutable binding before opening a source or applying an image.
    pub fn context(&self) -> &C {
        &self.header.context
    }

    /// Transfer the latest difference to a private publication journal.
    /// Recycle the caller's scratch allocation on the next commit.
    pub fn exchange_changes(&mut self, journal: &mut Vec<Change<P, Q, M>>) {
        journal.clear();
        std::mem::swap(journal, &mut self.changes);
    }

    /// Last committed sequence, times and coverage. Extra wire metadata stays upstream.
    pub fn header(&self) -> Option<&Header<C, P>> {
        self.initialized.then_some(&self.header)
    }

    /// Fixed physical limit, independent of financial coverage.
    pub fn capacity_per_side(&self) -> Option<usize> {
        self.capacity
    }

    fn full(&self) -> bool {
        self.initialized && matches!(self.header.coverage, Coverage::Full)
    }

    fn known(&self, side: Side, price: &P) -> bool
    where
        P: Ord,
    {
        self.initialized && self.header.coverage.covers_by(side, price, P::cmp)
    }
}

impl<C, P, Q, M, S, const E: bool> Initialized for Book<C, P, Q, M, S, E> {
    fn initialized(&self) -> bool {
        self.initialized
    }
}

impl<C, P, Q, M, S: Storage<P, Q, M>, const E: bool> Clear for Book<C, P, Q, M, S, E> {
    fn clear(&mut self) {
        self.storage.clear();
        self.initialized = false;
        self.changes.clear();
    }
}

impl<C, P, Q, M, S, const E: bool> View for Book<C, P, Q, M, S, E> {
    type Level<'a>
        = Level<P, Q, M>
    where
        Self: 'a;
}

impl<C, P: Copy + Ord, Q, M, S: Storage<P, Q, M>, const E: bool> Exact<P>
    for Book<C, P, Q, M, S, E>
{
    fn exact(&self, side: Side, price: &P) -> Liquidity<Self::Level<'_>> {
        if self.known(side, price) {
            self.storage
                .get(side, *price)
                .map_or(Liquidity::Absent, Liquidity::Present)
        } else {
            Liquidity::Unknown
        }
    }
}

impl<C, P, Q, M, S: Storage<P, Q, M>, const E: bool> Best for Book<C, P, Q, M, S, E> {
    fn best(&self, side: Side) -> Liquidity<Self::Level<'_>> {
        match self.storage.iter(side, None).next() {
            Some(level) => Liquidity::Present(level),
            None if self.full() => Liquidity::Absent,
            None => Liquidity::Unknown,
        }
    }
}

impl<C, P, Q, M, S: Storage<P, Q, M>, const E: bool> Ordered for Book<C, P, Q, M, S, E> {
    fn ordered(&self, side: Side) -> Window<impl Iterator<Item = Self::Level<'_>>> {
        Window {
            complete: self.full(),
            levels: self.storage.iter(side, None),
        }
    }
}

impl<C, P, Q, M, S: Storage<P, Q, M>, const E: bool> Top for Book<C, P, Q, M, S, E> {
    fn top(&self, side: Side, n: usize) -> Window<impl Iterator<Item = Self::Level<'_>>> {
        Window {
            complete: self.full() || self.storage.len(side) >= n,
            levels: self.storage.iter(side, None).take(n),
        }
    }
}

impl<C, P: Ord, Q, M, S: Storage<P, Q, M>, const E: bool> PriceRange<P> for Book<C, P, Q, M, S, E> {
    fn range(
        &self,
        side: Side,
        bounds: RangeInclusive<P>,
    ) -> Window<impl Iterator<Item = Self::Level<'_>>> {
        let edge = if side == Side::Bid {
            bounds.start()
        } else {
            bounds.end()
        };
        Window {
            complete: bounds.is_empty() || self.known(side, edge),
            levels: self.storage.iter(side, Some(bounds)),
        }
    }
}
