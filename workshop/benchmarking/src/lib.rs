//! Workloads independent of timing backends and verification runners.
use std::hint::black_box;

use marketforge_sdk::numerical::DecodeNumber;

/// One complete pass through a fixed sequence of valid ASCII fields.
/// Construct and validate the decoder and fixture outside the measured operation.
/// Return the first error so a fast rejection cannot count as completed work.
pub fn decode_text_batch<D: DecodeNumber>(decoder: &D, tokens: &[&[u8]]) -> Result<(), D::Error> {
    for &token in tokens {
        black_box(decoder.decode_text(black_box(token))?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use marketforge_numerical::{Domain, Error, FixedPointDecoder};

    #[test]
    fn rejected_field_fails_the_batch() {
        let decoder = FixedPointDecoder::new(2, Domain::Signed).unwrap();
        assert_eq!(decode_text_batch(&decoder, &[b"1", b"-2.50"]), Ok(()));
        assert_eq!(
            decode_text_batch(&decoder, &[b"1", b"2.001", b"?"]),
            Err(Error::Inexact)
        );
    }
}
