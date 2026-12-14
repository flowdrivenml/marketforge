//! Two deterministic C04 connections. Clock coordinates are scripted.
#[path = "../live_trades.rs"]
pub mod live_trades;

use futures_util::{SinkExt, StreamExt};
use marketforge_conversion::causal;
use marketforge_numerical::{Decimal, DecimalDecoder, Domain};
use marketforge_ordering::{Basis, Delivery, Message, Retained, Strict, direct};
use marketforge_sdk::causal::{Availability, Decision, Precision, Stamp};
use marketforge_subscription::Bitget;
use marketforge_trades::{
    Feed, Id, Market, Route,
    normalize::{Denomination, Exchange, Instrument, Native, Settings, Side},
};
use marketforge_websocket::Message as Wire;
use serde_json::json;
use std::time::Duration;
use tokio::{net::TcpListener, time::timeout};

#[derive(Debug)]
struct Row {
    id: u64,
    at: i128,
    price: Decimal,
    quantity: Decimal,
    side: Side,
}

impl Retained for Row {
    fn retained_bytes(&self) -> usize {
        0
    }
}

const PAIR: causal::Instrument<'_> = causal::Instrument {
    exchange: Exchange::Bitget,
    market: Market::Spot,
    symbol: "BTCUSDT",
    revision: 1,
    base: "BTC",
    quote: "USDT",
    contract: None,
};

async fn consume(source: usize, base: u64, q: &mut Strict<[Row; 2]>) {
    let peer = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let config = live_trades::Config {
        peer: Some(peer.local_addr().unwrap()),
        generation: 5,
        ..Default::default()
    };
    let server = async {
        let mut ws = tokio_tungstenite::accept_async(peer.accept().await.unwrap().0)
            .await
            .unwrap();
        let arg = json!({"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"});
        let req = ws.next().await.unwrap().unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&req.into_data()).unwrap(),
            json!({"op":"subscribe","args":[arg]})
        );
        ws.send(Wire::text(
            json!({"event":"subscribe","arg":arg}).to_string(),
        ))
        .await
        .unwrap();
        ws.send(Wire::text(json!({
            "action":"update","arg":arg,"ts":base+2,
            "data":[
                {"symbol":"BTCUSDT","i":base.to_string(),"T":base.to_string(),"p":"12.34","v":"0.123","S":"sell"},
                {"symbol":"BTCUSDT","i":(base+1).to_string(),"T":(base+1).to_string(),"p":"12.35","v":"0.124","S":"buy"}
            ]
        }).to_string())).await.unwrap();
        ws.close(None).await.unwrap();
    };
    let field = DecimalDecoder::new(Domain::NonNegative);
    let route = Route {
        feed: Feed::BitgetTrade,
        market: PAIR.market,
        symbol: PAIR.symbol,
    };
    let instrument = Instrument {
        exchange: PAIR.exchange,
        market: PAIR.market,
        symbol: PAIR.symbol,
        revision: PAIR.revision,
        native: Denomination::Base,
        contract: None,
    };
    let settings = Settings::new(route, instrument, field, Native(field)).unwrap();
    let client =
        live_trades::run::<Bitget, _, _, 1>(config, [settings], |generation, index, batch| {
            assert_eq!(index, 0);
            let borrowed = direct(Message {
                source,
                generation,
                ordinal: 0,
                event: Stamp {
                    ns: batch.frame().trades.last().unwrap().event_ns,
                    precision: Precision::Millis,
                },
                available: Availability {
                    ns: 10,
                    ordinal: source as u64,
                },
                payload: batch,
            });
            let whole = borrowed.map(|batch| {
                assert_eq!(batch.frame().trades.len(), 2);
                std::array::from_fn(|i| {
                    let trade = batch.frame().trades[i];
                    let Id::Text(id) = trade.metadata.id else {
                        panic!()
                    };
                    Row {
                        id: id.parse().unwrap(),
                        at: trade.event_ns,
                        price: trade.price,
                        quantity: trade.quantity,
                        side: trade.side,
                    }
                })
            });
            q.push(whole).unwrap();
            true
        });
    let (_, result) = tokio::join!(server, client);
    assert_eq!(result.unwrap().rows, 2);
}

