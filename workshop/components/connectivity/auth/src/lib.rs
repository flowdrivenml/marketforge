//! Simulated execution connectivity. Endpoints are closed over the supported
//! global environments. No redirect, endpoint override or retry API.
use std::time::Duration;

use marketforge_sdk::Transmission;
pub use marketforge_sdk::execution::{Account as Scope, Environment};
use tokio::time::Instant;

#[cfg(any(feature = "http", feature = "websocket"))]
mod credentials;
#[cfg(any(feature = "http", feature = "websocket"))]
pub use credentials::Credentials;
#[cfg(feature = "http")]
pub mod rest;
#[cfg(feature = "websocket")]
pub mod ws;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Service {
    Private,
    /// Bybit Testnet Trade.
    Trade,
}

pub fn websocket_url(env: Environment, service: Service) -> Result<&'static str, Error> {
    use Environment::*;
    match (env, service) {
        (BybitDemo, Service::Private) => Ok("wss://stream-demo.bybit.com/v5/private"),
        (BybitTestnet, Service::Private) => Ok("wss://stream-testnet.bybit.com/v5/private"),
        (BybitTestnet, Service::Trade) => Ok("wss://stream-testnet.bybit.com/v5/trade"),
        (OkxDemo, Service::Private) => Ok("wss://wspap.okx.com/ws/v5/private"),
        (BybitDemo | OkxDemo, Service::Trade) => Err(Error::Unsupported),
    }
}

pub fn rest_origin(env: Environment) -> &'static str {
    match env {
        Environment::BybitDemo => "https://api-demo.bybit.com",
        Environment::BybitTestnet => "https://api-testnet.bybit.com",
        Environment::OkxDemo => "https://openapi.okx.com",
    }
}

/// No forwarded transport errors, response text or request values.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("{self:?}")]
pub enum Error {
    Unsupported,
    Credential,
    Clock,
    Signature,
    InvalidRequest,
    Quota,
    Transport,
    Backpressure,
    Timeout,
    Disconnected,
    Generation,
    Pending,
    Correlation,
    Rejected,
    Protocol,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("{cause} ({transmission:?})")]
pub struct Failure {
    pub cause: Error,
    pub transmission: Transmission,
}

impl From<Error> for Failure {
    fn from(cause: Error) -> Self {
        Self {
            cause,
            transmission: Transmission::NotSent,
        }
    }
}

/// Extrapolate a server-time midpoint using a monotonic clock. For external
/// time sources, supply the bounds of the matching venue's server-time probe.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    environment: Environment,
    midpoint: Instant,
    server_ms: u64,
    uncertainty_ms: u64,
}

impl Clock {
    pub fn from_sample(
        environment: Environment,
        sent: Instant,
        received: Instant,
        server_ms: u64,
    ) -> Result<Self, Error> {
        let rtt = received.checked_duration_since(sent).ok_or(Error::Clock)?;
        if received > Instant::now()
            || rtt > Duration::from_millis(500)
            || !(1..=253402300769999).contains(&server_ms)
        {
            return Err(Error::Clock);
        }
        let sample = Self {
            environment,
            midpoint: sent + rtt / 2,
            server_ms,
            uncertainty_ms: rtt.as_millis() as u64 / 2 + 1,
        };
        sample.timestamp(environment)?;
        Ok(sample)
    }

    pub fn uncertainty_ms(&self) -> u64 {
        self.uncertainty_ms
    }

    /// Require the entire uncertainty interval to fit the native window.
    /// The caller reserves additional delivery time for queued work.
    pub fn validate_rest(
        &self,
        environment: Environment,
        stamp: u64,
        delivery_ms: u64,
    ) -> Result<(), Error> {
        let now = self.timestamp(environment)?;
        let earliest = now.saturating_sub(self.uncertainty_ms);
        let latest = now
            .checked_add(self.uncertainty_ms)
            .and_then(|v| v.checked_add(delivery_ms))
            .ok_or(Error::Clock)?;
        let accepted = match environment {
            Environment::OkxDemo => {
                stamp >= latest.saturating_sub(30_000) && stamp <= earliest + 30_000
            }
            Environment::BybitDemo | Environment::BybitTestnet => {
                stamp >= latest.saturating_sub(5000) && stamp < earliest + 1000
            }
        };
        if accepted { Ok(()) } else { Err(Error::Clock) }
    }

