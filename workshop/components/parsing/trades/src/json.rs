//! Typed projections borrow strings and exact numeric tokens. Field aliases
//! are deliberately local to their venue and wire shape.
use super::*;
#[cfg(feature = "normalize")]
mod socket;
use marketforge_sdk::numerical::DecodeNumber;
use serde::Deserialize;
use serde::de::{MapAccess, SeqAccess, Visitor, value::MapAccessDeserializer};
use serde_json::{from_slice, value::RawValue};

// Serde's derived struct decoder also accepts positional arrays. Native
// envelopes, argument objects and each record require named JSON fields.
struct Record<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Record<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct Named<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Named<T> {
            type Value = Record<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<M: MapAccess<'de>>(
                self,
                map: M,
            ) -> std::result::Result<Self::Value, M::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Record)
            }
        }
        d.deserialize_map(Named(std::marker::PhantomData))
    }
}

fn envelope<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T, Error> {
    Ok(from_slice::<Record<T>>(bytes)?.0)
}

fn named<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(d: D) -> Result<T, D::Error> {
    Record::deserialize(d).map(|row| row.0)
}

fn argument<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    named(d).map(Some)
}

#[derive(Deserialize)]
#[serde(transparent, bound(deserialize = "T: Deserialize<'de>"))]
struct Rows<T>(#[serde(deserialize_with = "named_rows")] Vec<T>);

fn page_rows<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<T>>, D::Error> {
    // A REST failure can carry an explicit null instead of a page.
    Option::<Rows<T>>::deserialize(d).map(|rows| rows.map(|r| r.0))
}

#[cfg(feature = "normalize")]
fn records<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<T>>, D::Error> {
    named_rows(d).map(Some)
}

fn named_rows<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Vec<T>, D::Error> {
    struct Rows<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Rows<T> {
        type Value = Vec<T>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("an array of trade objects")
        }
        fn visit_seq<S: SeqAccess<'de>>(self, seq: S) -> std::result::Result<Vec<T>, S::Error> {
            read_rows(seq)
        }
    }
    d.deserialize_seq(Rows(std::marker::PhantomData))
}

fn read_rows<'de, T: Deserialize<'de>, S: SeqAccess<'de>>(
    mut seq: S,
) -> std::result::Result<Vec<T>, S::Error> {
    let mut rows = vec![];
    while let Some(Record(row)) = seq.next_element()? {
        rows.push(row);
    }
    Ok(rows)
}

/// Preserve a present null (notably Binance success) and reject duplicate
/// control keys through the derived struct deserializer.
fn present<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[cfg(feature = "normalize")]
pub(crate) use socket::inspect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feed {
    BinanceTrade,
    BinanceAggregate,
    BinanceCombinedTrade,
    BinanceCombinedAggregate,
    BinanceRecent,
    BinanceHistorical,
    BinanceAggregates,
    BybitTrade,
    BybitRecent,
    BitgetTrade,
    BitgetUsdcTrade,
    BitgetRecent,
    BitgetHistorical,
    OkxTrades,
    OkxAll,
    OkxRecent,
    OkxHistorical,
    GateTrades,
    GateRecent,
    GateHistorical,
}

/// Bind the native symbol and market to the actual request. REST responses
/// without an instrument field inherit that request's symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route<'a> {
    pub feed: Feed,
    pub symbol: &'a str,
    pub market: Market,
}

fn require(condition: bool) -> Result<(), Error> {
    condition.then_some(()).ok_or(Error::Identity)
}

fn integer(token: &str) -> Result<u64, Error> {
    if token.is_empty() || !token.bytes().all(|c| c.is_ascii_digit()) {
        return Err(Error::Field("integer"));
    }
    token.parse().map_err(|_| Error::Field("integer"))
}

