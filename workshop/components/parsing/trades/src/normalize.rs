//! Stateless trade normalization. The private projection stage retains message
//! atomicity and binds even unlabelled REST rows to their exact request.
use super::*;
pub use marketforge_conversion::{Contract, Denomination};
pub use marketforge_exchanges::Exchange;
use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, FixedPointDecoder, IntegerTickDecoder,
};
use marketforge_sdk::numerical::{DecodeExponent, DecodeNumber};
use marketforge_subscription::{Plan, Venue};
use std::marker::PhantomData;

mod quantity;
pub use quantity::{Converted, Destination, Field, Native, Quantity, Targets};

type Result<T> = std::result::Result<T, Error>;

/// Authoritative instrument information supplied from the same revision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Instrument<'a> {
    pub exchange: Exchange,
    pub symbol: &'a str,
    pub market: Market,
    pub revision: u64,
    pub native: Denomination,
    pub contract: Option<Contract>,
}

fn validate(route: Route<'_>, instrument: Instrument<'_>) -> Result<()> {
    use Denomination::*;
    use Feed::*;
    use Market::*;
    let exchange = match route.feed {
        BinanceTrade | BinanceCombinedTrade if route.market != Spot => return Err(Error::Identity),
        BitgetUsdcTrade if route.market != Linear => return Err(Error::Identity),
        BinanceTrade
        | BinanceAggregate
        | BinanceCombinedTrade
        | BinanceCombinedAggregate
        | BinanceRecent
        | BinanceHistorical
        | BinanceAggregates => Exchange::Binance,
        BybitTrade | BybitRecent => Exchange::Bybit,
        BitgetTrade | BitgetUsdcTrade | BitgetRecent | BitgetHistorical => Exchange::Bitget,
        OkxTrades | OkxAll | OkxRecent | OkxHistorical => Exchange::Okx,
        GateTrades | GateRecent | GateHistorical => Exchange::GateIo,
    };
    let unit = match (exchange, route.market) {
        (_, Spot) => Base,
        (Exchange::Bitget, Inverse) if route.feed == BitgetHistorical => Base,
        (Exchange::GateIo | Exchange::Okx, _) | (Exchange::Binance, Inverse) => Contracts,
        (_, Inverse) => Quote,
        (_, Linear) => Base,
    };
    if route.symbol.is_empty()
        || route.symbol != instrument.symbol
        || exchange != instrument.exchange
        || route.market != instrument.market
        || unit != instrument.native
    {
        return Err(Error::Identity);
    }
    if let Some(c) = instrument.contract
        && (c.amount <= Decimal::ZERO
            || !matches!((route.market, c.unit), (Linear, Base) | (Inverse, Quote)))
    {
        return Err(Error::Field("contract"));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Details<'a> {
    pub id: Id<'a>,
    pub direction: Direction<'a>,
    pub time: Time<'a>,
    pub sequence: Option<u64>,
    pub related_id: Option<Id<'a>>,
    pub attributes: Attributes<'a>,
}

pub trait Metadata<'a>: Copy {
    fn select(value: Details<'a>) -> Self;
}
impl<'a> Metadata<'a> for Details<'a> {
    fn select(value: Details<'a>) -> Self {
        value
    }
}
impl<'a> Metadata<'a> for Id<'a> {
    fn select(value: Details<'a>) -> Self {
        value.id
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sequence(pub Option<u64>);
impl Metadata<'_> for Sequence {
    fn select(value: Details<'_>) -> Self {
        Self(value.sequence)
    }
}
impl Metadata<'_> for () {
    fn select(_: Details<'_>) {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Execution<'a, P, Q, M> {
    pub group: Group<'a>,
    pub side: Side,
    pub event_ns: i128,
    pub price: P,
    pub quantity: Q,
    pub metadata: M,
}

#[derive(Debug, Clone, Copy)]
pub struct Settings<'a, P, Q, M = ()> {
    route: Route<'a>,
    instrument: Instrument<'a>,
    price: P,
    quantity: Q,
    metadata: PhantomData<M>,
}

#[derive(Debug)]
pub struct Batch<'a, P, Q, M, T> {
    settings: Settings<'a, P, Q, M>,
    pub sent_ns: Option<i128>,
    pub request_ns: Option<i128>,
    pub received_ns: Option<i128>,
    frame: Projection<'a, T>,
}

impl<'a, P, Q, M, T> Batch<'a, P, Q, M, T> {
    pub fn settings(&self) -> &Settings<'a, P, Q, M> {
        &self.settings
    }
    pub fn frame(&self) -> &Projection<'a, T> {
        &self.frame
    }
}

type NormalizedRow<'a, P, Q, M> =
    Execution<'a, <P as DecodeNumber>::Output, <Q as Quantity>::Output, M>;
pub type Output<'a, P, Q, M> = Batch<'a, P, Q, M, NormalizedRow<'a, P, Q, M>>;
type NativeRow<'a, P, Q> =
    Trade<'a, <P as DecodeNumber>::Output, <<Q as Quantity>::Input as DecodeNumber>::Output>;
