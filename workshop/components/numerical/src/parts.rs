//! Internal base-ten coefficient and scale. The coefficient uses checked
//! i128 operations so an overflowing alignment cannot become a valid index.

use super::{Decimal, Error};

pub(super) struct Parts {
    coefficient: i128,
    scale: i64,
}

fn unsigned(input: &[u8]) -> (bool, &[u8]) {
    match input {
        [b'-', rest @ ..] => (true, rest),
        [b'+', rest @ ..] => (false, rest),
        _ => (false, input),
    }
}

fn exponent(input: &[u8]) -> Result<i32, Error> {
    let (negative, digits) = unsigned(input);
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return Err(Error::Malformed);
    }
    let magnitude = digits
        .iter()
        .try_fold(0i32, |value, digit| {
            value.checked_mul(10)?.checked_add(i32::from(digit - b'0'))
        })
        .ok_or(Error::Overflow)?;
    Ok(if negative { -magnitude } else { magnitude })
}

impl Parts {
    pub(super) fn parse(input: &[u8]) -> Result<Self, Error> {
        let (negative, input) = unsigned(input);
        let (base, exponent) = match input.iter().position(|b| matches!(b, b'e' | b'E')) {
            Some(i) => (&input[..i], exponent(&input[i + 1..])?),
            None => (input, 0),
        };
        if !base.first().is_some_and(u8::is_ascii_digit)
            || !base.last().is_some_and(u8::is_ascii_digit)
        {
            return Err(Error::Malformed);
        }

        // Skip trailing zeroes before accumulating the coefficient. Even a
        // padded token with more than 38 digits can represent a small number.
        let mut coefficient = 0i128;
        let mut point = None;
        let mut trailing = 0i64;
        for (i, &b) in base.iter().enumerate() {
            match b {
                b'.' if point.is_none() => point = Some(i),
                b'0' => trailing += 1,
                b'1'..=b'9' => {
                    coefficient = shift(coefficient, trailing + 1)?
                        .checked_add(i128::from(b - b'0'))
                        .ok_or(Error::Overflow)?;
                    trailing = 0;
                }
                _ => return Err(Error::Malformed),
            }
        }
        let fraction = point.map_or(0, |i| base.len() - i - 1);
        let scale = i64::try_from(fraction)
            .map_err(|_| Error::Overflow)?
            .checked_sub(trailing)
            .and_then(|s| s.checked_sub(i64::from(exponent)))
            .ok_or(Error::Overflow)?;
        Ok(Self {
            coefficient: if negative { -coefficient } else { coefficient },
            scale,
        })
    }

    pub(super) fn exponent(mantissa: i64, exponent: i8) -> Self {
        if exponent < 0 {
            Self::reduced(mantissa.into(), u32::from(exponent.unsigned_abs()))
        } else {
            Self {
                coefficient: mantissa.into(),
                scale: -i64::from(exponent),
            }
        }
    }

    pub(super) fn scaled(mantissa: i64, scale: u32) -> Result<Self, Error> {
        if scale > Decimal::MAX_SCALE {
            return Err(Error::InvalidScale);
        }
        Ok(Self::reduced(mantissa.into(), scale))
    }

    pub(super) fn reduced(mut coefficient: i128, mut scale: u32) -> Self {
        while scale > 0 && coefficient % 10 == 0 {
            coefficient /= 10;
            scale -= 1;
        }
        Self {
            coefficient,
            scale: scale.into(),
        }
    }

    pub(super) fn at_scale(&self, scale: u32) -> Result<i128, Error> {
        if self.coefficient == 0 {
            return Ok(0);
        }
        // The coefficient has no remaining fractional trailing zeroes.
        if self.scale > i64::from(scale) {
            return Err(Error::Inexact);
        }
        shift(
            self.coefficient,
            i64::from(scale)
                .checked_sub(self.scale)
                .ok_or(Error::Overflow)?,
        )
    }

    pub(super) fn decimal(&self) -> Result<Decimal, Error> {
        let scale = self.scale.clamp(0, i64::from(Decimal::MAX_SCALE)) as u32;
        Decimal::try_from_i128_with_scale(self.at_scale(scale)?, scale).map_err(|_| Error::Overflow)
    }
}

fn shift(value: i128, digits: i64) -> Result<i128, Error> {
    if value == 0 {
        return Ok(0);
    }
    let digits = u32::try_from(digits).map_err(|_| Error::Overflow)?;
    let factor = 10i128.checked_pow(digits).ok_or(Error::Overflow)?;
    value.checked_mul(factor).ok_or(Error::Overflow)
}
