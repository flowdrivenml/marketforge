//! Exercise the real socket through D09 and a subsequent ordinary mutation.
use super::{
    C, LIMIT, Side, Units, bridge, listener,
    live_depth::{Event, run},
    snapshot, spot, tree,
};
use marketforge_books::Change;
use marketforge_depth::{Coverage, Header, Level};
use tokio::{sync::oneshot, time::timeout};

use marketforge_observability::Health;
use marketforge_ordering::{Basis, Delivery, Message, Retained, Strict};
use marketforge_sdk::{
    causal::{Availability, Precision, Stamp},
    depth::Ordered,
    observability::{Observe, Signal},
};
use marketforge_subscription::Binance;

#[derive(Debug, Eq, PartialEq)]
struct Image {
    header: Header<C, i64>,
    levels: [Level<i64, i64>; 2],
    change: Option<Change<i64, i64>>,
}

impl Retained for Image {
    fn retained_bytes(&self) -> usize {
        0
    }
}

#[tokio::test]
async fn only_committed_images_advance_ordering_and_health() {
    timeout(LIMIT, async {
        let (peer, mut config) = listener(2).await;
        config.id.subscription = 22;
        config.id.generation = 3;
        let id = config.id;
        let (http, mut recovery) = snapshot(50).await;
        let mut budget = Units(5);
        let (first, done) = oneshot::channel();
        let mut first = Some(first);
        let server = bridge(peer, http, done);
        let mut health = Health::default();
        let mut order = Strict::new(1, Basis::Event, 0).unwrap();
        let mut revoked = false;
        let book = tree(spot());
        let client = run::<Binance, _, _, _, true>(
            config,
            book,
            Some(&mut recovery),
            &mut budget,
            |event| {
                match event {
                    Event::Recovering(key) => {
                        assert_eq!(key, id);
                        health.observe(Signal::Connected);
                        health.observe(Signal::Invalidated);
                        assert!(health.degraded && !health.valid);
                    }
                    Event::Published {
                        id: key,
                        book,
                        recovered,
                        changes,
                    } => {
                        assert_eq!(key, id);
                        let ordinal = health.progress;
                        assert_eq!(recovered, ordinal == 0);
                        let header = *book.header().unwrap();
                        let levels = [Side::Bid, Side::Ask].map(|side| {
                            let mut view = book.ordered(side);
                            assert!(!view.complete);
                            let only = view.levels.next().unwrap();
                            assert!(view.levels.next().is_none());
                            only
                        });
                        let change = changes.map(|rows| {
                            assert_eq!(rows.len(), 1);
                            rows[0]
                        });
                        // Script a monotonic consumer clock at each commit.
                        let available = Availability {
                            ns: 500 + ordinal,
                            ordinal,
                        };
                        let event = Stamp {
                            ns: header.source_ns.unwrap(),
                            precision: Precision::Millis,
                        };
                        let payload = Image {
                            header,
                            levels,
                            change,
                        };
                        order
                            .push(Message {
                                source: 0,
                                generation: key.generation,
                                ordinal,
                                event,
                                available,
                                payload,
                            })
                            .unwrap();
                        let Delivery::Ready(msg) = order.poll().unwrap() else {
                            panic!("no publication")
                        };
                        assert_eq!(
                            (msg.generation, msg.ordinal, msg.available),
                            (3, ordinal, available)
                        );
                        let image = msg.payload;
                        assert_eq!(image.header.context, spot());
                        assert!(image.header.received_ns.is_some());
                        assert_eq!(
                            image.header.coverage,
                            Coverage::Bounded {
                                bid_floor: Some(1000),
                                ask_ceiling: Some(1200)
                            }
                        );
                        assert_eq!(image.header.sequence.last, Some(11 + i128::from(ordinal)));
                        assert_eq!(
                            image.levels.map(|l| (l.price, l.quantity)),
                            [(1000, if recovered { 300 } else { 500 }), (1200, 400)]
                        );
                        if recovered {
                            assert!(image.change.is_none());
                            first.take().unwrap().send(()).unwrap();
                        } else {
                            let edit = image.change.unwrap();
                            assert_eq!(edit.side, Side::Bid);
                            assert_eq!(edit.before.unwrap().quantity, 300);
                            assert_eq!(edit.after, Some(image.levels[0]));
                        }
                        health.observe(Signal::Progress);
                        assert!(health.valid && !health.degraded);
                    }
                    Event::Invalidated(key) => {
                        assert_eq!(key, id);
                        health.observe(Signal::Invalidated);
                        revoked = true;
                    }
                    _ => panic!("unexpected authority"),
                }
                true
            },
        );
        let (result, ()) = tokio::join!(client, server);
        assert_eq!(result.unwrap(), 2);
        assert!(revoked && !health.valid && health.degraded);
        assert_eq!((budget.0, health.progress), (0, 2));
    })
    .await
    .unwrap()
}
