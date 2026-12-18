//! Finite CLI proof of two independent acquisitions. No user-provided address.
use super::{AcquisitionLimits, Retirement, WriterStatus, live_trades};
use crate::{
    bootstrap::{Live, Population, Request, Startup},
    depth::{self, Frame},
    evidence::{Definition, Source},
    spool,
};
use futures_util::{SinkExt, StreamExt};
use marketforge_engine::{
    canonical::BookSide,
    instrument::{InstrumentCatalog, InstrumentKind, InstrumentSpec},
    shared::persistence::config::ParquetResourceConfig,
    storage::parquet::TradeBatchBuilder,
};
use marketforge_numerical::Decimal;
use marketforge_subscription::Binance;
use marketforge_trades::{Feed, normalize::Denomination};
use marketforge_websocket::Message;
use parquet::arrow::ArrowWriter;
use serde_json::{Value, json};
use std::{
    fs::{self, File},
    io::{self, Error, Write},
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
    let (done, mut completed) = oneshot::channel();
    let path = root.to_owned();
    let producer = async {
        let mut socket = peer(listener).await?;
        socket
            .send(Message::text(frames[4].clone()))
            .await
            .map_err(Error::other)?;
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
        done.send(prefix)
            .map_err(|_| Error::other("retired owner"))?;
        finish(socket, &frames[5..]).await?;
        Ok::<_, Error>(depth)
    };
    let mut start = Some(Startup::new(publication, GENERATION, 4, 8192, DEADLINE)?);
    let mut begin = Some(begin);
    let mut live: Option<Live> = None;
    let mut handover = None;
    let mut fenced = false;
    let mut observed = Vec::new();
    let mut failure = None;
    let mut metrics = live_trades::Report::default();
    let acquire = live_trades::run_with::<Binance, _, _, 1>(
        config,
        [authority.0.settings()?],
        &mut metrics,
        |generation, _, batch| {
            let mut receive = || -> io::Result<()> {
                let raw = batch.frame().bytes;
                let receipt = i64::try_from(
                    batch
                        .received_ns
                        .ok_or_else(|| Error::other("missing receipt"))?,
                )
                .map_err(Error::other)?;
                if let Some(active) = &mut live {
                    observed.push(active.next(generation, raw, receipt)?.id);
                    return Ok(());
                }
                let owner = start
                    .as_mut()
                    .ok_or_else(|| Error::other("missing owner"))?;
                owner.admit(generation, raw, receipt)?;
                if let Some(tx) = begin.take() {
                    tx.send(owner.request()?)
                        .map_err(|_| Error::other("missing replay worker"))?;
                } else if !fenced {
                    owner.fence(completed.try_recv().map_err(Error::other)?)?;
                    fenced = true;
                } else {
                    let (active, report) = start
                        .take()
                        .ok_or_else(|| Error::other("missing owner"))?
                        .activate(generation)?;
                    observed.extend(report.applied.iter().map(|row| row.id));
                    live = Some(active);
                    handover = Some(report);
                }
                Ok(())
            };
            failure = receive().err();
            failure.is_none()
        },
    );
    let (result, server) =
        tokio::time::timeout(DEADLINE, async { tokio::join!(acquire, producer) })
            .await
            .map_err(Error::other)?;
    if let Some(error) = failure {
        return Err(error);
    }
    let snapshot = server?.snapshot();
    result.map_err(Error::other)?;
    let state = live
        .as_ref()
        .ok_or_else(|| Error::other("consumer not activated"))?
        .state();
    let splice = handover.ok_or_else(|| Error::other("no handover"))?;
    if observed != IDS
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
        "boundary":splice.boundary,"duplicates":splice.duplicates,"buffer_events":splice.peak_events,
        "buffer_bytes":splice.peak_bytes,"applied":observed,"buy_count":state.buys,
        "high":state.high.map(|p|p.normalize().to_string()),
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
