//! A single physical connection, independent of subscription and financial state.
use std::fmt;

/// A failed send must distinguish safe local rejection from possible delivery.
#[derive(Debug)]
pub struct SendError<E> {
    pub outcome: crate::Transmission,
    pub source: E,
}

impl<E: fmt::Display> fmt::Display for SendError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "transmission {:?}: {}", self.outcome, self.source)
    }
}

impl<E: std::error::Error + 'static> std::error::Error for SendError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// Operations are ordered per connection. Implementations specify control-frame
/// visibility, bounded buffering and send cancellation behavior.
/// Dropping a polled send must be treated as uncertain unless proven otherwise.
pub trait WebSocket: Sized {
    type Config;
    type Error;
    type Inbound<'a>
    where
        Self: 'a;
    type Outbound<'a>;

    /// Success establishes only the transport handshake.
    fn connect(
        endpoint: &str,
        config: Self::Config,
    ) -> impl Future<Output = Result<Self, Self::Error>>;

    /// Return one complete message in wire order, possibly borrowing its storage.
    /// Dropping a pending receive preserves the session and unread messages,
    /// so the same owner can send while the peer is idle.
    fn receive(&mut self) -> impl Future<Output = Result<Self::Inbound<'_>, Self::Error>>;

    /// Apply backpressure until flushed locally. Success does not imply peer acceptance.
    fn send(
        &mut self,
        message: Self::Outbound<'_>,
    ) -> impl Future<Output = Result<(), SendError<Self::Error>>>;

    /// Bounded closing handshake. Release the physical connection on every outcome.
    fn close(self) -> impl Future<Output = Result<(), Self::Error>>;
}