fn number<D: DecodeNumber>(
    d: &D,
    token: &str,
    signed: bool,
    key: &'static str,
) -> Result<D::Output, Error> {
    let value = d
        .decode_text(token.as_bytes())
        .map_err(|_| Error::Field(key))?;
    if (!signed && token.starts_with('-'))
        || !token
            .bytes()
            .take_while(|c| !matches!(c, b'e' | b'E'))
            .any(|c| matches!(c, b'1'..=b'9'))
    {
        return Err(Error::Field(key));
    }
    Ok(value)
}

fn side(token: &str) -> Result<Direction<'_>, Error> {
    match token {
        "Buy" | "Sell" | "buy" | "sell" => Ok(Direction::Side(token)),
        _ => Err(Error::Field("side")),
    }
}

fn bitget_flags(value: Option<&str>) -> Result<Attributes<'_>, Error> {
    let rpi = match value {
        Some("YES" | "yes") => Some(true),
        Some("NO" | "no") => Some(false),
        None => None,
        _ => return Err(Error::Field("isRPI")),
    };
    Ok(Attributes {
        rpi,
        ..Default::default()
    })
}

fn text_id(value: &str) -> Result<Id<'_>, Error> {
    if value.is_empty() {
        return Err(Error::Field("id"));
    }
    Ok(Id::Text(value))
}

fn binance_identity(
    route: Route<'_>,
    symbol: Option<&str>,
    pair: Option<&str>,
    market_type: Option<u8>,
) -> Result<(), Error> {
    require(
        symbol.is_none_or(|v| v == route.symbol)
            && pair.is_none_or(|v| route.symbol.split('_').next() == Some(v))
            && market_type.is_none_or(|v| {
                matches!(
                    (route.market, v),
                    (Market::Linear, 1) | (Market::Inverse, 2)
                )
            }),
    )
}

#[derive(Deserialize)]
struct Binance<'a> {
    #[serde(default, deserialize_with = "present")]
    symbol: Option<&'a str>,
    e: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    s: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    st: Option<u8>,
    #[serde(default, deserialize_with = "present")]
    ps: Option<&'a str>,
    #[serde(rename = "E")]
    sent: Option<u64>,
    t: Option<u64>,
    a: Option<u64>,
    f: Option<u64>,
    l: Option<u64>,
    p: &'a str,
    q: &'a str,
    nq: Option<&'a str>,
    m: bool,
    #[serde(rename = "T")]
    time: u64,
    #[serde(
        default,
        alias = "error",
        alias = "code",
        alias = "result",
        alias = "stream",
        alias = "data",
        deserialize_with = "reject_control"
    )]
    _control: (),
}

fn reject_control<'de, D: serde::Deserializer<'de>>(_: D) -> Result<(), D::Error> {
    Err(serde::de::Error::custom("control or incompatible envelope"))
}

#[derive(Deserialize)]
struct Combined<'a> {
    #[serde(default, deserialize_with = "present")]
    s: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    ps: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    st: Option<u8>,
    #[serde(default, deserialize_with = "present")]
    symbol: Option<&'a str>,
    stream: &'a str,
    #[serde(borrow, deserialize_with = "named")]
    data: Binance<'a>,
    #[serde(
        default,
        alias = "error",
        alias = "code",
        alias = "result",
        alias = "e",
        deserialize_with = "reject_control"
    )]
    _control: (),
}

#[derive(Deserialize)]
struct BinanceRest<'a> {
    #[serde(default, deserialize_with = "present")]
    symbol: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    s: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    ps: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    st: Option<u8>,
    #[serde(rename = "baseQty")]
    base: Option<&'a str>,
    #[serde(rename = "quoteQty")]
    quote: Option<&'a str>,
    id: u64,
    price: &'a str,
    qty: &'a str,
    time: u64,
    #[serde(rename = "isBuyerMaker")]
    maker: bool,
    #[serde(rename = "isRPITrade")]
    rpi: Option<bool>,
    #[serde(
        default,
        rename = "a",
        alias = "f",
        alias = "l",
        deserialize_with = "reject_control"
    )]
    _aggregate: (),
}

