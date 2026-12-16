use marketforge_depth::{Coverage, Denomination::*};
use marketforge_depth_decoding::*;
use marketforge_numerical::Decimal;
use marketforge_sdk::depth::Side::*;

fn ws(venue: Exchange, name: &'static str, depth: u16, ms: u32) -> Decoder<'static> {
    Decoder::websocket(
        &Catalog::load().unwrap(),
        venue,
        Market::Spot,
        Selection {
            depth: Some(depth),
            interval_ms: Some(ms),
            ..Selection::new(name, "BTC")
        },
    )
    .unwrap()
}
fn fixed() -> Settings<Fixed, Fixed> {
    Settings::new(1, Base, Fixed::new(2).unwrap(), Fixed::new(3).unwrap())
}
fn snapshot() -> Decoder<'static> {
    Decoder::rest(
        &Catalog::load().unwrap(),
        Exchange::Binance,
        Market::Spot,
        "depth",
        "BTC",
    )
    .unwrap()
}
#[test]
fn raw_tokens_header_and_count_selection() {
    let d = ws(Exchange::Okx, "books", 400, 100);
    let b=br#"{"arg":{"instId":"BTC","channel":"books"},"action":"snapshot","data":[{"asks":[["12.30","1.000","0","4"]],"bids":[["1.2e1","0.1","0","1"]],"ts":"7","seqId":9007199254740993,"prevSeqId":-1,"checksum":-44}]}"#;
    let n = d.decode(b).unwrap();
    assert_eq!(n.rows[0].price, Number::Text("12.30"));
    assert_eq!(n.rows[0].quantity, Size::Single(Number::Text("1.000")));
    assert_eq!(n.metadata.sequence.previous, Some(-1));
    assert_eq!(n.metadata.sequence.last, Some(9007199254740993));
    let Depth::Snapshot(batch) = n.normalize(&fixed().received(111).with_counts()).unwrap() else {
        panic!()
    };
    assert_eq!(batch.header.extra.checksum, Some(-44));
    assert_eq!(batch.header.source_ns, Some(7_000_000));
    assert_eq!(batch.header.received_ns, Some(111));
    assert!(std::ptr::eq(batch.header.extra.bytes, b.as_slice()));
    assert_eq!(batch.rows.0[0].0, Ask);
    assert_eq!(batch.rows.0[0].1.metadata, Some(4));
    assert_eq!(batch.rows.0[1].1.price, 1200);
    assert_eq!(
        batch.header.coverage,
        Coverage::Bounded {
            bid_floor: Some(1200),
            ask_ceiling: Some(1230)
        }
    );
    let Depth::Snapshot(direct) = d.normalize(b, &fixed()).unwrap() else {
        panic!()
    };
    assert_eq!(direct.rows.0[1].1.quantity, 100);
    let Depth::Snapshot(mixed) = d
        .normalize(
            b,
            &Settings::new(
                1,
                Base,
                Ticks::new(Decimal::new(5, 2)).unwrap(),
                ExactDecimal,
            ),
        )
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(mixed.rows.0[0].1.price, 246);
    assert_eq!(mixed.rows.0[0].1.quantity, Decimal::ONE);
}

