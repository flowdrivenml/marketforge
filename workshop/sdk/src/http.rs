//! Single-attempt HTTP operations. Status codes, including 3xx, 4xx and 5xx,
//! are responses. Retry, redirect and application policy belong to the caller.
use crate::Transmission;

/// One operation per mutable handle provides backpressure without an internal queue.
/// Dropping the future cancels the operation. Implementations must discard any
/// incomplete exchange and leave its transmission state observable to the caller.
pub trait HttpTransport {
    type Request;
    type Response;
    type Error;

    fn execute(
        &mut self,
        request: Self::Request,
    ) -> impl Future<Output = Result<Self::Response, Self::Error>>;

    /// Inspect after failure or cancellation, before polling another operation.
    /// None initially or after a complete response. Unpolled futures have no effect.
    fn failed_transmission(&self) -> Option<Transmission>;
}
