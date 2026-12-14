//! Offline B06 financial replay. Inputs are pinned before use. The reference
//! uses a JSON tree and independent decimal parser or pinned XML byte offsets.
#[cfg(feature = "normalize")]
#[path = "replay/normalization.rs"]
mod normalization;
use marketforge_numerical::{Decimal, Domain, FixedPoint, FixedPointDecoder};
use marketforge_subscription::Timestamps;
use marketforge_trades::*;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    hint::black_box,
    path::{Path, PathBuf},
};

fn checked(path: impl AsRef<Path>, sha: &str) -> Vec<u8> {
    let data = fs::read(path.as_ref()).unwrap();
    assert_eq!(
        Sha256::digest(&data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        sha,
        "{}",
        path.as_ref().display()
    );
    data
}
fn string(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn token(v: &Value) -> &str {
    match v {
        Value::String(s) => s,
        Value::Number(n) => n.as_str(),
        _ => panic!("expected a number or string"),
    }
}
fn number(v: &Value) -> u64 {
    token(v).parse().unwrap()
}

fn json_reference(bytes: &[u8], m: &Message<FixedPoint, FixedPoint>) {
    let trades = &m.trades;
    let v: Value = serde_json::from_slice(bytes).unwrap();
    let Header::Json {
        sent_ms,
        request_ms,
        ..
    } = m.header
    else {
        panic!()
    };
    assert_eq!(
        sent_ms,
        ["E", "ts", "time_ms", "time"]
            .iter()
            .find_map(|k| v.get(k))
            .map(number)
    );
    assert_eq!(request_ms, v.get("requestTime").map(number));
    let data = if v.get("data").is_some() {
        &v["data"]
    } else if let Some(result) = v.get("result") {
        result.get("list").unwrap_or(result)
    } else {
        &v
    };
    let rows = data
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_else(|| std::slice::from_ref(data));
    assert!(!rows.is_empty());
    assert_eq!(rows.len(), trades.len());
    for (r, t) in rows.iter().zip(trades) {
        let get = |names: &[&str]| names.iter().find_map(|k| r.get(k)).unwrap();
        let exact = |names: &[&str]| Decimal::from_str_exact(token(get(names))).unwrap();
        assert_eq!(
            exact(&["p", "price", "px"]),
            Decimal::new(t.price.units(), 8)
        );
        assert_eq!(
            exact(&["q", "v", "qty", "amount", "size", "sz"]),
            Decimal::new(t.size.units(), 8)
        );
        let id = get(&["a", "t", "i", "tradeId", "id", "execId"]);
        assert_eq!(
            t.id,
            match id.as_str() {
                Some(s) => Id::Text(s),
                None => Id::Number(number(id)),
            }
        );
        let link = if let Some(value) = r.get("id_market") {
            Some(Id::Number(number(value)))
        } else if r.get("s").is_none() {
            r.get("execLinkId")
                .or_else(|| r.get("L"))
                .map(|v| Id::Text(string(v)))
        } else {
            None
        };
        assert_eq!(t.related_id, link);
        assert_eq!(
            t.attributes.block,
            r.get("BT")
                .or_else(|| r.get("isBlockTrade"))
                .map(|v| v.as_bool().unwrap())
        );
        assert_eq!(
            t.attributes.rpi,
            r.get("RPI")
                .or_else(|| r.get("isRPITrade"))
                .map(|v| v.as_bool().unwrap())
                .or_else(|| r
                    .get("isRPI")
                    .map(|v| string(v).eq_ignore_ascii_case("yes")))
        );
        assert_eq!(t.attributes.non_rpi_quantity, r.get("nq").map(string));
        assert_eq!(t.attributes.source, r.get("source").map(string));
        let d = if let Some(maker) = r.get("m").or_else(|| r.get("isBuyerMaker")) {
            Direction::BuyerMaker(maker.as_bool().unwrap())
        } else if let Some(s) = r.get("side").or_else(|| r.get("S")) {
            Direction::Side(string(s))
        } else {
            Direction::SignedSize
        };
        assert_eq!(t.direction, d);
        let time = if let Some(time) = r.get("create_time") {
            Time::Gate {
                create_time: token(time),
                create_time_ms: token(&r["create_time_ms"]),
            }
        } else {
            Time::Millis(number(get(&["time", "ts", "T"])))
        };
        assert_eq!(t.time, time);
        if r.get("a").is_some() {
            assert_eq!(
                t.group,
                Group::Binance {
                    first: number(&r["f"]),
                    last: number(&r["l"])
                }
            )
        }
        if r.get("count").is_some() {
            assert_eq!(
                t.group,
                Group::Okx {
                    count: number(&r["count"]),
                    source: r["source"].as_str()
                }
            )
        }
        if r.get("range").is_some() {
            assert_eq!(
                t.group,
                Group::Gate {
                    range: r["range"].as_str()
                }
            )
        }
        assert_eq!(
            t.sequence,
            ["seq", "seqId", "sequence_id"]
                .iter()
                .find_map(|k| r.get(k))
                .map(number)
        );
    }
}

fn binary_reference(m: &Message<FixedPoint, FixedPoint>) {
    let b = m.bytes;
    let bitget = b[6] == 5;
    let (price_exp, time, entries, width, p, q) = if bitget {
        (8, 10, 28, 40, 16, 24)
    } else {
        (17, 8, 23, 32, 24, 16)
    };
    let read = |i: usize| u64::from_le_bytes(b[i..i + 8].try_into().unwrap());
    let Header::Sbe {
        timestamps,
        exponents,
        ..
    } = m.header
    else {
        panic!()
    };
    assert_eq!(
        (exponents.price, exponents.size),
        (b[price_exp] as i8, b[price_exp + 1] as i8)
    );
    assert_eq!(
        timestamps,
        if bitget {
            Timestamps::Bitget {
                sts: read(time),
                ts: None,
            }
        } else {
            Timestamps::Gate {
                time: read(time) as i64,
                t: None,
            }
        }
    );
    assert_eq!(
        m.trades.len(),
        u16::from_le_bytes([b[entries - 2], b[entries - 1]]) as usize
    );
    for (i, t) in m.trades.iter().enumerate() {
        let base = entries + i * width;
        let units = |field, scale: usize| {
            let mantissa = read(base + field) as i64;
            // Captures use exponents in -8..=0. Fail on any expansion
            // outside this oracle's declared domain.
            let exp = b[scale] as i8;
            assert!((-8..=0).contains(&exp));
            Decimal::new(mantissa, exp.unsigned_abs().into())
        };
        assert_eq!(units(p, price_exp), Decimal::new(t.price.units(), 8));
        assert_eq!(units(q, price_exp + 1), Decimal::new(t.size.units(), 8));
        assert_eq!(t.id, Id::Number(read(base + 8)));
        assert_eq!(
            t.time,
            if bitget {
                Time::BitgetMicros(read(base))
            } else {
                Time::GateMicros(read(base) as i64)
            }
        );
        assert_eq!(
            t.direction,
            if bitget {
                Direction::Bitget {
                    side: b[base + 32],
                    rpi: b[base + 33] == 1,
                }
            } else {
                Direction::SignedSize
            }
        );
    }
}

fn feed(x: &Value) -> Feed {
    use Feed::*;
    match (
        string(&x["exchange"]),
        string(&x["name"]),
        x["request"]["ws"].is_string(),
    ) {
        ("Binance", "trade", true) => BinanceTrade,
        ("Binance", "aggTrade", true) => BinanceAggregate,
        ("Binance", "trades", false) => BinanceRecent,
        ("Binance", "historicalTrades", false) => BinanceHistorical,
        ("Binance", "aggTrades", false) => BinanceAggregates,
        ("Bybit", "publicTrade", true) => BybitTrade,
        ("Bybit", "recent-trade", false) => BybitRecent,
        ("Bitget", "publicTrade", true) => BitgetTrade,
        ("Bitget", "fills", false) => BitgetRecent,
        ("Bitget", "fills-history", false) => BitgetHistorical,
        ("Okx", "trades-all", true) => OkxAll,
        ("Okx", "trades", true) => OkxTrades,
        ("Okx", "trades", false) => OkxRecent,
        ("Okx", "history-trades", false) => OkxHistorical,
        ("GateIo", "trades", true) => GateTrades,
        ("GateIo", "trades", false) => GateRecent,
        ("GateIo", "history-trades", false) => GateHistorical,
        _ => panic!("unrecognized variant"),
    }
}

fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).expect("fixture root"));
    let index: Value = serde_json::from_slice(&checked(
        root.join("b04-trades.json"),
        "6078157b665e3ca2671b417c865fb76016ec43f551bde3531b1482553af7ed6c",
    ))
    .unwrap();
    for (run, h) in index["matrix_sha256"].as_object().unwrap() {
        checked(root.join(run).join("matrix.json"), string(h));
    }
    let catalog = Catalog::load().unwrap();
    let price = FixedPointDecoder::new(8, Domain::NonNegative).unwrap();
    let size = FixedPointDecoder::new(8, Domain::Signed).unwrap();
    let mut counts = [0usize; 4];
    let mut observations = 0;
    for (variant, n) in index["latest_attempt_index"].as_object().unwrap() {
        let x = &index["attempts"][number(n) as usize];
        let path = root.join(string(&x["run"])).join(string(&x["connection"]));
        let manifest: Value = serde_json::from_slice(&checked(
            path.join("manifest.json"),
            string(&x["fixture_sha256"]),
        ))
        .unwrap();
        let market = match string(&x["market"]) {
            "Spot" => Market::Spot,
            "Linear" => Market::Linear,
            "Inverse" => Market::Inverse,
            _ => panic!(),
        };
        let symbol = string(&x["symbol"]);
        let route = Route {
            feed: feed(x),
            symbol,
            market,
        };
        let bit = if x["request"]["template"] == 1003 {
            Some(bitget(&catalog, market, symbol, None).unwrap())
        } else {
            None
        };
        let gate = if x["request"]["template"] == 2 {
            Some(gate(&catalog, symbol).unwrap())
        } else {
            None
        };
        let is_binary = bit.is_some() || gate.is_some();
        if is_binary {
            let schema = if gate.is_some() {
                "mfd-gate.xml"
            } else {
                "mfd-bitget.xml"
            };
            checked(
                root.join("b04-schemas").join(schema),
                string(&x["request"]["schema_sha256"]),
            );
        }
        let mut frames = vec![];
        for r in manifest["records"].as_array().unwrap() {
            let bytes = checked(
                path.join(format!("{}.bin", r["ordinal"])),
                string(&r["sha256"]),
            );
            if r["kind"] == "body" || r["annotation"]["count"].is_number() {
                frames.push(bytes);
            }
        }
        assert!(!frames.is_empty());
        if manifest["status"] == 400 {
            assert_eq!(variant, "Bitget-Inverse-fills-history-get");
            assert!(matches!(
                json(route, &frames[0], &price, &size),
                Err(Error::Response)
            ));
            counts[3] += 1;
            continue;
        }
        #[cfg(feature = "normalize")]
        normalization::verify(&root, x, route, &frames, bit.as_ref(), gate.as_ref());
        let decode = |i: usize| {
            let b = &frames[i];
            if let Some(plan) = &bit {
                binary(plan, b, &price, &size)
            } else if let Some(plan) = &gate {
                binary(plan, b, &price, &size)
            } else {
                json(route, b, &price, &size)
            }
        };
        for (i, b) in frames.iter().enumerate() {
            let m = decode(i).unwrap_or_else(|e| panic!("{variant} {i} {e}"));
            assert!(std::ptr::eq(b.as_slice(), m.bytes));
            if is_binary {
                binary_reference(&m)
            } else {
                json_reference(b, &m)
            }
            observations += m.trades.len();
        }
        counts[if is_binary {
            0
        } else if x["request"]["ws"].is_string() {
            1
        } else {
            2
        }] += frames.len();
        // Preloaded, bounded decoding workload. Keep construction, I/O
        // and reference checks outside the loop.
        for _ in 0..8 {
            for i in 0..frames.len() {
                black_box(decode(black_box(i)).unwrap());
            }
        }
        println!("{variant} {} verified messages", frames.len());
    }
    assert_eq!(observations, 770);
    assert_eq!(counts, [29, 146, 27, 1]);
    println!("Passed {observations} trades, {counts:?} binary/text/pages/rejections");
}
