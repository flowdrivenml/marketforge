//! Fixed, experimental public subscriptions for one physical WebSocket.
//! See the component README for integration, deadlines and evidence limits.
mod classify;
mod control;
mod sbe;
pub use classify::{Frame, Hit, JsonHeader, Metadata};
pub use control::State;
use marketforge_exchanges::{Catalog, Encoding, Exchange, Market, Subscription};
pub use sbe::{Exponents, Timestamps};
use serde_json::{Value, json};
use std::{marker::PhantomData, time::Duration};

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
    #[error("unsupported or incompatible profile")]
    Profile,
    #[error("missing or unsafe native identity")]
    Instrument,
    #[error("duplicate or indistinguishable subscription")]
    Ambiguous,
    #[error("invalid configuration or subscription limit exceeded")]
    Limit,
    #[error("non-monotonic connection clock")]
    Clock,
    #[error("invalid subscription state or request index")]
    State,
    #[error("unmatched or obsolete confirmation")]
    Correlation,
    #[error("malformed protocol message")]
    Malformed,
    #[error("unexpected data identity or control")]
    Unexpected,
    #[error("incompatible wire encoding, schema or template")]
    Encoding,
}

pub trait Venue {
    const EXCHANGE: Exchange;
}
pub struct Binance;
pub struct Bybit;
pub struct Bitget;
pub struct Okx;
pub struct GateIo;
impl Venue for Binance {
    const EXCHANGE: Exchange = Exchange::Binance;
}
impl Venue for Bybit {
    const EXCHANGE: Exchange = Exchange::Bybit;
}
impl Venue for Bitget {
    const EXCHANGE: Exchange = Exchange::Bitget;
}
impl Venue for Okx {
    const EXCHANGE: Exchange = Exchange::Okx;
}
impl Venue for GateIo {
    const EXCHANGE: Exchange = Exchange::GateIo;
}

