use crate::Error;
use std::num::NonZeroU64;

/// Irregular event arrival intensity. All rates are per second.
pub struct ArrivalRate {
    half_life_ns: NonZeroU64,
    min_gap_ns: NonZeroU64,
    times: Option<(u64, u64)>,
    rate: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Intensity {
    /// Actual, unclamped elapsed time.
    pub gap_ns: u64,
    pub instantaneous: f64,
    /// Unavailable until five elapsed half-lives after the first event.
    pub estimate: Option<f64>,
}

impl ArrivalRate {
    pub fn new(half_life_ns: NonZeroU64, min_gap_ns: NonZeroU64) -> Self {
        Self {
            half_life_ns,
            min_gap_ns,
            times: None,
            rate: 0.0,
        }
    }

    pub fn observe(&mut self, time_ns: u64) -> Result<Option<Intensity>, Error> {
        let Some((start, last)) = self.times else {
            self.times = Some((time_ns, time_ns));
            return Ok(None);
        };
        let gap_ns = time_ns.checked_sub(last).ok_or(Error::Time)?;
        let gap = gap_ns.max(self.min_gap_ns.get()) as f64;
        let half = self.half_life_ns.get();
        let gain = -(-std::f64::consts::LN_2 * gap / half as f64).exp_m1();
        let instantaneous = 1e9 / gap;
        self.rate = (1.0 - gain) * self.rate + gain * instantaneous;
        self.times = Some((start, time_ns));
        Ok(Some(Intensity {
            gap_ns,
            instantaneous,
            estimate: ((time_ns - start) / half >= 5).then_some(self.rate),
        }))
    }
}