    pub fn timestamp(&self, environment: Environment) -> Result<u64, Error> {
        let age = Instant::now()
            .checked_duration_since(self.midpoint)
            .ok_or(Error::Clock)?;
        if self.environment != environment || age >= Duration::from_secs(30) {
            return Err(Error::Clock);
        }
        Ok(self.server_ms + age.as_millis() as u64)
    }
}

/// One budget per egress IP and venue, shared across accounts. Conservative
/// spacing avoids bursts and keeps per-UID requests below endpoint ceilings.
#[cfg(any(feature = "http", feature = "websocket", feature = "orders"))]
#[derive(Default)]
pub struct Budget {
    #[cfg(feature = "orders")]
    orders: Vec<orders::Charge>,
    #[cfg(feature = "http")]
    rest: Option<Instant>,
    #[cfg(feature = "websocket")]
    connect: Option<Instant>,
    #[cfg(feature = "websocket")]
    active: std::sync::Arc<()>,
}

#[cfg(any(feature = "http", feature = "websocket"))]
fn reserve(slot: &mut Option<Instant>, spacing: Duration) -> Result<(), Error> {
    let now = Instant::now();
    if slot.is_some_and(|until| now < until) {
        return Err(Error::Quota);
    }
    *slot = Some(now + spacing);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use Environment::*;

    #[tokio::test(start_paused = true)]
    async fn clock_sample_bounds_are_monotonic_and_scoped() {
        let sent = Instant::now();
        tokio::time::advance(Duration::from_millis(500)).await;
        let now = Instant::now();
        let clock = Clock::from_sample(BybitDemo, sent, now, 1_700_000_000_000).unwrap();
        assert_eq!(clock.timestamp(BybitDemo), Ok(1_700_000_000_250));
        assert_eq!(clock.uncertainty_ms(), 251);
        assert_eq!(clock.timestamp(BybitTestnet), Err(Error::Clock));
        assert!(Clock::from_sample(BybitDemo, now, sent, 1).is_err());
        assert!(Clock::from_sample(BybitDemo, sent - Duration::from_millis(1), now, 1).is_err());
        tokio::time::advance(Duration::from_millis(29750)).await;
        assert_eq!(clock.timestamp(BybitDemo), Err(Error::Clock));
    }

    #[tokio::test(start_paused = true)]
    async fn receive_windows_reject_skew_and_reserve_delivery_time() {
        let now = Instant::now();
        for (env, early, late) in [(BybitDemo, 4999, 998), (OkxDemo, 29999, 29999)] {
            let time = Clock::from_sample(env, now, now, 100_000).unwrap();
            assert_eq!(time.validate_rest(env, 100_000 - early, 0), Ok(()));
            assert_eq!(
                time.validate_rest(env, 100_000 - early, 1),
                Err(Error::Clock)
            );
            assert_eq!(time.validate_rest(env, 100_000 + late, 0), Ok(()));
            assert_eq!(
                time.validate_rest(env, 100_001 + late, 0),
                Err(Error::Clock)
            );
            assert_eq!(
                time.validate_rest(env, 100_000, u64::MAX),
                Err(Error::Clock)
            );
        }
    }

    #[test]
    fn allowlist_is_exhaustive() {
        assert_eq!(rest_origin(BybitDemo), "https://api-demo.bybit.com");
        assert_eq!(rest_origin(BybitTestnet), "https://api-testnet.bybit.com");
        assert_eq!(rest_origin(OkxDemo), "https://openapi.okx.com");
        assert_eq!(
            websocket_url(BybitDemo, Service::Trade),
            Err(Error::Unsupported)
        );
        assert_eq!(
            websocket_url(OkxDemo, Service::Trade),
            Err(Error::Unsupported)
        );
        assert_eq!(
            websocket_url(BybitTestnet, Service::Trade),
            Ok("wss://stream-testnet.bybit.com/v5/trade")
        );
        assert_eq!(
            websocket_url(BybitDemo, Service::Private),
            Ok("wss://stream-demo.bybit.com/v5/private")
        );
        assert_eq!(
            websocket_url(BybitTestnet, Service::Private),
            Ok("wss://stream-testnet.bybit.com/v5/private")
        );
        assert_eq!(
            websocket_url(OkxDemo, Service::Private),
            Ok("wss://wspap.okx.com/ws/v5/private")
        );
    }
}

#[cfg(feature = "orders")]
pub mod orders;
#[cfg(all(test, any(feature = "http", feature = "websocket")))]
mod sample;
