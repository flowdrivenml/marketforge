use super::*;
use marketforge_depth::{Batch, Context, Coverage, Denomination, Flat, Header, Level};
use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, FixedPointDecoder, IntegerTickDecoder,
};
use marketforge_sdk::{
    depth::{Absolute, Observation, Snapshot},
    numerical::DecodeExponent,
};

impl Number<'_> {
    fn parse<D: DecodeExponent<Error = marketforge_numerical::Error>>(
        self,
        d: &D,
    ) -> Result<D::Output> {
        Ok(match self {
            Self::Text(t) => d.decode_text(t.as_bytes())?,
            Self::Binary(n, e) => d.decode_exponent(n, e)?,
        })
    }
}

/// A field setting is part of the D01 context, so units cannot be relabeled.
pub trait Field: Copy + Eq {
    type Value: Copy + Ord + Default + std::fmt::Debug;
    fn read(self, n: Number<'_>) -> Result<Self::Value>;
    fn sum(self, organic: Number<'_>, rpi: Number<'_>) -> Result<Self::Value> {
        total(Size::Split { organic, rpi })?.read(self)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Fixed(u32, FixedPointDecoder);
impl Fixed {
    pub fn new(scale: u32) -> Result<Self> {
        Ok(Self(
            scale,
            FixedPointDecoder::new(scale, Domain::NonNegative)?,
        ))
    }
    pub fn scale(self) -> u32 {
        self.0
    }
}
impl PartialEq for Fixed {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for Fixed {}
impl Field for Fixed {
    type Value = i64;
    fn read(self, n: Number<'_>) -> Result<i64> {
        Ok(n.parse(&self.1)?.units())
    }
    fn sum(self, organic: Number<'_>, rpi: Number<'_>) -> Result<Self::Value> {
        self.read(organic)?
            .checked_add(self.read(rpi)?)
            .ok_or(Error::Conversion)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ticks(Decimal, IntegerTickDecoder);
impl Ticks {
    pub fn new(tick: Decimal) -> Result<Self> {
        Ok(Self(
            tick,
            IntegerTickDecoder::new(Some(tick), Domain::NonNegative)?,
        ))
    }
    pub fn quantum(self) -> Decimal {
        self.0
    }
}
impl PartialEq for Ticks {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for Ticks {}
impl Field for Ticks {
    type Value = i64;
    fn read(self, n: Number<'_>) -> Result<i64> {
        Ok(n.parse(&self.1)?.ticks())
    }
    fn sum(self, organic: Number<'_>, rpi: Number<'_>) -> Result<Self::Value> {
        self.read(organic)?
            .checked_add(self.read(rpi)?)
            .ok_or(Error::Conversion)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExactDecimal;
impl Field for ExactDecimal {
    type Value = Decimal;
    fn read(self, n: Number<'_>) -> Result<Decimal> {
        n.parse(&DecimalDecoder::new(Domain::NonNegative))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Contract {
    pub amount: Decimal,
    pub unit: Denomination,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Instrument<'a> {
    pub route: Route<'a>,
    pub revision: u64,
    pub native: Denomination,
    pub contract: Option<Contract>,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings<P, Q, M = ()> {
    price: P,
    quantity: Q,
    revision: u64,
    native: Denomination,
    target: Denomination,
    contract: Option<Contract>,
    received_ns: Option<i128>,
    count: std::marker::PhantomData<M>,
}

impl<P, Q> Settings<P, Q> {
    pub fn new(revision: u64, native: Denomination, price: P, quantity: Q) -> Self {
        Self {
            price,
            quantity,
            revision,
            native,
            target: native,
            contract: None,
            received_ns: None,
            count: std::marker::PhantomData,
        }
    }
    pub fn with_counts(self) -> Settings<P, Q, Option<u64>> {
        Settings {
            price: self.price,
            quantity: self.quantity,
            revision: self.revision,
            native: self.native,
            target: self.target,
            contract: self.contract,
            received_ns: self.received_ns,
            count: std::marker::PhantomData,
        }
    }
}
impl<P, Q, M> Settings<P, Q, M> {
    pub fn received(mut self, ns: i128) -> Self {
        self.received_ns = Some(ns);
        self
    }
    pub fn convert(mut self, target: Denomination, contract: Option<Contract>) -> Result<Self> {
        use Denomination::*;
        if self.native != target
            && (self.native == Native
                || target == Native
                || ((self.native == Contracts || target == Contracts) && contract.is_none()))
        {
            return Err(Error::Conversion);
        }
        if contract.is_some_and(|c| c.amount <= Decimal::ZERO || !matches!(c.unit, Base | Quote)) {
            return Err(Error::Conversion);
        }
        self.target = target;
        self.contract = contract;
        Ok(self)
    }
}

pub trait Counts {
    fn select(value: Option<u64>) -> Self;
}
impl Counts for () {
    fn select(_: Option<u64>) {}
}
impl Counts for Option<u64> {
    fn select(value: Option<u64>) -> Self {
        value
    }
}

// Only denomination conversion and split-liquidity addition enter this path.
// No rounded Decimal arithmetic. Cancel common factors before multiplication,
// then require a finite, exactly representable base-ten result.
struct Ratio(i128, i128);
fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
fn mul(a: i128, b: i128) -> Result<i128> {
    a.checked_mul(b).ok_or(Error::Conversion)
}
impl Ratio {
    fn decimal(d: Decimal) -> Self {
        let d = d.normalize();
        Self(d.mantissa(), 10_i128.pow(d.scale()))
    }
    fn factor(self, d: Decimal, divide: bool) -> Result<Self> {
        if d <= Decimal::ZERO {
            return Err(Error::Conversion);
        }
        let Self(a, b) = Self::decimal(d);
        let (a, b) = if divide { (b, a) } else { (a, b) };
        let x = gcd(self.0, b);
        let y = gcd(a, self.1);
        Ok(Self(mul(self.0 / x, a / y)?, mul(self.1 / y, b / x)?))
    }
    fn read<Q: Field>(self, q: Q) -> Result<Q::Value> {
        let d = gcd(self.0, self.1);
        let (mut n, mut m) = (self.0 / d, self.1 / d);
        let mut scale = 0;
        while m > 1 {
            let k = gcd(m, 10);
            if k == 1 {
                return Err(Error::Conversion);
            }
            m /= k;
            n = mul(n, 10 / k)?;
            scale += 1;
        }
        q.read(Number::Text(&format!("{n}e-{scale}")))
    }
}

fn total(size: Size<'_>) -> Result<Ratio> {
    let d = ExactDecimal;
    Ok(match size {
        Size::Single(n) => Ratio::decimal(d.read(n)?),
        Size::Consolidated { total, organic } => {
            let value = d.read(total)?;
            check(d.read(organic)? <= value)?;
            Ratio::decimal(value)
        }
        Size::Split { organic, rpi } => {
            let Ratio(a, b) = Ratio::decimal(d.read(organic)?);
            let Ratio(c, e) = Ratio::decimal(d.read(rpi)?);
            let m = b.max(e);
            Ratio(
                mul(a, m / b)?
                    .checked_add(mul(c, m / e)?)
                    .ok_or(Error::Conversion)?,
                m,
            )
        }
    })
}

type Decoded<P, Q, M> = (Side, Level<<P as Field>::Value, <Q as Field>::Value, M>);
pub type Message<'a, O, P, Q, M> = Batch<
    O,
    Header<Context<Instrument<'a>, P, Q>, <P as Field>::Value, Metadata<'a>>,
    Flat<Vec<(Side, Level<<P as Field>::Value, <Q as Field>::Value, M>)>>,
>;

#[derive(Debug)]
pub enum Depth<'a, P: Field, Q: Field, M = ()> {
    Snapshot(Message<'a, Snapshot, P, Q, M>),
    Absolute(Message<'a, Absolute, P, Q, M>),
    Observation(Message<'a, Observation, P, Q, M>),
}

impl<P: Field, Q: Field, M: Counts> Settings<P, Q, M> {
    fn amount(&self, row: Row<'_>) -> Result<Q::Value> {
        use Denomination::*;
        if self.native == self.target {
            match row.quantity {
                Size::Single(n) => return self.quantity.read(n),
                Size::Consolidated { total, organic } => {
                    let value = self.quantity.read(total)?;
                    check(self.quantity.read(organic)? <= value)?;
                    return Ok(value);
                }
                Size::Split { organic, rpi } => return self.quantity.sum(organic, rpi),
            }
        }
        let mut size = total(row.quantity)?;
        if self.native != self.target {
            let mut from = self.native;
            if from == Contracts {
                let c = self.contract.ok_or(Error::Conversion)?;
                from = c.unit;
                size = size.factor(c.amount, false)?;
            }
            let target = if self.target == Contracts {
                self.contract.ok_or(Error::Conversion)?.unit
            } else {
                self.target
            };
            if from != target {
                size = size.factor(ExactDecimal.read(row.price)?, from == Quote)?;
            }
            if self.target == Contracts {
                size = size.factor(self.contract.ok_or(Error::Conversion)?.amount, true)?;
            }
        }
        size.read(self.quantity)
    }

    fn level(&self, row: Row<'_>) -> Result<Decoded<P, Q, M>> {
        let price = self.price.read(row.price)?;
        check(price > P::Value::default())?;
        let quantity = self.amount(row)?;
        Ok((
            row.side,
            Level {
                price,
                quantity,
                metadata: M::select(row.count),
            },
        ))
    }
    fn finish<'a>(
        &self,
        meta: Metadata<'a>,
        rows: Vec<Decoded<P, Q, M>>,
    ) -> Result<Depth<'a, P, Q, M>> {
        let coverage = if meta.kind == Kind::Absolute {
            Coverage::Bounded {
                bid_floor: None,
                ask_ceiling: None,
            }
        } else {
            let mut bid_floor: Option<P::Value> = None;
            let mut ask_ceiling: Option<P::Value> = None;
            for (side, l) in &rows {
                check(l.quantity > Q::Value::default())?;
                match side {
                    Side::Bid => bid_floor = Some(bid_floor.map_or(l.price, |p| p.min(l.price))),
                    Side::Ask => {
                        ask_ceiling = Some(ask_ceiling.map_or(l.price, |p| p.max(l.price)))
                    }
                }
            }
            Coverage::Bounded {
                bid_floor,
                ask_ceiling,
            }
        };
        let instrument = Instrument {
            route: meta.route,
            revision: self.revision,
            native: self.native,
            contract: self.contract,
        };
        let header = Header {
            context: Context {
                instrument,
                price: self.price,
                quantity: self.quantity,
                denomination: self.target,
            },
            coverage,
            source_ns: meta.engine.or(meta.service).map(Timestamp::nanos),
            received_ns: self.received_ns,
            sequence: meta.sequence,
            extra: meta,
        };
        let rows = Flat(rows);
        Ok(match meta.kind {
            Kind::Snapshot => Depth::Snapshot(Batch::new(Snapshot, header, rows)),
            Kind::Absolute => Depth::Absolute(Batch::new(Absolute, header, rows)),
            Kind::Observation => Depth::Observation(Batch::new(Observation, header, rows)),
        })
    }
}
impl<'a> Native<'a> {
    pub fn normalize<P: Field, Q: Field, M: Counts>(
        &self,
        settings: &Settings<P, Q, M>,
    ) -> Result<Depth<'a, P, Q, M>> {
        let rows = self
            .rows
            .iter()
            .map(|row| settings.level(*row))
            .collect::<Result<_>>()?;
        settings.finish(self.metadata, rows)
    }
}
impl<'a> Decoder<'a> {
    /// Normalize directly into a private output buffer. Even the last row
    /// must validate before any output becomes visible.
    pub fn normalize<P: Field, Q: Field, M: Counts>(
        &self,
        bytes: &'a [u8],
        settings: &Settings<P, Q, M>,
    ) -> Result<Depth<'a, P, Q, M>> {
        let mut rows = Vec::new();
        let meta = self.read(bytes, |row| {
            rows.push(settings.level(row)?);
            Ok(())
        })?;
        settings.finish(meta, rows)
    }
}

/// Attach externally established coverage to an absolute batch. A standalone
/// update cannot by itself prove a baseline or grow the known region.
pub fn bind_prior<P: Field, Q: Field, M, E>(
    update: &mut Message<'_, Absolute, P, Q, M>,
    prior: &Header<Context<Instrument<'_>, P, Q>, P::Value, E>,
) -> Result<()> {
    if update.header.context != prior.context
        || update
            .rows
            .0
            .iter()
            .any(|(side, l)| !prior.coverage.covers_by(*side, &l.price, Ord::cmp))
    {
        return Err(Error::Coverage);
    }
    update.header.coverage = prior.coverage;
    Ok(())
}
