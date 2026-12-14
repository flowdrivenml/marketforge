//! Reuse the multiplexed Bitget peer and both wire encodings. Make availability
//! deterministic at the consumer, independent of OS scheduling and wall time.
use super::{A, B, Encoding, LIMIT, SBE, accept, confirm, listener, live_trades, setting, trade};
use futures_util::SinkExt;
use marketforge_observability::{Counter, Gauge, Health, Metrics};
use marketforge_ordering::{Basis, Delivery, Message, Retained, Strict};
use marketforge_sdk::causal::{Availability, Precision, Stamp};
use marketforge_sdk::observability::FrameMetrics;
use marketforge_subscription::Bitget;
use marketforge_trades::normalize::Side;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Trades {
    revision: u64,
    rows: [(i128, i64, i64, Side); 2],
}

impl Retained for Trades {
    fn retained_bytes(&self) -> usize {
        0
    }
}

async fn replay(encoding: Encoding, metrics: &mut impl FrameMetrics) -> Vec<Message<Trades>> {
    let (peer, config) = listener(encoding).await;
    let server = async {
        let mut ws = accept(peer, &[A, B]).await;
        for frame in [
            confirm(A),
            confirm(B),
            trade(B, encoding),
            trade(A, encoding),
        ] {
            ws.send(frame).await.unwrap();
        }
        ws.close(None).await.unwrap();
    };
    let mut frames = vec![];
    let client = live_trades::run_with::<Bitget, _, _, 2>(
        config,
        [setting(A, 2), setting(B, 4)],
        metrics,
        |generation, source, batch| {
            assert!(batch.received_ns.is_some());
            let rows = &batch.frame().trades;
            assert_eq!(rows.len(), 2);
            frames.push(Message {
                source,
                generation,
                ordinal: 0,
                event: Stamp {
                    ns: batch.sent_ns.unwrap(),
                    precision: if encoding == SBE {
                        Precision::Micros
                    } else {
                        Precision::Millis
                    },
                },
                available: Availability {
                    ns: 100,
                    ordinal: frames.len() as u64,
                },
                payload: Trades {
                    revision: batch.settings().instrument().revision,
                    rows: std::array::from_fn(|i| {
                        let row = &rows[i];
                        (
                            row.event_ns,
                            row.price.units(),
                            row.quantity.units(),
                            row.side,
                        )
                    }),
                },
            });
            true
        },
    );
    let (_, outcome) = tokio::join!(server, client);
    outcome.unwrap();
    frames
}

#[tokio::test]
async fn diagnostics_and_merge_preserve_complete_trade_messages() {
    tokio::time::timeout(LIMIT, async {
        for encoding in [Encoding::Json, SBE] {
            let plain = replay(encoding, &mut ()).await;
            let mut observed = Metrics::<Counter, Counter, Gauge, Health>::default();
            let frames = replay(encoding, &mut observed).await;
            assert_eq!(frames, plain);
            assert_eq!(
                (
                    observed.frames.value,
                    observed.rows.value,
                    observed.batch.value
                ),
                (2, 4, 2)
            );
            assert_eq!(observed.health.progress, 2);
            assert_eq!(plain.iter().map(|m| m.source).collect::<Vec<_>>(), [1, 0]);
            let mut merge = Strict::new(2, Basis::Event, 0).unwrap();
            merge.push(frames[0]).unwrap();
            assert_eq!(merge.poll().unwrap(), Delivery::Pending);
            merge.push(frames[1]).unwrap();
            // The common publication time ties. Rank reverses the arrival
            // order without changing either frame's original availability.
            for expected in plain.into_iter().rev() {
                assert_eq!(merge.poll().unwrap(), Delivery::Ready(expected));
                merge.finish(expected.source).unwrap();
            }
            assert_eq!(merge.poll().unwrap(), Delivery::Exhausted);
        }
    })
    .await
    .unwrap();
}
