//! One measured iteration processes every common cents token in order.
#[path = "../../components/numerical/fixtures/common.rs"]
mod common;

use criterion::{Criterion, Throughput};
use marketforge_benchmarking::decode_text_batch;
use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, FixedPointDecoder, IntegerTickDecoder,
};
use marketforge_sdk::numerical::DecodeNumber;
use std::{
    env, fs,
    path::PathBuf,
    time::{Duration, SystemTime},
};

fn verify<D: DecodeNumber>(decoder: &D, exact: impl Fn(D::Output, i64) -> bool) {
    for &(token, cents) in common::CENTS {
        assert!(decoder.decode_text(token).is_ok_and(|v| exact(v, cents)));
    }
    for &bad in common::MALFORMED.iter().chain(common::OUT_OF_RANGE) {
        assert!(decoder.decode_text(bad).is_err());
    }
}

fn main() {
    // Preflight every representation before measuring any of them.
    let decimal = DecimalDecoder::new(Domain::Signed);
    let fixed = FixedPointDecoder::new(2, Domain::Signed).unwrap();
    let ticks = IntegerTickDecoder::new(Some(Decimal::new(5, 2)), Domain::Signed).unwrap();
    verify(&decimal, |v, cents| v == Decimal::new(cents, 2));
    verify(&fixed, |v, cents| v.units() == cents);
    verify(&ticks, |v, cents| v.ticks().checked_mul(5) == Some(cents));
    let tokens: Vec<_> = common::CENTS.iter().map(|&(token, _)| token).collect();
    assert!(!tokens.is_empty());

    // Reserve a fresh group. Criterion's implicit comparisons against older
    // baselines would bypass Workshop's eligibility and provenance checks.
    let root = env::var_os("CRITERION_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let stamp = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            env::temp_dir().join(format!("marketforge-fields-{stamp}"))
        });
    fs::create_dir_all(&root).unwrap();
    fs::create_dir(root.join("cents")).expect("use a fresh CRITERION_HOME per run");
    println!("Criterion evidence directory {}", root.display());
    let mut criterion = Criterion::default()
        .output_directory(&root)
        .without_plots()
        .configure_from_args();
    let mut group = criterion.benchmark_group("cents");
    group
        .sample_size(20)
        .warm_up_time(Duration::from_millis(100))
        .measurement_time(Duration::from_millis(250))
        .confidence_level(0.95)
        .throughput(Throughput::Elements(tokens.len() as u64));
    group.bench_function("decimal", |b| {
        b.iter(|| decode_text_batch(&decimal, &tokens).unwrap())
    });
    group.bench_function("fixed", |b| {
        b.iter(|| decode_text_batch(&fixed, &tokens).unwrap())
    });
    group.bench_function("ticks", |b| {
        b.iter(|| decode_text_batch(&ticks, &tokens).unwrap())
    });
    group.finish();
    criterion.final_summary();
}
