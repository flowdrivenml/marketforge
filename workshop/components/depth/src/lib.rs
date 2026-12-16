//! Compact representations of a single depth message. No book storage,
//! integrity policy or financial conversion is imposed on the consumer.

use marketforge_sdk::depth::{Side, Visit};
use std::cmp::Ordering;
use std::ops::Deref;

pub use marketforge_sdk::numerical::Denomination;

/// Keep field settings once per batch. I identifies the venue, market,
/// instrument and specification revision. P and Q identify the exact price
/// and quantity representations including each scale or quantum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Context<I, P, Q> {
    pub instrument: I,
    pub price: P,
    pub quantity: Q,
    pub denomination: Denomination,
}

impl<I: Eq, P: Eq, Q: Eq> Context<I, P, Q> {
    /// Compare keys only within equal contexts. In particular integer units
    /// from different price grids have no common ordering without conversion.
    pub fn compare<L, K: Ord>(
        &self,
        left: &L,
        other: &Self,
        right: &L,
        key: impl Fn(&L) -> K,
    ) -> Option<Ordering> {
        (self == other).then(|| key(left).cmp(&key(right)))
    }
}

/// Authoritative price region after a snapshot. A bounded image covers from
/// the best through the declared inclusive edge. A missing edge establishes
/// no absence on that side. A top-N image alone never establishes a full book.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Coverage<P> {
    Full,
    Bounded {
        bid_floor: Option<P>,
        ask_ceiling: Option<P>,
    },
}

impl<P> Coverage<P> {
    /// Compare in one validated price context.
    pub fn covers_by(&self, side: Side, price: &P, cmp: impl Fn(&P, &P) -> Ordering) -> bool {
        match self {
            Self::Full => true,
            Self::Bounded {
                bid_floor,
                ask_ceiling,
            } => match side {
                Side::Bid => bid_floor.as_ref().is_some_and(|p| !cmp(price, p).is_lt()),
                Side::Ask => ask_ceiling.as_ref().is_some_and(|p| !cmp(price, p).is_gt()),
            },
        }
    }
}

/// Native sequence fields. Missing, zero and signed sentinel values differ.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Sequence {
    pub first: Option<i128>,
    pub last: Option<i128>,
    pub previous: Option<i128>,
}

/// Unix nanoseconds. E retains any required stream identity, source event ID,
/// checksum and exact native checksum inputs. Use () when none are required.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Header<C, P, E = ()> {
    pub context: C,
    pub coverage: Coverage<P>,
    pub source_ns: Option<i128>,
    pub received_ns: Option<i128>,
    pub sequence: Sequence,
    pub extra: E,
}

/// Q is a resting amount, absolute amount or signed delta as selected by the
/// operation. Choose () for no additional metadata or a count type if needed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Level<P, Q, M = ()> {
    pub price: P,
    pub quantity: Q,
    pub metadata: M,
}

/// R can own a vector or borrow a reusable slice. Use split sides only
/// where bids followed by asks is a valid order for the source.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Split<R> {
    pub bids: R,
    pub asks: R,
}

/// Flat, side-tagged rows preserve arbitrary cross-side interleaving.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Flat<R>(pub R);

/// O selects the operation statically. Each operation can bind a different
/// row type and only supported combinations need implement SDK Apply.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Batch<O, H, R> {
    pub operation: O,
    pub header: H,
    pub rows: R,
}

impl<O, H, R> Batch<O, H, R> {
    pub fn new(operation: O, header: H, rows: R) -> Self {
        Self {
            operation,
            header,
            rows,
        }
    }
}

/// Borrow a layout without allocating an intermediate batch.
pub trait Rows {
    type Level;
    fn for_each<'a>(&'a self, emit: impl FnMut(Side, &'a Self::Level))
    where
        Self::Level: 'a;
}

impl<L, R: Deref<Target = [L]>> Rows for Split<R> {
    type Level = L;
    fn for_each<'a>(&'a self, mut emit: impl FnMut(Side, &'a L))
    where
        L: 'a,
    {
        for level in self.bids.iter() {
            emit(Side::Bid, level);
        }
        for level in self.asks.iter() {
            emit(Side::Ask, level);
        }
    }
}

impl<L, R: Deref<Target = [(Side, L)]>> Rows for Flat<R> {
    type Level = L;
    fn for_each<'a>(&'a self, mut emit: impl FnMut(Side, &'a L))
    where
        L: 'a,
    {
        for (side, level) in self.0.iter() {
            emit(*side, level);
        }
    }
}

impl<O, H, R: Rows> Visit for Batch<O, H, R> {
    type Operation = O;
    type Header = H;
    type Level = R::Level;

    fn operation(&self) -> &O {
        &self.operation
    }
    fn header(&self) -> &H {
        &self.header
    }
    fn visit<'a>(&'a self, emit: impl FnMut(Side, &'a Self::Level))
    where
        Self::Level: 'a,
    {
        self.rows.for_each(emit);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StreamId {
    pub subscription: u64,
    pub generation: u64,
}

/// Already demultiplexed application messages in receipt order. The source
/// must preserve unread items between polls, including on cancellation.
pub enum Input {
    Frame {
        stream: StreamId,
        bytes: Vec<u8>,
        received_ns: i128,
    },
    Interrupt(StreamId),
}
