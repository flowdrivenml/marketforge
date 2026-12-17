//! Single-stream offline E04.1 composition. No catalogue or network authority.
#[path = "../../live/collector/projection.rs"]
mod projection;
mod storage;

use marketforge_admission::{
    Action, ContentAwareWindow, Eviction, RejectInvalid, TradeContent, TradeGate, Unordered,
};
use marketforge_engine::canonical::Trade;
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_subscription::Binance;
use marketforge_trades::{
    Feed, Market, Route,
    normalize::{Denomination, Exchange, Instrument, Native, Packet, Settings, text},
};
use serde::Serialize;
use std::{collections::VecDeque, io, path::Path};

#[derive(Clone, PartialEq, Serialize)]
struct Identity {
    stream_id: String,
    instrument_id: i64,
    revision: u64,
    generation: u64,
}

#[derive(Clone, Copy)]
struct Limits {
    events: usize,
    bytes: usize,
    segment_bytes: usize,
    age_ns: u64,
    row_group_bytes: u64,
    file_bytes: u64,
}

const ROUTE: Route<'static> = Route {
    feed: Feed::BinanceTrade,
    market: Market::Spot,
    symbol: "BTCUSDT",
};

struct Pending {
    trade: Trade,
    position: u64,
    bytes: usize,
}

// Includes the inline slot and all owned variable-length values. Encoder
// buffers have their own row group and physical file targets.
fn charge(row: &Trade) -> usize {
    size_of::<Pending>()
        + row.envelope.symbol.capacity()
        + row.envelope.stream_id.capacity()
        + row.trade_id.as_ref().map_or(0, String::capacity)
}

struct Collector {
    identity: Identity,
    settings: Settings<'static, DecimalDecoder, Native<DecimalDecoder>>,
    gate: TradeGate<'static, ContentAwareWindow<TradeContent>, Unordered, RejectInvalid>,
    limits: Limits,
    queue: VecDeque<Pending>,
    in_flight: Option<Pending>,
    bytes: usize,
    accepted: u64,
    stopped: bool,
    writer: storage::Writer,
}

impl Collector {
    fn new(root: &Path, identity: Identity, limits: Limits) -> io::Result<Self> {
        if identity.instrument_id <= 0
            || identity.stream_id.trim().is_empty()
            || identity.stream_id.len() > 128
            || identity.revision == 0
            || identity.generation == 0
            || limits.events == 0
            || limits.bytes == 0
        {
            return Err(io::Error::other("invalid stream or queue configuration"));
        }
        let instrument = Instrument {
            exchange: Exchange::Binance,
            market: ROUTE.market,
            symbol: ROUTE.symbol,
            revision: identity.revision,
            native: Denomination::Base,
            contract: None,
        };
        let decimal = DecimalDecoder::new(Domain::NonNegative);
        let settings =
            Settings::new(ROUTE, instrument, decimal, Native(decimal)).map_err(io::Error::other)?;
        let history = ContentAwareWindow::new(64, 64, Eviction::Fifo)
            .map_err(|e| io::Error::other(format!("admission: {e:?}")))?;
        let gate = TradeGate::new(
            ROUTE,
            instrument,
            identity.generation,
            1,
            history,
            Unordered,
            RejectInvalid,
        )
        .map_err(|e| io::Error::other(format!("admission: {e:?}")))?;
        let mut queue = VecDeque::new();
        queue
            .try_reserve_exact(limits.events)
            .map_err(io::Error::other)?;
        let writer = storage::Writer::new(root, identity.clone(), limits)?;
        Ok(Self {
            identity,
            settings,
            gate,
            limits,
            queue,
            in_flight: None,
            bytes: 0,
            accepted: 0,
            stopped: false,
            writer,
        })
    }

