use super::*;

/// A decoder and its exact interpretation stay paired for the entire message.
pub trait Field: DecodeExponent<Output: Copy> + Copy {
    fn domain(self) -> Domain;
    fn magnitude(self, value: Self::Output) -> Result<(bool, Self::Output)>;
    fn decimal(self, value: Self::Output) -> Result<Decimal>;
}

impl Field for DecimalDecoder {
    fn domain(self) -> Domain {
        self.domain()
    }
    fn magnitude(self, v: Decimal) -> Result<(bool, Decimal)> {
        Ok((v < Decimal::ZERO, v.abs()))
    }
    fn decimal(self, v: Decimal) -> Result<Decimal> {
        Ok(v)
    }
}
impl Field for FixedPointDecoder {
    fn domain(self) -> Domain {
        self.domain()
    }
    fn magnitude(self, v: Self::Output) -> Result<(bool, Self::Output)> {
        Ok((
            v.units() < 0,
            v.checked_abs().ok_or(Error::Field("magnitude overflow"))?,
        ))
    }
    fn decimal(self, v: Self::Output) -> Result<Decimal> {
        Ok(self.to_decimal(v))
    }
}
impl Field for IntegerTickDecoder {
    fn domain(self) -> Domain {
        self.domain()
    }
    fn magnitude(self, v: Self::Output) -> Result<(bool, Self::Output)> {
        Ok((
            v.ticks() < 0,
            v.checked_abs().ok_or(Error::Field("magnitude overflow"))?,
        ))
    }
    fn decimal(self, v: Self::Output) -> Result<Decimal> {
        self.to_decimal(v)
            .map_err(|_| Error::Field("price capacity"))
    }
}

pub trait Quantity: Copy {
    type Input: Field;
    type Output;
    fn input(self) -> Self::Input;
    fn validate(self, instrument: Instrument<'_>) -> Result<()>;
    fn normalize<P: Field>(
        self,
        instrument: Instrument<'_>,
        price: P,
        p: P::Output,
        q: <Self::Input as DecodeNumber>::Output,
    ) -> Result<(bool, Self::Output)>;
}

/// Preserve native units. Fixed and tick quantities expose nonnegative counts.
#[derive(Clone, Copy, Debug)]
pub struct Native<D>(pub D);
impl<D: Field> Quantity for Native<D> {
    type Input = D;
    type Output = D::Output;
    fn input(self) -> D {
        self.0
    }
    fn validate(self, i: Instrument<'_>) -> Result<()> {
        if i.exchange == Exchange::GateIo
            && i.market != Market::Spot
            && self.0.domain() != Domain::Signed
        {
            return Err(Error::Field("signed size required"));
        }
        Ok(())
    }
    fn normalize<P: Field>(
        self,
        _: Instrument<'_>,
        _: P,
        _: P::Output,
        q: D::Output,
    ) -> Result<(bool, Self::Output)> {
        self.0.magnitude(q)
    }
}

/// Convert the signed wire amount using this execution's price only.
#[derive(Clone, Copy, Debug)]
pub struct Converted<T>(pub T);
impl<T: Targets> Quantity for Converted<T> {
    type Input = DecimalDecoder;
    type Output = T::Output;
    fn input(self) -> DecimalDecoder {
        DecimalDecoder::new(Domain::Signed)
    }
    fn validate(self, i: Instrument<'_>) -> Result<()> {
        self.0.validate(i)
    }
    fn normalize<P: Field>(
        self,
        i: Instrument<'_>,
        price: P,
        p: P::Output,
        q: Decimal,
    ) -> Result<(bool, Self::Output)> {
        Ok((
            q < Decimal::ZERO,
            self.0.read(
                i,
                self.0
                    .requires_price(i)
                    .then(|| price.decimal(p))
                    .transpose()?,
                q.abs(),
            )?,
        ))
    }
}

pub trait Targets: Copy {
    type Output;
    fn validate(self, i: Instrument<'_>) -> Result<()>;
    fn requires_price(self, i: Instrument<'_>) -> bool;
    fn read(self, i: Instrument<'_>, price: Option<Decimal>, q: Decimal) -> Result<Self::Output>;
}

#[derive(Clone, Copy, Debug)]
pub struct Destination<D>(pub Denomination, pub D);
impl<D: Field> Targets for Destination<D> {
    type Output = D::Output;
    fn requires_price(self, i: Instrument<'_>) -> bool {
        marketforge_conversion::requires_price(i.native, self.0, i.contract)
    }
    fn validate(self, i: Instrument<'_>) -> Result<()> {
        marketforge_conversion::validate(i.native, self.0, i.contract)
            .map_err(|_| Error::Field("quantity units"))
    }
    fn read(self, i: Instrument<'_>, price: Option<Decimal>, q: Decimal) -> Result<Self::Output> {
        let token = marketforge_conversion::convert(q, i.native, self.0, price, i.contract)
            .map_err(|_| Error::Field("inexact or overflowing quantity conversion"))?;
        self.1
            .decode_text(token.as_bytes())
            .map_err(|_| Error::Field("quantity representation"))
    }
}
impl<A: Targets, B: Targets> Targets for (A, B) {
    type Output = (A::Output, B::Output);
    fn requires_price(self, i: Instrument<'_>) -> bool {
        self.0.requires_price(i) || self.1.requires_price(i)
    }
    fn validate(self, i: Instrument<'_>) -> Result<()> {
        self.0.validate(i)?;
        self.1.validate(i)
    }
    fn read(self, i: Instrument<'_>, price: Option<Decimal>, q: Decimal) -> Result<Self::Output> {
        Ok((self.0.read(i, price, q)?, self.1.read(i, price, q)?))
    }
}
