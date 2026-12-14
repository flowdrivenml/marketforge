//! Reuse B10 Criterion and HDR independently. No metered allocator here.
#[path = "../observe/mod.rs"]
mod observe;
use criterion::{BenchmarkGroup, Criterion, Throughput, measurement::WallTime};
use marketforge_measurement::Latencies;
use observe::{EXPECTED, Input, Runner, settings};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

struct Timing<'a>(BenchmarkGroup<'a, WallTime>);
impl Runner for Timing<'_> {
    fn run<M>(&mut self, label: &str, make: impl Fn() -> M, work: impl Fn(&mut M, &Input) -> i64) {
        let input = settings();
        let mut metrics = make();
        let mut frame = || work(black_box(&mut metrics), &input);
        assert_eq!(frame(), EXPECTED);
        self.0.bench_function(label, |b| b.iter(&mut frame));
        for trial in 0..5 {
            let mut histogram = Latencies::new(Duration::from_secs(1)).unwrap();
            for _ in 0..20_000 {
                let start = Instant::now();
                let result = frame();
                let elapsed = start.elapsed();
                assert_eq!(result, EXPECTED);
                histogram.record(elapsed).unwrap();
            }
            println!(
                "latency_ns {label} {trial} p50={} p99={} p999={}",
                histogram.quantile(0.5).unwrap().as_nanos(),
                histogram.quantile(0.99).unwrap().as_nanos(),
                histogram.quantile(0.999).unwrap().as_nanos()
            );
        }
    }
}

fn main() {
    let mut c = Criterion::default().without_plots().configure_from_args();
    {
        let mut t = Timing(c.benchmark_group("observability"));
        t.0.throughput(Throughput::Elements(1))
            .sample_size(50)
            .nresamples(10000)
            .warm_up_time(Duration::from_millis(250))
            .measurement_time(Duration::from_secs(1))
            .confidence_level(0.95);
        observe::suite(&mut t);
        t.0.finish();
    }
    c.final_summary();
}
