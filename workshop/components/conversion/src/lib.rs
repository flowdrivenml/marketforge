//! Exact quantity conversion. Callers bind the instrument, revision and price source.
#[cfg(feature = "causal")]
pub mod causal;

use marketforge_numerical::Decimal;
pub use marketforge_sdk::numerical::Denomination;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConversionError;
type Result<T> = std::result::Result<T, ConversionError>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Contract {
    pub amount: Decimal,
    pub unit: Denomination,
}

pub fn validate(
    from: Denomination,
    target: Denomination,
    contract: Option<Contract>,
) -> Result<()> {
    use Denomination::*;
    if from != target
        && (from == Native
            || target == Native
            || ((from == Contracts || target == Contracts) && contract.is_none()))
    {
        return Err(ConversionError);
    }
    if contract.is_some_and(|c| c.amount <= Decimal::ZERO || !matches!(c.unit, Base | Quote)) {
        return Err(ConversionError);
    }
    Ok(())
}

/// Check whether a validated conversion crosses base and quote units.
pub fn requires_price(from: Denomination, to: Denomination, contract: Option<Contract>) -> bool {
    let resolve = |unit| {
        if unit == Denomination::Contracts {
            contract.map_or(unit, |c| c.unit)
        } else {
            unit
        }
    };
    resolve(from) != resolve(to)
}

/// Produce a scientific token for an independently selected exact field decoder.
/// A price (quote per base) is required only when crossing base and quote.
pub fn convert(
    quantity: Decimal,
    from: Denomination,
    to: Denomination,
    price: Option<Decimal>,
    contract: Option<Contract>,
) -> Result<String> {
    Ratio::new(quantity)?
        .convert(from, to, price, contract)?
        .text()
}

// Only denomination conversion and split-liquidity addition enter this path.
// No rounded Decimal arithmetic. Cancel common factors before multiplication,
// then require a finite, exactly representable base-ten result.
pub struct Ratio(i128, i128);
enum Reduction {
    Overflow,
    Recurring,
}
fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
fn mul(a: i128, b: i128) -> Result<i128> {
    a.checked_mul(b).ok_or(ConversionError)
}
impl Ratio {
    fn decimal(d: Decimal) -> Self {
        let d = d.normalize();
        Self(d.mantissa(), 10_i128.pow(d.scale()))
    }
    fn factor(self, d: Decimal, divide: bool) -> Result<Self> {
        if d <= Decimal::ZERO {
            return Err(ConversionError);
        }
        let Self(a, b) = Self::decimal(d);
        let (a, b) = if divide { (b, a) } else { (a, b) };
        let x = gcd(self.0, b);
        let y = gcd(a, self.1);
        Ok(Self(mul(self.0 / x, a / y)?, mul(self.1 / y, b / x)?))
    }
    pub fn text(self) -> Result<String> {
        let (n, scale) = self.parts().map_err(|_| ConversionError)?;
        Ok(format!("{n}e-{scale}"))
    }
    fn parts(self) -> std::result::Result<(i128, u32), Reduction> {
        let d = gcd(self.0, self.1);
        let (mut n, mut m) = (self.0 / d, self.1 / d);
        let mut scale = 0;
        while m > 1 {
            let k = gcd(m, 10);
            if k == 1 {
                return Err(Reduction::Recurring);
            }
            m /= k;
            n = mul(n, 10 / k).map_err(|_| Reduction::Overflow)?;
            scale += 1;
        }
        Ok((n, scale))
    }
}

impl Ratio {
    pub fn new(value: Decimal) -> Result<Self> {
        if value < Decimal::ZERO {
            return Err(ConversionError);
        }
        Ok(Self::decimal(value))
    }
    pub fn sum(first: Decimal, second: Decimal) -> Result<Self> {
        if first < Decimal::ZERO || second < Decimal::ZERO {
            return Err(ConversionError);
        }
        let Ratio(a, b) = Ratio::decimal(first);
        let Ratio(c, e) = Ratio::decimal(second);
        let m = b.max(e);
        Ok(Ratio(
            mul(a, m / b)?
                .checked_add(mul(c, m / e)?)
                .ok_or(ConversionError)?,
            m,
        ))
    }
    pub fn convert(
        mut self,
        mut from: Denomination,
        to: Denomination,
        price: Option<Decimal>,
        contract: Option<Contract>,
    ) -> Result<Self> {
        use Denomination::*;
        validate(from, to, contract)?;
        if from == to {
            return Ok(self);
        }
        if from == Contracts {
            let c = contract.ok_or(ConversionError)?;
            from = c.unit;
            self = self.factor(c.amount, false)?;
        }
        let target = if to == Contracts {
            contract.ok_or(ConversionError)?.unit
        } else {
            to
        };
        if from != target {
            self = self.factor(price.ok_or(ConversionError)?, from == Quote)?;
        }
        if to == Contracts {
            self = self.factor(contract.ok_or(ConversionError)?.amount, true)?;
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::{Denomination::*, *};
    #[test]
    fn exact_contract_roundtrip_and_rejections() {
        let c = Some(Contract {
            amount: 100.into(),
            unit: Quote,
        });
        let p = Some(400.into());
        assert_eq!(convert(2.into(), Contracts, Base, p, c).unwrap(), "5e-1");
        assert_eq!(
            convert(Decimal::new(5, 1), Base, Contracts, p, c).unwrap(),
            "2e-0"
        );
        assert_eq!(
            convert(2.into(), Contracts, Quote, None, c).unwrap(),
            "200e-0"
        );
        assert!(convert(1.into(), Quote, Base, Some(3.into()), None).is_err());
        assert!(convert(1.into(), Quote, Base, None, None).is_err());
        assert!(convert(1.into(), Native, Base, p, None).is_err());
        assert!(convert(1.into(), Contracts, Base, p, None).is_err());
        assert!(convert((-1).into(), Base, Quote, p, None).is_err());
        assert!(convert(Decimal::MAX, Base, Quote, Some(Decimal::MAX), None).is_err());
    }
}
