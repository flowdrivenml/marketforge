//! Whole-message ordering. Source indices also establish deterministic ranks.
use crate::causal::{Availability, Stamp};

/// One atomic delivery, with coordinates fixed before any buffering.
/// Ordinals increase strictly within a source generation. Availability
/// uses one common monotonic clock and an arrival tie-break ordinal.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Message<T> {
    pub source: usize,
    pub generation: u64,
    pub ordinal: u64,
    pub event: Stamp,
    pub available: Availability,
    pub payload: T,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Delivery<T> {
    Ready(Message<T>),
    Pending,
    Exhausted,
}

impl<T> Message<T> {
    /// Project the complete payload into a retained representation.
    pub fn map<U>(self, project: impl FnOnce(T) -> U) -> Message<U> {
        Message {
            source: self.source,
            generation: self.generation,
            ordinal: self.ordinal,
            event: self.event,
            available: self.available,
            payload: project(self.payload),
        }
    }
}
