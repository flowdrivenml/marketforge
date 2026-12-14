//! Borrowed native observations. Keep the route bound to its capture or
//! connection. Publication occurs only after the entire frame succeeds.
mod json;
mod normalize;
mod sbe;
pub use marketforge_exchanges::{Exchange, Market};
pub use normalize::*;
pub use sbe::BinaryPlan;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unsupported route or instrument mismatch")]
    Route,
    #[error("invalid or empty application message")]
    Message,
    #[error("invalid JSON message")]
    Json(#[from] serde_json::Error),
    #[error("incompatible binary message")]
    Binary(#[from] marketforge_subscription::Error),
    #[error("invalid or inexact financial value")]
    Numeric(#[from] marketforge_numerical::Error),
    #[error("missing or incompatible conversion context")]
    Conversion,
    #[error("missing baseline, stale or out-of-order observation")]
    State,
}
pub type Result<T> = std::result::Result<T, Error>;
fn check(ok: bool) -> Result<()> {
    ok.then_some(()).ok_or(Error::Message)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route<'a> {
    pub exchange: Exchange,
    pub market: Market,
    pub name: &'a str,
    pub symbol: &'a str,
    pub rest: bool,
    pub sbe: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Bid,
    BidSize,
    Ask,
    AskSize,
    Last,
    Open,
    High,
    Low,
    Volume,
    Turnover,
    BaseVolume,
    Change,
    ChangeRatio,
    Mark,
    Index,
    Funding,
    OpenInterest,
    OpenInterestUsd,
    OpenInterestBase,
    IndicativeFunding,
    SettledFunding,
    OrderPrice,
    ExecutionPrice,
    BankruptcyPrice,
    LiquidationPrice,
    LiquidationMark,
    Size,
    PositionSize,
    ExecutedSize,
    LongLiquidations,
    ShortLiquidations,
    SingleOpenInterest,
    SettlementVolume,
    BidRpi,
    AskRpi,
}
impl Field {
    pub const fn mask(self) -> u64 {
        1 << self as u8
    }
}
pub const BBO: u64 =
    Field::Bid.mask() | Field::Ask.mask() | Field::BidSize.mask() | Field::AskSize.mask();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number<'a> {
    Text(&'a str),
    Binary(i64, i8),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value<T> {
    Absent,
    Unchanged,
    Unavailable,
    Number(T),
}
impl<T> Value<T> {
    pub fn try_map<U>(self, f: impl FnOnce(T) -> Result<U>) -> Result<Value<U>> {
        Ok(match self {
            Self::Absent => Value::Absent,
            Self::Unchanged => Value::Unchanged,
            Self::Unavailable => Value::Unavailable,
            Self::Number(v) => Value::Number(f(v)?),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Long,
    Short,
    Net,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reporting {
    LatestPerSymbolPerSecond,
    LargestPerPositionPerSymbolPerSecond,
    AllReported500Ms,
    Bounded,
    PublicOrder,
    IntervalTotals,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    Rolling24h,
    ExplicitMs { start: u64, end: u64 },
}

#[derive(Debug)]
pub struct Frame<'a> {
    pub route: Route<'a>,
    pub bytes: &'a [u8],
    pub rows: Vec<Row<'a>>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Timing {
    pub settlement_ms: Option<u64>,
    pub previous_ms: Option<u64>,
    pub next_ms: Option<u64>,
    pub interval_ms: Option<u64>,
    pub settlement_state: Option<Settlement>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Settlement {
    Settled,
    Processing,
}

#[derive(Debug)]
pub struct Row<'a> {
    pub route: Route<'a>,
    pub symbol: &'a str,
    /// Native event or calculation time, falling back to service time. For
    /// microsecond sources use timestamp_us instead of the coarse ms view.
    pub timestamp_ms: Option<u64>,
    pub observation_ms: Option<u64>,
    pub timestamp_us: Option<u64>,
    pub observation_us: Option<u64>,
    pub sequence: Option<u64>,
    pub cross_sequence: Option<u64>,
    pub patch: bool,
    pub timing: Timing,
    pub window: Option<Window>,
    pub reporting: Option<Reporting>,
    pub side: Option<Side>,
    pub position: Option<Position>,
    has_engine_time: bool,
    selected: u64,
    fields: Vec<(Field, Value<Number<'a>>)>,
}
impl<'a> Row<'a> {
    fn new<const MASK: u64>(route: Route<'a>, symbol: &'a str) -> Result<Self> {
        if symbol.is_empty()
            || !symbol
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            || !(symbol == route.symbol
                || matches!(
                    (route.exchange, route.name, route.symbol),
                    (Exchange::Bitget, "liquidation", "*")
                        | (Exchange::Okx, "liquidation-orders", "SWAP" | "FUTURES")
                        | (Exchange::GateIo, "tickers", "*")
                ))
        {
            return Err(Error::Route);
        }
        Ok(Self {
            route,
            symbol,
            timestamp_ms: None,
            observation_ms: None,
            timestamp_us: None,
            observation_us: None,
            sequence: None,
            cross_sequence: None,
            patch: false,
            timing: Timing::default(),
            window: None,
            reporting: None,
            side: None,
            position: None,
            has_engine_time: false,
            selected: MASK,
            fields: Vec::new(),
        })
    }
    pub fn get(&self, field: Field) -> Value<Number<'a>> {
        self.fields
            .iter()
            .find(|(k, _)| *k == field)
            .map(|(_, v)| *v)
            .unwrap_or(if self.patch {
                Value::Unchanged
            } else {
                Value::Absent
            })
    }
    pub fn fields(&self) -> impl Iterator<Item = (Field, Value<Number<'a>>)> + '_ {
        self.fields.iter().copied()
    }
    pub fn nanos(&self) -> Option<i128> {
        self.timestamp_us
            .map(|t| i128::from(t) * 1000)
            .or_else(|| self.timestamp_ms.map(|t| i128::from(t) * 1_000_000))
    }
}

impl<'a> Route<'a> {
    pub fn decode(self, bytes: &'a [u8]) -> Result<Frame<'a>> {
        let rows = self.project::<{ u64::MAX }, _>(bytes, Ok)?;
        Ok(Frame {
            route: self,
            bytes,
            rows,
        })
    }
    /// Stage the projected output until all records succeed. Keep the transform
    /// pure. Do not publish from inside the transform.
    pub fn project<const MASK: u64, T>(
        self,
        bytes: &'a [u8],
        f: impl Fn(Row<'a>) -> Result<T>,
    ) -> Result<Vec<T>> {
        if self.sbe {
            BinaryPlan::new([self])?.project::<MASK, T>(bytes, f)
        } else {
            json::decode::<MASK, T>(self, bytes, f)
        }
    }
}
