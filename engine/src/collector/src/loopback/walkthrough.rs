//! Finite CLI proof of two independent acquisitions. No user-provided address.
use super::{AcquisitionLimits, Retirement, WriterStatus, live_trades};
use crate::{
    bootstrap::{Live, Observation, Population, Prefix, Report, Request, Startup},
    depth::{self, Frame},
    evidence::{Definition, Source},
    spool,
};
use futures_util::{SinkExt, StreamExt};
use marketforge_engine::{
    canonical::{BookSide, TradeSide},
    instrument::{InstrumentCatalog, InstrumentKind, InstrumentSpec},
    shared::persistence::config::ParquetResourceConfig,
    storage::parquet::TradeBatchBuilder,
};
use marketforge_numerical::{Decimal, Domain, FixedPointDecoder};
use marketforge_sdk::numerical::DecodeNumber;
use marketforge_spectra::{Bar, Bars, Sampling, Side, Tick};
use marketforge_subscription::Binance;
use marketforge_trades::{Feed, normalize::Denomination};
use marketforge_websocket::Message;
use parquet::arrow::ArrowWriter;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    fs::{self, File},
    io::{self, Error, Write},
    num::NonZeroU64,
    path::Path,
    time::Duration,
};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::oneshot,
};
use tokio_tungstenite::{WebSocketStream, accept_async};

const DEADLINE: Duration = Duration::from_secs(8);
const IDS: [u64; 8] = [11, 7, 100, 23, 60, 13, 71, 91];
const GENERATION: u64 = 19;

fn publication() -> [String; 8] {
    std::array::from_fn(|i| {
        json!({
            "e":"trade","s":"BTCUSDT",
            "E":1700000000100_u64+i as u64,"T":1700000000000_u64+i as u64,
            "t":IDS[i],"m":i%2==0,"p":format!("100.{i}0"),"q":"0.001"
        })
        .to_string()
    })
}

fn source() -> io::Result<Source> {
    let mut file = tempfile::NamedTempFile::new()?;
    file.write_all(include_bytes!(
        "../../../live/tests/support/collector-spot.json"
    ))?;
    let catalog = InstrumentCatalog::load(file.path()).map_err(Error::other)?;
    let spec = Definition {
        namespace: "fixture:bootstrap:1",
        instrument_id: 57,
        instrument_key: "binance/spot/spot/BTCUSDT",
        stream_id: "binance.spot.spot.BTCUSDT.trades",
        feed: Feed::BinanceTrade,
        base: "BTC",
        quote: "USDT",
        quantity: Denomination::Base,
        revision: 31,
        kind: "fixture",
        provenance: "offline bootstrap publication v1",
        validity: 1_700_000_000_000_000_000..1_700_000_000_008_000_000,
        terms: InstrumentSpec {
            instrument_kind: InstrumentKind::Spot,
            contract_kind: None,
            tick_size: Decimal::new(1, 2),
            contract_value: None,
            contract_value_asset: None,
        },
    };
    Source::resolve(&catalog, &spec, &spec, spec.validity.clone())
}

