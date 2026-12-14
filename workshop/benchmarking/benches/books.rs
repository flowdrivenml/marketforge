//! Timing only. The allocation probe lives in a separate verification executable.
#[path = "../books/mod.rs"]
mod books;

use books::{Runner, Store, Trace};
use criterion::{BenchmarkGroup, Criterion, Throughput, measurement::WallTime};
use marketforge_measurement::Latencies;
use serde_json::json;
use std::{
    env,
    fmt::Debug,
    fs,
    path::PathBuf,
    time::{Duration, Instant, SystemTime},
};

struct Timing<'a>(BenchmarkGroup<'a, WallTime>);
impl Runner for Timing<'_> {
    fn run<Q, B>(&mut self, trace: Trace<Q>, make: impl Fn() -> B)
    where
        Q: Copy + From<i16> + Debug + Eq,
        B: Store<Q>,
    {
        let mut book = make();
        trace.initialize(&mut book);
        trace.cycle::<true>(&mut book);
        self.0
            .throughput(Throughput::Elements(trace.case.operations));
        self.0.bench_function(trace.case.id(), |b| {
            b.iter(|| trace.cycle::<false>(&mut book))
        });
        trace.cycle::<true>(&mut book);

        // Independent, closed-loop trace samples. Exclude recording and reporting.
        let mut initialization = Vec::new();
        let mut distributions = Vec::new();
        for _ in 0..3 {
            // Separate constructor + first validated snapshot. Do not time teardown.
            let mut initial = Latencies::new(Duration::from_secs(1)).unwrap();
            for _ in 0..512 {
                let start = Instant::now();
                let mut fresh = make();
                trace.initialize(&mut fresh);
                std::hint::black_box(&fresh);
                initial.record(start.elapsed()).unwrap();
            }
            let init = initial.summary().unwrap();
            initialization.push(json!({
                "count": init.count, "p50_ns": init.p50.as_nanos(),
                "p99_ns": init.p99.as_nanos()
            }));
            let mut histogram = Latencies::new(Duration::from_secs(1)).unwrap();
            let mut instance = make();
            trace.initialize(&mut instance);
            trace.cycle::<true>(&mut instance);
            for _ in 0..512 {
                let start = Instant::now();
                trace.cycle::<false>(&mut instance);
                histogram.record(start.elapsed()).unwrap();
            }
            trace.cycle::<true>(&mut instance);
            let summary = histogram.summary().unwrap();
            distributions.push(json!({
                "count": summary.count, "p50_ns": summary.p50.as_nanos(),
                "p99_ns": summary.p99.as_nanos()
            }));
        }
        println!(
            "book_latency={}",
            json!({
                "case": trace.case, "id": trace.case.id(), "distributions": distributions,
                "initialization": initialization
            })
        );
    }
}

fn main() {
    let root = env::var_os("CRITERION_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let stamp = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            env::temp_dir().join(format!("marketforge-books-{stamp}"))
        });
    fs::create_dir_all(&root).unwrap();
    fs::create_dir(root.join("books")).expect("use a fresh CRITERION_HOME per run");
    println!("Criterion evidence directory {}", root.display());
    let mut criterion = Criterion::default()
        .output_directory(&root)
        .without_plots()
        .configure_from_args();
    {
        let mut timing = Timing(criterion.benchmark_group("books"));
        timing
            .0
            .sample_size(10)
            .nresamples(10000)
            .warm_up_time(Duration::from_millis(25))
            .measurement_time(Duration::from_millis(75))
            .confidence_level(0.95);
        books::suite(&mut timing);
        timing.0.finish();
    }
    criterion.final_summary();
}