#[derive(Deserialize)]
struct Bybit<'a> {
    topic: &'a str,
    ts: u64,
    r#type: &'a str,
    #[serde(borrow, deserialize_with = "named_rows")]
    data: Vec<BybitRow<'a>>,
    #[serde(
        default,
        alias = "success",
        alias = "op",
        alias = "retCode",
        deserialize_with = "reject_control"
    )]
    _control: (),
}
#[derive(Deserialize)]
struct BybitRow<'a> {
    #[serde(rename = "RPI")]
    rpi: Option<bool>,
    #[serde(rename = "BT")]
    block: Option<bool>,
    i: &'a str,
    s: &'a str,
    p: &'a str,
    v: &'a str,
    #[serde(rename = "T")]
    time: u64,
    #[serde(rename = "S")]
    side: &'a str,
    seq: Option<u64>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BybitRest<'a> {
    ret_code: i64,
    time: Option<u64>,
    #[serde(borrow, deserialize_with = "named")]
    result: BybitResult<'a>,
}
#[derive(Deserialize)]
struct BybitResult<'a> {
    category: &'a str,
    #[serde(borrow, deserialize_with = "named_rows")]
    list: Vec<BybitFill<'a>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BybitFill<'a> {
    #[serde(rename = "isRPITrade")]
    rpi: Option<bool>,
    is_block_trade: Option<bool>,
    exec_id: &'a str,
    symbol: &'a str,
    side: &'a str,
    time: &'a str,
    price: &'a str,
    size: &'a str,
    seq: Option<&'a str>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BitgetArg<'a> {
    inst_type: &'a str,
    topic: &'a str,
    symbol: &'a str,
}
#[derive(Deserialize)]
struct Bitget<'a> {
    action: &'a str,
    ts: u64,
    #[serde(borrow, deserialize_with = "named")]
    arg: BitgetArg<'a>,
    #[serde(borrow, deserialize_with = "named_rows")]
    data: Vec<BitgetRow<'a>>,
    #[serde(
        default,
        alias = "event",
        alias = "op",
        alias = "code",
        deserialize_with = "reject_control"
    )]
    _control: (),
}
#[derive(Deserialize)]
struct BitgetRow<'a> {
    #[serde(rename = "isRPI")]
    rpi: Option<&'a str>,
    symbol: Option<&'a str>,
    #[serde(rename = "L")]
    link: Option<&'a str>,
    i: &'a str,
    p: &'a str,
    v: &'a str,
    #[serde(rename = "T")]
    time: &'a str,
    #[serde(rename = "S")]
    side: &'a str,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BitgetFill<'a> {
    #[serde(rename = "isRPI")]
    rpi: Option<&'a str>,
    exec_link_id: Option<&'a str>,
    exec_id: Option<&'a str>,
    trade_id: Option<&'a str>,
    symbol: Option<&'a str>,
    price: &'a str,
    size: &'a str,
    side: &'a str,
    ts: &'a str,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OkxArg<'a> {
    channel: &'a str,
    inst_id: &'a str,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OkxRow<'a> {
    source: Option<&'a str>,
    inst_id: &'a str,
    trade_id: &'a str,
    px: &'a str,
    sz: &'a str,
    side: &'a str,
    ts: &'a str,
    count: Option<&'a str>,
    seq_id: Option<u64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct Page<'a, T> {
    code: Option<&'a str>,
    request_time: Option<u64>,
    #[serde(borrow, default, deserialize_with = "argument")]
    arg: Option<OkxArg<'a>>,
    #[serde(default, deserialize_with = "page_rows")]
    data: Option<Vec<T>>,
    #[serde(
        default,
        alias = "event",
        alias = "op",
        deserialize_with = "reject_control"
    )]
    _control: (),
}

#[derive(Deserialize)]
struct Gate<'a, T> {
    channel: &'a str,
    event: &'a str,
    time_ms: u64,
    result: T,
    #[serde(default, alias = "error", deserialize_with = "reject_control")]
    _control: (),
}
impl<'a, T> Gate<'a, T> {
    fn map<U>(self, f: impl FnOnce(T) -> U) -> Gate<'a, U> {
        Gate {
            channel: self.channel,
            event: self.event,
            time_ms: self.time_ms,
            result: f(self.result),
            _control: (),
        }
    }
}

