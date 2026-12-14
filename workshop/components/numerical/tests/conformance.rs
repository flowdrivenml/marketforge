#[path = "../fixtures/common.rs"]
mod common;

use common::{CENTS, MALFORMED, OUT_OF_RANGE};
use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, Error, FixedPointDecoder, IntegerTickDecoder, decode_i64_le,
};
use marketforge_sdk::numerical::DecodeNumber;
use std::fmt::Debug;

fn verify_common<D, T>(decoder: D, observe: impl Fn(D::Output) -> T, expected: impl Fn(i64) -> T)
where
    D: DecodeNumber<Error = Error>,
    D::Output: Debug + PartialEq,
    T: Debug + PartialEq,
{
    marketforge_conformance::exact_cents(&decoder, CENTS, &observe, &expected);
    for &(_, cents) in CENTS {
        assert_eq!(
            observe(decode_i64_le(&decoder, &cents.to_le_bytes(), 2).unwrap()),
            expected(cents)
        );
    }
    for &text in MALFORMED {
        assert_eq!(decoder.decode_text(text), Err(Error::Malformed), "{text:?}");
    }
    for &text in OUT_OF_RANGE {
        assert_eq!(decoder.decode_text(text), Err(Error::Overflow), "{text:?}");
    }
    for bytes in [&[][..], &[0; 7], &[0; 9]] {
        assert_eq!(decode_i64_le(&decoder, bytes, 2), Err(Error::InvalidWidth));
    }
    for scale in [29, u32::MAX] {
        assert_eq!(decoder.decode_scaled(1, scale), Err(Error::InvalidScale));
    }
    for text in [b"1e-29".as_slice(), b"1e-2147483647"] {
        assert_eq!(decoder.decode_text(text), Err(Error::Inexact));
    }
    for text in [b"1e2147483648".as_slice(), b"1e-2147483648"] {
        assert_eq!(decoder.decode_text(text), Err(Error::Overflow));
    }
    // Failures leave metadata and precision intact.
    assert_eq!(
        observe(decoder.decode_text(b"12.35").unwrap()),
        expected(1235)
    );
}

#[test]
fn common_exact_contract() {
    verify_common(
        DecimalDecoder::new(Domain::Signed),
        |d| d,
        |n| Decimal::new(n, 2),
    );
    verify_common(
        FixedPointDecoder::new(2, Domain::Signed).unwrap(),
        |f| f.units(),
        |n| n,
    );
    verify_common(
        IntegerTickDecoder::new(Some(Decimal::new(5, 2)), Domain::Signed).unwrap(),
        |t| t.ticks(),
        |n| n / 5,
    );
}

#[test]
fn signed_bounds_and_next_values() {
    let fixed = FixedPointDecoder::new(2, Domain::Signed).unwrap();
    let ticks = IntegerTickDecoder::new(Some(Decimal::new(5, 2)), Domain::Signed).unwrap();
    for (number, decimal, price) in [
        (i64::MAX, "92233720368547758.07", "461168601842738790.35"),
        (i64::MIN, "-92233720368547758.08", "-461168601842738790.40"),
    ] {
        let value = fixed.decode_text(decimal.as_bytes()).unwrap();
        assert_eq!(value.units(), number);
        assert_eq!(fixed.to_decimal(value), Decimal::new(number, 2));
        let level = ticks.decode_text(price.as_bytes()).unwrap();
        assert_eq!(level.ticks(), number);
        assert_eq!(
            ticks.to_decimal(level).unwrap(),
            Decimal::from_str_exact(price).unwrap()
        );
        assert_eq!(fixed.decode_scaled(number, 2).unwrap(), value);
        assert_eq!(
            decode_i64_le(&fixed, &number.to_le_bytes(), 2).unwrap(),
            value
        );
        assert_eq!(fixed.decode_scaled(number, 1), Err(Error::Overflow));
    }
    for text in ["92233720368547758.08", "-92233720368547758.09"] {
        assert_eq!(fixed.decode_text(text.as_bytes()), Err(Error::Overflow));
    }
    for text in ["461168601842738790.40", "-461168601842738790.45"] {
        assert_eq!(ticks.decode_text(text.as_bytes()), Err(Error::Overflow));
    }
}

#[test]
fn decimal_exactness_and_boundaries() {
    let decimal = DecimalDecoder::new(Domain::Signed);
    assert_eq!(
        decimal.decode_text(b"79228162514264337593543950335.0000"),
        Ok(Decimal::MAX)
    );
    assert_eq!(
        decimal.decode_text(b"-79228162514264337593543950335"),
        Ok(Decimal::MIN)
    );
    assert_eq!(
        decimal.decode_text(b"79228162514264337593543950336"),
        Err(Error::Overflow)
    );
    assert_eq!(decimal.decode_text(b"7.98e-05"), Ok(Decimal::new(798, 7)));
    assert_eq!(
        decimal.decode_text(b"0.12345678901234567890123456789"),
        Err(Error::Inexact)
    );
    assert_eq!(decimal.decode_scaled(1, 28), Ok(Decimal::new(1, 28)));
    assert_eq!(
        decimal.decode_text(b"1000000000000000000000000000000000000000000000000000e-51"),
        Ok(Decimal::ONE)
    );
    assert_eq!(decimal.decode_text(b"0e2147483647"), Ok(Decimal::ZERO));
}

