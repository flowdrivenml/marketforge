//! The measured binary uses the normal allocator.
#[path = "../analytics/mod.rs"]
mod analytics;
#[path = "../books/mod.rs"]
pub mod books;

use criterion::{BatchSize, BenchmarkGroup, Criterion, Throughput, measurement::WallTime};
use marketforge_measurement::Latencies;
use serde_json::json;
use std::{
    env, fs,
    hint::black_box,
    path::PathBuf,
    time::{Duration, Instant, SystemTime},
};

struct Clock<'a>(BenchmarkGroup<'a, WallTime>);
impl analytics::Runner for Clock<'_> {
    fn measure<T>(&mut self, label: &str, mut work: impl FnMut() -> T) {
        self.0.bench_function(label, |b| {
            if label.ends_with("-build") {
                b.iter_batched(|| (), |()| work(), BatchSize::PerIteration);
            } else {
                b.iter(&mut work);
            }
        });
        for trial in 0..3 {
            let mut histogram = Latencies::new(Duration::from_secs(1)).unwrap();
            for _ in 0..1024 {
                let start = Instant::now();
                let _result = black_box(work());
                histogram.record(start.elapsed()).unwrap();
            }
            let summary = histogram.summary().unwrap();
            println!(
                "analytics_latency={}",
                json!({"id":label,"trial":trial,"count":summary.count,"p50":summary.p50.as_nanos(),"p99":summary.p99.as_nanos()})
            );
        }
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
            env::temp_dir().join(format!("marketforge-analytics-{stamp}"))
        });
    fs::create_dir_all(&root).unwrap();
    fs::create_dir(root.join("analytics")).expect("use a fresh directory");
    let mut c = Criterion::default()
        .output_directory(&root)
        .without_plots()
        .configure_from_args();
    {
        let mut clock = Clock(c.benchmark_group("analytics"));
        clock
            .0
            .throughput(Throughput::Elements(1))
            .sample_size(20)
            .nresamples(10000)
            .warm_up_time(Duration::from_millis(50))
            .measurement_time(Duration::from_millis(150))
            .confidence_level(0.95);
        analytics::suite(&mut clock);
        clock.0.finish();
    }
    c.final_summary();
}