pub type Separated<'a, P, Q, M> = Batch<'a, P, Q, M, NativeRow<'a, P, Q>>;

impl<'a, P: Field, Q: Quantity> Settings<'a, P, Q> {
    pub fn new(
        route: Route<'a>,
        instrument: Instrument<'a>,
        price: P,
        quantity: Q,
    ) -> Result<Self> {
        validate(route, instrument)?;
        quantity.validate(instrument)?;
        Ok(Self {
            route,
            instrument,
            price,
            quantity,
            metadata: PhantomData,
        })
    }
    pub fn detailed(self) -> Settings<'a, P, Q, Details<'a>> {
        self.with_metadata()
    }
    pub fn identities(self) -> Settings<'a, P, Q, Id<'a>> {
        self.with_metadata()
    }
    pub fn sequences(self) -> Settings<'a, P, Q, Sequence> {
        self.with_metadata()
    }
    fn with_metadata<M: Metadata<'a>>(self) -> Settings<'a, P, Q, M> {
        Settings {
            route: self.route,
            instrument: self.instrument,
            price: self.price,
            quantity: self.quantity,
            metadata: PhantomData,
        }
    }
}

fn gate_ns(route: Route<'_>, seconds: &str, millis: &str) -> Result<i128> {
    let parse = |text: &str, scale: usize| -> Result<i128> {
        let (whole, frac) = text.split_once('.').unwrap_or((text, ""));
        let whole = whole.parse::<u64>().map_err(|_| Error::Field("seconds"))?;
        let digits = frac.trim_end_matches('0');
        let pad = scale
            .checked_sub(digits.len())
            .ok_or(Error::Field("precision"))?;
        let part = if digits.is_empty() {
            0
        } else {
            digits
                .parse::<u32>()
                .map_err(|_| Error::Field("fraction"))?
        };
        Ok(i128::from(whole) * 10_i128.pow(scale as u32)
            + i128::from(part) * 10_i128.pow(pad as u32))
    };
    let ns = parse(seconds, 9)?;
    // Only the captured futures GETs repeat a fractional second in both fields.
    if route.market != Market::Spot
        && matches!(route.feed, Feed::GateRecent | Feed::GateHistorical)
        && seconds.contains('.')
        && millis.contains('.')
        && parse(millis, 9)? == ns
    {
        return Ok(ns);
    }
    let from_ms = parse(millis, 6)?;
    let inconsistent = if seconds.contains('.') {
        ns != from_ms
    } else {
        ns / 1_000_000_000 != from_ms / 1_000_000_000
    };
    if inconsistent {
        return Err(Error::Field("inconsistent Gate time"));
    }
    Ok(from_ms)
}

fn millis_ns(ms: u64) -> i128 {
    i128::from(ms) * 1_000_000
}

