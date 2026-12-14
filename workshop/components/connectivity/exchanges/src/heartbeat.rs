//! Public endpoint heartbeat requirements apply independently of feed encoding.
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeartbeatRule {
    BinanceSpot,
    BinanceFutures,
    Bybit,
    Bitget,
    Okx,
    GateSpot,
    GateFutures,
}

impl HeartbeatRule {
    /// Documented WebSocket server Ping cadence and response limit where specified.
    /// Automatic protocol replies belong to the transport.
    pub fn server_ping(self) -> Option<(Duration, Duration)> {
        let (period, timeout) = match self {
            Self::BinanceSpot => (20, 60),
            Self::BinanceFutures => (180, 600),
            _ => return None,
        };
        Some((Duration::from_secs(period), Duration::from_secs(timeout)))
    }

    /// The public client either relies on transport controls alone or enables
    /// optional channel probes. Other endpoints use an application heartbeat.
    pub fn allows_disabled(self) -> bool {
        matches!(
            self,
            Self::BinanceSpot | Self::BinanceFutures | Self::GateSpot | Self::GateFutures
        )
    }
}
