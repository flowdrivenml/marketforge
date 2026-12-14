use super::*;
use Field::*;
pub use marketforge_conversion::{Contract, Denomination};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain, Error as Numeric};
use marketforge_sdk::numerical::DecodeExponent;

pub trait Decoder: DecodeExponent<Error = Numeric> {}
impl<T: DecodeExponent<Error = Numeric>> Decoder for T {}

impl Number<'_> {
    pub fn decode<D: Decoder>(self, d: &D) -> Result<D::Output> {
        Ok(match self {
            Self::Text(s) => d.decode_text(s.as_bytes())?,
            Self::Binary(n, e) => d.decode_exponent(n, e)?,
        })
    }
    fn percent<D: Decoder>(self, d: &D) -> Result<D::Output> {
        // Move the exponent, never divide or round the coefficient.
        let text = match self {
            Self::Binary(n, e) => format!("{n}e{}", i16::from(e) - 2),
            Self::Text(s) => {
                let (base, e) = match s.split_once(['e', 'E']) {
                    Some((base, e)) => (base, e.parse::<i32>().map_err(|_| Numeric::Overflow)?),
                    None => (s, 0),
                };
                format!("{base}e{}", e.checked_sub(2).ok_or(Numeric::Overflow)?)
            }
        };
        Ok(d.decode_text(text.as_bytes())?)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Instrument<'a> {
    pub exchange: Exchange,
    pub market: Market,
    pub symbol: &'a str,
    pub revision: u64,
    pub contract: Option<Contract>,
}

