//! One application heartbeat per physical connection. The owner drives all
//! calls with monotonic time and independently enforces other protocol timers.

use crate::Transmission;

pub trait Heartbeat {
    type Time;
    type Request;
    type Input<'a>;
    type Error;

    /// Absolute next action or expiry, including during interrupted I/O.
    fn deadline(&self) -> Option<Self::Time>;

    /// Take a due request once. Wall time is only for native wire timestamps.
    fn poll(
        &mut self,
        now: Self::Time,
        unix_seconds: u64,
    ) -> Result<Option<Self::Request>, Self::Error>;

    /// Resolve a request write, including cancellation with uncertain delivery.
    fn sent(
        &mut self,
        now: Self::Time,
        outcome: Result<(), Transmission>,
    ) -> Result<(), Self::Error>;

    /// True only when a response was matched. Transport Ping/Pong bypass this interface.
    fn observe(&mut self, now: Self::Time, input: Self::Input<'_>) -> Result<bool, Self::Error>;
}
