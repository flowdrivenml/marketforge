//! Independent C04 acquisitions. The live socket stays on its original owner
//! through replay, effect gating and the first ordinary event.
use super::*;
use crate::{
    bootstrap::{Live, Population, Request, Startup},
    evidence::tests::bound,
};
use marketforge_engine::storage::parquet::TradeBatchBuilder;
use parquet::arrow::ArrowWriter;

#[tokio::test]
async fn separate_connections_one_live_owner_through_activation() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("collector");
    let source = bound();
    let out = drive_source(&root, Case::Complete, Start::Fresh, source.0.clone()).await;
    assert_eq!(out.committed, 10);
    let mut population = trace();
    for id in [58, 59] {
        let mut next = population.last().unwrap().clone();
        next.id = id;
        population.push(next);
    }
    let frames: Vec<_> = population.iter().map(|p| frame(p).into_data()).collect();
    let publication = Population::from_publisher(
        source.clone(),
        &frames[..11].iter().map(AsRef::as_ref).collect::<Vec<_>>(),
    )
    .unwrap();
    let settings = source.0.settings().unwrap();
    let history = temp.path().join("historical.parquet");
    let mut rows = TradeBatchBuilder::new();
    for raw in &frames[..3] {
        let mut trade = source.0.project(settings, raw, 111).unwrap().1;
        trade.envelope.system_timestamp_ns = None;
        rows.push(trade);
    }
    let batch = rows.finish().unwrap().unwrap();
    let mut writer =
        ArrowWriter::try_new(fs::File::create(&history).unwrap(), batch.schema(), None).unwrap();
    writer.write(&batch).unwrap();
    writer.close().unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let config = live_trades::Config {
        generation: 17,
        peer: Some(listener.local_addr().unwrap()),
        ..Default::default()
    };
    let (begin, work) = oneshot::channel::<(Request, u64)>();
    let (done, mut completed) = oneshot::channel();
    let (release, blocked) = oneshot::channel();
    let (sent, published) = oneshot::channel();
    let replay = async {
        blocked.await.unwrap();
        let (r, first) = work.await.unwrap();
        let prefix = tokio::task::spawn_blocking(move || r.read(&history, 3, &root, first))
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert!(done.send(prefix).is_ok());
        sent.send(()).unwrap();
    };
    let peer = async {
        let mut socket = subscribed(&listener).await;
        socket
            .send(Message::text(r#"{"id":1,"result":null}"#))
            .await
            .unwrap();
        socket.send(frame(&population[8])).await.unwrap();
        socket.send(frame(&population[9])).await.unwrap();
        // Force one extra arrival with the replay worker still blocked,
        // then arrange delivery on both sides of the activation boundary.
        published.await.unwrap();
        for event in &population[10..] {
            socket.send(frame(event)).await.unwrap();
        }
        socket.send(Message::Close(None)).await.unwrap();
        assert!(matches!(socket.next().await, Some(Ok(Message::Close(_)))));
    };
    let mut start = Some(Startup::new(publication, 17, 4, 8192, Duration::from_secs(8)).unwrap());
    let mut begin = Some(begin);
    let mut release = Some(release);
    let mut pending = None;
    let mut live: Option<Live> = None;
    let mut observed = Vec::new();
    let mut report = live_trades::Report::default();
    let acquire = live_trades::run_with::<Binance, _, _, 1>(
        config,
        [settings],
        &mut report,
        |generation, _, batch| {
            let raw = batch.frame().bytes;
            let receipt = i64::try_from(batch.received_ns.unwrap()).unwrap();
            if let Some(active) = &mut live {
                observed.push(active.next(generation, raw, receipt).unwrap().id);
                return true;
            }
            let owner = start.as_mut().unwrap();
            owner.admit(generation, raw, receipt).unwrap();
            if let Some(tx) = begin.take() {
                assert!(tx.send(owner.request().unwrap()).is_ok());
            } else if pending.is_none() {
                match completed.try_recv() {
                    Ok(prefix) => pending = Some(prefix),
                    Err(oneshot::error::TryRecvError::Empty) => {
                        release.take().unwrap().send(()).unwrap();
                    }
                    Err(oneshot::error::TryRecvError::Closed) => panic!("worker dropped"),
                }
            }
            if owner.covered().unwrap()
                && let Some(prefix) = pending.take()
            {
                owner.fence(prefix).unwrap();
                let (active, report) = start.take().unwrap().activate(generation).unwrap();
                assert_eq!((report.boundary, report.duplicates), (3, 2));
                observed.extend(report.applied.iter().map(|row| row.id));
                live = Some(active);
            }
            true
        },
    );
    let (_, _, result) = timeout(Duration::from_secs(10), async {
        tokio::join!(peer, replay, acquire)
    })
    .await
    .unwrap();
    result.unwrap();
    assert_eq!(report.rows, 4);
    assert_eq!(
        observed,
        population.iter().map(|p| p.id).collect::<Vec<_>>()
    );
    let active = live.unwrap();
    assert_eq!(
        active.state().buys,
        population.iter().filter(|p| !p.sell).count()
    );
    assert_eq!(
        active.state().high,
        population.iter().map(|p| p.price).max()
    );
}
