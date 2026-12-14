//! Separate fixed-set request preparation, acceptance and data classification.
//! Time arguments are monotonic durations since a common origin, except Unix seconds.
use crate::Transmission;
use std::time::Duration;

/// Begin once before attempting transmission. Success only starts a confirmation
/// window. Report failed or interrupted sends explicitly, never retry implicitly.
pub trait Requests {
    type Request: ?Sized;
    type Error;
    fn begin(
        &mut self,
        request: usize,
        now: Duration,
        unix_seconds: u64,
    ) -> Result<&Self::Request, Self::Error>;
    fn failed(&mut self, request: usize, outcome: Transmission) -> Result<(), Self::Error>;
}

/// Tag replies with their originating connection generation. An interruption
/// does not restart an absolute confirmation deadline.
pub trait Acknowledgments {
    type Reply: ?Sized;
    type Error;
    fn ack(
        &mut self,
        generation: u64,
        now: Duration,
        reply: &Self::Reply,
    ) -> Result<(), Self::Error>;
    fn deadline(&self) -> Option<Duration>;
    fn expire(&mut self, now: Duration);
}

/// Emit zero or more borrowed observations in wire order. A later error may
/// follow an emitted prefix. Never infer subscription acceptance from data.
/// Retain frame context alongside each record, extracting shared metadata
/// once and preserving native numeric precision. Frame and observation types
/// are implementation choices. A parsed JSON tree is one reference approach.
pub trait Classify {
    type Frame<'a>;
    type Observation<'a>;
    type Error;
    fn classify<'a>(
        &self,
        frame: Self::Frame<'a>,
        emit: impl FnMut(Self::Observation<'a>),
    ) -> Result<(), Self::Error>;
}