#[derive(Deserialize)]
struct GateRow<'a> {
    #[serde(default, deserialize_with = "present")]
    stock: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    money: Option<&'a str>,
    #[serde(default, deserialize_with = "present")]
    trade_mode: Option<u8>,
    id_market: Option<u64>,
    #[serde(borrow)]
    id: &'a RawValue,
    price: &'a str,
    #[serde(borrow)]
    create_time: &'a RawValue,
    #[serde(borrow)]
    create_time_ms: &'a RawValue,
    currency_pair: Option<&'a str>,
    contract: Option<&'a str>,
    side: Option<&'a str>,
    amount: Option<&'a str>,
    #[serde(borrow)]
    size: Option<&'a RawValue>,
    range: Option<&'a str>,
    sequence_id: Option<&'a str>,
}

fn scalar(token: &RawValue) -> &str {
    let s = token.get();
    s.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(s)
}

fn timestamp(token: &RawValue) -> Result<&str, Error> {
    let s = scalar(token);
    let (a, b) = s.split_once('.').unwrap_or((s, "0"));
    integer(a)?;
    if b.is_empty() || !b.bytes().all(|c| c.is_ascii_digit()) {
        return Err(Error::Field("time"));
    }
    Ok(s)
}

/// Decode one original data message. Dispatch uses the selected route once.
/// REST status, subscription generations and receipt times belong to the caller.
pub fn json<'a, P: DecodeNumber, Q: DecodeNumber>(
    route: Route<'a>,
    bytes: &'a [u8],
    price: &P,
    size: &Q,
) -> Result<Message<'a, P::Output, Q::Output>, Error> {
    project(route, bytes, price, size, Ok)
}

pub(super) fn project<'a, P: DecodeNumber, Q: DecodeNumber, T>(
    route: Route<'a>,
    bytes: &'a [u8],
    price: &P,
    size: &Q,
    map: impl FnMut(Trade<'a, P::Output, Q::Output>) -> Result<T, Error>,
) -> Result<Projection<'a, T>, Error> {
    use Feed::*;
    let wire = match route.feed {
        BinanceTrade | BinanceAggregate => Some(Wire::Binance(envelope(bytes)?)),
        BybitTrade => Some(Wire::Bybit(envelope(bytes)?)),
        BitgetTrade | BitgetUsdcTrade => Some(Wire::Bitget(envelope(bytes)?)),
        OkxTrades | OkxAll | OkxRecent | OkxHistorical => Some(Wire::Okx(envelope(bytes)?)),
        GateTrades if route.market == Market::Spot => {
            let frame: Gate<Record<GateRow>> = envelope(bytes)?;
            Some(Wire::GateSpot(frame.map(|Record(row)| vec![row])))
        }
        GateTrades => {
            let frame: Gate<Rows<GateRow>> = envelope(bytes)?;
            Some(Wire::GateFutures(frame.map(|Rows(rows)| rows)))
        }
        _ => None,
    };
    project_wire(route, bytes, price, size, map, wire)
}

