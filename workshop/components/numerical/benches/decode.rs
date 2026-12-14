//! Bounded component workload. Run after the conformance suite.
#[path = "../fixtures/common.rs"]
mod common;

use common::{CENTS, MALFORMED, OUT_OF_RANGE};
use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, FixedPointDecoder, IntegerTickDecoder,
};
use marketforge_sdk::numerical::DecodeNumber;
use std::{hint::black_box, time::Instant};

fn measure<T>(representation: &str, operation: &str, mut sample: impl FnMut(usize) -> T) {
    for i in 0..1_000 {
        black_box(sample(i));
    }
    const N: usize = 100_000;
    for repetition in 1..=3 {
        let start = Instant::now();
        for i in 0..N {
            black_box(sample(i));
        }
        let elapsed = start.elapsed();
        println!(
            "{representation} {operation} run={repetition} fields={N} elapsed_ns={} fields_per_s={:.0}",
            elapsed.as_nanos(),
            N as f64 / elapsed.as_secs_f64()
        );
    }
}

fn workload<D: DecodeNumber>(
    name: &str,
    init: impl Fn() -> D,
    correct: impl Fn(D::Output, i64) -> bool,
) {
    let decoder = init();
    for &(text, cents) in CENTS {
        assert!(
            decoder
                .decode_text(text)
                .is_ok_and(|value| correct(value, cents))
        );
        assert!(
            decoder
                .decode_scaled(cents, 2)
                .is_ok_and(|value| correct(value, cents))
        );
    }
    for &invalid in MALFORMED.iter().chain(OUT_OF_RANGE) {
        assert!(decoder.decode_text(invalid).is_err());
    }
    measure(name, "init", |_| init());
    measure(name, "text", |i| {
        decoder.decode_text(black_box(CENTS[i % CENTS.len()].0))
    });
    measure(name, "scaled", |i| {
        decoder.decode_scaled(black_box(CENTS[i % CENTS.len()].1), 2)
    });
    measure(name, "malformed", |i| {
        decoder.decode_text(black_box(MALFORMED[i % MALFORMED.len()]))
    });
    measure(name, "overflow", |i| {
        decoder.decode_text(black_box(OUT_OF_RANGE[i % OUT_OF_RANGE.len()]))
    });
}

fn main() {
    workload(
        "decimal",
        || DecimalDecoder::new(black_box(Domain::Signed)),
        |value, cents| value == Decimal::new(cents, 2),
    );
    workload(
        "fixed",
        || FixedPointDecoder::new(black_box(2), Domain::Signed).unwrap(),
        |value, cents| value.units() == cents,
    );
    let tick = Decimal::new(5, 2);
    workload(
        "ticks",
        || IntegerTickDecoder::new(Some(black_box(tick)), Domain::Signed).unwrap(),
        |value, cents| value.ticks() == cents / 5,
    );
}
