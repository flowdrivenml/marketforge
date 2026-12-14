//! Reusable contract cases. Construction and representation adapters live with each implementation.
#[cfg(feature = "books")]
pub mod books;
#[cfg(feature = "http")]
pub mod http;
#[cfg(feature = "websocket")]
pub mod websocket;

use marketforge_sdk::numerical::DecodeNumber;

/// C01.1 and C01.2 on the exact intersection selected by the caller.
/// The supplied coefficients are the oracle, never another decoder.
pub fn exact_cents<D: DecodeNumber, T: PartialEq + std::fmt::Debug>(
    decoder: &D,
    cases: &[(&[u8], i64)],
    observe: impl Fn(D::Output) -> T,
    expected: impl Fn(i64) -> T,
) where
    D::Error: std::fmt::Debug,
{
    assert!(!cases.is_empty());
    for &(text, cents) in cases {
        assert_eq!(
            observe(decoder.decode_text(text).unwrap()),
            expected(cents),
            "{text:?}"
        );
        assert_eq!(
            observe(decoder.decode_scaled(cents, 2).unwrap()),
            expected(cents)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct WrongScale;
    impl DecodeNumber for WrongScale {
        type Output = i64;
        type Error = ();
        fn decode_text(&self, _: &[u8]) -> Result<i64, ()> {
            Ok(12)
        }
        fn decode_scaled(&self, m: i64, _: u32) -> Result<i64, ()> {
            Ok(m)
        }
    }
    #[test]
    #[should_panic(expected = "left == right")]
    fn rejects_truncated_cents() {
        exact_cents(&WrongScale, &[(b"12.35", 1235)], |n| n, |n| n);
    }
}
