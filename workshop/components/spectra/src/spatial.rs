use crate::{Error, Side, Tick};
use marketforge_conversion::causal::Selected;
use marketforge_depth::Level;
use marketforge_sdk::depth::{Side as Resting, Top};
use std::num::NonZeroU64;

/// Signed base volume per fixed execution-price interval, left closed.
/// Keep the origin and width constant for the entire sampling interval.
pub struct Footprint<const N: usize> {
    origin: i64,
    width: NonZeroU64,
    buckets: [i128; N],
}

impl<const N: usize> Footprint<N> {
    pub fn new(origin: i64, width: NonZeroU64) -> Result<Self, Error> {
        if N == 0 || origin < 0 {
            return Err(Error::Grid);
        }
        Ok(Self {
            origin,
            width,
            buckets: [0; N],
        })
    }

    pub fn push(&mut self, tick: Tick) -> Result<(), Error> {
        tick.validate()?;
        let distance = u64::try_from(tick.price - self.origin).map_err(|_| Error::Grid)?;
        let index = usize::try_from(distance / self.width).map_err(|_| Error::Grid)?;
        let bucket = self.buckets.get_mut(index).ok_or(Error::Grid)?;
        let amount = i128::from(tick.quantity);
        *bucket = bucket
            .checked_add(if tick.side == Side::Buy {
                amount
            } else {
                -amount
            })
            .ok_or(Error::Overflow)?;
        Ok(())
    }

    pub fn close(&mut self) -> [i128; N] {
        std::mem::replace(&mut self.buckets, [0; N])
    }
}

/// Exact per-rank spread in basis points is spread_bps_numerator / twice_mid.
/// Depth quantities remain in the publication's original units.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Ladder<const N: usize> {
    pub twice_mid: i128,
    pub spread_bps_numerator: [i128; N],
    pub bids: [i64; N],
    pub asks: [i64; N],
}

/// Read one committed, authoritative publication. Never fill missing ranks.
pub fn ladder<'a, const N: usize>(
    book: &'a impl Top<Level<'a> = Level<i64, i64>>,
) -> Result<Ladder<N>, Error> {
    let bids = book.top(Resting::Bid, N);
    let asks = book.top(Resting::Ask, N);
    if N == 0 || !bids.complete || !asks.complete {
        return Err(Error::Depth);
    }
    let mut result = Ladder {
        twice_mid: 0,
        spread_bps_numerator: [0; N],
        bids: [0; N],
        asks: [0; N],
    };
    let mut rows = bids.levels.zip(asks.levels);
    for rank in 0..N {
        let (bid, ask) = rows.next().ok_or(Error::Depth)?;
        if bid.price <= 0 || ask.price <= bid.price || bid.quantity <= 0 || ask.quantity <= 0 {
            return Err(Error::Depth);
        }
        if rank == 0 {
            result.twice_mid = i128::from(ask.price) + i128::from(bid.price);
        }
        result.spread_bps_numerator[rank] = i128::from(ask.price - bid.price) * 20_000;
        result.bids[rank] = bid.quantity;
        result.asks[rank] = ask.quantity;
    }
    Ok(result)
}

/// Signed left-minus-right price at one decision. Returns integer units and
/// decimal scale. Retain the supplied selections as the as-of evidence.
pub fn cross_market(left: Selected<'_>, right: Selected<'_>) -> Result<(i128, u32), Error> {
    let a = left.source();
    let b = right.source();
    if left.decision() != right.decision()
        || (a.instrument.exchange == b.instrument.exchange
            && a.instrument.market == b.instrument.market
            && a.instrument.symbol == b.instrument.symbol)
        || a.instrument.base != b.instrument.base
        || a.instrument.quote != b.instrument.quote
        || a.kind != b.kind
        || a.basis != b.basis
    {
        return Err(Error::Reference);
    }
    let scale = left.price().scale().max(right.price().scale());
    let units = |selected: Selected<'_>| {
        let price = selected.price();
        price
            .mantissa()
            .checked_mul(10_i128.pow(scale - price.scale()))
            .ok_or(Error::Overflow)
    };
    Ok((units(left)? - units(right)?, scale))
}

/// Snapshot state and trade volume over the preceding interval in the same
/// fixed grid and quantity units. The caller supplies both from aligned feeds.
pub struct LiquidityState<const N: usize> {
    time_ns: u64,
    visible: [u64; N],
    traded: [u64; N],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LiquidityInterval<const N: usize> {
    pub duration_ns: u64,
    /// Per-bucket quantity × ns. Divide the sum by the total interval length
    /// for the time-weighted average under a last-observation hold.
    pub exposure: [u128; N],
    pub withdrawal: [u128; N],
    pub provision: [u128; N],
}

impl<const N: usize> LiquidityState<N> {
    pub fn new(time_ns: u64, visible: [u64; N], traded: [u64; N]) -> Result<Self, Error> {
        if N == 0 {
            return Err(Error::Grid);
        }
        Ok(Self {
            time_ns,
            visible,
            traded,
        })
    }

    pub fn advance(
        &mut self,
        time_ns: u64,
        visible: [u64; N],
        traded: [u64; N],
    ) -> Result<LiquidityInterval<N>, Error> {
        if time_ns <= self.time_ns {
            return Err(Error::Time);
        }
        let duration_ns = time_ns - self.time_ns;
        let mut output = LiquidityInterval {
            duration_ns,
            exposure: [0; N],
            withdrawal: [0; N],
            provision: [0; N],
        };
        for index in 0..N {
            let previous = i128::from(self.visible[index]) - i128::from(self.traded[index]);
            let current = i128::from(visible[index]) - i128::from(traded[index]);
            output.exposure[index] = u128::from(self.visible[index]) * u128::from(duration_ns);
            let change = current - previous;
            if change < 0 {
                output.withdrawal[index] = change.unsigned_abs();
            } else {
                output.provision[index] = change as u128;
            }
        }
        *self = Self {
            time_ns,
            visible,
            traded,
        };
        Ok(output)
    }
}
