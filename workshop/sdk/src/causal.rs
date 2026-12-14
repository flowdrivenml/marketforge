//! Time coordinates for as-of financial reference selection. A selection
//! must satisfy both bounds independently, including on repeated queries.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Precision {
    Seconds,
    Millis,
    Micros,
    Nanos,
}

/// Native observation time normalized to Unix nanoseconds. Retain the
/// published precision even if a particular value ends in zeroes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stamp {
    pub ns: i128,
    pub precision: Precision,
}

/// When information became available to this consumer, in local monotonic
/// nanoseconds. Use one clock domain per decision and an arrival ordinal
/// to order observations at the same local instant.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Availability {
    pub ns: u64,
    pub ordinal: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Decision {
    pub event: Stamp,
    /// Inclusive. Later arrivals cannot contribute, even on an earlier event.
    pub known: Availability,
}