#[test]
fn control_identity_sequence_and_late_errors() {
    let d = ws(Exchange::Bybit, "orderbook", 50, 20);
    const UPDATE: &str = r#"{"topic":"orderbook.50.BTC","type":"delta","ts":25,"data":{"s":"BTC","u":7,"seq":80,"b":[["9","1"],["8","0"]],"a":[]}}"#;
    for (from, to) in [
        ("50.BTC", "50.ETH"),
        ("delta", "pong"),
        ("80", "null"),
        ("80", "8.1"),
        ("80", "-2"),
        ("80", "1e4"),
        (r#""0""#, r#""1X""#),
        ("25,", r#"25,"op":"subscribe","#),
        ("25,", r#"25,"result":{},"#),
    ] {
        assert!(d.decode(UPDATE.replace(from, to).as_bytes()).is_err());
    }
    for bad in ["0.0004", "999999999999999999999", "-1"] {
        assert!(
            d.normalize(
                UPDATE.replace(r#""0""#, &format!(r#""{bad}""#)).as_bytes(),
                &fixed()
            )
            .is_err()
        );
    }
    let Depth::Absolute(x) = d.normalize(UPDATE.as_bytes(), &fixed()).unwrap() else {
        panic!()
    };
    assert_eq!(x.rows.0.len(), 2);
    assert_eq!(x.rows.0[1].1.quantity, 0);
    assert_eq!(x.header.extra.cross_sequence, Some(80));
    assert!(
        snapshot()
            .decode(br#"{"code":-1,"lastUpdateId":5,"bids":[],"asks":[]}"#)
            .is_err()
    );
    assert!(
        snapshot()
            .decode(br#"{"lastUpdateId":5,"bids":[],"bids":[],"asks":[]}"#)
            .is_err()
    );
}

#[test]
fn bounded_images_deletion_and_explicit_prior() {
    let d = ws(Exchange::Bybit, "orderbook", 50, 20);
    let init=br#"{"topic":"orderbook.50.BTC","type":"snapshot","ts":20,"data":{"s":"BTC","u":1,"seq":4,"b":[["8","1"]],"a":[]}}"#;
    let delta=br#"{"topic":"orderbook.50.BTC","type":"delta","ts":21,"data":{"s":"BTC","u":2,"seq":5,"b":[["8","0"]],"a":[]}}"#;
    let Depth::Snapshot(snapshot) = d.normalize(init, &fixed()).unwrap() else {
        panic!()
    };
    let Depth::Absolute(mut update) = d.normalize(delta, &fixed()).unwrap() else {
        panic!()
    };
    assert_eq!(
        update.header.coverage,
        Coverage::Bounded {
            bid_floor: None,
            ask_ceiling: None
        }
    );
    let mut bad = snapshot.header;
    bad.context.instrument.revision = 7;
    assert!(bind_prior(&mut update, &bad).is_err());
    bad = snapshot.header;
    bad.coverage = Coverage::Bounded {
        bid_floor: None,
        ask_ceiling: None,
    };
    assert!(bind_prior(&mut update, &bad).is_err());
    bind_prior(&mut update, &snapshot.header).unwrap();
    assert_eq!(
        update.header.coverage,
        Coverage::Bounded {
            bid_floor: Some(800),
            ask_ceiling: None
        }
    );
    assert_eq!(update.rows.0[0].1.quantity, 0);
    // Absolute zero deletes. No conversion to a signed zero delta.
    let top = ws(Exchange::Binance, "partialDepth", 5, 100);
    assert!(matches!(
        top.normalize(
            br#"{"stream":"btc@depth5@100ms","data":{"lastUpdateId":8,"asks":[],"bids":[]}}"#,
            &fixed()
        ),
        Ok(Depth::Observation(_))
    ));
    assert!(
        top.decode(
            br#"{"stream":"btc@depth10@100ms","data":{"lastUpdateId":8,"asks":[],"bids":[]}}"#
        )
        .is_err()
    );
}

#[test]
fn exact_denominations_and_unrepresentable_amounts() {
    let d = snapshot();
    let b = br#"{"lastUpdateId":1,"asks":[],"bids":[["4","2"]]}"#;
    let q = Settings::new(2, Contracts, Fixed::new(2).unwrap(), Fixed::new(2).unwrap());
    assert!(q.convert(Base, None).is_err());
    let spec = Contract {
        amount: Decimal::new(5, 1),
        unit: Quote,
    };
    let config = q.convert(Base, Some(spec)).unwrap();
    let Depth::Snapshot(x) = d.normalize(b, &config).unwrap() else {
        panic!()
    };
    assert_eq!(x.rows.0[0].1.quantity, 25);
    assert_eq!(x.header.context.denomination, Base);
    assert_eq!(x.header.context.instrument.contract, Some(spec));
    let third = br#"{"lastUpdateId":1,"asks":[],"bids":[["3","2"]]}"#;
    assert!(matches!(
        d.normalize(third, &config),
        Err(Error::Conversion)
    ));
    assert!(
        q.convert(
            Base,
            Some(Contract {
                amount: Decimal::ZERO,
                ..spec
            })
        )
        .is_err()
    );
    let Depth::Snapshot(x) = d
        .normalize(b, &fixed().convert(Contracts, Some(spec)).unwrap())
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(x.rows.0[0].1.quantity, 16000);
    assert!(Fixed::new(29).is_err());
    assert!(Ticks::new(Decimal::ZERO).is_err());
    assert!(
        d.normalize(
            b,
            &Settings::new(
                1,
                Base,
                Ticks::new(Decimal::new(3, 0)).unwrap(),
                ExactDecimal
            )
        )
        .is_err()
    );
}

#[test]
fn split_and_consolidated_rpi_fields() {
    let split = Decoder::rest(
        &Catalog::load().unwrap(),
        Exchange::Bitget,
        Market::Spot,
        "rpi-orderbook",
        "BTC",
    )
    .unwrap();
    let b = br#"{"code":"00000","data":{"ts":"9","a":[[2.00,0.100,0.2]],"b":[[1,0,0.5]]}}"#;
    let n = split.decode(b).unwrap();
    assert_eq!(
        n.rows[0].quantity,
        Size::Split {
            organic: Number::Text("0.100"),
            rpi: Number::Text("0.2")
        }
    );
    let Depth::Snapshot(x) = n.normalize(&fixed()).unwrap() else {
        panic!()
    };
    assert_eq!(x.rows.0[0].1.quantity, 300);
    assert_eq!(x.rows.0[1].1.quantity, 500);
    let consolidated = ws(Exchange::Okx, "books-rpi", 400, 100);
    let b=br#"{"arg":{"instId":"BTC","channel":"books-rpi"},"action":"update","data":[{"asks":[["2.00","0.30","0.10","4"]],"bids":[],"ts":"8","prevSeqId":6,"seqId":7}]}"#;
    let Depth::Absolute(x) = consolidated.normalize(b, &fixed()).unwrap() else {
        panic!()
    };
    assert_eq!(x.rows.0[0].1.quantity, 300);
    assert!(
        consolidated
            .normalize(
                std::str::from_utf8(b)
                    .unwrap()
                    .replace("0.10", "0.31")
                    .as_bytes(),
                &fixed()
            )
            .is_err()
    );
}

#[test]
fn signed_sbe_scales_nulls_and_boundaries() {
    let d = Decoder::websocket(
        &Catalog::load().unwrap(),
        Exchange::Bitget,
        Market::Spot,
        Selection {
            depth: Some(50),
            interval_ms: Some(20),
            encoding: Encoding::Sbe {
                schema_id: 1,
                version: 5,
            },
            ..Selection::new("books50", "BTC")
        },
    )
    .unwrap();
    let mut data = vec![40, 0, 233, 3, 1, 0, 5, 0];
    data.extend(55u64.to_le_bytes());
    data.extend(7u64.to_le_bytes());
    data.extend([1, 0xfe]);
    data.extend(58u64.to_le_bytes());
    data.push(0);
    data.extend(6u64.to_le_bytes());
    data.extend([1, 0, 0, 0, 0]);
    data.extend([16, 0, 1, 0]);
    data.extend(12i64.to_le_bytes());
    data.extend(34i64.to_le_bytes());
    data.extend([16, 0, 0, 0]);
    data.extend(b"\x03BTC");
    let Depth::Absolute(x) = d.normalize(&data, &fixed()).unwrap() else {
        panic!()
    };
    assert_eq!(x.header.source_ns, Some(55_000));
    assert_eq!(x.header.extra.service, Some(Timestamp::Micros(58)));
    assert_eq!(x.header.sequence.previous, Some(6));
    assert_eq!(x.rows.0[0].1.price, 12000);
    assert_eq!(x.rows.0[0].1.quantity, 340);
    // 51 updates may touch more prices than a 50-level snapshot.
    let mut expanded = data[..52].to_vec();
    expanded[50] = 51;
    for price in 12_i64..63 {
        expanded.extend(price.to_le_bytes());
        expanded.extend(34_i64.to_le_bytes());
    }
    expanded.extend(&data[68..]);
    assert_eq!(d.decode(&expanded).unwrap().rows.len(), 51);
    expanded[43] = 0;
    assert!(d.decode(&expanded).is_err());
    assert!(d.normalize(&expanded, &fixed()).is_err());
    for n in 0..data.len() {
        assert!(d.decode(&data[..n]).is_err());
    }
    for (i, v) in [
        (0, 39),
        (2, 232),
        (4, 9),
        (6, 2),
        (24, 128),
        (25, 128),
        (34, 1),
        (43, 2),
        (48, 15),
        (50, 2),
        (70, 2),
    ] {
        let mut b = data.clone();
        b[i] = v;
        assert!(d.decode(&b).is_err(), "byte {i}");
    }
    for i in [8, 16, 26, 35, 52, 60] {
        let mut b = data.clone();
        let null = if i < 52 {
            u64::MAX.to_le_bytes()
        } else {
            i64::MIN.to_le_bytes()
        };
        b[i..i + 8].copy_from_slice(&null);
        assert!(d.decode(&b).is_err(), "byte {i}");
    }
}

#[test]
fn gate_stream_binding_and_empty_updates() {
    let d = ws(Exchange::GateIo, "obu", 50, 20);
    let delta =
        r#"{"channel":"spot.obu","event":"update","result":{"t":72,"s":"ob.BTC.50","U":4,"u":6}}"#;
    let Depth::Absolute(x) = d.normalize(delta.as_bytes(), &fixed()).unwrap() else {
        panic!()
    };
    assert!(x.rows.0.is_empty());
    assert_eq!(x.header.sequence.first, Some(4));
    for (old, new) in [
        ("ob.BTC", "rpi_ob.BTC"),
        ("50", "400"),
        (":4", ":7"),
        ("update", "subscribe"),
    ] {
        assert!(d.decode(delta.replace(old, new).as_bytes()).is_err());
    }
}

#[test]
fn preserve_interleaved_native_rows() {
    let mut native = snapshot()
        .decode(br#"{"lastUpdateId":1,"bids":[[4,5],[2,9]],"asks":[[6,8]]}"#)
        .unwrap();
    native.rows.swap(1, 2);
    let Depth::Snapshot(x) = native.normalize(&fixed()).unwrap() else {
        panic!()
    };
    assert_eq!(
        x.rows
            .0
            .iter()
            .map(|(s, l)| (*s, l.price))
            .collect::<Vec<_>>(),
        [(Bid, 400), (Ask, 600), (Bid, 200)]
    );
}

#[test]
fn gate_sbe_rpi_matches_equivalent_json_image() {
    let catalog = Catalog::load().unwrap();
    let mut selection = Selection {
        depth: Some(5),
        ..Selection::new("rpi_order_book", "BTC_USDT")
    };
    let json = Decoder::websocket(&catalog, Exchange::GateIo, Market::Linear, selection).unwrap();
    selection.encoding = Encoding::Sbe {
        schema_id: 1,
        version: 1,
    };
    let sbe = Decoder::websocket(&catalog, Exchange::GateIo, Market::Linear, selection).unwrap();
    let bytes=br#"{"channel":"futures.rpi_order_book","event":"all","time_ms":230,"time_us":230001,"result":{"t":220,"t_us":220021,"id":18,"contract":"BTC_USDT","l":"5","asks":[{"p":"123.45","s":7}],"bids":[]}}"#;
    let mut wire = vec![28, 0, 4, 0, 1, 0, 1, 0];
    wire.extend(230001i64.to_le_bytes());
    wire.push(3);
    wire.extend(220021i64.to_le_bytes());
    wire.extend(18i64.to_le_bytes());
    wire.extend([254, 0, 5, 16, 0, 1, 0]);
    wire.extend(12345i64.to_le_bytes());
    wire.extend(7i64.to_le_bytes());
    wire.extend([16, 0, 0, 0]);
    wire.extend(b"\x16futures.rpi_order_book\x08BTC_USDT");
    let settings = Settings::new(1, Contracts, Fixed::new(2).unwrap(), Fixed::new(0).unwrap());
    let Depth::Observation(a) = json.normalize(bytes, &settings).unwrap() else {
        panic!()
    };
    let Depth::Observation(b) = sbe.normalize(&wire, &settings).unwrap() else {
        panic!()
    };
    assert_eq!(a.rows, b.rows);
    assert_eq!(b.rows.0[0].1.quantity, 7);
    assert_eq!(b.header.source_ns, Some(220021000));
    assert_eq!(a.header.extra.service, b.header.extra.service);
    assert_eq!(a.header.sequence, b.header.sequence);
    for i in [8, 17, 25, 40, 48] {
        let mut null = wire.clone();
        null[i..i + 8].copy_from_slice(&i64::MIN.to_le_bytes());
        assert!(sbe.decode(&null).is_err());
    }
}

#[test]
fn binance_images_reject_control_fields_wrong_market_and_excess_depth() {
    let d = ws(Exchange::Binance, "partialDepth", 5, 100);
    let valid = r#"{"lastUpdateId":10,"bids":[["9","1"],["8","1"],["7","1"],["6","1"],["5","1"]],"asks":[["11","1"]]}"#;
    assert_eq!(d.decode(valid.as_bytes()).unwrap().rows.len(), 6);
    for marker in [
        r#""result":null,"id":1"#,
        r#""error":null"#,
        r#""code":null"#,
        r#""st":2"#,
    ] {
        let bad = valid.replacen('{', &format!("{{{marker},"), 1);
        assert!(d.decode(bad.as_bytes()).is_err());
        assert!(snapshot().normalize(bad.as_bytes(), &fixed()).is_err());
    }
    let too_deep = valid.replace(r#"["5","1"]"#, r#"["5","1"],["4","1"]"#);
    assert!(d.normalize(too_deep.as_bytes(), &fixed()).is_err());
    assert!(snapshot().normalize(too_deep.as_bytes(), &fixed()).is_ok());
}

#[test]
fn gate_absent_empty_and_null_sides() {
    for (name, prefix) in [("obu", "ob"), ("rpi_obu", "rpi_ob")] {
        let d = ws(Exchange::GateIo, name, 50, 20);
        for (side, other) in [("a", "b"), ("b", "a")] {
            for suffix in ["", ",[]", ",null"] {
                let field = if suffix.is_empty() {
                    String::new()
                } else {
                    format!(r#","{side}":{}"#, &suffix[1..])
                };
                let wire = format!(
                    r#"{{"channel":"spot.{name}","event":"update","result":{{"t":72,"s":"{prefix}.BTC.50","U":4,"u":6,"{other}":[["1","2"]]{field}}}}}"#
                );
                assert_eq!(
                    d.decode(wire.as_bytes()).map(|n| n.rows.len()).ok(),
                    (suffix != ",null").then_some(1),
                    "{wire}"
                );
            }
        }
    }
}

#[test]
fn bitget_max_depth_and_sequence() {
    for (name, depth, ms, limited) in [
        ("books", None, 50, false),
        ("books50", Some(50), 20, false),
        ("books1", Some(1), 1, true),
        ("books5", Some(5), 10, true),
        ("rpi-books", None, 100, false),
        ("rpi-books1", Some(1), 10, true),
        ("rpi-books5", Some(5), 100, true),
        ("rpi-books50", Some(50), 100, true),
    ] {
        let d = Decoder::websocket(
            &Catalog::load().unwrap(),
            Exchange::Bitget,
            Market::Spot,
            Selection {
                depth,
                interval_ms: Some(ms),
                ..Selection::new(name, "BTC")
            },
        )
        .unwrap();
        let max = if name == "books" {
            r#","maxDepth":"500""#
        } else {
            ""
        };
        for action in ["snapshot", "update"] {
            for seq in [r#","seq":"5","pseq":"0""#, r#","seq":"5""#, ""] {
                let wire = format!(
                    r#"{{"arg":{{"instType":"spot","topic":"{name}","symbol":"BTC"}},"action":"{action}","data":[{{"a":[],"b":[],"ts":"7"{max}{seq}}}]}}"#
                );
                let result = d.decode(wire.as_bytes());
                if seq.is_empty()
                    || (limited && action == "update")
                    || (!limited && !seq.contains("pseq"))
                {
                    assert!(result.is_err(), "{wire}");
                    continue;
                }
                let m = result.unwrap().metadata;
                assert_eq!(m.max_depth, (name == "books").then_some(500));
                assert_eq!(m.sequence.last, Some(5));
                assert_eq!(m.sequence.previous, seq.contains("pseq").then_some(0));
            }
        }
    }
}

#[test]
fn positional_depth_objects_never_normalize() {
    let gate = Decoder::rest(
        &Catalog::load().unwrap(),
        Exchange::GateIo,
        Market::Linear,
        "order_book",
        "BTC",
    )
    .unwrap();
    let cases = [
        (
            ws(Exchange::Okx, "books", 400, 100),
            r#"{"arg":{"channel":"books","instId":"BTC"},"action":"snapshot","data":[{"asks":[],"bids":[["10","2","0","3"]],"ts":"10","seqId":10,"prevSeqId":-1}]}"#,
            r#"{"channel":"books","instId":"BTC"}"#,
            r#"[null,null,null,"books","BTC"]"#,
            Base,
        ),
        (
            ws(Exchange::Bitget, "books50", 50, 20),
            r#"{"arg":{"topic":"books50","symbol":"BTC","instType":"spot"},"action":"snapshot","data":[{"a":[],"b":[["10","2"]],"ts":"8","pseq":0,"seq":12}]}"#,
            r#"{"topic":"books50","symbol":"BTC","instType":"spot"}"#,
            r#"["books50","BTC","spot",null,null]"#,
            Base,
        ),
        (
            gate,
            r#"{"id":10,"current_us":7,"update_us":6,"bids":[{"p":"11","s":"1"},{"p":"10","s":"2.75"}],"asks":[]}"#,
            r#"{"p":"10","s":"2.75"}"#,
            r#"["10","2.75"]"#,
            Contracts,
        ),
    ];
    let mut accepted = Vec::new();
    for (decoder, good, object, array, unit) in cases {
        let settings = Settings::new(1, unit, Fixed::new(2).unwrap(), Fixed::new(2).unwrap());
        decoder.normalize(good.as_bytes(), &settings).unwrap();
        let bad = good.replace(object, array);
        if decoder.decode(bad.as_bytes()).is_ok()
            || decoder.normalize(bad.as_bytes(), &settings).is_ok()
        {
            accepted.push(array);
        }
    }
    assert!(accepted.is_empty(), "{accepted:?}");
}

#[test]
fn arrays_of_books_still_require_named_envelopes_and_bodies() {
    let d = ws(Exchange::Okx, "books", 400, 100);
    let arg = r#"{"channel":"books","instId":"BTC"}"#;
    let book = r#"{"asks":[],"bids":[["10","2","0","3"]],"ts":"10","seqId":10,"prevSeqId":-1}"#;
    let envelope = format!(r#"{{"arg":{arg},"action":"snapshot","data":[{book}]}}"#);
    d.normalize(envelope.as_bytes(), &fixed()).unwrap();
    let positional = format!(
        r#"[{arg},null,null,null,null,null,null,null,"snapshot",null,null,[{book}],null,null,null,null,null,null]"#
    );
    for bad in [
        positional,
        envelope.replace(book, r#"[[],[],[],[],0,0,0,0,0,10,-1,0,0,0,false,"10"]"#),
    ] {
        assert!(d.decode(bad.as_bytes()).is_err());
        assert!(d.normalize(bad.as_bytes(), &fixed()).is_err());
    }
}

#[test]
fn revision_combined_identity() {
    let d = Decoder::websocket(
        &Catalog::load().unwrap(),
        Exchange::Binance,
        Market::Spot,
        Selection {
            interval_ms: Some(100),
            ..Selection::new("depth", "BTCUSDT")
        },
    )
    .unwrap();
    let body = r#"{"s":"BTCUSDT","e":"depthUpdate","E":9,"U":12,"u":12,"b":[["10","5"]],"a":[]}"#;
    let wrap = |outer: &str, inner: &str| {
        format!(r#"{{"stream":"btcusdt@depth@100ms",{outer}"data":{inner}}}"#)
    };
    for field in ["s", "symbol", "ps", "pair", "st"] {
        let bad = if field == "st" {
            r#""st":1,"#.to_owned()
        } else {
            format!(r#""{field}":"ETHUSDT","#)
        };
        let inner = if field == "s" {
            body.replace("BTCUSDT", "ETHUSDT")
        } else {
            body.replacen('{', &format!("{{{bad}"), 1)
        };
        for msg in [wrap(&bad, body), wrap("", &inner)] {
            assert!(d.decode(msg.as_bytes()).is_err(), "{msg}");
            assert!(d.normalize(msg.as_bytes(), &fixed()).is_err());
        }
    }
    for outer in ["", r#""s":"BTCUSDT","symbol":"BTCUSDT","pair":"BTCUSDT","#] {
        let msg = wrap(outer, body);
        assert!(d.decode(msg.as_bytes()).is_ok());
        assert!(d.normalize(msg.as_bytes(), &fixed()).is_ok());
    }
}

#[test]
fn binance_wrapper_pair_and_market_follow_the_bound_contract() {
    for (market, st) in [(Market::Linear, 1), (Market::Inverse, 2)] {
        let d = Decoder::websocket(
            &Catalog::load().unwrap(),
            Exchange::Binance,
            market,
            Selection {
                interval_ms: Some(100),
                ..Selection::new("depth", "BTCUSD_260327")
            },
        )
        .unwrap();
        let body = r#"{"s":"BTCUSD_260327","e":"depthUpdate","E":9,"T":8,"U":12,"u":12,"pu":11,"b":[],"a":[]}"#;
        let wrap = |fields: &str, body: &str| {
            format!(r#"{{"stream":"btcusd_260327@depth@100ms",{fields}"data":{body}}}"#)
        };
        let valid = format!(r#""ps":"BTCUSD","st":{st},"#);
        assert!(d.decode(wrap(&valid, body).as_bytes()).is_ok());
        for fields in [
            format!(r#""st":{},"#, 3 - st),
            r#""pair":"ETHUSD","#.into(),
            r#""ps":"BTCUSD","pair":"BTCUSD","#.into(),
        ] {
            assert!(d.decode(wrap(&fields, body).as_bytes()).is_err());
            let inner = body.replacen('{', &format!("{{{fields}"), 1);
            assert!(d.decode(wrap("", &inner).as_bytes()).is_err());
        }
        let missing = body.replace(r#""s":"BTCUSD_260327","#, "");
        assert!(
            d.decode(wrap(r#""s":"BTCUSD_260327","#, &missing).as_bytes())
                .is_err()
        );
    }
    let top = ws(Exchange::Binance, "partialDepth", 5, 100);
    let image = r#"{"lastUpdateId":10,"bids":[],"asks":[]}"#;
    for (symbol, valid) in [("null", true), (r#""BTC""#, true), (r#""ETH""#, false)] {
        let combined =
            format!(r#"{{"stream":"btc@depth5@100ms","symbol":{symbol},"data":{image}}}"#);
        assert_eq!(top.decode(combined.as_bytes()).is_ok(), valid);
        let rest = image.replacen('{', &format!(r#"{{"symbol":{symbol},"#), 1);
        assert_eq!(snapshot().decode(rest.as_bytes()).is_ok(), valid);
    }
}
