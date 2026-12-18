use marketforge_exchanges::{
    Catalog, Encoding, Exchange,
    Market::{self, *},
};
use marketforge_sdk::{
    Transmission,
    subscription::{Acknowledgments, Classify, Requests},
};
use marketforge_subscription::*;
use serde_json::{Value, json};
use std::time::Duration;

const T: Duration = Duration::ZERO;
fn plan<V: Venue, const N: usize>(market: Market, selections: [Selection<'_>; N]) -> Plan<V, N> {
    Plan::new(
        &Catalog::load().unwrap(),
        market,
        selections,
        Config::default(),
    )
    .unwrap()
}
fn launch<V: Venue, const N: usize>(p: &mut Plan<V, N>) -> Value {
    serde_json::from_str(p.begin(0, T, 123456).unwrap()).unwrap()
}
fn hits<V: Venue, const N: usize>(p: &Plan<V, N>, frame: Frame<'_>) -> Result<Vec<usize>, Error> {
    let mut ids = vec![];
    p.classify(frame, |hit| {
        assert_eq!(hit.ordinal, ids.len());
        ids.push(hit.index)
    })?;
    Ok(ids)
}

#[test]
fn every_catalog_variant_can_prepare_a_request() {
    let catalog = Catalog::load().unwrap();
    let mut count = 0;
    for profile in catalog.profiles() {
        for feed in &profile.feeds {
            let encoding = profile
                .endpoints
                .iter()
                .find(|e| e.id == feed.endpoint_id)
                .unwrap()
                .data;
            let symbol = match (profile.exchange, feed.name) {
                (Exchange::Okx, "liquidation-orders") => "SWAP",
                (Exchange::Okx, "funding-rate") => "BTC-USDT-SWAP",
                (Exchange::GateIo, _) => "BTC_USDT",
                _ => "BTCUSDT",
            };
            let selection = Selection {
                encoding,
                depth: feed.depth,
                interval_ms: feed.interval_ms,
                ..Selection::new(feed.name, symbol)
            };
            let m = profile.market;
            let request = match profile.exchange {
                Exchange::Binance => launch(&mut plan::<Binance, 1>(m, [selection])),
                Exchange::Bybit => launch(&mut plan::<Bybit, 1>(m, [selection])),
                Exchange::GateIo => launch(&mut plan::<GateIo, 1>(m, [selection])),
                Exchange::Okx => launch(&mut plan::<Okx, 1>(m, [selection])),
                Exchange::Bitget => launch(&mut plan::<Bitget, 1>(m, [selection])),
            };
            assert!(request.is_object());
            count += 1;
        }
    }
    assert_eq!(count, 272);
}

#[test]
fn method_and_url_identity() {
    let trade = Selection::new("trade", "BTCUSDT");
    let book = Selection {
        depth: Some(5),
        interval_ms: Some(100),
        ..Selection::new("partialDepth", "BTCUSDT")
    };
    let mut p = plan::<Binance, 2>(Spot, [trade, book]);
    assert_eq!(
        launch(&mut p),
        json!({"method":"SUBSCRIBE","id":1,"params":["btcusdt@trade","btcusdt@depth5@100ms"]})
    );
    assert_eq!(
        hits(&p, Frame::Json(&json!({"e":"trade","s":"BTCUSDT"}))),
        Ok(vec![0])
    );
    assert_eq!(
        hits(
            &p,
            Frame::Json(&json!({"lastUpdateId":32,"asks":[],"bids":[]}))
        ),
        Ok(vec![1])
    );
    assert!(p.ack(0, T, &json!({"id":2,"result":null})).is_err());
    p.ack(0, T, &json!({"id":1,"result":null})).unwrap();
    assert_eq!(p.state(1), Some(State::Accepted));
    let url = Config {
        url: true,
        ..Default::default()
    };
    let c = Catalog::load().unwrap();
    let mut p = Plan::<Binance, 2>::new(&c, Spot, [trade, book], url).unwrap();
    assert_eq!(
        p.endpoint(),
        "wss://stream.binance.com:9443/stream?streams=btcusdt@trade/btcusdt@depth5@100ms"
    );
    assert_eq!(p.request_count(), 0);
    p.url_connected(0).unwrap();
    assert_eq!(p.state(1), Some(State::UrlBound));
    let mut msg = json!({"stream":"btcusdt@trade","data":{"e":"trade","s":"BTCUSDT"}});
    assert_eq!(hits(&p, Frame::Json(&msg)), Ok(vec![0]));
    msg["data"]["s"] = json!("ETHUSDT");
    assert_eq!(hits(&p, Frame::Json(&msg)), Err(Error::Unexpected));
    let raw = Plan::<Binance, 1>::new(&c, Spot, [trade], url).unwrap();
    assert!(raw.endpoint().ends_with("/ws/btcusdt@trade"));
}

#[test]
fn local_and_native_limits_and_incompatible_selections() {
    let c = Catalog::load().unwrap();
    let trade = Selection::new("publicTrade", "BTCUSDT");
    for cfg in [
        Config {
            max_bytes: 4,
            ..Default::default()
        },
        Config {
            max_subscriptions: 0,
            ..Default::default()
        },
        Config {
            ack_timeout: T,
            ..Default::default()
        },
    ] {
        assert!(matches!(
            Plan::<Bybit, 1>::new(&c, Spot, [trade], cfg),
            Err(Error::Limit)
        ));
    }
    let settings = Config {
        max_batch: 30,
        ..Default::default()
    };
    let selection = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K"]
        .map(|s| Selection::new("publicTrade", s));
    let p = Plan::<Bybit, 11>::new(&c, Spot, selection, settings).unwrap();
    assert_eq!(p.request_count(), 2);
    assert!(matches!(
        Plan::<Bybit, 2>::new(&c, Spot, [trade, trade], settings),
        Err(Error::Ambiguous)
    ));
    assert!(matches!(
        Plan::<Bybit, 1>::new(&c, Spot, [Selection::new("publicTrade", "A.B")], settings),
        Err(Error::Instrument)
    ));
    let book = Selection {
        depth: Some(5),
        interval_ms: Some(100),
        ..Selection::new("partialDepth", "BTCUSDT")
    };
    assert!(matches!(
        Plan::<Binance, 2>::new(
            &c,
            Spot,
            [
                book,
                Selection {
                    symbol: "ETHUSDT",
                    ..book
                }
            ],
            settings
        ),
        Err(Error::Ambiguous)
    ));
    let selections = [
        Selection::new("trades", "BTC-USDT"),
        Selection::new("trades-all", "ETH-USDT"),
    ];
    for (selection, endpoint) in selections.into_iter().zip([
        "wss://ws.okx.com/ws/v5/public",
        "wss://ws.okx.com/ws/v5/business",
    ]) {
        let mut single = Plan::<Okx, 1>::new(&c, Spot, [selection], settings).unwrap();
        assert_eq!(single.endpoint(), endpoint);
        assert_eq!(
            launch(&mut single),
            json!({"id":"1","op":"subscribe","args":[{"channel":selection.name,"instId":selection.symbol}]})
        );
    }
    assert!(matches!(
        Plan::<Okx, 2>::new(&c, Spot, selections, settings),
        Err(Error::Profile)
    ));
    let binary = Selection {
        encoding: Encoding::Sbe {
            schema_id: 1,
            version: 1,
        },
        ..Selection::new("trades", "BTC_USDT")
    };
    assert!(matches!(
        Plan::<GateIo, 1>::new(&c, Spot, [binary], settings),
        Err(Error::Profile)
    ));
    assert!(matches!(
        Plan::<Okx, 1>::new(&c, Spot, [binary], settings),
        Err(Error::Profile)
    ));
}

#[test]
fn independent_absolute_deadlines_and_replacement() {
    let mut p = Plan::<Bybit, 2>::new(
        &Catalog::load().unwrap(),
        Spot,
        ["BTCUSDT", "ETHUSDT"].map(|s| Selection::new("publicTrade", s)),
        Config {
            max_batch: 1,
            ack_timeout: Duration::from_secs(3),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        launch(&mut p),
        json!({"op":"subscribe","args":["publicTrade.BTCUSDT"],"req_id":"1"})
    );
    p.begin(1, Duration::from_secs(1), 0).unwrap();
    let early = json!({"topic":"publicTrade.ETHUSDT","type":"snapshot","data":[{"s":"ETHUSDT"},{"s":"ETHUSDT"}]});
    assert_eq!(hits(&p, Frame::Json(&early)), Ok(vec![1, 1]));
    assert_eq!(p.state(1), Some(State::Pending(Duration::from_secs(4))));
    p.expire(Duration::from_secs(2));
    assert_eq!(p.deadline(), Some(Duration::from_secs(3)));
    let reply = json!({"op":"subscribe","success":true,"req_id":"2","ret_msg":""});
    for success in [true, false] {
        let mut stale = reply.clone();
        stale["success"] = json!(success);
        assert_eq!(
            p.ack_if(0, Duration::from_secs(2), &stale, |request| request == 0),
            Err(Error::Correlation)
        );
        assert_eq!(p.state(1), Some(State::Pending(Duration::from_secs(4))));
    }
    p.ack(0, Duration::from_secs(3), &reply).unwrap();
    assert_eq!(p.state(0), Some(State::TimedOut));
    assert_eq!(p.state(1), Some(State::Accepted));
    assert_eq!(p.deadline(), None);
    assert_eq!(
        p.ack(0, Duration::from_secs(3), &reply),
        Err(Error::Correlation)
    );
    assert_eq!(p.replace(), Ok(1));
    p.begin(1, T, 0).unwrap();
    assert_eq!(p.ack(0, T, &reply), Err(Error::Correlation));
    p.failed(1, Transmission::Uncertain).unwrap();
    assert_eq!(p.ack(1, T, &reply), Err(Error::Correlation));
    assert_eq!(p.state(1), Some(State::Failed(Transmission::Uncertain)));
    p.begin(0, T, 0).unwrap();
    p.failed(0, Transmission::NotSent).unwrap();
    assert_eq!(p.state(0), Some(State::Failed(Transmission::NotSent)));
    assert_eq!(p.begin(0, T, 0), Err(Error::State));
}

#[test]
fn per_argument_acceptance_and_partial_batch_rejection() {
    let mut p = plan::<Okx, 2>(
        Spot,
        ["BTC-USDT", "ETH-USDT"].map(|s| Selection::new("trades", s)),
    );
    assert_eq!(
        launch(&mut p),
        json!({"id":"1","op":"subscribe","args":[{"channel":"trades","instId":"BTC-USDT"},{"channel":"trades","instId":"ETH-USDT"}]})
    );
    let arg = json!({"channel":"trades","instId":"ETH-USDT"});
    p.ack(0, T, &json!({"event":"subscribe","id":"1","arg":arg}))
        .unwrap();
    p.ack(0, T, &json!({"event":"error","id":"1","code":"60012"}))
        .unwrap();
    assert_eq!(p.state(0), Some(State::Rejected));
    assert_eq!(p.state(1), Some(State::Accepted));
    assert_eq!(
        hits(
            &p,
            Frame::Json(&json!({"arg":arg,"data":[{"instId":"ETH-USDT"}]}))
        ),
        Ok(vec![1])
    );
    let mut p = plan::<Bitget, 1>(Inverse, [Selection::new("publicTrade", "BTCUSD")]);
    let arg = json!({"topic":"publicTrade","symbol":"BTCUSD","instType":"coin-futures"});
    assert_eq!(launch(&mut p), json!({"op":"subscribe","args":[arg]}));
    p.ack(0, T, &json!({"event":"subscribe","arg":arg}))
        .unwrap();
    assert_eq!(
        hits(
            &p,
            Frame::Json(&json!({"action":"update","arg":arg,"data":[{"symbol":"BTCUSD"}]}))
        ),
        Ok(vec![0])
    );
}

#[test]
fn gate_channel_multiple_identities() {
    let mut p = plan::<GateIo, 2>(
        Linear,
        ["BTC_USDT", "ETH_USDT"].map(|s| Selection::new("trades", s)),
    );
    assert_eq!(
        launch(&mut p),
        json!({"time":123456,"channel":"futures.trades","event":"subscribe","payload":["BTC_USDT"],"id":1})
    );
    p.ack(0,T,&json!({"event":"subscribe","channel":"futures.trades","result":{"status":"success"},"id":1})).unwrap();
    assert_eq!(p.state(0), Some(State::Accepted));
    let mut msg = json!({"event":"update","channel":"futures.trades","result":[{"contract":"ETH_USDT"},{"contract":"BTC_USDT"},{"contract":"BTC_USDT"}]});
    assert_eq!(hits(&p, Frame::Json(&msg)), Ok(vec![1, 0, 0]));
    msg["result"][0]["contract"] = json!("DOGE_USDT");
    assert_eq!(hits(&p, Frame::Json(&msg)), Err(Error::Unexpected));
}

#[test]
fn binance_derivative_identity_and_malformed_envelopes() {
    let book = Selection {
        depth: Some(5),
        interval_ms: Some(100),
        ..Selection::new("partialDepth", "BTCUSD_PERP")
    };
    let inverse = plan::<Binance, 1>(Inverse, [book]);
    let linear = plan::<Binance, 1>(Linear, [book]);
    let mut msg = json!({"e":"depthUpdate","st":2,"s":"BTCUSD_PERP","ps":"BTCUSD","data":false});
    assert_eq!(hits(&inverse, Frame::Json(&msg)), Ok(vec![0]));
    assert_eq!(hits(&linear, Frame::Json(&msg)), Err(Error::Unexpected));
    msg["st"] = json!(1);
    linear
        .classify(Frame::Json(&msg), |hit| {
            let Frame::Json(row) = hit.observation else {
                panic!()
            };
            assert!(std::ptr::eq(row, &msg));
        })
        .unwrap();
    msg["ps"] = json!("ETHUSD");
    assert_eq!(hits(&linear, Frame::Json(&msg)), Err(Error::Unexpected));
    assert_eq!(
        hits(&inverse, Frame::Json(&json!({"e":"partialDepth"}))),
        Err(Error::Malformed)
    );
    let spot = plan::<Binance, 1>(Spot, [book]);
    assert_eq!(
        hits(&spot, Frame::Json(&json!({"e":"partialDepth"}))),
        Err(Error::Malformed)
    );
    assert!(matches!(
        Plan::<Binance, 1>::new(
            &Catalog::load().unwrap(),
            Spot,
            [Selection::new("trade", "btcusdt")],
            Config::default()
        ),
        Err(Error::Instrument)
    ));
}

#[test]
fn regressing_clock_cannot_confirm_requests() {
    let mut p = plan::<Bybit, 1>(Spot, [Selection::new("publicTrade", "BTCUSDT")]);
    p.begin(0, Duration::from_secs(10), 0).unwrap();
    let reply = json!({"op":"subscribe","req_id":"1","ret_msg":"","success":true});
    assert_eq!(p.ack(0, Duration::from_secs(9), &reply), Err(Error::Clock));
    p.expire(Duration::from_secs(19));
    assert_eq!(p.ack(0, Duration::from_secs(15), &reply), Err(Error::Clock));
    assert_eq!(p.deadline(), Some(Duration::from_secs(20)));
    assert_eq!(
        p.ack(0, Duration::from_secs(20), &reply),
        Err(Error::Correlation)
    );
    assert_eq!(p.state(0), Some(State::TimedOut));
}

#[test]
fn liquidation_scope_preserves_nested_observations() {
    let p = plan::<Okx, 1>(Linear, [Selection::new("liquidation-orders", "SWAP")]);
    let msg = json!({"arg":{"channel":"liquidation-orders","instType":"SWAP"},"data":[
        {"instType":"SWAP","instId":"BTC-USDT-SWAP","details":[{"sz":"1"},{"sz":"2"}]},
        {"instType":"SWAP","instId":"ETH-USDT-SWAP","details":[{"sz":"3"}]}
    ]});
    let mut sizes = vec![];
    p.classify(Frame::Json(&msg), |hit| {
        let Frame::Json(row) = hit.observation else {
            panic!()
        };
        for item in row["details"].as_array().unwrap() {
            sizes.push((
                row["instId"].as_str().unwrap(),
                item["sz"].as_str().unwrap(),
            ));
        }
    })
    .unwrap();
    assert_eq!(
        sizes,
        [
            ("BTC-USDT-SWAP", "1"),
            ("BTC-USDT-SWAP", "2"),
            ("ETH-USDT-SWAP", "3")
        ]
    );
}

#[test]
fn force_order_validates_envelope_pair_and_nested_instrument() {
    let p = plan::<Binance, 1>(
        Inverse,
        [Selection {
            interval_ms: Some(1000),
            ..Selection::new("forceOrder", "BTCUSD_PERP")
        }],
    );
    let mut msg = json!({"e":"forceOrder","st":2,"ps":"BTCUSD","o":{"s":"BTCUSD_PERP"}});
    assert_eq!(hits(&p, Frame::Json(&msg)), Ok(vec![0]));
    msg["ps"] = json!("ETHUSD");
    assert_eq!(hits(&p, Frame::Json(&msg)), Err(Error::Unexpected));
}

#[test]
fn bitget_product_wide_and_filtered_liquidations() {
    let all = Selection {
        interval_ms: Some(1000),
        ..Selection::new("liquidation", "*")
    };
    let mut p = plan::<Bitget, 1>(Linear, [all]);
    let arg = json!({"instType":"usdt-futures","topic":"liquidation"});
    assert_eq!(launch(&mut p), json!({"op":"subscribe","args":[arg]}));
    let literal = json!({"instType":"usdt-futures","topic":"liquidation","symbol":"*"});
    assert_eq!(
        p.ack(0, T, &json!({"event":"subscribe","arg":literal})),
        Err(Error::Correlation)
    );
    p.ack(0, T, &json!({"event":"subscribe","arg":arg}))
        .unwrap();
    let msg =
        json!({"arg":arg,"action":"update","data":[{"symbol":"BTCUSDT"},{"symbol":"ETHUSDT"}]});
    let mut symbols = vec![];
    p.classify(Frame::Json(&msg), |hit| {
        let Frame::Json(row) = hit.observation else {
            panic!()
        };
        symbols.push(row["symbol"].as_str().unwrap());
    })
    .unwrap();
    assert_eq!(symbols, ["BTCUSDT", "ETHUSDT"]);
    let one = Selection {
        symbol: "BTCUSDT",
        ..all
    };
    let mut p = plan::<Bitget, 1>(Linear, [one]);
    assert_eq!(
        launch(&mut p),
        json!({"op":"subscribe","args":[{"instType":"usdt-futures",
            "topic":"liquidation","symbol":"BTCUSDT"}]})
    );
    for wrong in [
        json!({"instType":"usdt-futures","topic":"liquidation","symbol":"ETHUSDT"}),
        json!({"instType":"usdc-futures","topic":"liquidation"}),
    ] {
        assert_eq!(
            p.ack(0, T, &json!({"event":"subscribe","arg":wrong})),
            Err(Error::Correlation)
        );
    }
    // A product-only confirmation says nothing about native filtering.
    p.ack(0, T, &json!({"event":"subscribe","arg":arg}))
        .unwrap();
    let single = json!({"arg":arg,"action":"update","data":[{"symbol":"BTCUSDT"}]});
    assert_eq!(hits(&p, Frame::Json(&single)), Ok(vec![0]));
    assert_eq!(hits(&p, Frame::Json(&msg)), Err(Error::Unexpected));
    assert!(matches!(
        Plan::<Bitget, 2>::new(
            &Catalog::load().unwrap(),
            Linear,
            [
                one,
                Selection {
                    symbol: "ETHUSDT",
                    ..one
                }
            ],
            Config::default()
        ),
        Err(Error::Ambiguous)
    ));
    assert!(matches!(
        Plan::<Bitget, 2>::new(
            &Catalog::load().unwrap(),
            Linear,
            [one, all],
            Config::default()
        ),
        Err(Error::Ambiguous)
    ));
}
