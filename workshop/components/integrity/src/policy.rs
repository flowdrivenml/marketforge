use super::*;
use marketforge_depth_decoding::{Encoding, Exchange::*, Market::*, Metadata};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Policy {
    Observation,
    SpotRange,
    FuturesRange,
    GateRange,
    GateObu,
    GateImage,
    BitgetChain,
    OkxChain,
    BybitCross,
    BybitFull,
}

impl Policy {
    /// Input routes must come from a catalog-bound D02 decoder.
    pub fn select(r: Route<'_>) -> Result<Self> {
        use Policy::*;
        if r.rest {
            return Err(Error::Binding);
        }
        let profile = match (r.exchange, r.name, r.market) {
            (Exchange::Bybit, "orderbook", _) if r.depth == Some(1) => Observation,
            (Binance, "partialDepth", _)
            | (GateIo, "order_book", Spot)
            | (GateIo, "rpi_order_book", _)
            | (Okx, "books5", _)
            | (Bitget, "books1" | "books5" | "rpi-books1" | "rpi-books5" | "rpi-books50", _) => {
                Observation
            }
            (Binance, "depth", Spot) => SpotRange,
            (Binance, "depth", Linear | Inverse) | (Binance, "rpiDepth", Linear) => FuturesRange,
            (GateIo, "order_book_update", _) => GateRange,
            (GateIo, "obu" | "rpi_obu", _) => GateObu,
            (GateIo, "order_book", _) => GateImage,
            (Bitget, "books" | "books50" | "rpi-books", _) => BitgetChain,
            (Okx, "books" | "books-rpi", _) => OkxChain,
            (Exchange::Bybit, "orderbook" | "orderbook.rpi", _) => Policy::BybitCross,
            (Exchange::Bybit, "orderbook.full", _) => BybitFull,
            _ => return Err(Error::Binding),
        };
        match (r.exchange, r.name, r.market, r.encoding) {
            (_, _, _, Encoding::Json)
            | (
                Bitget,
                "books1" | "books50",
                _,
                Encoding::Sbe {
                    schema_id: 1,
                    version: 5,
                },
            )
            | (
                GateIo,
                _,
                Linear,
                Encoding::Sbe {
                    schema_id: 1,
                    version: 1,
                },
            ) => Ok(profile),
            _ => Err(Error::Binding),
        }
    }

    pub(crate) fn snapshot(self, m: Metadata<'_>) -> Result<()> {
        let p = m.sequence.previous;
        let allowed = match self {
            Self::OkxChain => p == Some(-1),
            Self::BitgetChain => p == Some(0),
            Self::BybitCross => m.cross_sequence.is_some(),
            Self::GateImage | Self::GateRange | Self::GateObu => true,
            _ => false,
        };
        if allowed {
            Ok(())
        } else {
            Err(Error::Sequence)
        }
    }

