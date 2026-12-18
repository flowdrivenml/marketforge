//! Exact features over already normalized, authoritative observations.
//! Keep one instance per instrument revision, stream and set of field units.
//! Consumers own continuity and reset state on invalidation.
mod intensity;
mod spatial;
pub use intensity::{ArrivalRate, Intensity};
pub use spatial::{Footprint, Ladder, LiquidityInterval, LiquidityState, cross_market, ladder};

use marketforge_numerical::FixedPoint;
use marketforge_sdk::numerical::Denomination;
pub use marketforge_trades::normalize::Side;
use marketforge_trades::{Group, normalize::Execution};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU64;

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
    #[error("expected positive prices and quantities")]
    Values,
    #[error("expected an individual execution with base quantity")]
    Units,
    #[error("invalid or decreasing event time")]
    Time,
    #[error("financial accumulator overflow")]
    Overflow,
    #[error("incomplete or crossed depth")]
    Depth,
    #[error("incompatible reference sources or decisions")]
    Reference,
    #[error("outside the declared price grid")]
    Grid,
}

/// One individual execution in fixed price and base quantity units.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tick {
    pub time_ns: u64,
    pub price: i64,
    pub quantity: i64,
    #[serde(deserialize_with = "side")]
    pub side: Side,
}

fn side<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Side, D::Error> {
    match String::deserialize(input)?.as_str() {
        "buy" => Ok(Side::Buy),
        "sell" => Ok(Side::Sell),
        _ => Err(serde::de::Error::custom("expected buy or sell")),
    }
}

impl Tick {
    /// Pass the denomination of the normalization output, after any conversion.
    pub fn from_execution<M>(
        row: &Execution<'_, FixedPoint, FixedPoint, M>,
        unit: Denomination,
    ) -> Result<Self, Error> {
        if row.group != Group::Individual || unit != Denomination::Base {
            return Err(Error::Units);
        }
        let tick = Self {
            time_ns: row.event_ns.try_into().map_err(|_| Error::Time)?,
            price: row.price.units(),
            quantity: row.quantity.units(),
            side: row.side,
        };
        tick.validate()?;
        Ok(tick)
    }

    fn validate(self) -> Result<(), Error> {
        if self.price <= 0 || self.quantity <= 0 {
            return Err(Error::Values);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sampling {
    Ticks,
    Volume,
    Notional,
    TimeNs,
    TickImbalance,
    VolumeImbalance,
    NotionalImbalance,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Bar {
    pub first_ns: u64,
    pub last_ns: u64,
    /// Event time of the input proving closure. This is not a receive clock.
    pub available_ns: Option<u64>,
    pub open: i64,
    pub high: i64,
    pub low: i64,
    pub close: i64,
    pub ticks: u64,
    pub volume: i128,
    pub buy_volume: i128,
    pub sell_volume: i128,
    pub delta: i128,
    /// Exact quote units scaled by 10^(price_scale + quantity_scale).
    pub notional: i128,
}

/// Exact candle lengths in the bar's price units. The signed body is
/// positive on rising bars. Normalized lengths share the same denominator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Candle {
    pub range: i64,
    pub body: i64,
    pub upper_wick: i64,
    pub lower_wick: i64,
}

impl Candle {
    /// Denominator for dimensionless ratios. Flat bars have no defined ratios.
    pub fn denominator(self) -> Option<NonZeroU64> {
        NonZeroU64::new(self.range.try_into().ok()?)
    }
}

impl Bar {
    /// Only completed, valid OHLC measurements can describe a candle.
    pub fn candle(&self) -> Option<Candle> {
        let top = self.open.max(self.close);
        let bottom = self.open.min(self.close);
        if self.ticks == 0
            || self.low <= 0
            || self.low > bottom
            || self.high < top
            || self.first_ns > self.last_ns
            || self.available_ns? < self.last_ns
        {
            return None;
        }
        Some(Candle {
            range: self.high - self.low,
            body: self.close - self.open,
            upper_wick: self.high - top,
            lower_wick: bottom - self.low,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Pending {
    bar: Bar,
    imbalance: i128,
}

impl Pending {
    fn append(&mut self, tick: Tick, sampling: Sampling) -> Result<i128, Error> {
        let bar = &mut self.bar;
        if bar.ticks == 0 {
            bar.first_ns = tick.time_ns;
            bar.open = tick.price;
            bar.low = tick.price;
        }
        bar.last_ns = tick.time_ns;
        bar.high = bar.high.max(tick.price);
        bar.low = bar.low.min(tick.price);
        bar.close = tick.price;
        bar.ticks = bar.ticks.checked_add(1).ok_or(Error::Overflow)?;
        let quantity = i128::from(tick.quantity);
        let value = i128::from(tick.price) * quantity;
        bar.notional = bar.notional.checked_add(value).ok_or(Error::Overflow)?;
        // Positive integer prices bound total volume and every signed subtotal
        // by the already checked sum of notionals.
        bar.volume += quantity;
        let sign = match tick.side {
            Side::Buy => {
                bar.buy_volume += quantity;
                1
            }
            Side::Sell => {
                bar.sell_volume += quantity;
                -1
            }
        };
        bar.delta += sign * quantity;
        Ok(match sampling {
            Sampling::TimeNs => 0,
            Sampling::Ticks => i128::from(bar.ticks),
            Sampling::Volume => bar.volume,
            Sampling::Notional => bar.notional,
            Sampling::VolumeImbalance => bar.delta.abs(),
            Sampling::TickImbalance | Sampling::NotionalImbalance => {
                self.imbalance += sign
                    * if sampling == Sampling::TickImbalance {
                        1
                    } else {
                        value
                    };
                self.imbalance.abs()
            }
        })
    }
}

/// A single ordered stream. Whole trades stay in the bar crossing a threshold.
pub struct Bars {
    sampling: Sampling,
    threshold: NonZeroU64,
    last: Option<u64>,
    pending: Pending,
}

impl Bars {
    pub fn new(sampling: Sampling, threshold: NonZeroU64) -> Self {
        Self {
            sampling,
            threshold,
            last: None,
            pending: Pending::default(),
        }
    }

    pub fn partial(&self) -> Option<Bar> {
        (self.pending.bar.ticks != 0).then_some(self.pending.bar)
    }

    /// Reject without mutation. The caller must repair any missing coverage
    /// before continuing. Discard the instance on a generation break.
    pub fn push(&mut self, tick: Tick) -> Result<Option<Bar>, Error> {
        tick.validate()?;
        if self.last.is_some_and(|last| tick.time_ns < last) {
            return Err(Error::Time);
        }
        let limit = self.threshold.get();
        let rollover = self.sampling == Sampling::TimeNs
            && self
                .last
                .is_some_and(|last| last.div_ceil(limit) != tick.time_ns.div_ceil(limit));
        let mut next = if rollover {
            Pending::default()
        } else {
            self.pending
        };
        let measure = next.append(tick, self.sampling)?;
        let mut closed = if rollover {
            Some(self.pending.bar)
        } else if measure >= i128::from(limit) {
            Some(std::mem::take(&mut next).bar)
        } else {
            None
        };
        if let Some(bar) = &mut closed {
            bar.available_ns = Some(tick.time_ns);
        }
        self.last = Some(tick.time_ns);
        self.pending = next;
        Ok(closed)
    }
}