impl Instrument<'_> {
    /// Validate optional terms against the resolved instrument, including
    /// on subscriptions spanning both linear and inverse instruments.
    pub fn valid_contract(&self) -> bool {
        self.contract.is_none_or(|c| {
            c.amount > Decimal::ZERO
                && matches!(
                    (self.market, c.unit),
                    (Market::Linear, Denomination::Base) | (Market::Inverse, Denomination::Quote)
                )
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReferenceKind {
    Mark,
    Index,
}
#[derive(Clone, Copy, Debug)]
pub struct Reference<T> {
    pub kind: ReferenceKind,
    pub price: T,
    pub timestamp_ns: Option<i128>,
}
#[derive(Clone, Copy, Debug)]
pub struct Price<'a> {
    pub instrument: Instrument<'a>,
    pub reference: Reference<Decimal>,
    pub max_age_ns: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bbo<P, Q> {
    pub bid: Value<P>,
    pub ask: Value<P>,
    pub bid_size: Value<Q>,
    pub ask_size: Value<Q>,
    pub unit: Denomination,
    pub timestamp_ns: Option<i128>,
}
#[derive(Clone, Copy, Debug)]
pub struct Liquidation<'a, P, Q> {
    pub symbol: &'a str,
    pub observation_ns: Option<i128>,
    pub kind: Field,
    pub price: P,
    pub quantity: Q,
    pub quantity_field: Field,
    pub unit: Denomination,
    pub timestamp_ns: i128,
    pub reporting: Reporting,
    pub order_side: Option<Side>,
    pub position: Option<Position>,
}
#[derive(Clone, Copy, Debug)]
pub struct Exposure<Q> {
    pub value: Value<Q>,
    pub unit: Denomination,
    pub timestamp_ns: Option<i128>,
    pub single_side: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateKind {
    Current,
    Predicted,
    Settled,
    Processing,
}
#[derive(Clone, Copy, Debug)]
pub struct Rate<R> {
    pub value: Value<R>,
    pub kind: RateKind,
    pub settlement_ms: Option<u64>,
    pub interval_ms: Option<u64>,
    pub timestamp_ns: Option<i128>,
}
#[derive(Clone, Copy, Debug)]
pub struct Ticker<T, const N: usize> {
    pub values: [(Field, Value<T>); N],
    pub timestamp_ns: Option<i128>,
    pub window: Option<Window>,
    pub patch: bool,
}
impl<'a> Row<'a> {
    /// Ratio outputs are dimensionless. Native access keeps percentage tokens unchanged.
    pub fn normalize<D: Decoder>(&self, field: Field, d: &D) -> Result<Value<D::Output>> {
        check(self.selected & field.mask() != 0)?;
        self.get(field).try_map(|n| {
            if field == ChangeRatio
                && matches!(self.route.exchange, Exchange::GateIo | Exchange::Binance)
            {
                n.percent(d)
            } else {
                n.decode(d)
            }
        })
    }
    pub fn unit(&self, field: Field) -> Option<Denomination> {
        use Denomination::*;
        use Exchange::*;
        let r = self.route;
        let inverse = r.market == Market::Inverse;
        let spot = r.market == Market::Spot;
        Some(match field {
            BaseVolume | OpenInterestBase => Base,
            OpenInterestUsd | SettlementVolume => Native,
            Turnover => match r.exchange {
                Okx if !spot => Base,
                Bybit | Binance if inverse => Base,
                _ => Quote,
            },
            Volume if r.exchange == Bitget => Base,
            Size if r.exchange == Bitget => Quote,
            OpenInterest if r.exchange == Bitget => Native,
            Size | PositionSize | ExecutedSize | OpenInterest | SingleOpenInterest | Volume
            | BidSize | AskSize | BidRpi | AskRpi | LongLiquidations | ShortLiquidations => {
                if spot {
                    Base
                } else {
                    match r.exchange {
                        GateIo | Okx => Contracts,
                        Binance if inverse => Contracts,
                        Bybit | Bitget if inverse => Quote,
                        _ => Base,
                    }
                }
            }
            _ => return None,
        })
    }
    /// A native selection needs no conversion context. The caller binds the
    /// route to its instrument revision at subscription or request time.
    pub fn quantity<D: Decoder>(
        &self,
        field: Field,
        target: Denomination,
        instrument: Instrument<'_>,
        price: Option<Price<'_>>,
        d: &D,
    ) -> Result<Value<D::Output>> {
        let from = self.unit(field).ok_or(Error::Conversion)?;
        if instrument.exchange != self.route.exchange
            || instrument.symbol != self.symbol
            || instrument.market != self.route.market
            || !instrument.valid_contract()
            || (instrument.market == Market::Spot && target == Denomination::Contracts)
        {
            return Err(Error::Conversion);
        }
        if target == Denomination::Native || from == target {
            return self.normalize(field, d);
        }
        // An OKX instType subscription can span both linear and inverse
        // contracts. The connection profile cannot identify contract type.
        if self.route.name == "liquidation-orders" {
            return Err(Error::Conversion);
        }
        marketforge_conversion::validate(from, target, instrument.contract)
            .map_err(|_| Error::Conversion)?;
        let price = price
            .map(|p| {
                let age = self
                    .nanos()
                    .and_then(|now| now.checked_sub(p.reference.timestamp_ns?))
                    .ok_or(Error::Conversion)?;
                if instrument != p.instrument
                    || !(0..=i128::from(p.max_age_ns)).contains(&age)
                    || p.reference.price <= Decimal::ZERO
                {
                    return Err(Error::Conversion);
                }
                Ok(p.reference.price)
            })
            .transpose()?;
        check(self.selected & field.mask() != 0)?;
        self.get(field).try_map(|n| {
            let amount = n.decode(&DecimalDecoder::new(Domain::Signed))?;
            let signed = amount < Decimal::ZERO;
            let mut text = marketforge_conversion::convert(
                amount.abs(),
                from,
                target,
                price,
                instrument.contract,
            )
            .map_err(|_| Error::Conversion)?;
            if signed {
                text.insert(0, '-')
            }
            Ok(d.decode_text(text.as_bytes())?)
        })
    }
    pub fn reference<D: Decoder>(
        &self,
        kind: ReferenceKind,
        d: &D,
    ) -> Result<Reference<Value<D::Output>>> {
        let field = match kind {
            ReferenceKind::Mark => Mark,
            ReferenceKind::Index => Index,
        };
        Ok(Reference {
            kind,
            price: self.normalize(field, d)?,
            timestamp_ns: self.nanos(),
        })
    }
    pub fn exposure<D: Decoder>(&self, field: Field, d: &D) -> Result<Exposure<D::Output>> {
        check(matches!(
            field,
            OpenInterest | OpenInterestBase | OpenInterestUsd | SingleOpenInterest
        ))?;
        Ok(Exposure {
            value: self.normalize(field, d)?,
            unit: self.unit(field).ok_or(Error::Conversion)?,
            timestamp_ns: self.nanos(),
            single_side: field == SingleOpenInterest,
        })
    }
    pub fn rate<D: Decoder>(&self, field: Field, d: &D) -> Result<Rate<D::Output>> {
        let t = self.timing;
        let (kind, settlement_ms, interval_ms) = match field {
            Funding if self.route.exchange == Exchange::Okx => {
                (RateKind::Predicted, t.settlement_ms, t.interval_ms)
            }
            Funding => (RateKind::Current, t.settlement_ms, t.interval_ms),
            IndicativeFunding if self.route.exchange == Exchange::Okx => (
                RateKind::Predicted,
                t.next_ms,
                t.next_ms.zip(t.settlement_ms).map(|(n, c)| n - c),
            ),
            IndicativeFunding => (RateKind::Predicted, t.settlement_ms, t.interval_ms),
            SettledFunding => match t.settlement_state {
                Some(Settlement::Settled) => (RateKind::Settled, t.previous_ms, None),
                Some(Settlement::Processing) => {
                    (RateKind::Processing, t.settlement_ms, t.interval_ms)
                }
                None => return Err(Error::Message),
            },
            _ => return Err(Error::Message),
        };
        Ok(Rate {
            value: self.normalize(field, d)?,
            kind,
            settlement_ms,
            interval_ms,
            timestamp_ns: self.nanos(),
        })
    }
    pub fn bbo<P: Decoder, Q: Decoder>(&self, p: &P, q: &Q) -> Result<Bbo<P::Output, Q::Output>> {
        Ok(Bbo {
            bid: self.normalize(Bid, p)?,
            ask: self.normalize(Ask, p)?,
            bid_size: self.normalize(BidSize, q)?,
            ask_size: self.normalize(AskSize, q)?,
            unit: self.unit(BidSize).ok_or(Error::Conversion)?,
            timestamp_ns: self.nanos(),
        })
    }
    pub fn liquidation<P: Decoder, Q: Decoder>(
        &self,
        kind: Field,
        p: &P,
        q: &Q,
    ) -> Result<Liquidation<'a, P::Output, Q::Output>> {
        check(matches!(
            kind,
            OrderPrice | ExecutionPrice | LiquidationPrice | LiquidationMark | BankruptcyPrice
        ))?;
        let size = if kind == ExecutionPrice && self.route.exchange == Exchange::Binance {
            ExecutedSize
        } else {
            Size
        };
        let Value::Number(price) = self.normalize(kind, p)? else {
            return Err(Error::Message);
        };
        let Value::Number(quantity) = self.normalize(size, q)? else {
            return Err(Error::Message);
        };
        Ok(Liquidation {
            symbol: self.symbol,
            observation_ns: self
                .observation_us
                .map(|v| i128::from(v) * 1000)
                .or_else(|| self.observation_ms.map(|v| i128::from(v) * 1_000_000)),
            kind,
            price,
            quantity,
            quantity_field: size,
            unit: self.unit(size).ok_or(Error::Conversion)?,
            timestamp_ns: self.nanos().ok_or(Error::Message)?,
            reporting: self.reporting.ok_or(Error::Message)?,
            order_side: self.side,
            position: self.position,
        })
    }
    pub fn ticker<D: Decoder, const N: usize>(
        &self,
        fields: [Field; N],
        d: &D,
    ) -> Result<Ticker<D::Output, N>>
    where
        D::Output: Copy,
    {
        let mut values = fields.map(|field| (field, Value::Absent));
        for (field, v) in &mut values {
            *v = self.normalize(*field, d)?
        }
        Ok(Ticker {
            values,
            timestamp_ns: self.nanos(),
            window: self.window,
            patch: self.patch,
        })
    }
}

/// Keep only the selected fields of one stream. Bind a new state at each
/// connection generation. Sequence counters order changes, without implying
/// consecutive delivery. A snapshot replaces even omitted values.
pub struct State<'a, D: Decoder, const N: usize> {
    decoder: D,
    route: Route<'a>,
    fields: [Field; N],
    values: Option<[Value<D::Output>; N]>,
    last_ns: Option<i128>,
    service_ms: Option<u64>,
    sequence: Option<u64>,
    cross: Option<u64>,
}
impl<'a, D: Decoder, const N: usize> State<'a, D, N>
where
    D::Output: Copy,
{
    pub fn new(route: Route<'a>, fields: [Field; N], decoder: D) -> Self {
        Self {
            route,
            decoder,
            fields,
            values: None,
            last_ns: None,
            service_ms: None,
            sequence: None,
            cross: None,
        }
    }
    pub fn apply(
        &mut self,
        row: &Row<'_>,
        fresh: Option<(i128, u64)>,
    ) -> Result<[Value<D::Output>; N]>
    where
        D::Output: PartialEq,
    {
        let event = row.nanos();
        let level_one = self.route.exchange == Exchange::Bybit && self.route.name == "orderbook";
        // Keep cts and ts on separate clocks even when event time falls back to ts.
        let ordered_time = if level_one && !row.has_engine_time {
            None
        } else {
            event
        };
        let restart =
            level_one && !row.patch && row.sequence == Some(1) && row.cross_sequence > self.cross;
        if self.route != row.route
            || row.symbol != self.route.symbol
            || level_one
                && (row.observation_ms < self.service_ms
                    || row.cross_sequence.is_none()
                    || row.sequence.is_none())
            || (row.patch && self.values.is_none())
            || self
                .last_ns
                .is_some_and(|last| ordered_time.is_none_or(|t| t < last))
            || row.cross_sequence < self.cross
            || !restart
                && self
                    .sequence
                    .is_some_and(|last| row.sequence.is_none_or(|s| s < last))
            || fresh.is_some_and(|(now, max)| {
                event
                    .and_then(|ts| now.checked_sub(ts))
                    .is_none_or(|age| !(0..=i128::from(max)).contains(&age))
            })
        {
            return Err(Error::State);
        }
        let mut next = if row.patch {
            self.values.ok_or(Error::State)?
        } else {
            [Value::Absent; N]
        };
        for (value, field) in next.iter_mut().zip(self.fields) {
            let v = row.normalize(field, &self.decoder)?;
            if !matches!(v, Value::Unchanged) {
                *value = v
            }
        }
        // An idle level-one repeat refreshes ordering only. An advancing
        // restart may replace even a previous u=1 image.
        if level_one && !restart && row.sequence == self.sequence && Some(next) != self.values {
            return Err(Error::State);
        }
        self.values = Some(next);
        self.last_ns = ordered_time;
        self.service_ms = row.observation_ms;
        self.sequence = row.sequence;
        self.cross = row.cross_sequence;
        Ok(next)
    }
}