    pub(crate) fn delta(self, old: Baseline, next: Baseline, empty: bool) -> Result<Decision> {
        use Decision::*;
        use Policy::*;
        let last = old.last;
        let id = next.last;
        let prev = next.sequence.previous;
        match self {
            GateObu => {
                if next.first()? != last + 1 {
                    return Err(Error::Gap);
                }
            }
            SpotRange | GateRange | FuturesRange => {
                let start = next.first()?;
                if id < last {
                    return Ok(Stale);
                }
                if id == last {
                    return Err(Error::Conflict);
                }
                // Futures IDs can skip between messages. Link by pu, not U=u+1.
                if self == FuturesRange {
                    if prev != Some(last) || start <= last {
                        return Err(Error::Gap);
                    }
                } else if start > last + 1 {
                    return Err(Error::Gap);
                }
            }
            OkxChain | BitgetChain => {
                if self == BitgetChain && prev == Some(0) {
                    return Err(Error::Reset);
                }
                if prev != Some(last) {
                    return Err(Error::Gap);
                }
                if id == last {
                    return if self == OkxChain && empty {
                        Ok(Keepalive)
                    } else {
                        Err(Error::Conflict)
                    };
                }
                if id < last {
                    return if self == OkxChain || next.bitget_maintenance {
                        Ok(LinkedReset)
                    } else {
                        Err(Error::Reset)
                    };
                }
            }
            BybitCross | BybitFull => {
                let (a, b) = old.cross.zip(next.cross).ok_or(Error::Sequence)?;
                if id == 1 {
                    return Err(Error::Reset);
                }
                if id < last && b <= a {
                    return Ok(Stale);
                }
                if id <= last || b < a || (self == BybitCross && next.older_time(old)) {
                    return Err(Error::Conflict);
                }
                if self == BybitFull && id != last + 1 {
                    return Err(Error::Gap);
                }
            }
            GateImage => {
                if id < last {
                    return Ok(Stale);
                }
                if id == last {
                    return Err(Error::Conflict);
                }
            }
            Observation => return Err(Error::Sequence),
        }
        Ok(Update)
    }

    pub(crate) fn status(self, d: Decision) -> Status {
        if matches!(self, Self::BybitCross | Self::GateImage) && d == Decision::Update {
            Status::Unverified
        } else {
            Status::Valid
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Baseline {
    pub sequence: Sequence,
    pub last: i128,
    pub cross: Option<u64>,
    bitget_maintenance: bool,
    engine_ns: Option<i128>,
    service_ns: Option<i128>,
}
impl Baseline {
    pub(crate) fn from_meta(m: Metadata<'_>) -> Result<Self> {
        let last = m
            .sequence
            .last
            .filter(|n| u64::try_from(*n).is_ok())
            .ok_or(Error::Sequence)?;
        let bybit = m.route.exchange == Bybit;
        Ok(Self {
            sequence: m.sequence,
            last,
            cross: m.cross_sequence,
            engine_ns: m.engine.filter(|_| bybit).map(|t| t.nanos()),
            service_ns: m.service.filter(|_| bybit).map(|t| t.nanos()),
            bitget_maintenance: m.route.exchange == Bitget
                && m.route.encoding == Encoding::Json
                && matches!(m.route.name, "books" | "books50"),
        })
    }

    // Bybit images can replace a baseline without consecutive update IDs.
    // A restart may lower u, but never the independent cross-sequence or clocks.
    pub(crate) fn bybit_image(self, old: Self) -> Result<Decision> {
        let (previous, current) = old.cross.zip(self.cross).ok_or(Error::Sequence)?;
        let restart = self.last == 1 && current > previous;
        if current < previous || self.older_time(old) || (self.last < old.last && !restart) {
            return Ok(Decision::Stale);
        }
        if self.last == old.last && !restart {
            return Ok(Decision::Duplicate);
        }
        Ok(Decision::Image)
    }

    fn older_time(self, old: Self) -> bool {
        self.engine_ns < old.engine_ns || self.service_ns < old.service_ns
    }

    pub(crate) fn first(self) -> Result<i128> {
        self.sequence
            .first
            .filter(|n| *n >= 0 && *n <= self.last)
            .ok_or(Error::Sequence)
    }
}

/// Check an adjacent pair without claiming that a snapshot or complete
/// reconstruction exists. Useful for independent message replay.
pub fn adjacency(old: Metadata<'_>, next: &Native<'_>) -> Result<Decision> {
    let m = next.metadata;
    if old.route != m.route || m.kind != Kind::Absolute || old.kind == Kind::Observation {
        return Err(Error::Binding);
    }
    let policy = Policy::select(m.route)?;
    if old.bytes == m.bytes && old.sequence == m.sequence {
        return Ok(Decision::Duplicate);
    }
    policy.delta(
        Baseline::from_meta(old)?,
        Baseline::from_meta(m)?,
        next.rows.is_empty(),
    )
}
