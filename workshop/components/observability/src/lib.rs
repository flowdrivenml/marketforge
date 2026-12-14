//! Single-owner collection. No reporter, task, shared lock or clock by default.
pub use marketforge_sdk::observability::FrameMetrics;
use marketforge_sdk::observability::{Observe, Signal, Timer};
use std::time::{Duration, Instant};

#[cfg(feature = "distribution")]
mod distribution;
#[cfg(feature = "distribution")]
pub use distribution::{Distribution, Snapshot};

#[derive(Default, Debug)]
pub struct Counter {
    pub value: u64,
    pub overflow: bool,
}
impl Observe<u64> for Counter {
    fn observe(&mut self, delta: u64) {
        self.value = self.value.checked_add(delta).unwrap_or_else(|| {
            self.overflow = true;
            u64::MAX
        });
    }
}

#[derive(Default, Debug)]
pub struct Gauge {
    pub value: u64,
    pub populated: bool,
}
impl Observe<u64> for Gauge {
    fn observe(&mut self, value: u64) {
        self.value = value;
        self.populated = true;
    }
}

#[derive(Default, Debug)]
pub struct Health {
    pub connected: bool,
    pub live: bool,
    pub valid: bool,
    pub degraded: bool,
    pub progress: u64,
}
impl Observe<Signal> for Health {
    fn observe(&mut self, signal: Signal) {
        match signal {
            Signal::Connected => {
                self.connected = true;
                self.live = false;
                self.valid = false;
            }
            Signal::Activity => self.live = self.connected,
            Signal::Progress if self.connected => {
                self.live = true;
                self.valid = true;
                self.degraded = false;
                self.progress = self.progress.saturating_add(1);
            }
            Signal::Progress => {}
            Signal::Stalled => {
                self.live = false;
                self.degraded = true;
            }
            Signal::Invalidated | Signal::Rejected => {
                self.valid = false;
                self.degraded = true;
            }
            Signal::Disconnected => {
                self.connected = false;
                self.valid = false;
                self.live = false;
            }
        }
    }
}

/// Sum of committed durations with saturation at Duration::MAX.
#[derive(Default)]
pub struct Elapsed(pub Duration);
impl Timer for Elapsed {
    type Mark = Instant;
    type Sample = Duration;
    fn start(&mut self) -> Instant {
        Instant::now()
    }
    fn stop(&self, mark: Instant) -> Duration {
        mark.elapsed()
    }
    fn record(&mut self, sample: Duration) {
        self.0 = self.0.saturating_add(sample);
    }
}

/// Independent selection for a frame-oriented pipeline.
#[derive(Default)]
pub struct Metrics<F = (), R = (), B = (), H = (), E = (), D = (), C = (), T = ()> {
    pub frames: F,
    pub rows: R,
    pub batch: B,
    pub health: H,
    pub early_rows: E,
    pub decode: D,
    pub consume: C,
    pub total: T,
}

impl<F, R, B, H, E, D, C, T> FrameMetrics for Metrics<F, R, B, H, E, D, C, T>
where
    F: Observe<u64>,
    R: Observe<u64>,
    B: Observe<u64>,
    H: Observe<Signal>,
    E: Observe<u64>,
    D: Timer,
    C: Timer,
    T: Timer,
{
    type Receipt = T::Mark;
    type Start = D::Mark;
    type Decoded = D::Sample;
    type Call = C::Mark;
    fn signal(&mut self, event: Signal) {
        self.health.observe(event);
    }
    fn received(&mut self) -> Self::Receipt {
        self.total.start()
    }
    fn begin(&mut self) -> Self::Start {
        self.decode.start()
    }
    fn decoded(&self, start: Self::Start) -> Self::Decoded {
        self.decode.stop(start)
    }
    fn early(&mut self, rows: usize) {
        self.early_rows.observe(rows as u64);
    }
    fn calling(&mut self) -> Self::Call {
        self.consume.start()
    }
    #[inline]
    fn delivered(
        &mut self,
        receipt: Self::Receipt,
        decoded: Self::Decoded,
        start: Self::Call,
        rows: usize,
    ) {
        let call = self.consume.stop(start);
        let end = self.total.stop(receipt);
        self.consume.record(call);
        self.total.record(end);
        self.decode.record(decoded);
        self.frames.observe(1);
        self.rows.observe(rows as u64);
        self.batch.observe(rows as u64);
        self.signal(Signal::Progress);
    }
}

/// Pull snapshots at most once per interval. A failed sink consumes the
/// interval to bound retry pressure. Call from a reporting boundary only.
pub struct Reporter {
    interval: Duration,
    last: Option<Duration>,
}
impl Reporter {
    pub fn new(interval: Duration) -> Option<Self> {
        (!interval.is_zero()).then_some(Self {
            interval,
            last: None,
        })
    }

    pub fn poll<S, E>(
        &mut self,
        now: Duration,
        snapshot: impl FnOnce() -> S,
        sink: impl FnOnce(S) -> Result<(), E>,
    ) -> Result<bool, E> {
        if self
            .last
            .is_some_and(|last| now.saturating_sub(last) < self.interval)
        {
            return Ok(false);
        }
        self.last = Some(now);
        sink(snapshot()).map(|()| true)
    }
}