    fn admit(&mut self, source: &Identity, wire: &[u8], receipt: i128) -> io::Result<Action> {
        if self.stopped || source != &self.identity || wire.len() > 4096 {
            return Err(io::Error::other("closed, foreign or oversized frame"));
        }
        let Packet::Data(0, batch) =
            text::<Binance, _, _, 1>(&[self.settings], wire, receipt).map_err(io::Error::other)?
        else {
            return Err(io::Error::other("expected individual trade"));
        };
        let trade = projection::Binding {
            instrument: self.settings.instrument(),
            instrument_id: source.instrument_id,
            stream_id: &source.stream_id,
        }
        .project(&batch)
        .map_err(io::Error::other)?;
        let bytes = charge(&trade);
        if self.queue.len() + usize::from(self.in_flight.is_some()) >= self.limits.events
            || bytes > self.limits.bytes - self.bytes
        {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        let position = self
            .accepted
            .checked_add(1)
            .ok_or_else(|| io::Error::other("position overflow"))?;
        let decisions = self
            .gate
            .admit(source.generation, &batch)
            .map_err(|e| io::Error::other(format!("admission: {e:?}")))?;
        let action = decisions[0].action;
        match action {
            Action::Accept => {
                self.queue.push_back(Pending {
                    trade,
                    position,
                    bytes,
                });
                self.bytes += bytes;
                self.accepted = position;
            }
            Action::Suppress => {}
            _ => return Err(io::Error::other("unexpected admission decision")),
        }
        Ok(action)
    }

    fn claim(&mut self) {
        if self.in_flight.is_none() {
            self.in_flight = self.queue.pop_front();
        }
    }

    // Keep ownership charged through the blocking write. A failed sink is
    // terminal even if a previous segment was published during this call.
    fn drain(&mut self, now_ns: u64, finish: bool) -> io::Result<()> {
        if self.stopped {
            return Err(io::Error::other("collector stopped"));
        }
        self.stopped = true;
        self.writer.tick(now_ns)?;
        loop {
            self.claim();
            let Some(batch) = self.in_flight.take() else {
                break;
            };
            self.writer
                .append(batch.trade, batch.position, batch.bytes, now_ns)?;
            self.bytes -= batch.bytes;
        }
        if finish {
            self.writer.seal()?;
        } else {
            self.stopped = false;
        }
        Ok(())
    }
}

fn source() -> Identity {
    Identity {
        stream_id: "fixture.binance.spot.trade".into(),
        instrument_id: 41,
        revision: 7,
        generation: 1,
    }
}
const LIMITS: Limits = Limits {
    events: 2,
    bytes: 4096,
    segment_bytes: 4096,
    age_ns: 100,
    row_group_bytes: 1,
    file_bytes: 1,
};
const RECEIPT: i128 = 1_700_000_000_135_123_456;
fn wire(id: u64, sell: bool) -> String {
    format!(
        r#"{{"e":"trade","s":"BTCUSDT","E":1700000000127,"T":1700000000123,"t":{id},"m":{sell},"p":"12345.6700","q":"0.0000000000000000000000000001"}}"#
    )
}

/// Run only in a fresh temporary spool. Returns accepted and committed positions.
pub fn fixture(root: &Path) -> io::Result<(u64, u64)> {
    let source = source();
    let mut collector = Collector::new(root, source.clone(), LIMITS)?;
    run_trace(&mut collector, &source).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "fixture failed at accepted={} committed={}: {error}",
                collector.accepted,
                collector.writer.committed()
            ),
        )
    })?;
    Ok((collector.accepted, collector.writer.committed()))
}

fn run_trace(collector: &mut Collector, source: &Identity) -> io::Result<()> {
    for (i, id) in [1, 2, 3, 4, u64::MAX].into_iter().enumerate() {
        let wire = wire(id, i % 2 == 0);
        collector.admit(source, wire.as_bytes(), RECEIPT + i as i128)?;
        if i % 2 == 1 {
            let now = (i as u64 / 2) * LIMITS.age_ns;
            collector.drain(now, false)?;
            collector.drain(now + LIMITS.age_ns, false)?;
        }
    }
    collector.drain(2 * LIMITS.age_ns, true)?;
    Ok(())
}

#[cfg(test)]
mod tests;
