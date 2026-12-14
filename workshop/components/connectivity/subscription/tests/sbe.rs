//! Independent byte fixtures from the public 1:5 UTA and 1:1 futures XMLs.
use marketforge_exchanges::{Catalog, Encoding, Market};
use marketforge_sdk::subscription::{Acknowledgments, Classify, Requests};
use marketforge_subscription::*;
use serde_json::json;
use std::time::Duration;

fn put(bytes: &mut Vec<u8>, s: &str) {
    bytes.push(u8::try_from(s.len()).unwrap());
    bytes.extend(s.as_bytes());
}
fn record(width: u8, template: u16, version: u8) -> Vec<u8> {
    let [lo, hi] = template.to_le_bytes();
    let mut bytes = vec![width, 0, lo, hi, 1, 0, version, 0];
    bytes.resize(8 + usize::from(width), 0);
    bytes
}
fn ids<V: Venue, const N: usize>(plan: &Plan<V, N>, bytes: &[u8]) -> Result<Vec<usize>, Error> {
    let mut hits = vec![];
    plan.classify(Frame::Binary(bytes), |hit| {
        assert_eq!(hit.ordinal, hits.len());
        hits.push(hit.index)
    })?;
    Ok(hits)
}
const BIT: Encoding = Encoding::Sbe {
    schema_id: 1,
    version: 5,
};
const GATE: Encoding = Encoding::Sbe {
    schema_id: 1,
    version: 1,
};

#[test]
fn bitget_mixed_controls_and_trade_records() {
    let mut plan = Plan::<Bitget, 1>::new(
        &Catalog::load().unwrap(),
        Market::Spot,
        [Selection {
            encoding: BIT,
            ..Selection::new("publicTrade", "BTCUSDT")
        }],
        Config::default(),
    )
    .unwrap();
    let raw = plan.begin(0, Duration::ZERO, 0).unwrap();
    let arg = json!({"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"});
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(raw).unwrap(),
        json!({"op":"subscribe","args":[arg]})
    );
    plan.ack(0, Duration::ZERO, &json!({"event":"subscribe","arg":arg}))
        .unwrap();
    assert_eq!(plan.state(0), Some(State::Accepted));
    let mut wire = record(16, 1003, 5);
    wire.extend([40, 0, 2, 0]);
    wire.extend([1; 40]);
    wire.extend([2; 40]);
    put(&mut wire, "BTCUSDT");
    assert_eq!(ids(&plan, &wire), Ok(vec![0, 0]));
    for end in 0..wire.len() {
        assert!(ids(&plan, &wire[..end]).is_err());
    }
    for pos in [0, 2, 4, 6, 18, 24, 26, 109] {
        let mut bad = wire.clone();
        bad[pos] ^= 1;
        assert!(ids(&plan, &bad).is_err(), "mutation at {pos}");
    }
    wire.push(0);
    assert_eq!(ids(&plan, &wire), Err(Error::Malformed));
    assert_eq!(
        plan.classify(Frame::Json(&arg), |_| {}),
        Err(Error::Encoding)
    );
}

#[test]
fn bitget_depth_and_bbo_product_identity() {
    for (market, category, symbol) in [
        (Market::Spot, 0, "BTCUSDT"),
        (Market::Linear, 1, "BTCUSDT"),
        (Market::Inverse, 2, "BTCUSD"),
    ] {
        let plan = Plan::<Bitget, 2>::new(
            &Catalog::load().unwrap(),
            market,
            [
                Selection {
                    encoding: BIT,
                    depth: Some(50),
                    interval_ms: Some(20),
                    ..Selection::new("books50", symbol)
                },
                Selection {
                    encoding: BIT,
                    depth: Some(1),
                    ..Selection::new("books1", symbol)
                },
            ],
            Config::default(),
        )
        .unwrap();
        let mut depth = record(40, 1001, 5);
        depth[8 + 26] = category;
        depth.extend([16, 0, 1, 0]);
        depth.extend([0; 16]);
        depth.extend([16, 0, 0, 0]);
        put(&mut depth, symbol);
        assert_eq!(ids(&plan, &depth), Ok(vec![0]));
        let mut bbo = record(64, 1002, 5);
        bbo[8 + 58] = category;
        put(&mut bbo, symbol);
        assert_eq!(ids(&plan, &bbo), Ok(vec![1]));
        bbo[8 + 58] = 9;
        assert_eq!(ids(&plan, &bbo), Err(Error::Unexpected));
    }
}

#[test]
fn gate_tickers_preserve_multiple_subscription_identities() {
    let p = Plan::<GateIo, 2>::new(
        &Catalog::load().unwrap(),
        Market::Linear,
        ["BTC_USDT", "ETH_USDT"].map(|s| Selection {
            encoding: GATE,
            ..Selection::new("tickers", s)
        }),
        Config::default(),
    )
    .unwrap();
    let mut bytes = record(9, 9, 1);
    bytes[16] = 2;
    bytes.extend([122, 0, 3, 0]);
    for s in ["ETH_USDT", "BTC_USDT", "ETH_USDT"] {
        bytes.extend([0; 122]);
        for v in [s, "", "index", ""] {
            put(&mut bytes, v)
        }
    }
    put(&mut bytes, "futures.tickers");
    assert_eq!(ids(&p, &bytes), Ok(vec![1, 0, 1]));
    for end in 0..bytes.len() {
        assert!(ids(&p, &bytes[..end]).is_err())
    }
    *bytes.last_mut().unwrap() = b'X';
    assert_eq!(ids(&p, &bytes), Err(Error::Unexpected));
}

#[test]
fn gate_channels_with_shared_templates() {
    for (name, template, width, depth, interval) in [
        ("book_ticker", 1, 59, Some(1), None),
        ("trades", 2, 11, None, None),
        ("obu", 3, 36, Some(50), Some(20)),
        ("rpi_obu", 3, 36, Some(50), Some(20)),
        ("order_book", 4, 28, Some(10), None),
        ("rpi_order_book", 4, 28, Some(10), None),
        ("order_book_update", 5, 36, Some(20), Some(100)),
    ] {
        let selection = Selection {
            encoding: GATE,
            depth,
            interval_ms: interval,
            ..Selection::new(name, "BTC_USDT")
        };
        let p = Plan::<GateIo, 1>::new(
            &Catalog::load().unwrap(),
            Market::Linear,
            [selection],
            Config::default(),
        )
        .unwrap();
        let mut bytes = record(width, template, 1);
        bytes[16] = 2;
        if template >= 4 {
            *bytes.last_mut().unwrap() = depth.unwrap() as u8;
        }
        if template == 2 {
            bytes.extend([32, 0, 1, 0]);
            bytes.extend([0; 32]);
        }
        if template >= 3 {
            bytes.extend([16, 0, 0, 0, 16, 0, 0, 0]);
        }
        put(&mut bytes, &format!("futures.{name}"));
        put(
            &mut bytes,
            match name {
                "obu" => "ob.BTC_USDT.50",
                "rpi_obu" => "rpi_ob.BTC_USDT.50",
                _ => "BTC_USDT",
            },
        );
        assert_eq!(ids(&p, &bytes), Ok(vec![0]));
        *bytes.last_mut().unwrap() = b'X';
        assert_eq!(ids(&p, &bytes), Err(Error::Unexpected));
    }
}
