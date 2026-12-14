//! Native public trade messages. Bind the exact subscription or request and
//! numeric settings externally. A failed decode publishes no observations.
mod json;
#[cfg(feature = "normalize")]
pub mod normalize;
mod sbe;
pub use json::{Feed, Route, json};
pub use marketforge_exchanges::{Catalog, Market};
use marketforge_subscription::{Exponents, Timestamps};
pub use sbe::{binary, bitget, gate};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid trade JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid subscription or binary frame: {0}")]
    Framing(#[from] marketforge_subscription::Error),
    #[error("unexpected trade identity or envelope")]
    Identity,
    #[error("trade response error")]
    Response,
    #[error("invalid trade field: {0}")]
    Field(&'static str),
    #[error("invalid SBE trade record")]
    Binary,
}

/// Exact original envelope, including auxiliary fields outside the selected
/// projection. Position in trades is the native ordinal.
#[derive(Debug)]
pub struct Projection<'a, T> {
    pub bytes: &'a [u8],
    pub header: Header<'a>,
    pub trades: Vec<T>,
}

pub type Message<'a, P, Q> = Projection<'a, Trade<'a, P, Q>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Header<'a> {
    Json {
        route: Route<'a>,
        /// Native event or server timestamp (E, ts, time_ms or time).
        /// Distinct from a Bitget REST requestTime.
        sent_ms: Option<u64>,
        request_ms: Option<u64>,
    },
    Sbe {
        symbol: &'a str,
        index: usize,
        root: &'a [u8],
        exponents: Exponents,
        timestamps: Timestamps,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Id<'a> {
    Number(u64),
    Text(&'a str),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Time<'a> {
    Millis(u64),
    /// Preserve both fields. Gate futures REST can send the same fractional
    /// seconds value in both fields despite their different names.
    Gate {
        create_time: &'a str,
        create_time_ms: &'a str,
    },
    BitgetMicros(u64),
    GateMicros(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction<'a> {
    BuyerMaker(bool),
    Side(&'a str),
    Bitget { side: u8, rpi: bool },
    SignedSize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group<'a> {
    Individual,
    Binance { first: u64, last: u64 },
    Okx { count: u64, source: Option<&'a str> },
    Gate { range: Option<&'a str> },
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Attributes<'a> {
    pub rpi: Option<bool>,
    pub block: Option<bool>,
    pub source: Option<&'a str>,
    /// Binance aggregate quantity excluding RPI. Keep the native token.
    pub non_rpi_quantity: Option<&'a str>,
}

#[derive(Debug, Clone, Copy)]
pub struct Trade<'a, P, Q> {
    pub id: Id<'a>,
    pub price: P,
    pub size: Q,
    pub time: Time<'a>,
    pub attributes: Attributes<'a>,
    pub direction: Direction<'a>,
    pub group: Group<'a>,
    pub sequence: Option<u64>,
    /// Bitget L / execLinkId or Gate spot id_market when present.
    pub related_id: Option<Id<'a>>,
}