#[test]
fn reject_invalid_metadata_and_negative_fields() {
    let domain = Domain::NonNegative;
    assert_eq!(
        IntegerTickDecoder::new(None, domain).unwrap_err(),
        Error::MissingTick
    );
    for tick in [Decimal::ZERO, Decimal::new(-1, 2)] {
        assert_eq!(
            IntegerTickDecoder::new(Some(tick), domain).unwrap_err(),
            Error::InvalidTick
        );
    }
    assert_eq!(
        FixedPointDecoder::new(29, domain).unwrap_err(),
        Error::InvalidScale
    );
    let price = IntegerTickDecoder::new(Some(Decimal::new(50, 3)), domain).unwrap();
    assert_eq!(price.decode_text(b"-0.05"), Err(Error::Negative));
    assert_eq!(price.decode_scaled(-5, 2), Err(Error::Negative));
    let qty = FixedPointDecoder::new(3, domain).unwrap();
    assert_eq!(qty.decode_text(b"-1.000"), Err(Error::Negative));
    assert_eq!(qty.decode_text(b"0.0001"), Err(Error::Inexact));
    assert_eq!(
        DecimalDecoder::new(domain).decode_text(b"-1"),
        Err(Error::Negative)
    );
    assert_eq!(qty.decode_text(b"-0").unwrap().units(), 0);
}

#[test]
fn intermediate_alignment_and_decimal_conversion_cannot_wrap() {
    let fixed = FixedPointDecoder::new(28, Domain::Signed).unwrap();
    assert_eq!(fixed.decode_text(b"1e-28").unwrap().units(), 1);
    assert_eq!(fixed.decode_text(b"1e11"), Err(Error::Overflow));
    assert_eq!(fixed.decode_scaled(i64::MAX, 0), Err(Error::Overflow));
    let large = IntegerTickDecoder::new(Some(Decimal::MAX), Domain::Signed).unwrap();
    let twice = large
        .decode_text(b"158456325028528675187087900670")
        .unwrap();
    assert_eq!(twice.ticks(), 2);
    assert_eq!(large.to_decimal(twice), Err(Error::Overflow));
    let ordinary = IntegerTickDecoder::new(Some(Decimal::ONE), Domain::Signed).unwrap();
    let last = ordinary.decode_scaled(i64::MAX, 0).unwrap();
    assert_eq!(large.to_decimal(last), Err(Error::Overflow));
}

#[test]
fn divisibility_matches_integer_lattice_in_both_directions() {
    // All values are thousandths. A tick is exactly 25 thousandths.
    let price = IntegerTickDecoder::new(Some(Decimal::new(25, 3)), Domain::Signed).unwrap();
    for milli in -1000i64..=1000 {
        let result = price.decode_scaled(milli, 3);
        let token = format!("{milli}e-3");
        assert_eq!(price.decode_text(token.as_bytes()), result);
        if milli % 25 == 0 {
            let level = result.unwrap();
            assert_eq!(level.ticks(), milli / 25);
            assert_eq!(price.to_decimal(level).unwrap(), Decimal::new(milli, 3));
        } else {
            assert_eq!(result, Err(Error::Inexact));
        }
    }
}

#[test]
fn signed_binary_exponents() {
    use marketforge_sdk::numerical::DecodeExponent;
    let cents = FixedPointDecoder::new(2, Domain::Signed).unwrap();
    let quarter = IntegerTickDecoder::new(Some(Decimal::new(25, 2)), Domain::Signed).unwrap();
    let decimal = DecimalDecoder::new(Domain::NonNegative);
    for (m, e, units) in [
        (125, -2, 125),
        (-1250, -3, -125),
        (37, 0, 3700),
        (-32, 2, -320000),
    ] {
        assert_eq!(cents.decode_exponent(m, e).unwrap().units(), units);
        assert_eq!(quarter.decode_exponent(m, e).unwrap().ticks(), units / 25);
        assert_eq!(
            decimal.decode_exponent(m.abs(), e),
            Ok(Decimal::new(units.abs(), 2))
        );
    }
    assert_eq!(quarter.decode_exponent(1, -2), Err(Error::Inexact));
    assert_eq!(cents.decode_exponent(1, i8::MIN), Err(Error::Inexact));
    assert_eq!(decimal.decode_exponent(-1, 0), Err(Error::Negative));
    assert_eq!(decimal.decode_exponent(10, -29), Ok(Decimal::new(1, 28)));
    for e in [i8::MAX, i8::MIN] {
        assert_eq!(decimal.decode_exponent(0, e), Ok(Decimal::ZERO));
    }
    assert_eq!(cents.decode_exponent(1, i8::MAX), Err(Error::Overflow));
    assert_eq!(quarter.decode_exponent(i64::MAX, 0), Err(Error::Overflow));
}