/// Exact catalog key plus the caller's native instrument. Use SWAP or FUTURES
/// as the subscription scope for OKX liquidation-orders. For Bitget liquidation
/// use "*" to select an entire product without sending a symbol.
#[derive(Clone, Copy, Debug)]
pub struct Selection<'a> {
    pub name: &'a str,
    pub symbol: &'a str,
    pub depth: Option<u16>,
    pub interval_ms: Option<u32>,
    pub encoding: Encoding,
    /// Optional explicit Bitget product (defaults to USDT for linear).
    pub product: Option<&'a str>,
}
impl<'a> Selection<'a> {
    pub fn new(name: &'a str, symbol: &'a str) -> Self {
        Self {
            name,
            symbol,
            depth: None,
            interval_ms: None,
            encoding: Encoding::Json,
            product: None,
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub ack_timeout: Duration,
    pub max_batch: usize,
    pub max_subscriptions: usize,
    pub max_bytes: usize,
    /// Binance only. One raw URL or a combined stream URL.
    pub url: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            ack_timeout: Duration::from_secs(10),
            max_batch: 10,
            max_subscriptions: 1024,
            max_bytes: 64 * 1024,
            url: false,
        }
    }
}
struct Binding {
    symbol: String,
    name: &'static str,
    key: String,
    argument: Value,
    depth: Option<u16>,
    template: Option<u16>,
    product: Option<u8>,
}
struct Request {
    indices: std::ops::Range<usize>,
    wire: String,
}
/// The venue and number of bindings are static. Only initialization consults
/// the catalog. Requests and confirmations are separate from data inspection.
pub struct Plan<V, const N: usize> {
    venue: PhantomData<V>,
    market: Market,
    endpoint: String,
    encoding: Encoding,
    config: Config,
    bindings: Box<[Binding; N]>,
    requests: Vec<Request>,
    generation: u64,
    last_time: Duration,
    states: [State; N],
}
impl<V: Venue, const N: usize> Plan<V, N> {
    pub fn new(
        catalog: &Catalog,
        market: Market,
        selections: [Selection<'_>; N],
        config: Config,
    ) -> Result<Self, Error> {
        if N == 0
            || N > config.max_subscriptions
            || config.max_batch == 0
            || config.ack_timeout.is_zero()
            || (config.url && V::EXCHANGE != Exchange::Binance)
        {
            return Err(Error::Limit);
        }
        let encoding = selections[0].encoding;
        let mut endpoint = String::new();
        let mut bindings: Vec<Binding> = Vec::with_capacity(N);
        let mut batch = config.max_batch;
        let mut cap = config.max_bytes;
        let mut chars = 0;
        for s in selections {
            let route = catalog
                .websocket(
                    V::EXCHANGE,
                    market,
                    s.name,
                    s.encoding,
                    s.depth,
                    s.interval_ms,
                )
                .map_err(|_| Error::Profile)?;
            if bindings.is_empty() {
                endpoint = route.endpoint.url.into();
            }
            if encoding != s.encoding || endpoint != route.endpoint.url {
                return Err(Error::Profile);
            }
            let family = route.endpoint.protocol.subscription;
            let limits = family.limits(market);
            if limits.subscriptions.is_some_and(|max| N > max) {
                return Err(Error::Limit);
            }
            batch = batch.min(limits.batch.unwrap_or(N));
            cap = cap.min(limits.request_bytes.unwrap_or(cap));
            let b = Binding::new(s, route.feed.name, route.feed.template_id, market, family)?;
            chars += b.key.len();
            if limits.argument_chars.is_some_and(|limit| chars > limit) {
                return Err(Error::Limit);
            }
            if bindings
                .iter()
                .any(|old| old.conflicts(&b, V::EXCHANGE, config.url && N > 1, market))
            {
                return Err(Error::Ambiguous);
            }
            bindings.push(b);
        }
        let mut requests = vec![];
        if config.url {
            let streams = bindings
                .iter()
                .map(|b| b.key.as_str())
                .collect::<Vec<_>>()
                .join("/");
            endpoint.push_str(if N == 1 { "/ws/" } else { "/stream?streams=" });
            endpoint.push_str(&streams);
            if endpoint.len() > cap {
                return Err(Error::Limit);
            }
        } else {
            if V::EXCHANGE == Exchange::Binance {
                endpoint.push_str("/ws")
            }
            // Gate payloads are channel-specific positional arguments.
            if V::EXCHANGE == Exchange::GateIo {
                batch = 1
            }
            for start in (0..N).step_by(batch) {
                let indices = start..(start + batch).min(N);
                let first = &bindings[start];
                let args: Vec<_> = bindings[indices.clone()]
                    .iter()
                    .map(|b| &b.argument)
                    .collect();
                let id = requests.len() + 1;
                let request = match V::EXCHANGE {
                    Exchange::Binance => json!({"method":"SUBSCRIBE","params":args,"id":id}),
                    Exchange::Bybit => {
                        json!({"op":"subscribe","args":args,"req_id":id.to_string()})
                    }
                    Exchange::Bitget => json!({"op":"subscribe","args":args}),
                    Exchange::Okx => json!({"op":"subscribe","args":args,"id":id.to_string()}),
                    Exchange::GateIo => first.gate_request(id, u64::MAX),
                };
                let wire = request.to_string();
                if wire.len() > cap {
                    return Err(Error::Limit);
                }
                requests.push(Request { wire, indices });
            }
        }
        Ok(Self {
            venue: PhantomData,
            market,
            config,
            endpoint,
            encoding,
            bindings: bindings
                .into_boxed_slice()
                .try_into()
                .map_err(|_| Error::Profile)?,
            requests,
            generation: 0,
            last_time: Duration::ZERO,
            states: [State::Idle; N],
        })
    }
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
    pub fn request_count(&self) -> usize {
        self.requests.len()
    }
}

impl Binding {
    fn new(
        s: Selection<'_>,
        name: &'static str,
        template: Option<u16>,
        market: Market,
        family: Subscription,
    ) -> Result<Self, Error> {
        let symbol = s.symbol;
        let product_wide =
            family == Subscription::Product && name == "liquidation" && symbol == "*";
        if symbol.is_empty()
            || (family == Subscription::Stream && symbol.bytes().any(|b| b.is_ascii_lowercase()))
            || !product_wide
                && !symbol
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            || (s.product.is_some() && family != Subscription::Product)
        {
            return Err(Error::Instrument);
        }
        let mut product = None;
        let (key, argument) = match family {
            Subscription::Stream => {
                let mut key = format!("{}@", symbol.to_ascii_lowercase());
                match name {
                    "partialDepth" => {
                        key.push_str(&format!("depth{}", s.depth.ok_or(Error::Profile)?))
                    }
                    _ => key.push_str(name),
                }
                match (name, s.interval_ms) {
                    ("markPrice", Some(1000)) => key.push_str("@1s"),
                    ("depth" | "partialDepth" | "rpiDepth", Some(ms @ (100 | 500))) => {
                        key.push_str(&format!("@{ms}ms"))
                    }
                    _ => (),
                }
                (key.clone(), Value::String(key))
            }
            Subscription::Topic => {
                let key = if name == "orderbook" {
                    format!("orderbook.{}.{symbol}", s.depth.ok_or(Error::Profile)?)
                } else {
                    format!("{name}.{symbol}")
                };
                (key.clone(), Value::String(key))
            }
            Subscription::Product => {
                let (kind, id) = match (market, s.product) {
                    (Market::Spot, None | Some("spot")) => ("spot", 0),
                    (Market::Linear, None | Some("usdt-futures")) => ("usdt-futures", 1),
                    (Market::Linear, Some("usdc-futures")) => ("usdc-futures", 3),
                    (Market::Inverse, None | Some("coin-futures")) => ("coin-futures", 2),
                    _ => return Err(Error::Profile),
                };
                product = Some(id);
                let arg = if product_wide {
                    json!({"instType":kind,"topic":name})
                } else {
                    json!({"instType":kind,"topic":name,"symbol":symbol})
                };
                (name.into(), arg)
            }
            Subscription::Channel => {
                if name == "liquidation-orders" {
                    if !matches!(symbol, "SWAP" | "FUTURES") {
                        return Err(Error::Instrument);
                    }
                    (name.into(), json!({"channel":name,"instType":symbol}))
                } else {
                    if name == "funding-rate" && !symbol.ends_with("-SWAP") {
                        return Err(Error::Instrument);
                    }
                    (name.into(), json!({"channel":name,"instId":symbol}))
                }
            }
            Subscription::Event => {
                let scope = if market == Market::Spot {
                    "spot"
                } else {
                    "futures"
                };
                (format!("{scope}.{name}"), gate_payload(s, market)?)
            }
        };
        Ok(Self {
            name,
            symbol: symbol.into(),
            key,
            argument,
            depth: s.depth,
            template,
            product,
        })
    }

