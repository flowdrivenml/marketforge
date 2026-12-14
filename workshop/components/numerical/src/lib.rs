//! Exact numerical decoders. Bind one decoder per field. The integer outputs
//! carry no scale or metadata, so keep them paired with the original decoder.

mod parts;

use marketforge_sdk::numerical::{DecodeExponent, DecodeNumber};
use parts::Parts;
pub use rust_decimal::Decimal;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum Error {
    #[error("invalid numeric token")]
    Malformed,
    #[error("expected eight little-endian mantissa bytes")]
    InvalidWidth,
    #[error("scale must be in 0..=28")]
    InvalidScale,
    #[error("missing instrument tick size")]
    MissingTick,
    #[error("tick size must be positive")]
    InvalidTick,
    #[error("negative value outside the field domain")]
    Negative,
    #[error("value is not an exact multiple of the field quantum")]
    Inexact,
    #[error("intermediate or output exceeds the representation range")]
    Overflow,
}

/// Decode a signed, two's-complement, little-endian i64 with an external
/// decimal scale. Exchange framing and null sentinels belong to callers.
pub fn decode_i64_le<D: DecodeNumber<Error = Error>>(
    decoder: &D,
    bytes: &[u8],
    scale: u32,
) -> Result<D::Output, Error> {
    let mantissa = i64::from_le_bytes(bytes.try_into().map_err(|_| Error::InvalidWidth)?);
    decoder.decode_scaled(mantissa, scale)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Domain {
    Signed,
    NonNegative,
}

impl Domain {
    fn check(&self, negative: bool) -> Result<(), Error> {
        if negative && *self == Self::NonNegative {
            return Err(Error::Negative);
        }
        Ok(())
    }
}

/// Compatibility with Shared's canonical Decimal values.
#[derive(Debug, Clone, Copy)]
pub struct DecimalDecoder {
    domain: Domain,
}

impl DecimalDecoder {
    pub fn domain(self) -> Domain {
        self.domain
    }

    pub fn new(domain: Domain) -> Self {
        Self { domain }
    }

    fn decode(&self, parts: Parts) -> Result<Decimal, Error> {
        let value = parts.decimal()?;
        self.domain.check(value < Decimal::ZERO)?;
        Ok(value)
    }
}

impl DecodeNumber for DecimalDecoder {
    type Output = Decimal;
    type Error = Error;

    fn decode_text(&self, input: &[u8]) -> Result<Decimal, Error> {
        self.decode(Parts::parse(input)?)
    }

    fn decode_scaled(&self, mantissa: i64, scale: u32) -> Result<Decimal, Error> {
        self.decode(Parts::scaled(mantissa, scale)?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedPoint(i64);

impl FixedPoint {
    pub fn checked_abs(self) -> Option<Self> {
        self.0.checked_abs().map(Self)
    }

    pub fn units(self) -> i64 {
        self.0
    }
}

/// Zero-origin i64 multiples of 10^(-scale).
#[derive(Debug, Clone, Copy)]
pub struct FixedPointDecoder {
    scale: u32,
    domain: Domain,
}

impl FixedPointDecoder {
    pub fn domain(self) -> Domain {
        self.domain
    }

    pub fn new(scale: u32, domain: Domain) -> Result<Self, Error> {
        if scale > Decimal::MAX_SCALE {
            return Err(Error::InvalidScale);
        }
        Ok(Self { scale, domain })
    }

    fn decode(&self, parts: Parts) -> Result<FixedPoint, Error> {
        let units = parts.at_scale(self.scale)?;
        self.domain.check(units < 0)?;
        Ok(FixedPoint(
            i64::try_from(units).map_err(|_| Error::Overflow)?,
        ))
    }

    pub fn to_decimal(&self, value: FixedPoint) -> Decimal {
        Decimal::new(value.units(), self.scale)
    }
}

impl DecodeNumber for FixedPointDecoder {
    type Output = FixedPoint;
    type Error = Error;

    fn decode_text(&self, input: &[u8]) -> Result<FixedPoint, Error> {
        self.decode(Parts::parse(input)?)
    }

    fn decode_scaled(&self, mantissa: i64, scale: u32) -> Result<FixedPoint, Error> {
        self.decode(Parts::scaled(mantissa, scale)?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickIndex(i64);

impl TickIndex {
    pub fn checked_abs(self) -> Option<Self> {
        self.0.checked_abs().map(Self)
    }

    pub fn ticks(self) -> i64 {
        self.0
    }
}

/// Zero-origin tick count for a validated instrument quantum.
#[derive(Debug, Clone, Copy)]
pub struct IntegerTickDecoder {
    quantum: i128,
    scale: u32,
    domain: Domain,
}

impl IntegerTickDecoder {
    pub fn domain(self) -> Domain {
        self.domain
    }

    pub fn new(tick_size: Option<Decimal>, domain: Domain) -> Result<Self, Error> {
        let tick_size = tick_size.ok_or(Error::MissingTick)?.normalize();
        if tick_size <= Decimal::ZERO {
            return Err(Error::InvalidTick);
        }
        Ok(Self {
            quantum: tick_size.mantissa(),
            scale: tick_size.scale(),
            domain,
        })
    }

    fn decode(&self, parts: Parts) -> Result<TickIndex, Error> {
        let units = parts.at_scale(self.scale)?;
        self.domain.check(units < 0)?;
        if units % self.quantum != 0 {
            return Err(Error::Inexact);
        }
        Ok(TickIndex(
            i64::try_from(units / self.quantum).map_err(|_| Error::Overflow)?,
        ))
    }

    /// Convert explicitly. Some exact tick values exceed Decimal's 96-bit coefficient.
    pub fn to_decimal(&self, value: TickIndex) -> Result<Decimal, Error> {
        let units = i128::from(value.ticks())
            .checked_mul(self.quantum)
            .ok_or(Error::Overflow)?;
        Parts::reduced(units, self.scale).decimal()
    }
}

impl DecodeNumber for IntegerTickDecoder {
    type Output = TickIndex;
    type Error = Error;

    fn decode_text(&self, input: &[u8]) -> Result<TickIndex, Error> {
        self.decode(Parts::parse(input)?)
    }

    fn decode_scaled(&self, mantissa: i64, scale: u32) -> Result<TickIndex, Error> {
        self.decode(Parts::scaled(mantissa, scale)?)
    }
}

impl DecodeExponent for FixedPointDecoder {
    fn decode_exponent(&self, mantissa: i64, exponent: i8) -> Result<Self::Output, Error> {
        self.decode(Parts::exponent(mantissa, exponent))
    }
}

impl DecodeExponent for IntegerTickDecoder {
    fn decode_exponent(&self, mantissa: i64, exponent: i8) -> Result<Self::Output, Error> {
        self.decode(Parts::exponent(mantissa, exponent))
    }
}

impl DecodeExponent for DecimalDecoder {
    fn decode_exponent(&self, mantissa: i64, exponent: i8) -> Result<Self::Output, Error> {
        self.decode(Parts::exponent(mantissa, exponent))
    }
}
