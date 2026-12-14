use marketforge_exchanges::{Catalog, Market};
use marketforge_sdk::subscription::Classify;
use marketforge_subscription::*;
use serde_json::{Value, json};
use std::ptr;

#[test]
fn shared_bybit_header_and_lossless_record_numbers() {
    let p = Plan::<Bybit, 1>::new(
        &Catalog::load().unwrap(),
        Market::Spot,
        [Selection::new("publicTrade", "BTCUSDT")],
        Config::default(),
    )
    .unwrap();
    let msg: Value = serde_json::from_str(
        r#"{
        "topic":"publicTrade.BTCUSDT","type":"snapshot","ts":1234,"cts":1233,
        "cs":1844674407370955161600001,
        "data":[{"s":"BTCUSDT","p":0.123456789012345678901234567890},
                {"s":"BTCUSDT","p":-99999999999999999999999999999}]
    }"#,
    )
    .unwrap();
    let expected = [
        "0.123456789012345678901234567890",
        "-99999999999999999999999999999",
    ];
    let mut count = 0;
    p.classify(Frame::Json(&msg), |hit| {
        let Metadata::Json {
            envelope,
            header:
                JsonHeader::Bybit {
                    topic,
                    kind,
                    ts: Some(ts),
                    cts: Some(cts),
                    cs: Some(cs),
                },
        } = hit.metadata
        else {
            panic!("missing Bybit frame context")
        };
        assert!(ptr::eq(envelope, &msg));
        assert_eq!((topic, kind), ("publicTrade.BTCUSDT", "snapshot"));
        assert!(ptr::eq(ts, &msg["ts"]) && ptr::eq(cts, &msg["cts"]));
        assert_eq!(cs.to_string(), "1844674407370955161600001");
        let Frame::Json(row) = hit.observation else {
            panic!("missing JSON record")
        };
        assert!(ptr::eq(row, &msg["data"][count]));
        assert_eq!(row["p"].to_string(), expected[count]);
        assert_eq!((hit.index, hit.ordinal), (0, count));
        count += 1;
    })
    .unwrap();
    assert_eq!(count, 2);
}

#[test]
fn binance_combined_stream_retains_wrapper_and_event() {
    let p = Plan::<Binance, 2>::new(
        &Catalog::load().unwrap(),
        Market::Spot,
        ["ETHUSDT", "BTCUSDT"].map(|s| Selection::new("trade", s)),
        Config {
            url: true,
            ..Default::default()
        },
    )
    .unwrap();
    let msg = json!({"stream":"btcusdt@trade","data":{"e":"trade","s":"BTCUSDT","E":1234}});
    let mut hits = vec![];
    p.classify(Frame::Json(&msg), |hit| hits.push(hit)).unwrap();
    let [
        Hit {
            index: 1,
            metadata:
                Metadata::Json {
                    envelope,
                    header:
                        JsonHeader::Binance {
                            stream: Some(stream),
                            event: "trade",
                            event_time: Some(time),
                        },
                },
            observation: Frame::Json(row),
            ..
        },
    ] = hits.as_slice()
    else {
        panic!("missing combined event")
    };
    assert!(ptr::eq(*envelope, &msg) && ptr::eq(*stream, &msg["stream"]));
    assert!(ptr::eq(*row, &msg["data"]) && ptr::eq(*time, &row["E"]));
}

#[test]
fn argument_action_and_push_time_survive_fan_out() {
    let p = Plan::<Bitget, 1>::new(
        &Catalog::load().unwrap(),
        Market::Inverse,
        [Selection::new("publicTrade", "BTCUSD")],
        Config::default(),
    )
    .unwrap();
    let msg = json!({"arg":{"topic":"publicTrade","symbol":"BTCUSD","instType":"coin-futures"},
        "action":"update","ts":"1234","data":[{"symbol":"BTCUSD"},{"symbol":"BTCUSD"}]});
    let mut count = 0;
    p.classify(Frame::Json(&msg), |hit| {
        let Metadata::Json {
            envelope,
            header:
                JsonHeader::Argument {
                    arg,
                    action: Some(action),
                    ts: Some(ts),
                },
        } = hit.metadata
        else {
            panic!("missing argument context")
        };
        assert!(ptr::eq(envelope, &msg) && ptr::eq(arg, &msg["arg"]));
        assert_eq!(action, "update");
        assert_eq!(ts, "1234");
        count += 1;
    })
    .unwrap();
    assert_eq!(count, 2);
}

#[test]
fn gate_multiple_identities_share_native_event_and_times() {
    let p = Plan::<GateIo, 2>::new(
        &Catalog::load().unwrap(),
        Market::Linear,
        ["BTC_USDT", "ETH_USDT"].map(|s| Selection::new("trades", s)),
        Config::default(),
    )
    .unwrap();
    let msg = json!({"channel":"futures.trades","event":"update","time":12,"time_ms":12345,
        "result":[{"contract":"ETH_USDT"},{"contract":"BTC_USDT"}]});
    let mut ids = vec![];
    p.classify(Frame::Json(&msg), |hit| {
        let Metadata::Json {
            envelope,
            header:
                JsonHeader::Gate {
                    channel: "futures.trades",
                    event: Some(event),
                    time: Some(time),
                    time_ms: Some(ms),
                },
        } = hit.metadata
        else {
            panic!("missing Gate event")
        };
        assert!(ptr::eq(envelope, &msg) && ptr::eq(event, &msg["event"]));
        assert_eq!(time, 12);
        assert_eq!(ms, 12345);
        ids.push(hit.index);
    })
    .unwrap();
    assert_eq!(ids, [1, 0]);
}