async fn peer(listener: TcpListener) -> io::Result<WebSocketStream<TcpStream>> {
    let mut socket = accept_async(listener.accept().await?.0)
        .await
        .map_err(Error::other)?;
    let request = socket
        .next()
        .await
        .ok_or_else(|| Error::other("missing subscription"))?
        .map_err(Error::other)?;
    if serde_json::from_slice::<Value>(&request.into_data())?
        != json!({"id":1,"method":"SUBSCRIBE","params":["btcusdt@trade"]})
    {
        return Err(Error::other("unexpected subscription"));
    }
    socket
        .send(Message::text(r#"{"id":1,"result":null}"#))
        .await
        .map_err(Error::other)?;
    Ok(socket)
}

async fn finish(mut socket: WebSocketStream<TcpStream>, frames: &[String]) -> io::Result<()> {
    for frame in frames {
        socket
            .send(Message::text(frame.clone()))
            .await
            .map_err(Error::other)?;
    }
    socket
        .send(Message::Close(None))
        .await
        .map_err(Error::other)?;
    if !matches!(socket.next().await, Some(Ok(Message::Close(_)))) {
        return Err(Error::other("incomplete peer shutdown"));
    }
    Ok(())
}

fn book(sequence: u64, snapshot: bool) -> Frame {
    let mut levels = vec![(BookSide::Bid, 100.into(), Decimal::from(sequence))];
    if snapshot {
        levels.push((BookSide::Ask, 101.into(), 3.into()));
    }
    Frame {
        sequence,
        snapshot,
        execution_ns: sequence as i64 * 1_000_000,
        receipt_ns: sequence as i64 * 1_000_000 + 1,
        levels,
    }
}

async fn record(root: &Path) -> io::Result<Value> {
    let authority = source()?;
    let frames = publication();
    fs::create_dir(root)?;
    let mut rows = TradeBatchBuilder::new();
    for frame in &frames[..3] {
        let mut trade = authority
            .0
            .project(authority.0.settings()?, frame.as_bytes(), 0)?
            .1;
        trade.envelope.system_timestamp_ns = None;
        rows.push(trade);
    }
    let batch = rows
        .finish()
        .map_err(Error::other)?
        .ok_or_else(|| Error::other("missing historical rows"))?;
    let mut history = ArrowWriter::try_new(
        File::create_new(root.join("history.parquet"))?,
        batch.schema(),
        None,
    )
    .map_err(Error::other)?;
    history.write(&batch).map_err(Error::other)?;
    history.close().map_err(Error::other)?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let (_stop, stopped) = oneshot::channel();
    let spool = root.join("trades");
    let writer = authority.run_limited(
        &spool,
        Some(address),
        stopped,
        0,
        AcquisitionLimits {
            duration: DEADLINE,
            messages: 12,
            bytes: 8192,
        },
    );
    let producer = async { finish(peer(listener).await?, &frames[1..6]).await };
    let (capture, server) = tokio::join!(writer, tokio::time::timeout(DEADLINE, producer));
    let capture = capture?;
    server.map_err(Error::other)??;
    let out = capture.outcome;
    if !capture.confirmed
        || capture.writer != WriterStatus::Finished
        || out.reason != Retirement::Closed
        || out.accepted != 5
        || out.committed != 5
    {
        return Err(Error::other("incomplete trade publication"));
    }
    let mut depth = depth::Recorder::open(
        &root.join("depth"),
        false,
        ParquetResourceConfig {
            row_group_target_bytes: 512,
            file_target_bytes: 4096,
        },
    )?;
    depth.publish(&[book(1, true), book(2, false)])?;
    depth.publish(&[book(2, true), book(3, false)])?;
    drop(depth);
    // A failed attempt can leave complete individual segments. Never present
    // such a directory as an eligible three-source fixture.
    let result = record_report(out.accepted, out.committed, capture.confirmed);
    let mut marker = tempfile::NamedTempFile::new_in(root)?;
    serde_json::to_writer(&mut marker, &result)?;
    marker
        .persist_noclobber(root.join("complete-v1"))
        .map_err(Error::other)?;
    Ok(result)
}

fn record_report(accepted: usize, committed: u64, confirmed: bool) -> Value {
    json!({
        "operation":"record-fixture","source":"loopback","accepted":accepted,
        "committed":committed,"confirmed":confirmed,"writer":"finished","depth_segments":2,
        "native_coverage":"unknown","durable":false
    })
}

// The publication declares individual executions, cent prices and milli-BTC.
// Refuse an inexact projection. In particular do not round a small fill to zero.
fn tick(row: Observation) -> io::Result<Tick> {
    let units = |value: Decimal, scale| {
        let value = value.normalize();
        FixedPointDecoder::new(scale, Domain::NonNegative)
            .map_err(Error::other)?
            .decode_scaled(
                value.mantissa().try_into().map_err(Error::other)?,
                value.scale(),
            )
            .map(|n| n.units())
            .map_err(Error::other)
    };
    Ok(Tick {
        time_ns: row.execution_ns.try_into().map_err(Error::other)?,
        price: units(row.price, 2)?,
        quantity: units(row.base, 3)?,
        side: match row.side {
            TradeSide::Buy => Side::Buy,
            TradeSide::Sell => Side::Sell,
            TradeSide::Unknown => return Err(Error::other("missing aggressor side")),
        },
    })
}

fn bars() -> Bars {
    Bars::new(Sampling::Ticks, NonZeroU64::new(4).unwrap())
}

// Only the final executor accesses this owner. An admission and a joined
// replay result are independent turns. Neither waits for the other.
struct Owner {
    start: Option<Startup>,
    begin: Option<oneshot::Sender<(Request, u64)>>,
    ready: Option<oneshot::Sender<()>>,
    prefix: Option<Prefix>,
    live: Option<Live>,
    handover: Option<Report>,
    observed: Vec<u64>,
    bars: Bars,
    closed: Vec<Bar>,
}

impl Owner {
    fn new(
        start: Startup,
        begin: oneshot::Sender<(Request, u64)>,
        ready: oneshot::Sender<()>,
    ) -> Self {
        Self {
            start: Some(start),
            begin: Some(begin),
            ready: Some(ready),
            prefix: None,
            live: None,
            handover: None,
            observed: Vec::new(),
            bars: bars(),
            closed: Vec::new(),
        }
    }
    fn apply(&mut self, row: Observation) -> io::Result<()> {
        if let Some(bar) = self.bars.push(tick(row)?).map_err(Error::other)? {
            self.closed.push(bar);
        }
        self.observed.push(row.id);
        Ok(())
    }

    fn admit(&mut self, generation: u64, raw: &[u8], receipt: i64) -> io::Result<()> {
        if let Some(active) = &mut self.live {
            let row = active.next(generation, raw, receipt)?;
            return self.apply(row);
        }
        let owner = self
            .start
            .as_mut()
            .ok_or_else(|| Error::other("missing owner"))?;
        owner.admit(generation, raw, receipt)?;
        if let Some(tx) = self.begin.take() {
            tx.send(owner.request()?)
                .map_err(|_| Error::other("missing replay worker"))?;
        }
        self.advance()
    }

    fn complete(&mut self, prefix: Prefix) -> io::Result<()> {
        if self.prefix.is_some() || self.start.is_none() {
            return Err(Error::other("stale completion"));
        }
        self.prefix = Some(prefix);
        self.advance()
    }

    fn advance(&mut self) -> io::Result<()> {
        let owner = self
            .start
            .as_ref()
            .ok_or_else(|| Error::other("missing owner"))?;
        if self.prefix.is_none() || !owner.covered()? {
            return Ok(());
        }
        let mut owner = self.start.take().unwrap();
        owner.fence(self.prefix.take().unwrap())?;
        let (live, mut report) = owner.activate(GENERATION)?;
        // Retain only splice diagnostics after initializing the consumer.
        for row in std::mem::take(&mut report.applied) {
            self.apply(row)?;
        }
        self.live = Some(live);
        self.handover = Some(report);
        self.ready
            .take()
            .unwrap()
            .send(())
            .map_err(|_| Error::other("retired peer"))
    }
}

fn uninterrupted() -> io::Result<Vec<Bar>> {
    // Construct the reference from the publisher contract independently
    // of the normalizer, startup reader, splice and scaled conversion.
    let mut reference = bars();
    let mut closed = Vec::new();
    for i in 0..IDS.len() as u64 {
        let tick = Tick {
            time_ns: 1_700_000_000_000_000_000 + i * 1_000_000,
            price: 10_000 + i as i64 * 10,
            quantity: 1,
            side: if i % 2 == 0 { Side::Sell } else { Side::Buy },
        };
        if let Some(bar) = reference.push(tick).map_err(Error::other)? {
            closed.push(bar);
        }
    }
    Ok(closed)
}

async fn start(root: &Path) -> io::Result<Value> {
    spool::directory(root)?;
    let path = root.join("complete-v1");
    let marker = path.symlink_metadata()?;
    if !marker.is_file()
        || marker.len() > 4096
        || fs::read(path)? != serde_json::to_vec(&record_report(5, 5, true))?
    {
        return Err(Error::other("incomplete fixture"));
    }
    let authority = source()?;
    let frames = publication();
    let publication = Population::from_publisher(
        authority.clone(),
        &frames[..7].iter().map(|s| s.as_bytes()).collect::<Vec<_>>(),
    )?;
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let config = live_trades::Config {
        generation: GENERATION,
        peer: Some(listener.local_addr()?),
        ..Default::default()
    };
    let (begin, work) = oneshot::channel::<(Request, u64)>();
    let (ready, activated) = oneshot::channel();
    let owner = RefCell::new(Owner::new(
        Startup::new(publication, GENERATION, 4, 8192, DEADLINE)?,
        begin,
        ready,
    ));
    let producer = async {
        let mut socket = peer(listener).await?;
        // Emit the whole initialization suffix without waiting for storage.
        for frame in &frames[4..7] {
            socket
                .send(Message::text(frame.clone()))
                .await
                .map_err(Error::other)?;
        }
        // Generate a separate ordinary execution after handover to demonstrate
        // continuation on this same subscription.
        activated.await.map_err(Error::other)?;
        finish(socket, &frames[7..]).await
    };
    let path = root.to_owned();
    let replay = async {
        let (r, first) = work.await.map_err(Error::other)?;
        let (prefix, depth) = tokio::task::spawn_blocking(move || {
            let depth = path.join("depth");
            let all = depth::discover(&depth)?;
            if all != [(1, 1), (1, 2)] {
                return Err(Error::other("unexpected depth inventory"));
            }
            let restored =
                depth::resume(&depth, &all, GENERATION, &[(GENERATION, book(4, false))])?;
            let prefix = r
                .read(
                    &path.join("history.parquet"),
                    3,
                    &path.join("trades"),
                    first,
                )?
                .ok_or_else(|| Error::other("incomplete recorder coverage"))?;
            Ok::<_, Error>((prefix, restored))
        })
        .await
        .map_err(Error::other)??;
        owner.borrow_mut().complete(prefix)?;
        Ok::<_, Error>(depth)
    };
    let mut metrics = live_trades::Report::default();
    let receive = async {
        let mut failure = None;
        let result = live_trades::run_with::<Binance, _, _, 1>(
            config,
            [authority.0.settings()?],
            &mut metrics,
            |generation, _, batch| {
                let receive = || -> io::Result<()> {
                    let raw = batch.frame().bytes;
                    let receipt = i64::try_from(
                        batch
                            .received_ns
                            .ok_or_else(|| Error::other("missing receipt"))?,
                    )
                    .map_err(Error::other)?;
                    owner.borrow_mut().admit(generation, raw, receipt)
                };
                failure = receive().err();
                failure.is_none()
            },
        )
        .await;
        if let Some(error) = failure {
            return Err(error);
        }
        result.map_err(Error::other)?;
        if owner.borrow().live.is_none() {
            return Err(Error::other("connection retired before activation"));
        }
        Ok::<_, Error>(())
    };
    let result = tokio::time::timeout(DEADLINE, async {
        tokio::try_join!(receive, replay, producer)
    })
    .await;
    let (_, depth, ()) = result.map_err(Error::other)??;
    let snapshot = depth.snapshot();
    let Owner {
        live,
        handover,
        observed,
        bars,
        closed,
        ..
    } = owner.into_inner();
    let state = live
        .as_ref()
        .ok_or_else(|| Error::other("consumer not activated"))?
        .state();
    let splice = handover.ok_or_else(|| Error::other("no handover"))?;
    if observed != IDS
        || closed != uninterrupted()?
        || bars.partial().is_some()
        || state.count != 8
        || state.buys != 4
        || state.high != Some(Decimal::new(1007, 1))
        || metrics.rows != 4
        || snapshot.sequence != Some(4)
        || snapshot.state.bids.len() != 1
        || snapshot.state.asks.len() != 1
        || snapshot.state.bids[0].price != 100.into()
        || snapshot.state.asks[0].price != 101.into()
        || snapshot.state.bids[0].quantity_base != Some(4.into())
        || snapshot.state.asks[0].quantity_base != Some(3.into())
    {
        return Err(Error::other(
            "fixture did not reproduce uninterrupted execution",
        ));
    }
    Ok(json!({
        "operation":"bootstrap-fixture","source":"loopback","activated":true,"connected":false,
        "generation":GENERATION,"history":splice.history_rows,"cut":splice.cut_id,
        "recorder_first_id":splice.recorder_first_id,"recorder_epochs":splice.recorder_epochs,
        "catch_up_events":splice.peak_events - splice.duplicates,
        "timing":{"startup_ns":splice.elapsed.as_nanos(),"drain_ns":splice.drain.as_nanos()},
        "boundary":splice.boundary,"duplicates":splice.duplicates,"buffer_events":splice.peak_events,
        "buffer_bytes":splice.peak_bytes,"applied":observed,"buy_count":state.buys,
        "high":state.high.map(|p|p.normalize().to_string()),
        "bars":closed, "price_scale":2, "base_scale":3,
        "depth_sequence":snapshot.sequence,"depth_fingerprint":snapshot.fingerprint
    }))
}

pub fn record_fixture(root: &Path) -> io::Result<Value> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(record(root))
}
pub fn bootstrap_fixture(root: &Path) -> io::Result<Value> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(start(root))
}

