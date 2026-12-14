//! Bounded preloaded smoke workload. No network, wire decoding or file I/O in the loop.
use marketforge_conversion::{Denomination::*, causal::*};
use marketforge_numerical::{Domain, FixedPointDecoder};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let instrument = Instrument {
        exchange: Exchange::Bybit,
        market: Market::Linear,
        symbol: "BTCUSDT",
        revision: 1,
        base: "BTC",
        quote: "USDT",
        contract: None,
    };
    let source = Source {
        instrument,
        stream: "tickers",
        kind: Kind::Mark,
        basis: Basis::Service,
        precision: Precision::Millis,
    };
    let policy = Policy {
        boundary: Boundary::Before,
        max_age_ns: 1_000_000_000,
    };
    let stamp = |ms: i128| Stamp {
        ns: ms * 1_000_000,
        precision: Precision::Millis,
    };
    let mut history = History::new(source, 64).unwrap();
    for index in 0..64 {
        let point = Observation {
            event: stamp(index),
            available: Availability {
                ns: index as u64,
                ordinal: 0,
            },
            price: Some((60000 + index as i64).into()),
        };
        history.observe(source, point).unwrap();
    }
    let output = FixedPointDecoder::new(2, Domain::NonNegative).unwrap();
    let d = Decision {
        event: stamp(64),
        known: Availability { ns: 64, ordinal: 0 },
    };
    let selected = history.select(source, d, policy).unwrap();
    let consume = |selected| {
        instrument
            .reference(
                black_box(2.into()),
                Base,
                Quote,
                Reference {
                    source,
                    policy,
                    selected,
                },
                d,
                &output,
            )
            .unwrap()
            .value
            .units()
    };
    assert_eq!(consume(selected), 12_012_600);
    fn run(label: &str, mut work: impl FnMut()) {
        let operations = 100_000;
        let start = Instant::now();
        for _ in 0..operations {
            work();
        }
        println!(
            "{label} {operations} operations in {} ns",
            start.elapsed().as_nanos()
        );
    }
    run("selection", || {
        black_box(history.select(source, black_box(d), policy).unwrap());
    });
    run("arithmetic", || {
        black_box(consume(black_box(selected)));
    });
    run("composed", || {
        black_box(consume(
            history.select(source, black_box(d), policy).unwrap(),
        ));
    });
}
