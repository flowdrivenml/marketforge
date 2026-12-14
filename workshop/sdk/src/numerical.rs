//! Stateless decoding of one exact numeric field at a time.

/// Decode into a representation chosen by the consumer at composition time.
///
/// Successful results preserve the exact input value in the configured field
/// units. Reject malformed, out-of-domain or inexact inputs without rounding
/// or mutating the field configuration. No financial unit conversion occurs.
pub trait DecodeNumber {
    type Output;
    type Error;

    /// A complete ASCII integer, decimal or scientific token.
    fn decode_text(&self, input: &[u8]) -> Result<Self::Output, Self::Error>;

    /// Binary field after wire byte order has been resolved.
    /// The exact value is `mantissa * 10^(-scale)`.
    fn decode_scaled(&self, mantissa: i64, scale: u32) -> Result<Self::Output, Self::Error>;
}

/// Resolve a native signed exponent after the caller validates schema
/// sentinels. The value is exactly `mantissa * 10^exponent`.
pub trait DecodeExponent: DecodeNumber {
    fn decode_exponent(&self, mantissa: i64, exponent: i8) -> Result<Self::Output, Self::Error>;
}

/// Native preserves an unresolved wire unit. It cannot participate in conversion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Denomination {
    Native,
    Base,
    Quote,
    Contracts,
}
