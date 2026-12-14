//! Explicitly bound observations and exact quantity and currency conversions.
use super::{Contract, Denomination, Ratio, validate};
pub use marketforge_exchanges::{Exchange, Market};
use marketforge_numerical::{Decimal, Error as Numeric};
pub use marketforge_sdk::causal::{Availability, Decision, Precision, Stamp};
use marketforge_sdk::numerical::DecodeNumber;

mod history;
pub use history::{History, Selected};

type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidTerms,
    InvalidTime,
    InvalidPrice,
    Capacity,
    Identity,
    Backdated,
    Missing,
    Future,
    Evicted,
    Unavailable,
    Stale,
    Path(usize),
    Overflow,
    Inexact,
    Output(Numeric),
}

/// Trusted pair and instrument terms bound at subscription configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Instrument<'a> {
    pub exchange: Exchange,
    pub market: Market,
    pub symbol: &'a str,
    pub revision: u64,
    pub contract: Option<Contract>,
    pub base: &'a str,
    pub quote: &'a str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Mark,
    Index,
    Trade,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Basis {
    Event,
    Calculation,
    Service,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Source<'a> {
    pub instrument: Instrument<'a>,
    pub stream: &'a str,
    pub kind: Kind,
    pub basis: Basis,
    pub precision: Precision,
}