#[tokio::test]
async fn earlier_frame_released_first_cannot_revise_an_earlier_decision() {
    let mut q = Strict::new(2, Basis::Event, 0).unwrap();
    timeout(Duration::from_secs(5), async {
        consume(0, 20, &mut q).await;
        assert!(matches!(q.poll(), Ok(Delivery::Pending)));
        consume(1, 10, &mut q).await;
    })
    .await
    .unwrap();
    let Delivery::Ready(reference) = q.poll().unwrap() else {
        panic!()
    };
    q.finish(1).unwrap();
    let Delivery::Ready(execution) = q.poll().unwrap() else {
        panic!()
    };
    for (m, source, base) in [(&reference, 1, 10), (&execution, 0, 20)] {
        assert_eq!((m.source, m.generation, m.ordinal), (source, 5, 0));
        for (i, t) in m.payload.iter().enumerate() {
            assert_eq!(t.id, base + i as u64);
            assert_eq!(t.at, i128::from(t.id) * 1_000_000);
            assert_eq!(t.price, Decimal::new(1234 + i as i64, 2));
            assert_eq!(t.quantity, Decimal::new(123 + i as i64, 3));
            assert_eq!(t.side, [Side::Sell, Side::Buy][i]);
        }
    }
    let source = causal::Source {
        instrument: PAIR,
        stream: "reference",
        kind: causal::Kind::Trade,
        basis: causal::Basis::Event,
        precision: Precision::Millis,
    };
    let policy = causal::Policy {
        boundary: causal::Boundary::Before,
        max_age_ns: 20_000_000,
    };
    let decision = Decision {
        event: execution.event,
        known: execution.available,
    };
    let mut history = causal::History::new(source, 1).unwrap();
    assert_eq!(
        history.select(source, decision, policy),
        Err(causal::Error::Missing)
    );
    history
        .observe(
            source,
            causal::Observation {
                available: reference.available,
                event: reference.event,
                price: Some(reference.payload[1].price),
            },
        )
        .unwrap();
    assert_eq!(
        history.select(source, decision, policy),
        Err(causal::Error::Missing)
    );
    let later = Decision {
        known: reference.available,
        ..decision
    };
    assert_eq!(
        history.select(source, later, policy).unwrap().price(),
        Decimal::new(1235, 2)
    );
}

#[test]
fn depth_snapshot_retains_sequence_and_all_rows_together() {
    use marketforge_depth_decoding as depth;
    #[derive(Debug)]
    struct Snapshot(
        depth::Message<'static, marketforge_sdk::depth::Snapshot, depth::Fixed, depth::Fixed, ()>,
    );
    impl Retained for Snapshot {
        fn retained_bytes(&self) -> usize {
            let rows = &self.0.rows.0;
            rows.capacity() * size_of_val(&rows[0])
        }
    }
    let settings = depth::Settings::new(
        1,
        marketforge_depth::Denomination::Base,
        depth::Fixed::new(2).unwrap(),
        depth::Fixed::new(2).unwrap(),
    );
    let decoder = depth::Decoder::websocket(
        &depth::Catalog::load().unwrap(),
        Exchange::Bybit,
        Market::Spot,
        depth::Selection {
            depth: Some(50),
            interval_ms: Some(20),
            ..depth::Selection::new("orderbook", "BTCUSDT")
        },
    )
    .unwrap();
    let bytes = br#"{"topic":"orderbook.50.BTCUSDT","type":"snapshot","ts":25,"data":{"s":"BTCUSDT","u":42,"seq":80,"b":[["9.99","1"],["9.98","2"]],"a":[["10","3"]]}}"#;
    let depth::Depth::Snapshot(batch) = decoder.normalize(bytes, &settings).unwrap() else {
        panic!()
    };
    let payload = Snapshot(batch);
    let mut q = Strict::new(1, Basis::Available, payload.retained_bytes()).unwrap();
    q.push(Message {
        source: 0,
        generation: 2,
        ordinal: 8,
        event: Stamp {
            ns: payload.0.header.source_ns.unwrap(),
            precision: Precision::Millis,
        },
        available: Availability { ns: 1, ordinal: 0 },
        payload,
    })
    .unwrap();
    let Delivery::Ready(m) = q.poll().unwrap() else {
        panic!()
    };
    assert_eq!(m.event.ns, 25_000_000);
    let batch = m.payload.0;
    assert_eq!(batch.header.extra.bytes, bytes);
    assert_eq!(batch.header.sequence.last, Some(42));
    assert_eq!(
        batch
            .rows
            .0
            .iter()
            .map(|(_, x)| (x.price, x.quantity))
            .collect::<Vec<_>>(),
        [(999, 100), (998, 200), (1000, 300)]
    );
    assert!(matches!(q.poll(), Ok(Delivery::Pending)));
}
