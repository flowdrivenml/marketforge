//! One public L2 application message per call. Decoder inputs are bound to
//! immutable catalog selections. Preserve transport identity in the caller.
mod json;
mod normalize;
mod sbe;

use marketforge_depth::Sequence;
pub use marketforge_exchanges::{Catalog, Encoding, Exchange, Market};
use marketforge_sdk::depth::Side;
pub use marketforge_subscription::Selection;
use marketforge_subscription::{Bitget, GateIo, Plan};
pub use normalize::*;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unsupported or incompatible depth route")]
    Route,
    #[error("invalid depth message or control")]
    Message,
    #[error("invalid JSON depth body")]
    Json(#[from] serde_json::Error),
    #[error("invalid SBE message")]
    Sbe(#[from] marketforge_subscription::Error),
    #[error("invalid field")]
    Field(#[from] marketforge_numerical::Error),
    #[error("invalid or unrepresentable unit conversion")]
    Conversion,
    #[error("invalid depth coverage")]
    Coverage,
}

type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Snapshot,
    Observation,
    Absolute,
}

/// Keep each scalar token for native consumers. JSON quotes are stripped
/// without changing any digits. Binary exponents come from the shared root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number<'a> {
    Text(&'a str),
    Binary(i64, i8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size<'a> {
    Single(Number<'a>),
    Split {
        organic: Number<'a>,
        rpi: Number<'a>,
    },
    Consolidated {
        total: Number<'a>,
        organic: Number<'a>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Row<'a> {
    pub side: Side,
    pub price: Number<'a>,
    pub quantity: Size<'a>,
    pub count: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timestamp {
    Millis(u64),
    Micros(u64),
}
impl Timestamp {
    pub fn nanos(self) -> i128 {
        // Widen before multiplication. Even u64::MAX * 10^6 fits i128.
        match self {
            Self::Millis(n) => i128::from(n) * 1_000_000,
            Self::Micros(n) => i128::from(n) * 1_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route<'a> {
    pub exchange: Exchange,
    pub market: Market,
    pub name: &'a str,
    pub symbol: &'a str,
    pub product: Option<&'a str>,
    pub depth: Option<u16>,
    pub interval_ms: Option<u32>,
    pub rest: bool,
    pub encoding: Encoding,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BinaryRoot {
    pub template: u16,
    pub price_exponent: i8,
    pub size_exponent: i8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metadata<'a> {
    pub route: Route<'a>,
    pub bytes: &'a [u8],
    pub kind: Kind,
    pub sequence: Sequence,
    pub cross_sequence: Option<u64>,
    pub binary: Option<BinaryRoot>,
    pub checksum: Option<i32>,
    pub engine: Option<Timestamp>,
    pub service: Option<Timestamp>,
    pub max_depth: Option<u64>,
}

#[derive(Debug)]
pub struct Native<'a> {
    pub metadata: Metadata<'a>,
    pub rows: Vec<Row<'a>>,
}

enum Wire {
    Json,
    Bitget(Plan<Bitget, 1>),
    Gate(Plan<GateIo, 1>),
}

pub struct Decoder<'a> {
    route: Route<'a>,
    wire: Wire,
    gate_decimal_sizes: bool,
    channel: String,
    symbol: String,
}

fn valid_symbol(symbol: &str) -> bool {
    !symbol.is_empty()
        && symbol
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
}

fn check(condition: bool) -> Result<()> {
    condition.then_some(()).ok_or(Error::Message)
}

impl<'a> Decoder<'a> {
    /// Resolved identity, including any catalog product defaults.
    pub fn route(&self) -> Route<'a> {
        self.route
    }

    /// Bind one unambiguous transport route. Raw Binance streams without
    /// embedded identity require a known connection/subscription binding.
    pub fn websocket(
        catalog: &Catalog,
        exchange: Exchange,
        market: Market,
        s: Selection<'a>,
    ) -> Result<Self> {
        catalog
            .websocket(exchange, market, s.name, s.encoding, s.depth, s.interval_ms)
            .map_err(|_| Error::Route)?;
        if !matches!(
            s.name,
            "depth"
                | "partialDepth"
                | "rpiDepth"
                | "orderbook"
                | "orderbook.full"
                | "orderbook.rpi"
                | "books"
                | "books1"
                | "books5"
                | "books50"
                | "books-rpi"
                | "rpi-books"
                | "rpi-books1"
                | "rpi-books5"
                | "rpi-books50"
                | "order_book"
                | "order_book_update"
                | "rpi_order_book"
                | "obu"
                | "rpi_obu"
        ) || !valid_symbol(s.symbol)
            || (exchange == Exchange::Binance && s.symbol.bytes().any(|c| c.is_ascii_lowercase()))
            || (s.product.is_some() && exchange != Exchange::Bitget)
        {
            return Err(Error::Route);
        }
        let wire = match (exchange, s.encoding) {
            (_, Encoding::Json) => Wire::Json,
            (Exchange::Bitget, _) => {
                Wire::Bitget(Plan::new(catalog, market, [s], Default::default())?)
            }
            (Exchange::GateIo, _) => {
                Wire::Gate(Plan::new(catalog, market, [s], Default::default())?)
            }
            _ => return Err(Error::Route),
        };
        let product = if exchange == Exchange::Bitget {
            Some(match (market, s.product) {
                (Market::Spot, None | Some("spot")) => "spot",
                (Market::Linear, None | Some("usdt-futures")) => "usdt-futures",
                (Market::Linear, Some("usdc-futures")) => "usdc-futures",
                (Market::Inverse, None | Some("coin-futures")) => "coin-futures",
                _ => return Err(Error::Route),
            })
        } else {
            None
        };
        let mut symbol = s.symbol.to_owned();
        let channel = match exchange {
            Exchange::Binance => {
                let name = if s.name == "partialDepth" {
                    format!("depth{}", s.depth.ok_or(Error::Route)?)
                } else {
                    s.name.into()
                };
                let suffix = match s.interval_ms {
                    Some(ms @ (100 | 500)) => format!("@{ms}ms"),
                    _ => String::new(),
                };
                format!("{}@{name}{suffix}", s.symbol.to_ascii_lowercase())
            }
            Exchange::Bybit if s.name == "orderbook" => {
                format!("orderbook.{}.{}", s.depth.ok_or(Error::Route)?, s.symbol)
            }
            Exchange::Bybit => format!("{}.{}", s.name, s.symbol),
            Exchange::GateIo => {
                if matches!(s.name, "obu" | "rpi_obu") {
                    let prefix = if s.name == "obu" { "ob" } else { "rpi_ob" };
                    symbol = format!("{prefix}.{}.{}", s.symbol, s.depth.ok_or(Error::Route)?);
                }
                format!(
                    "{}.{}",
                    if market == Market::Spot {
                        "spot"
                    } else {
                        "futures"
                    },
                    s.name
                )
            }
            _ => s.name.into(),
        };
        Ok(Self {
            route: Route {
                exchange,
                market,
                name: s.name,
                symbol: s.symbol,
                product,
                depth: s.depth,
                interval_ms: s.interval_ms,
                rest: false,
                encoding: s.encoding,
            },
            wire,
            gate_decimal_sizes: false,
            channel,
            symbol,
        })
    }

    /// The caller checks HTTP success, response completeness and request
    /// identity, including instrument and product where absent from the body.
    pub fn rest(
        catalog: &Catalog,
        exchange: Exchange,
        market: Market,
        name: &'a str,
        symbol: &'a str,
    ) -> Result<Self> {
        catalog
            .rest(exchange, market, name)
            .map_err(|_| Error::Route)?;
        if !valid_symbol(symbol)
            || !matches!(
                name,
                "depth"
                    | "rpiDepth"
                    | "orderbook"
                    | "full_orderbook"
                    | "rpi-orderbook"
                    | "books"
                    | "books-rpi"
                    | "books-full"
                    | "order_book"
            )
        {
            return Err(Error::Route);
        }
        Ok(Self {
            route: Route {
                exchange,
                market,
                name,
                symbol,
                product: None,
                depth: None,
                interval_ms: None,
                rest: true,
                encoding: Encoding::Json,
            },
            wire: Wire::Json,
            gate_decimal_sizes: false,
            channel: String::new(),
            symbol: symbol.into(),
        })
    }

    /// On Gate futures JSON order-book objects require the string sizes
    /// negotiated by X-Gate-Size-Decimal: 1. Integer-mode feeds can truncate
    /// fractional contracts. Other representations are unaffected.
    pub fn require_gate_decimal_sizes(mut self) -> Self {
        self.gate_decimal_sizes = true;
        self
    }

    fn read(
        &self,
        bytes: &'a [u8],
        mut emit: impl FnMut(Row<'a>) -> Result<()>,
    ) -> Result<Metadata<'a>> {
        let mut meta = Metadata {
            route: self.route,
            bytes,
            kind: Kind::Snapshot,
            sequence: Sequence::default(),
            cross_sequence: None,
            binary: None,
            checksum: None,
            engine: None,
            service: None,
            max_depth: None,
        };
        let mut sides = [0_usize; 2];
        let count = |row: Row<'a>| {
            sides[usize::from(row.side == Side::Ask)] += 1;
            emit(row)
        };
        match &self.wire {
            Wire::Json => self.json(&mut meta, count)?,
            Wire::Bitget(plan) => sbe::read(plan, &mut meta, count)?,
            Wire::Gate(plan) => sbe::read(plan, &mut meta, count)?,
        }
        // A depth subscription limits an image per side. One delta can
        // remove old levels and insert their replacements in the same frame.
        if meta.kind != Kind::Absolute
            && let Some(limit) = self.route.depth
        {
            check(sides.into_iter().all(|n| n <= usize::from(limit)))?;
        }
        if meta
            .sequence
            .first
            .zip(meta.sequence.last)
            .is_some_and(|(lo, hi)| lo > hi)
        {
            return Err(Error::Message);
        }
        Ok(meta)
    }

    pub fn decode(&self, bytes: &'a [u8]) -> Result<Native<'a>> {
        let mut rows = Vec::new();
        let metadata = self.read(bytes, |row| {
            rows.push(row);
            Ok(())
        })?;
        Ok(Native { metadata, rows })
    }
}