/// A replacement. Explicit unavailability supersedes older prices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    pub event: Stamp,
    pub available: Availability,
    pub price: Option<Decimal>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Boundary {
    /// Require a strict predecessor for independently timed external data.
    Before,
    /// Admit equal event times when known by the decision.
    Through,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Policy {
    pub boundary: Boundary,
    pub max_age_ns: u64,
}

fn check_stamp(stamp: Stamp) -> Result<()> {
    let quantum = match stamp.precision {
        Precision::Seconds => 1_000_000_000,
        Precision::Millis => 1_000_000,
        Precision::Micros => 1_000,
        Precision::Nanos => 1,
    };
    if stamp.ns < 0 || stamp.ns % quantum != 0 {
        return Err(Error::InvalidTime);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Execution {
    pub event: Stamp,
    pub price: Decimal,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Quantity<'a, T, P> {
    pub instrument: Instrument<'a>,
    pub from: Denomination,
    pub to: Denomination,
    pub value: T,
    pub provenance: P,
}

// Match Shared Currency::new without linking the historical Engine.
fn currency_code(code: &str) -> bool {
    !code.is_empty()
        && code
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

impl<'a> Instrument<'a> {
    fn check(&self) -> Result<()> {
        if !currency_code(self.base)
            || !currency_code(self.quote)
            || self.symbol.trim().is_empty()
            || self.base == self.quote
            || self.contract.is_some_and(|c| {
                c.amount <= Decimal::ZERO
                    || !matches!(
                        (self.market, c.unit),
                        (Market::Linear, Denomination::Base)
                            | (Market::Inverse, Denomination::Quote)
                    )
            })
        {
            return Err(Error::InvalidTerms);
        }
        Ok(())
    }

    fn amount<D: DecodeNumber<Error = Numeric>>(
        self,
        quantity: Decimal,
        from: Denomination,
        to: Denomination,
        price: Decimal,
        output: &D,
    ) -> Result<D::Output> {
        self.check()?;
        if price <= Decimal::ZERO {
            return Err(Error::InvalidPrice);
        }
        if (from == Denomination::Contracts || to == Denomination::Contracts)
            && self.contract.is_none()
        {
            return Err(Error::InvalidTerms);
        }
        validate(from, to, self.contract).map_err(|_| Error::InvalidTerms)?;
        let ratio = Ratio::new(quantity)
            .map_err(|_| Error::InvalidTerms)?
            .convert(from, to, Some(price), self.contract)
            .map_err(|_| Error::Overflow)?;
        decode(ratio, output)
    }

    /// Convert with this execution's own price. Requires no reference state.
    pub fn execution<D: DecodeNumber<Error = Numeric>>(
        self,
        quantity: Decimal,
        from: Denomination,
        to: Denomination,
        price: Decimal,
        event: Stamp,
        output: &D,
    ) -> Result<Quantity<'a, D::Output, Execution>> {
        check_stamp(event)?;
        Ok(Quantity {
            instrument: self,
            from,
            to,
            value: self.amount(quantity, from, to, price, output)?,
            provenance: Execution { event, price },
        })
    }

    /// Consume an as-of price for this exact instrument and decision.
    pub fn reference<D: DecodeNumber<Error = Numeric>>(
        self,
        quantity: Decimal,
        from: Denomination,
        to: Denomination,
        reference: Reference<'a>,
        decision: Decision,
        output: &D,
    ) -> Result<Quantity<'a, D::Output, Selected<'a>>> {
        if reference.source.instrument != self || !reference.matches(decision) {
            return Err(Error::Identity);
        }
        Ok(Quantity {
            instrument: self,
            from,
            to,
            value: self.amount(quantity, from, to, reference.selected.price(), output)?,
            provenance: reference.selected,
        })
    }
}

fn decode<D: DecodeNumber<Error = Numeric>>(ratio: Ratio, output: &D) -> Result<D::Output> {
    let (mantissa, scale) = ratio.parts().map_err(|error| match error {
        super::Reduction::Overflow => Error::Overflow,
        super::Reduction::Recurring => Error::Inexact,
    })?;
    if let Ok(value) = i64::try_from(mantissa) {
        output.decode_scaled(value, scale)
    } else {
        output.decode_text(format!("{mantissa}e-{scale}").as_bytes())
    }
    .map_err(Error::Output)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Direct,
    Inverse,
}

/// Bind the selected proof to the consuming configuration. Supply the active
/// source and policy independently of any retained observation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reference<'a> {
    pub source: Source<'a>,
    pub policy: Policy,
    pub selected: Selected<'a>,
}

impl Reference<'_> {
    fn matches(self, decision: Decision) -> bool {
        self.source == self.selected.source()
            && self.policy == self.selected.policy()
            && self.selected.decision() == decision
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Leg<'a> {
    pub reference: Reference<'a>,
    pub direction: Direction,
}

impl<'a> Leg<'a> {
    fn pair(self) -> (&'a str, &'a str) {
        let i = self.reference.source.instrument;
        match self.direction {
            Direction::Direct => (i.base, i.quote),
            Direction::Inverse => (i.quote, i.base),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Converted<'a, T, const N: usize> {
    pub from: &'a str,
    pub to: &'a str,
    pub value: T,
    pub legs: [Leg<'a>; N],
}

/// Apply a preselected simple currency path. Preserve the rational value
/// across all legs, even when an intermediate rate has no finite decimal.
pub fn path<'a, D: DecodeNumber<Error = Numeric>, const N: usize>(
    amount: Decimal,
    from: &'a str,
    to: &'a str,
    decision: Decision,
    legs: [Leg<'a>; N],
    output: &D,
) -> Result<Converted<'a, D::Output, N>> {
    check_stamp(decision.event)?;
    let mut rate = Ratio::new(amount).map_err(|_| Error::InvalidTerms)?;
    let mut currency = from;
    for (index, leg) in legs.iter().enumerate() {
        let (start, end) = leg.pair();
        if start != currency
            || !leg.reference.matches(decision)
            || legs[..index]
                .iter()
                .any(|previous| previous.pair().0 == end)
        {
            return Err(Error::Path(index));
        }
        rate = rate
            .factor(
                leg.reference.selected.price(),
                leg.direction == Direction::Inverse,
            )
            .map_err(|_| Error::Overflow)?;
        currency = end;
    }
    if currency != to || (N == 0 && !currency_code(to)) {
        return Err(Error::Path(N));
    }
    Ok(Converted {
        from,
        to,
        value: decode(rate, output)?,
        legs,
    })
}
