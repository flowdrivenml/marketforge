use super::*;
use marketforge_measurement::{Latencies, LatencyError, LatencySummary};
use std::num::NonZeroU64;

/// Sample attempts 1, 1 + every, ... . A discarded attempt still advances
/// the schedule. Unselected attempts read no diagnostic clock.
pub struct Distribution {
    every: NonZeroU64,
    skip: u64,
    limit: Duration,
    histogram: Latencies,
    rejected: u64,
    accepted: u64,
    min: Duration,
    max: Duration,
    sum_ns: u128,
}

#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
    pub every: NonZeroU64,
    pub limit: Duration,
    pub rejected: u64,
    pub summary: Option<LatencySummary>,
    pub min: Option<Duration>,
    pub max: Option<Duration>,
    /// Arithmetic mean rounded down to whole nanoseconds.
    pub mean: Option<Duration>,
    pub p95: Option<Duration>,
    pub p999: Option<Duration>,
}

impl Distribution {
    pub fn new(limit: Duration, every: NonZeroU64) -> Result<Self, LatencyError> {
        Ok(Self {
            every,
            limit,
            histogram: Latencies::new(limit)?,
            skip: 0,
            rejected: 0,
            accepted: 0,
            min: Duration::MAX,
            max: Duration::ZERO,
            sum_ns: 0,
        })
    }

    pub fn snapshot(&self) -> Snapshot {
        let summary = self.histogram.summary();
        Snapshot {
            every: self.every,
            limit: self.limit,
            rejected: self.rejected,
            summary,
            min: summary.map(|_| self.min),
            max: summary.map(|_| self.max),
            mean: summary.map(|s| Duration::from_nanos((self.sum_ns / u128::from(s.count)) as u64)),
            p95: self.histogram.quantile(0.95),
            p999: self.histogram.quantile(0.999),
        }
    }
}

impl Timer for Distribution {
    type Mark = Option<Instant>;
    type Sample = Option<Duration>;
    fn start(&mut self) -> Self::Mark {
        if self.skip == 0 {
            self.skip = self.every.get() - 1;
            Some(Instant::now())
        } else {
            self.skip -= 1;
            None
        }
    }
    fn stop(&self, mark: Self::Mark) -> Self::Sample {
        mark.map(|t| t.elapsed())
    }
    fn record(&mut self, sample: Self::Sample) {
        let Some(elapsed) = sample else { return };
        if self.accepted == u64::MAX || self.histogram.record(elapsed).is_err() {
            self.rejected = self.rejected.saturating_add(1);
            return;
        }
        self.accepted += 1;
        self.min = self.min.min(elapsed);
        self.max = self.max.max(elapsed);
        // Each accepted duration and the maximum count fit u64.
        self.sum_ns += elapsed.as_nanos();
    }
}
