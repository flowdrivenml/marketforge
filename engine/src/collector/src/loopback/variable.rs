//! Finite synthetic capture. The peer determines trade contents. Only the
//! peer-side oracle receives the expected trace. Replay resolves its own binding.
use super::*;
use marketforge_engine::{
    canonical::{EventEnvelope, Exchange as Venue, TradeSide},
    instrument::InstrumentCatalog,
};
use marketforge_numerical::Decimal;
use tokio::sync::oneshot;

mod reader;
mod rows;
pub use reader::Reader;
#[cfg(test)]
mod reader_tests;

/// Per-run bound for accepted timestamps and independent replay evidence.
pub const MAX_ROWS: usize = 32;

/// Offline declaration only. The catalogue supplies currencies and the
/// instrument key, never the canonical namespace ID or terms revision.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Declaration<'a> {
    pub instrument_id: i64,
    pub stream_id: &'a str,
    pub revision: u64,
}

pub const SYNTHETIC: Declaration<'static> = Declaration {
    instrument_id: 4,
    stream_id: "binance.spot.spot.BTCUSDT.trades",
    revision: 23,
};
pub(crate) const GENERATION: u64 = 7;

fn identity() -> Identity {
    Identity {
        instrument_id: SYNTHETIC.instrument_id,
        stream_id: SYNTHETIC.stream_id.into(),
        revision: SYNTHETIC.revision,
        generation: GENERATION,
        evidence: None,
    }
}

fn resolve(
    catalog: Option<&InstrumentCatalog>,
    declaration: Option<Declaration<'_>>,
) -> io::Result<Identity> {
    let Some(d) = declaration.filter(|d| *d == SYNTHETIC) else {
        return Err(io::Error::other("missing or foreign synthetic declaration"));
    };
    let resolved = crate::spot::resolve(
        catalog.ok_or_else(|| io::Error::other("missing instrument catalogue"))?,
        d.instrument_id,
        d.stream_id,
        d.revision,
    )
    .map_err(io::Error::other)?;
    let source = identity();
    if resolved.instrument != source.settings()?.instrument()
        || resolved.instrument_id != source.instrument_id
        || resolved.stream_id != source.stream_id
    {
        return Err(io::Error::other("incompatible synthetic route"));
    }
    Ok(source)
}

/// Start a fresh capture. A populated root is refused.
/// Send a stop request and await this future to observe the writer's
/// final result. Dropping the sender also retires acquisition.
pub async fn run(
    root: &Path,
    peer: Option<SocketAddr>,
    catalog: Option<&InstrumentCatalog>,
    declaration: Option<Declaration<'_>>,
    stop: oneshot::Receiver<()>,
) -> io::Result<Outcome> {
    let source = resolve(catalog, declaration)?;
    start_capture(root, peer, source, stop, Start::Fresh).await
}

/// Start an independent acquisition in an initialized, matching private spool.
/// Reservations survive cancellation and sink failure. Positions and admission
/// history start over. Await the result as for [`run`] to observe final publication.
pub async fn restart(
    root: &Path,
    peer: Option<SocketAddr>,
    catalog: Option<&InstrumentCatalog>,
    declaration: Option<Declaration<'_>>,
    stop: oneshot::Receiver<()>,
) -> io::Result<Outcome> {
    let source = resolve(catalog, declaration)?;
    start_capture(root, peer, source, stop, Start::Restart).await
}

impl crate::evidence::Source {
    /// Start a fresh v2 capture on a literal loopback socket. Await the
    /// outcome to observe the accepted prefix and any publication failure.
    pub async fn run(
        &self,
        root: &Path,
        peer: Option<SocketAddr>,
        stop: oneshot::Receiver<()>,
    ) -> io::Result<Outcome> {
        start_capture(root, peer, self.0.clone(), stop, Start::Fresh).await
    }

    /// Start an independent epoch in a matching v2 spool. Reuse requires
    /// the entire binding, including the original execution interval.
    pub async fn restart(
        &self,
        root: &Path,
        peer: Option<SocketAddr>,
        stop: oneshot::Receiver<()>,
    ) -> io::Result<Outcome> {
        start_capture(root, peer, self.0.clone(), stop, Start::Restart).await
    }
}

pub(super) fn handoff() -> Arc<Handoff> {
    Arc::new(Handoff::new(8, 8192))
}

async fn start_capture(
    root: &Path,
    peer: Option<SocketAddr>,
    source: Identity,
    stop: oneshot::Receiver<()>,
    start: Start,
) -> io::Result<Outcome> {
    capture(root, peer, source, handoff(), stop, start).await
}

async fn capture(
    root: &Path,
    peer: Option<SocketAddr>,
    source: Identity,
    shared: Arc<Handoff>,
    stop: oneshot::Receiver<()>,
    start: Start,
) -> io::Result<Outcome> {
    run_bound::<true>(root, peer, shared, source, start, retirement(stop)).await
}

pub(super) async fn retirement(stop: oneshot::Receiver<()>) -> Retirement {
    match stop.await {
        Ok(()) => Retirement::Stopped,
        Err(_) => Retirement::StopSenderDropped,
    }
}

/// Peer-side expectation, independent of stored bytes and collector output.
#[derive(Clone, Debug)]
pub struct Expected {
    pub id: u64,
    pub sell: bool,
    pub event_ns: i64,
    pub price: Decimal,
    pub quantity: Decimal,
}

/// Pin and verify the entire committed prefix, using only the corresponding
/// prefix of the original C04 receipts. No partial paths escape a failure.
pub fn pin_prefix(root: &Path, expected: &[Expected], receipts: &[i64]) -> io::Result<Pinned> {
    if expected.is_empty() || expected.len() > MAX_ROWS || expected.len() != receipts.len() {
        return Err(io::Error::other(
            "incomplete or excessive variable evidence",
        ));
    }
    let source = identity();
    pin_rows(
        root,
        &source,
        expected.len(),
        |i| expected[i].id,
        |path, start, rows| {
            replay::verify_rows(path, start, rows, |i| {
                let e = &expected[i];
                Ok(Trade {
                    envelope: EventEnvelope {
                        event_timestamp_ns: e.event_ns,
                        system_timestamp_ns: Some(receipts[i]),
                        exchange: Venue::Binance,
                        instrument_id: source.instrument_id,
                        symbol: ROUTE.symbol.into(),
                        stream_id: source.stream_id.clone(),
                    },
                    trade_id: Some(e.id.to_string()),
                    sequence: None,
                    side: if e.sell {
                        TradeSide::Sell
                    } else {
                        TradeSide::Buy
                    },
                    price: e.price,
                    quantity_base: Some(e.quantity),
                    quantity_quote: None,
                    quantity_contracts: None,
                    is_rpi: None,
                    trade_iv: None,
                    mark_iv: None,
                    index_price: None,
                    mark_price: None,
                })
            })
        },
    )
}

#[cfg(test)]
mod acquisition_tests;
#[cfg(test)]
mod archive;
#[cfg(test)]
mod deadline;
#[cfg(test)]
mod oracle;
#[cfg(test)]
mod restart_tests;
#[cfg(test)]
mod startup;
#[cfg(test)]
mod tests;