/// The socket path supplies the already parsed envelope and borrowed rows.
/// Direct C02/C03 callers can instead bind the route before deserialization.
enum Wire<'a> {
    Binance(Binance<'a>),
    Bybit(Bybit<'a>),
    Bitget(Bitget<'a>),
    Okx(Page<'a, OkxRow<'a>>),
    GateSpot(Gate<'a, Vec<GateRow<'a>>>),
    GateFutures(Gate<'a, Vec<GateRow<'a>>>),
}

fn project_wire<'a, P: DecodeNumber, Q: DecodeNumber, T>(
    route: Route<'a>,
    bytes: &'a [u8],
    price: &P,
    size: &Q,
    mut map: impl FnMut(Trade<'a, P::Output, Q::Output>) -> Result<T, Error>,
    wire: Option<Wire<'a>>,
) -> Result<Projection<'a, T>, Error> {
    use Feed::*;
    let Route {
        feed,
        symbol,
        market,
    } = route;
    require(!symbol.is_empty())?;
    let mut sent_ms = None;
    let mut request_ms = None;
    let mut trades = Vec::new();
    let mut push = |id, p, q, time, direction, group, sequence, related_id, attributes| {
        trades.push(map(Trade {
            attributes,
            id,
            price: number(price, p, false, "price")?,
            size: number(size, q, direction == Direction::SignedSize, "size")?,
            time,
            direction,
            group,
            sequence,
            related_id,
        })?);
        Ok::<(), Error>(())
    };
    let websocket = matches!(
        feed,
        BinanceTrade
            | BinanceAggregate
            | BinanceCombinedTrade
            | BinanceCombinedAggregate
            | BybitTrade
            | BitgetTrade
            | BitgetUsdcTrade
            | OkxAll
            | OkxTrades
            | GateTrades
    );
    match feed {
        BinanceTrade
        | BinanceCombinedTrade
        | BinanceAggregate
        | BinanceCombinedAggregate
        | BinanceAggregates => {
            let mut add = |r: Binance<'a>| {
                binance_identity(route, r.symbol, r.ps, r.st)?;
                let (id, group) = match (feed, r.t, r.a, r.f, r.l) {
                    (BinanceTrade | BinanceCombinedTrade, Some(t), None, None, None)
                        if market == Market::Spot =>
                    {
                        (t, Group::Individual)
                    }
                    (
                        BinanceAggregate | BinanceCombinedAggregate | BinanceAggregates,
                        None,
                        Some(a),
                        Some(first),
                        Some(last),
                    ) if first <= last => (a, Group::Binance { first, last }),
                    _ => return Err(Error::Field("trade range")),
                };
                push(
                    Id::Number(id),
                    r.p,
                    r.q,
                    Time::Millis(r.time),
                    Direction::BuyerMaker(r.m),
                    group,
                    None,
                    None,
                    Attributes {
                        non_rpi_quantity: r.nq,
                        ..Default::default()
                    },
                )
            };
            if websocket {
                let name = if matches!(feed, BinanceTrade | BinanceCombinedTrade) {
                    "trade"
                } else {
                    "aggTrade"
                };
                let r: Binance = if matches!(feed, BinanceCombinedTrade | BinanceCombinedAggregate)
                {
                    let c: Combined = envelope(bytes)?;
                    let (pair, channel) = c.stream.split_once('@').ok_or(Error::Identity)?;
                    binance_identity(route, c.symbol, c.ps, c.st)?;
                    require(
                        c.s.is_none_or(|id| id == symbol)
                            && pair.eq_ignore_ascii_case(symbol)
                            && channel == name,
                    )?;
                    c.data
                } else if let Some(Wire::Binance(row)) = wire {
                    row
                } else {
                    return Err(Error::Identity);
                };
                require(r.e == Some(name) && r.s == Some(symbol) && r.sent.is_some())?;
                sent_ms = r.sent;
                add(r)?;
            } else {
                for r in from_slice::<Rows<Binance>>(bytes)?.0 {
                    require(r.e.is_none() && r.s.is_none() && r.sent.is_none())?;
                    add(r)?;
                }
            }
        }
        BinanceRecent | BinanceHistorical => {
            for r in from_slice::<Rows<BinanceRest>>(bytes)?.0 {
                binance_identity(route, r.symbol, r.ps, r.st)?;
                require(
                    r.s.is_none_or(|v| v == symbol)
                        && if market == Market::Inverse {
                            r.quote.is_none()
                        } else {
                            r.base.is_none()
                        },
                )?;
                push(
                    Id::Number(r.id),
                    r.price,
                    r.qty,
                    Time::Millis(r.time),
                    Direction::BuyerMaker(r.maker),
                    Group::Individual,
                    None,
                    None,
                    Attributes {
                        rpi: r.rpi,
                        ..Default::default()
                    },
                )?;
            }
        }
        BybitTrade => {
            let Some(Wire::Bybit(f)) = wire else {
                return Err(Error::Identity);
            };
            require(
                f.topic.strip_prefix("publicTrade.") == Some(symbol) && f.r#type == "snapshot",
            )?;
            sent_ms = Some(f.ts);
            for r in f.data {
                require(r.s == symbol)?;
                push(
                    text_id(r.i)?,
                    r.p,
                    r.v,
                    Time::Millis(r.time),
                    side(r.side)?,
                    Group::Individual,
                    r.seq,
                    None,
                    Attributes {
                        rpi: r.rpi,
                        block: r.block,
                        ..Default::default()
                    },
                )?;
            }
        }
        BybitRecent => {
            let f: BybitRest = envelope(bytes)?;
            if f.ret_code != 0 {
                return Err(Error::Response);
            }
            sent_ms = f.time;
            require(matches!(
                (market, f.result.category),
                (Market::Spot, "spot") | (Market::Linear, "linear") | (Market::Inverse, "inverse")
            ))?;
            for r in f.result.list {
                require(r.symbol == symbol)?;
                push(
                    text_id(r.exec_id)?,
                    r.price,
                    r.size,
                    Time::Millis(integer(r.time)?),
                    side(r.side)?,
                    Group::Individual,
                    r.seq.map(integer).transpose()?,
                    None,
                    Attributes {
                        rpi: r.rpi,
                        block: r.is_block_trade,
                        ..Default::default()
                    },
                )?;
            }
        }
        BitgetTrade | BitgetUsdcTrade => {
            let Some(Wire::Bitget(f)) = wire else {
                return Err(Error::Identity);
            };
            require(
                f.action == "update"
                    && f.arg.topic == "publicTrade"
                    && f.arg.symbol == symbol
                    && matches!(
                        (feed, market, f.arg.inst_type),
                        (BitgetTrade, Market::Spot, "spot")
                            | (BitgetTrade, Market::Linear, "usdt-futures")
                            | (BitgetUsdcTrade, Market::Linear, "usdc-futures")
                            | (BitgetTrade, Market::Inverse, "coin-futures")
                    ),
            )?;
            sent_ms = Some(f.ts);
            for r in f.data {
                require(r.symbol.is_none_or(|s| s == symbol))?;
                push(
                    text_id(r.i)?,
                    r.p,
                    r.v,
                    Time::Millis(integer(r.time)?),
                    side(r.side)?,
                    Group::Individual,
                    None,
                    r.link.map(text_id).transpose()?,
                    bitget_flags(r.rpi)?,
                )?;
            }
        }
        BitgetRecent | BitgetHistorical => {
            let f: Page<BitgetFill> = envelope(bytes)?;
            if f.code != Some("00000") {
                return Err(Error::Response);
            }
            request_ms = f.request_time;
            require(f.arg.is_none())?;
            for r in f.data.ok_or(Error::Response)? {
                let id = match (feed, r.exec_id, r.trade_id) {
                    (BitgetRecent, Some(i), None) if r.symbol.is_none_or(|s| s == symbol) => i,
                    (BitgetHistorical, None, Some(i)) if r.symbol == Some(symbol) => i,
                    _ => return Err(Error::Identity),
                };
                push(
                    text_id(id)?,
                    r.price,
                    r.size,
                    Time::Millis(integer(r.ts)?),
                    side(r.side)?,
                    Group::Individual,
                    None,
                    r.exec_link_id.map(text_id).transpose()?,
                    bitget_flags(r.rpi)?,
                )?;
            }
        }
        OkxTrades | OkxAll | OkxRecent | OkxHistorical => {
            let Some(Wire::Okx(f)) = wire else {
                return Err(Error::Identity);
            };
            if websocket {
                let arg = f.arg.ok_or(Error::Identity)?;
                require(
                    f.code.is_none()
                        && arg.inst_id == symbol
                        && arg.channel
                            == if feed == OkxAll {
                                "trades-all"
                            } else {
                                "trades"
                            },
                )?;
            } else if f.code != Some("0") || f.arg.is_some() {
                return Err(Error::Response);
            }
            for r in f.data.ok_or(Error::Response)? {
                require(r.inst_id == symbol)?;
                let group = match (feed, r.count) {
                    (OkxTrades, Some(n)) => {
                        let count = integer(n)?;
                        require(count > 0)?;
                        Group::Okx {
                            count,
                            source: r.source,
                        }
                    }
                    (OkxTrades, None) | (_, Some(_)) => return Err(Error::Field("count")),
                    _ => Group::Individual,
                };
                push(
                    text_id(r.trade_id)?,
                    r.px,
                    r.sz,
                    Time::Millis(integer(r.ts)?),
                    side(r.side)?,
                    group,
                    r.seq_id,
                    None,
                    Attributes {
                        source: r.source,
                        ..Default::default()
                    },
                )?;
            }
        }
        GateTrades | GateRecent | GateHistorical => {
            let rows = if !websocket {
                from_slice::<Rows<GateRow>>(bytes)?.0
            } else if market == Market::Spot {
                let Some(Wire::GateSpot(f)) = wire else {
                    return Err(Error::Identity);
                };
                require(f.channel == "spot.trades" && f.event == "update")?;
                sent_ms = Some(f.time_ms);
                f.result
            } else {
                let Some(Wire::GateFutures(f)) = wire else {
                    return Err(Error::Identity);
                };
                require(f.channel == "futures.trades" && matches!(f.event, "update" | "all"))?;
                sent_ms = Some(f.time_ms);
                f.result
            };
            for r in rows {
                if let Some(range) = r.range {
                    let (first, last) = range.split_once('-').ok_or(Error::Field("range"))?;
                    require(market == Market::Spot && integer(first)? <= integer(last)?)?;
                }
                let (q, direction, group) = if market == Market::Spot {
                    // Only ordinary executions have the pair's base/quote units.
                    require(r.trade_mode.unwrap_or(0) == 0)?;
                    if r.stock.is_some() || r.money.is_some() {
                        let (base, quote) = symbol.rsplit_once('_').ok_or(Error::Identity)?;
                        require(
                            !base.is_empty()
                                && !quote.is_empty()
                                && r.stock.is_none_or(|v| v == base)
                                && r.money.is_none_or(|v| v == quote),
                        )?;
                    }
                    require(
                        r.currency_pair == Some(symbol) && r.contract.is_none() && r.size.is_none(),
                    )?;
                    (
                        r.amount.ok_or(Error::Field("amount"))?,
                        side(r.side.ok_or(Error::Field("side"))?)?,
                        Group::Gate { range: r.range },
                    )
                } else {
                    require(
                        r.contract == Some(symbol)
                            && r.currency_pair.is_none()
                            && r.amount.is_none()
                            && r.side.is_none(),
                    )?;
                    (
                        scalar(r.size.ok_or(Error::Field("size"))?),
                        Direction::SignedSize,
                        Group::Individual,
                    )
                };
                let time = Time::Gate {
                    create_time: timestamp(r.create_time)?,
                    create_time_ms: timestamp(r.create_time_ms)?,
                };
                let id = if r.id.get().starts_with('"') {
                    // RawValue retains escapes. Borrow only a literal string so
                    // two spellings cannot enter identity history separately.
                    let id = scalar(r.id);
                    require(!id.contains('\\'))?;
                    text_id(id)?
                } else {
                    Id::Number(integer(r.id.get())?)
                };
                push(
                    id,
                    r.price,
                    q,
                    time,
                    direction,
                    group,
                    r.sequence_id.map(integer).transpose()?,
                    r.id_market.map(Id::Number),
                    Attributes::default(),
                )?;
            }
        }
    }
    require(!websocket || !trades.is_empty())?;
    Ok(Projection {
        bytes,
        header: Header::Json {
            route,
            sent_ms,
            request_ms,
        },
        trades,
    })
}
