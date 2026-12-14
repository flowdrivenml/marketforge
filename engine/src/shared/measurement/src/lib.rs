//! Optional, thread-local duration distributions, independent of Engine and Workshop.
use hdrhistogram::{Histogram, errors::CreationError};
use std::time::Duration;

/// An empty distribution has no percentiles. Values are HDR bucket estimates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LatencySummary {
    pub count: u64,
    pub p50: Duration,
    pub p99: Duration,
}

/// Nanosecond samples with a strict upper bound and three significant digits.
pub struct Latencies {
    max_ns: u64,
    histogram: Histogram<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum LatencyError {
    #[error("duration exceeds the configured nanosecond range")]
    OutOfRange,
    #[error("invalid histogram configuration")]
    Configuration(#[from] CreationError),
}

impl Latencies {
    /// Reserve storage once. The limit must be at least two nanoseconds.
    pub fn new(max: Duration) -> Result<Self, LatencyError> {
        let max_ns = u64::try_from(max.as_nanos()).map_err(|_| LatencyError::OutOfRange)?;
        Ok(Self {
            max_ns,
            histogram: Histogram::new_with_bounds(1, max_ns, 3)?,
        })
    }

    /// Reject overflow even if the last allocated HDR bucket extends beyond the limit.
    pub fn record(&mut self, elapsed: Duration) -> Result<(), LatencyError> {
        if elapsed.as_nanos() > u128::from(self.max_ns) {
            return Err(LatencyError::OutOfRange);
        }
        self.histogram
            .record(elapsed.as_nanos() as u64)
            .map_err(|_| LatencyError::OutOfRange)
    }

    /// HDR returns the first occupied bucket's lower bound for zero and the
    /// selected bucket's upper bound otherwise. Clamp to the configured range.
    /// Invalid quantiles and empty histograms have no estimate.
    pub fn quantile(&self, q: f64) -> Option<Duration> {
        (!self.histogram.is_empty() && (0.0..=1.0).contains(&q))
            .then(|| Duration::from_nanos(self.histogram.value_at_quantile(q).min(self.max_ns)))
    }

    pub fn summary(&self) -> Option<LatencySummary> {
        Some(LatencySummary {
            count: self.histogram.len(),
            p50: self.quantile(0.50)?,
            p99: self.quantile(0.99)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_small_durations_and_no_samples() {
        let mut h = Latencies::new(Duration::from_micros(1)).unwrap();
        assert_eq!(h.summary(), None);
        assert_eq!(h.quantile(0.95), None);
        for ns in [0, 100, 100, 500, 1000] {
            h.record(Duration::from_nanos(ns)).unwrap();
        }
        assert_eq!(h.quantile(f64::NAN), None);
        assert_eq!(h.quantile(1.1), None);
        assert_eq!(h.quantile(0.95), Some(Duration::from_micros(1)));
        assert_eq!(
            h.summary(),
            Some(LatencySummary {
                count: 5,
                p50: Duration::from_nanos(100),
                p99: Duration::from_micros(1)
            })
        );
    }

    #[test]
    fn zero_quantile_uses_the_lower_edge_of_a_wide_bucket() {
        let mut h = Latencies::new(Duration::from_secs(1)).unwrap();
        h.record(Duration::from_nanos(4097)).unwrap();
        assert_eq!(h.quantile(0.0), Some(Duration::from_nanos(4096)));
        assert_eq!(h.quantile(1.0), Some(Duration::from_nanos(4099)));
    }

    #[test]
    fn invalid_bounds_and_oversized_samples_do_not_saturate() {
        for limit in [Duration::ZERO, Duration::from_nanos(1), Duration::MAX] {
            assert!(Latencies::new(limit).is_err());
        }
        let max = Duration::from_millis(1);
        let mut h = Latencies::new(max).unwrap();
        h.record(max).unwrap();
        for duration in [max + Duration::from_nanos(1), Duration::MAX] {
            assert_eq!(h.record(duration), Err(LatencyError::OutOfRange));
        }
        assert_eq!(
            h.summary(),
            Some(LatencySummary {
                count: 1,
                p50: max,
                p99: max
            })
        );
    }
}