#[cfg(test)]
mod bootstrap {
    use super::*;
    use tokio::sync::oneshot::error::TryRecvError;

    #[test]
    fn replay_both_before_next_arrival_and_after_all_buffered_arrivals() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("record");
        record_fixture(&root).unwrap();
        let frames = publication();
        // Vary both the publisher's required horizon and the order in
        // which storage and acquisition are allowed to progress.
        for horizon in [6, 7] {
            for completion in 5..=horizon {
                let population = Population::from_publisher(
                    source().unwrap(),
                    &frames[..horizon]
                        .iter()
                        .map(|s| s.as_bytes())
                        .collect::<Vec<_>>(),
                )
                .unwrap();
                let (begin, work) = oneshot::channel();
                let (ready, mut activated) = oneshot::channel();
                let mut owner = Owner::new(
                    Startup::new(population, GENERATION, 4, 8192, DEADLINE).unwrap(),
                    begin,
                    ready,
                );
                owner.admit(GENERATION, frames[4].as_bytes(), 5).unwrap();
                let (request, first) = work.blocking_recv().unwrap();
                std::thread::scope(|scope| {
                    let (go, wait) = oneshot::channel();
                    let path = &root;
                    let worker = scope.spawn(move || {
                        wait.blocking_recv().unwrap();
                        request
                            .read(
                                &path.join("history.parquet"),
                                3,
                                &path.join("trades"),
                                first,
                            )
                            .unwrap()
                            .unwrap()
                    });
                    for frame in &frames[5..completion] {
                        owner.admit(GENERATION, frame.as_bytes(), 6).unwrap();
                    }
                    assert!(owner.observed.is_empty());
                    assert!(matches!(activated.try_recv(), Err(TryRecvError::Empty)));
                    go.send(()).unwrap();
                    owner.complete(worker.join().unwrap()).unwrap();
                });
                for frame in &frames[completion..horizon] {
                    assert!(matches!(activated.try_recv(), Err(TryRecvError::Empty)));
                    owner.admit(GENERATION, frame.as_bytes(), 7).unwrap();
                }
                assert_eq!(activated.try_recv(), Ok(()));
                let splice = owner.handover.as_ref().unwrap();
                assert_eq!(splice.boundary, horizon - 4);
                assert_eq!(splice.applied.capacity(), 0);
                assert!(owner.start.is_none() && owner.prefix.is_none());
                assert!(owner.begin.is_none() && owner.ready.is_none());
                assert_eq!(owner.bars.partial().unwrap().ticks, (horizon - 4) as u64);
                for frame in &frames[horizon..] {
                    owner.admit(GENERATION, frame.as_bytes(), 8).unwrap();
                }
                assert_eq!(owner.observed, IDS);
                assert_eq!(owner.closed, uninterrupted().unwrap());
                assert!(owner.bars.partial().is_none());
            }
        }
    }

    #[test]
    fn closed_worker_never_activates_and_scaled_projection_never_rounds() {
        let frames = publication();
        let population = Population::from_publisher(
            source().unwrap(),
            &frames[..7].iter().map(|s| s.as_bytes()).collect::<Vec<_>>(),
        )
        .unwrap();
        let (begin, work) = oneshot::channel();
        let (ready, mut activated) = oneshot::channel();
        let mut owner = Owner::new(
            Startup::new(population, GENERATION, 4, 8192, DEADLINE).unwrap(),
            begin,
            ready,
        );
        drop(work);
        assert!(owner.admit(GENERATION, frames[4].as_bytes(), 5).is_err());
        assert!(owner.observed.is_empty());
        drop(owner);
        assert!(matches!(activated.try_recv(), Err(TryRecvError::Closed)));

        let row = Observation {
            id: 1,
            execution_ns: 7,
            price: Decimal::new(12340, 3),
            base: Decimal::new(10, 4),
            side: TradeSide::Buy,
        };
        assert_eq!(
            tick(row).unwrap(),
            Tick {
                time_ns: 7,
                price: 1234,
                quantity: 1,
                side: Side::Buy
            }
        );
        assert!(
            tick(Observation {
                price: Decimal::new(12341, 3),
                ..row
            })
            .is_err()
        );
        assert!(
            tick(Observation {
                base: Decimal::new(1, 4),
                ..row
            })
            .is_err()
        );
        assert!(
            tick(Observation {
                side: TradeSide::Unknown,
                ..row
            })
            .is_err()
        );
    }
}