    fn gate_request(&self, id: usize, seconds: u64) -> Value {
        json!({"event":"subscribe","channel":self.key,"payload":self.argument,"id":id,"time":seconds})
    }

    fn conflicts(&self, b: &Self, exchange: Exchange, combined: bool, market: Market) -> bool {
        if exchange == Exchange::Binance {
            if self.key == b.key {
                return true;
            }
            if combined {
                return false;
            }
            // A raw spot partial snapshot has no symbol. Futures partial and
            // differential books carry the same depthUpdate event.
            if market == Market::Spot && self.name == "partialDepth" && b.name == "partialDepth" {
                return true;
            }
            return self.symbol.eq_ignore_ascii_case(&b.symbol)
                && self.binance_event() == b.binance_event();
        }
        self.key == b.key
            && self.product == b.product
            && (self.symbol == b.symbol || self.name == "liquidation")
    }
    fn binance_event(&self) -> &str {
        match self.name {
            "partialDepth" | "depth" | "rpiDepth" => "depthUpdate",
            "ticker" => "24hrTicker",
            "miniTicker" => "24hrMiniTicker",
            "markPrice" => "markPriceUpdate",
            _ => self.name,
        }
    }
}

fn gate_payload(s: Selection<'_>, market: Market) -> Result<Value, Error> {
    let symbol = s.symbol;
    let spot = market == Market::Spot;
    let level = || s.depth.map(|v| v.to_string()).ok_or(Error::Profile);
    let ms = || {
        s.interval_ms
            .map(|v| format!("{v}ms"))
            .ok_or(Error::Profile)
    };
    Ok(match s.name {
        "order_book" | "rpi_order_book" => {
            json!([symbol, level()?, if spot { ms()? } else { "0".into() }])
        }
        "order_book_update" if spot => json!([symbol, ms()?]),
        "order_book_update" => json!([symbol, ms()?, level()?]),
        "obu" | "rpi_obu" => json!([format!(
            "{}.{symbol}.{}",
            if s.name == "obu" { "ob" } else { "rpi_ob" },
            level()?
        )]),
        "contract_stats" => {
            let minutes = s.interval_ms.ok_or(Error::Profile)? / 60000;
            let interval = match minutes {
                1 | 5 | 15 | 30 => format!("{minutes}m"),
                60 | 240 | 480 => format!("{}h", minutes / 60),
                _ => format!("{}d", minutes / 1440),
            };
            json!([symbol, interval])
        }
        _ => json!([symbol]),
    })
}
