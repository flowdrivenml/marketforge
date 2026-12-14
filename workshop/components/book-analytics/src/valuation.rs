//! Compile unit conversions at binding time. Only integer arithmetic touches levels.
use super::{Error, Result};
use marketforge_conversion::{Contract, requires_price, validate};
use marketforge_depth::{
    Context,
    Denomination::{self, *},
};
use marketforge_numerical::Decimal;

/// A positive decimal quantum per stored integer unit.
pub trait Quantum {
    fn quantum(&self) -> Result<Decimal>;
}

impl Quantum for Decimal {
    fn quantum(&self) -> Result<Decimal> {
        Ok(*self)
    }
}

/// Decimal places, as in the D06 and D07 field settings.
impl Quantum for u8 {
    fn quantum(&self) -> Result<Decimal> {
        Decimal::try_new(1, u32::from(*self)).map_err(|_| Error::Units)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Product {
    Spot,
    Linear,
    Inverse,
}

/// The D01 instrument identity must include its revision and any multiplier.
pub trait Instrument {
    fn terms(&self) -> (Product, Option<Contract>);
}

#[cfg(feature = "decoding")]
mod decoding {
    use super::*;
    use marketforge_depth_decoding::{self as d, Market};

    impl Instrument for d::Instrument<'_> {
        fn terms(&self) -> (Product, Option<Contract>) {
            (
                match self.route.market {
                    Market::Spot => Product::Spot,
                    Market::Linear => Product::Linear,
                    Market::Inverse => Product::Inverse,
                },
                self.contract,
            )
        }
    }

    impl Quantum for d::Fixed {
        fn quantum(&self) -> Result<Decimal> {
            Decimal::try_new(1, self.scale()).map_err(|_| Error::Units)
        }
    }

    impl Quantum for d::Ticks {
        fn quantum(&self) -> Result<Decimal> {
            Ok((*self).quantum())
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Valuation {
    pub priced: bool,
    numerator: i128,
    denominator: i128,
    pub scale: u32,
    pub denomination: Denomination,
}

impl Valuation {
    pub fn new<I: Instrument, P: Quantum, Q: Quantum>(
        context: &Context<I, P, Q>,
        scale: u32,
    ) -> Result<Self> {
        let denomination = context.denomination;
        let (product, contract) = context.instrument.terms();
        if scale > Decimal::MAX_SCALE
            || contract.is_some_and(|c| {
                !matches!(
                    (product, c.unit),
                    (Product::Linear, Base) | (Product::Inverse, Quote)
                )
            })
        {
            return Err(Error::Units);
        }
        validate(denomination, Quote, contract).map_err(|_| Error::Units)?;
        let priced = requires_price(denomination, Quote, contract);
        let price = context.price.quantum()?;
        let quantity = context.quantity.quantum()?;
        if price <= Decimal::ZERO || quantity <= Decimal::ZERO {
            return Err(Error::Units);
        }
        let mut numerator = 1_i128;
        let mut decimals = 0;
        for factor in [
            quantity,
            if priced { price } else { Decimal::ONE },
            if denomination == Contracts {
                contract.ok_or(Error::Units)?.amount
            } else {
                Decimal::ONE
            },
        ] {
            let factor = factor.normalize();
            numerator = numerator
                .checked_mul(factor.mantissa())
                .ok_or(Error::Overflow)?;
            decimals += factor.scale();
        }
        let power = 10_i128
            .checked_pow(scale.abs_diff(decimals))
            .ok_or(Error::Overflow)?;
        let denominator = if scale >= decimals {
            numerator = numerator.checked_mul(power).ok_or(Error::Overflow)?;
            1
        } else {
            power
        };
        Ok(Self {
            priced,
            numerator,
            denominator,
            scale,
            denomination,
        })
    }

    /// Convert only after summing. Sub-quantum rows may form an exact total.
    pub fn quote(self, total: i128) -> Result<i128> {
        let scaled = total.checked_mul(self.numerator).ok_or(Error::Overflow)?;
        if scaled % self.denominator != 0 {
            return Err(Error::Inexact);
        }
        Ok(scaled / self.denominator)
    }
}