impl<'a, P: Field, Q: Quantity, M: Metadata<'a>> Settings<'a, P, Q, M> {
    pub fn route(&self) -> Route<'a> {
        self.route
    }
    pub fn instrument(&self) -> Instrument<'a> {
        self.instrument
    }
    pub fn fields(&self) -> (P, Q) {
        (self.price, self.quantity)
    }

    pub(crate) fn project(&self, row: NativeRow<'a, P, Q>) -> Result<NormalizedRow<'a, P, Q, M>> {
        let (negative, quantity) =
            self.quantity
                .normalize(self.instrument, self.price, row.price, row.size)?;
        let side = match row.direction {
            Direction::BuyerMaker(true)
            | Direction::Side("Sell" | "sell")
            | Direction::Bitget { side: 1, .. } => Side::Sell,
            Direction::BuyerMaker(false)
            | Direction::Side("Buy" | "buy")
            | Direction::Bitget { side: 0, .. } => Side::Buy,
            Direction::SignedSize if negative => Side::Sell,
            Direction::SignedSize => Side::Buy,
            _ => return Err(Error::Field("side")),
        };
        let event_ns = match row.time {
            Time::Millis(t) => millis_ns(t),
            Time::BitgetMicros(t) => i128::from(t) * 1000,
            Time::GateMicros(t) => i128::from(t) * 1000,
            Time::Gate {
                create_time,
                create_time_ms,
            } => gate_ns(self.route, create_time, create_time_ms)?,
        };
        Ok(Execution {
            group: row.group,
            side,
            event_ns,
            price: row.price,
            quantity,
            metadata: M::select(Details {
                id: row.id,
                direction: row.direction,
                time: row.time,
                sequence: row.sequence,
                related_id: row.related_id,
                attributes: row.attributes,
            }),
        })
    }

    pub(crate) fn finish<T>(
        &self,
        frame: Projection<'a, T>,
        received_ns: Option<i128>,
    ) -> Result<Batch<'a, P, Q, M, T>> {
        let (sent_ns, request_ns) = match frame.header {
            Header::Json {
                sent_ms,
                request_ms,
                ..
            } => (sent_ms.map(millis_ns), request_ms.map(millis_ns)),
            Header::Sbe {
                symbol,
                root,
                timestamps,
                ..
            } => {
                if symbol != self.route.symbol {
                    return Err(Error::Identity);
                }
                let sent = match (self.route.feed, self.route.market, timestamps) {
                    (Feed::GateTrades, Market::Linear, Timestamps::Gate { time, .. }) => {
                        i128::from(time)
                    }
                    (feed, market, Timestamps::Bitget { sts, .. })
                        if matches!(
                            (feed, market, root.get(10)),
                            (Feed::BitgetTrade, Market::Spot, Some(0))
                                | (Feed::BitgetTrade, Market::Linear, Some(1))
                                | (Feed::BitgetTrade, Market::Inverse, Some(2))
                                | (Feed::BitgetUsdcTrade, Market::Linear, Some(3))
                        ) =>
                    {
                        i128::from(sts)
                    }
                    _ => return Err(Error::Identity),
                };
                (Some(sent * 1000), None)
            }
        };
        Ok(Batch {
            settings: *self,
            sent_ns,
            request_ns,
            received_ns,
            frame,
        })
    }

    pub fn native_json(
        &self,
        bytes: &'a [u8],
        received_ns: Option<i128>,
    ) -> Result<Separated<'a, P, Q, M>> {
        self.finish(
            json(self.route, bytes, &self.price, &self.quantity.input())?,
            received_ns,
        )
    }
    pub fn native_binary<V: Venue, const N: usize>(
        &self,
        plan: &Plan<V, N>,
        bytes: &'a [u8],
        received_ns: Option<i128>,
    ) -> Result<Separated<'a, P, Q, M>> {
        self.finish(
            binary(plan, bytes, &self.price, &self.quantity.input())?,
            received_ns,
        )
    }
    pub fn json(&self, bytes: &'a [u8], received_ns: Option<i128>) -> Result<Output<'a, P, Q, M>> {
        self.finish(
            json::project(
                self.route,
                bytes,
                &self.price,
                &self.quantity.input(),
                |r| self.project(r),
            )?,
            received_ns,
        )
    }
    pub fn binary<V: Venue, const N: usize>(
        &self,
        plan: &Plan<V, N>,
        bytes: &'a [u8],
        received_ns: Option<i128>,
    ) -> Result<Output<'a, P, Q, M>> {
        self.finish(
            sbe::project(plan, bytes, &self.price, &self.quantity.input(), |r| {
                self.project(r)
            })?,
            received_ns,
        )
    }
}

impl<'a, P: Field, Q: Quantity, M: Metadata<'a>> Separated<'a, P, Q, M> {
    pub fn normalize(&self) -> Result<Output<'a, P, Q, M>> {
        let trades = self
            .frame
            .trades
            .iter()
            .map(|r| self.settings.project(*r))
            .collect::<Result<_>>()?;
        self.settings.finish(
            Projection {
                bytes: self.frame.bytes,
                header: self.frame.header,
                trades,
            },
            self.received_ns,
        )
    }
}

/// One protocol control or one complete validated trade message.
#[allow(
    clippy::large_enum_variant,
    reason = "The hot path returns data inline to avoid a per-message heap allocation"
)]
pub enum Packet<'a, P: Field, Q: Quantity> {
    Control(serde_json::Value),
    Data(usize, Output<'a, P, Q, Details<'a>>),
}

/// Bind one fixed set of subscriptions to their respective numeric settings.
/// The caller keeps the plan and settings in the same order for this socket.
pub fn text<'a, V: Venue, P: Field, Q: Quantity, const N: usize>(
    settings: &[Settings<'a, P, Q>; N],
    bytes: &'a [u8],
    received_ns: i128,
) -> Result<Packet<'a, P, Q>> {
    json::inspect::<V, _, _, N>(settings, bytes, received_ns)
}

pub fn binary_selected<'a, V: Venue, P: Field, Q: Quantity, const N: usize>(
    plan: &Plan<V, N>,
    settings: &[Settings<'a, P, Q>; N],
    bytes: &'a [u8],
    received_ns: i128,
) -> Result<Packet<'a, P, Q>> {
    let mut binding = None;
    let frame = sbe::inspect(plan, bytes, |index, row, exponents| {
        let (_, selected, price, size) = binding.get_or_insert_with(|| {
            let selected = settings[index].detailed();
            let (price, quantity) = selected.fields();
            (index, selected, price, quantity.input())
        });
        selected.project(sbe::record(row, exponents, price, size)?)
    })?;
    // Both eligible templates identify one instrument for the whole group.
    let (index, selected, _, _) = binding.ok_or(Error::Binary)?;
    Ok(Packet::Data(
        index,
        selected.finish(frame, Some(received_ns))?,
    ))
}
