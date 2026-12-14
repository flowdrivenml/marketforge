//! Storage-independent L2 contracts, revision 1. Each capability is opt-in.
//! Consumers bind exact field units and instrument identity before comparing
//! prices or applying batches. Exchange continuity and recovery stay upstream.

use std::ops::RangeInclusive;

/// The side of a resting level, independent of trade aggressor direction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Bid,
    Ask,
}

/// Replace the authoritative image within the declared coverage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Snapshot;

/// Set resulting quantities. Zero deletes the level.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Absolute;

/// Apply signed deltas to known state with checked arithmetic. Zero is a no-op.
/// Only known absence can supply a missing level's initial zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Relative;

/// Observe a bounded subset without claiming an authoritative replacement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation;

/// One message. Visit each level once in source order. Split-side layouts are
/// permitted only where no meaningful interleaving would be lost.
pub trait Visit {
    type Operation;
    type Header;
    type Level;
    fn operation(&self) -> &Self::Operation;
    fn header(&self) -> &Self::Header;
    fn visit<'a>(&'a self, emit: impl FnMut(Side, &'a Self::Level))
    where
        Self::Level: 'a;
}

/// Implement separately for each supported message type. Snapshot application
/// initializes the book. Updates require initialization and compatible coverage.
/// Reject invalid inputs, duplicate (side, price) keys, capacity violations and
/// arithmetic errors atomically. No visible prefix, changed metadata or emitted
/// changes may survive a rejection. An unchanged level emits no change.
pub trait Apply<B> {
    type Error;
    /// Use () when change emission is disabled, or return committed changes.
    type Changes<'a>
    where
        Self: 'a;
    fn apply(&mut self, batch: &B) -> Result<Self::Changes<'_>, Self::Error>;
}

pub trait Initialized {
    /// An authoritative empty image is initialized.
    fn initialized(&self) -> bool;
}

pub trait Clear {
    /// Discard levels and coverage and restore the uninitialized state.
    fn clear(&mut self);
}

/// An empty lookup beyond known coverage or before initialization is unknown.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Liquidity<L> {
    Present(L),
    Absent,
    Unknown,
}

/// Implementation-selected borrowed or reconstructed level view.
pub trait View {
    type Level<'a>
    where
        Self: 'a;
}

pub trait Exact<P>: View {
    fn exact(&self, side: Side, price: &P) -> Liquidity<Self::Level<'_>>;
}

pub trait Best: View {
    /// Return Unknown when the best level cannot be established.
    fn best(&self, side: Side) -> Liquidity<Self::Level<'_>>;
}

/// Known occupied levels ordered best first (descending bids, ascending asks).
/// A partial view cannot establish absence outside its coverage.
pub struct Window<I> {
    pub levels: I,
    /// True only when the entire requested window is authoritative.
    pub complete: bool,
}

pub trait Ordered: View {
    fn ordered(&self, side: Side) -> Window<impl Iterator<Item = Self::Level<'_>>>;
}

pub trait Top: View {
    /// At most the first n occupied levels, without truncating retained state.
    fn top(&self, side: Side, n: usize) -> Window<impl Iterator<Item = Self::Level<'_>>>;
}

pub trait PriceRange<P>: View {
    /// Lower and upper bounds are inclusive on both sides. A reversed range
    /// is empty. Results retain best-to-worst order.
    fn range(
        &self,
        side: Side,
        bounds: RangeInclusive<P>,
    ) -> Window<impl Iterator<Item = Self::Level<'_>>>;
}
