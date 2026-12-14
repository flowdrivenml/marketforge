use marketforge_observability::{Counter, Elapsed, FrameMetrics, Gauge, Health, Metrics, Reporter};
use marketforge_sdk::observability::{Observe, Signal::*, Timer};
use std::time::Duration;

#[test]
fn independent_counts_gauge_and_duration() {
    let mut m = Metrics {
        frames: Counter::default(),
        rows: Counter::default(),
        batch: Gauge::default(),
        health: (),
        early_rows: Counter::default(),
        decode: Elapsed::default(),
        consume: (),
        total: (),
    };
    assert!(!m.batch.populated);
    m.early(2);
    m.delivered((), Duration::from_nanos(4), (), 5);
    m.delivered((), Duration::from_nanos(3), (), 1);
    assert_eq!(
        (
            m.frames.value,
            m.rows.value,
            m.batch.value,
            m.early_rows.value
        ),
        (2, 6, 1, 2)
    );
    assert!(m.batch.populated);
    assert_eq!(m.decode.0.as_nanos(), 7);
    m.decode.record(Duration::MAX);
    assert_eq!(m.decode.0, Duration::MAX);
    m.rows.observe(u64::MAX);
    assert!(m.rows.overflow);
    assert_eq!(m.rows.value, u64::MAX);
    assert!(!m.frames.overflow);
    assert_eq!(size_of::<Metrics>(), 0);
}

#[test]
fn stalls_and_recovery_preserve_distinct_health_dimensions() {
    let mut h = Health::default();
    h.observe(Connected);
    assert!(h.connected && !h.live && !h.valid);
    h.observe(Activity);
    assert!(h.live && !h.valid);
    h.observe(Progress);
    h.observe(Stalled);
    assert!(h.connected && h.valid && !h.live && h.degraded);
    h.observe(Invalidated);
    assert!(!h.valid);
    h.observe(Activity);
    assert!(h.live && !h.valid && h.degraded);
    h.observe(Progress);
    assert!(h.live && h.valid && !h.degraded);
    h.observe(Rejected);
    assert!(h.live && !h.valid && h.degraded);
    h.observe(Disconnected);
    h.observe(Progress);
    assert!(!h.connected && !h.live && !h.valid && h.degraded);
    assert_eq!(h.progress, 2);
    h.observe(Connected);
    h.observe(Progress);
    assert!(h.live && h.valid && !h.degraded);
    assert_eq!(h.progress, 3);
}

#[test]
fn rejected_snapshots_are_rate_limited() {
    let ns = Duration::from_nanos;
    assert!(Reporter::new(Duration::ZERO).is_none());
    let mut reporter = Reporter::new(ns(10)).unwrap();
    let mut counter = Counter::default();
    counter.observe(4);
    assert_eq!(
        reporter.poll(ns(20), || counter.value, |_| Err("full")),
        Err("full")
    );
    counter.observe(7);
    for now in [19, 20, 29] {
        assert_eq!(
            reporter.poll(ns(now), || panic!(), |_| Ok::<_, ()>(())),
            Ok(false)
        );
    }
    let mut result = 0;
    assert_eq!(
        reporter.poll(
            ns(30),
            || counter.value,
            |n| {
                result = n;
                Ok::<_, ()>(())
            }
        ),
        Ok(true)
    );
    assert_eq!(result, 11);
}

#[cfg(feature = "distribution")]
#[test]
fn sampling_attempts_and_strict_bounds() {
    use marketforge_observability::Distribution;
    let ns = Duration::from_nanos;
    let mut d = Distribution::new(ns(100), 3.try_into().unwrap()).unwrap();
    assert!(d.snapshot().summary.is_none());
    for (attempt, expected) in [
        Some(0),
        None,
        None,
        Some(50),
        None,
        None,
        Some(100),
        None,
        None,
        Some(101),
    ]
    .into_iter()
    .enumerate()
    {
        let mark = d.start();
        assert_eq!(mark.is_some(), expected.is_some(), "{attempt}");
        d.record(expected.map(ns));
    }
    let s = d.snapshot();
    assert_eq!(s.every.get(), 3);
    assert_eq!(s.rejected, 1);
    let summary = s.summary.unwrap();
    assert_eq!(
        (summary.count, summary.p50, summary.p99),
        (3, ns(50), ns(100))
    );
    assert_eq!(
        (s.min, s.mean, s.max),
        (Some(ns(0)), Some(ns(50)), Some(ns(100)))
    );
    assert_eq!((s.p95, s.p999), (Some(ns(100)), Some(ns(100))));
}
