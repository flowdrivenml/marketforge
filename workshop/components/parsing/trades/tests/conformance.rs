use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, FixedPointDecoder, IntegerTickDecoder,
};
use marketforge_trades::*;

const COINS: Route<'static> = Route {
    feed: Feed::BinanceAggregate,
    market: Market::Spot,
    symbol: "BTCUSDT",
};
const AGG: &str = r#"{"e":"aggTrade","s":"BTCUSDT","E":41,"T":37,"m":true,"p":"1.25e2","q":"0.1234567890123456789012345678","a":18446744073709551615,"f":40,"l":43}"#;

#[test]
fn aggregate_is_not_expanded_or_reinterpreted() {
    let price = IntegerTickDecoder::new(Some(Decimal::new(25, 2)), Domain::NonNegative).unwrap();
    let size = DecimalDecoder::new(Domain::NonNegative);
    let b = json(COINS, AGG.as_bytes(), &price, &size).unwrap();
    assert_eq!(b.trades.len(), 1);
    let t = &b.trades[0];
    assert_eq!(t.id, Id::Number(u64::MAX));
    assert_eq!(t.direction, Direction::BuyerMaker(true));
    assert_eq!(t.time, Time::Millis(37));
    assert!(matches!(
        b.header,
        Header::Json {
            sent_ms: Some(41),
            ..
        }
    ));
    assert_eq!(
        t.group,
        Group::Binance {
            first: 40,
            last: 43
        }
    );
    assert_eq!(t.price.ticks(), 500);
    assert_eq!(t.size.mantissa(), 1234567890123456789012345678);
    assert_eq!(t.size.scale(), 28);
    let combined = format!(r#"{{"stream":"btcusdt@aggTrade","data":{AGG}}}"#);
    let binding = Route {
        feed: Feed::BinanceCombinedAggregate,
        ..COINS
    };
    assert_eq!(
        json(binding, combined.as_bytes(), &price, &size)
            .unwrap()
            .trades[0]
            .id,
        t.id
    );
    assert!(json(COINS, combined.as_bytes(), &price, &size).is_err());
    for bad in [
        AGG.replace("BTCUSDT", "BTCUSD"),
        AGG.replace("43", "39"),
        AGG.replace("1.25e2", "1.01"),
        AGG.replace("1.25e2", "1e999"),
        AGG.replace("1.25e2", "0"),
        AGG.replace("true", "null"),
        AGG.replace("{", r#"{"result":null,"#),
    ] {
        assert!(json(COINS, bad.as_bytes(), &price, &size).is_err());
    }
}

#[test]
fn incomplete_or_misdirected_data_is_never_delivered() {
    let input = r#"{"topic":"publicTrade.BTCUSDT","ts":42,"type":"snapshot","data":[{"i":"1","T":22,"p":"10","v":"1","S":"Buy","s":"BTCUSDT"},{"i":"2","T":23,"p":"11","v":"0.1","S":"Sell","s":"BTCUSDT"}]}"#;
    let d = DecimalDecoder::new(Domain::NonNegative);
    let decode = |s: &str| {
        json(
            Route {
                feed: Feed::BybitTrade,
                ..COINS
            },
            s.as_bytes(),
            &d,
            &d,
        )
        .map(|m| m.trades.len())
    };
    assert_eq!(decode(input).unwrap(), 2);
    for bad in [
        input.replace("0.1", "0.1x"),
        input.replace("Sell", ""),
        input.replace("0.1", "-1"),
        input.replace("0.1", "0"),
        input.replace("Sell\",\"s\":\"BTCUSDT", "Sell\",\"s\":\"WRONG"),
        input.replacen('{', r#"{"op":"subscribe","#, 1),
    ] {
        assert!(decode(&bad).is_err());
    }
    assert!(decode(r#"{"op":"pong"}"#).is_err());
    assert!(matches!(
        json(
            Route {
                feed: Feed::BitgetHistorical,
                ..COINS
            },
            br#"{"code":"40034","data":null}"#,
            &d,
            &d
        ),
        Err(Error::Response)
    ));
}

#[test]
fn gate_fractional_times_and_signed_sizes_are_exact() {
    let input=br#"[{"contract":"BTC_USDT","id":13,"size":-0.123456789012345678,"price":"42","create_time":1599090000.1,"create_time_ms":1599090000.100}]"#;
    let route = Route {
        symbol: "BTC_USDT",
        market: Market::Linear,
        feed: Feed::GateRecent,
    };
    let d = FixedPointDecoder::new(18, Domain::Signed).unwrap();
    let m = json(route, input, &DecimalDecoder::new(Domain::NonNegative), &d).unwrap();
    assert_eq!(
        m.trades[0].time,
        Time::Gate {
            create_time: "1599090000.1",
            create_time_ms: "1599090000.100"
        }
    );
    assert_eq!(m.trades[0].size.units(), -123456789012345678);
    assert_eq!(m.trades[0].direction, Direction::SignedSize);
}

#[test]
fn sbe_mixed_signs_sentinels_and_late_errors() {
    let plan = bitget(&Catalog::load().unwrap(), Market::Spot, "BTCUSDT", None).unwrap();
    let mut b = vec![16, 0, 235, 3, 1, 0, 5, 0, 2, 254];
    b.extend(777u64.to_le_bytes());
    b.extend([0; 6]);
    b.extend([40, 0, 2, 0]);
    for id in [1u64, u64::MAX - 1] {
        b.extend(123000u64.to_le_bytes());
        b.extend(id.to_le_bytes());
        b.extend(12i64.to_le_bytes());
        b.extend(99i64.to_le_bytes());
        b.extend([1, 0, 0, 0, 0, 0, 0, 0]);
    }
    b.extend(b"\x07BTCUSDT");
    let d = FixedPointDecoder::new(2, Domain::NonNegative).unwrap();
    let m = binary(&plan, &b, &d, &d).unwrap();
    assert!(std::ptr::eq(m.bytes, b.as_slice()));
    assert_eq!(m.trades.len(), 2);
    assert_eq!(m.trades[1].id, Id::Number(u64::MAX - 1));
    assert_eq!(m.trades[0].price.units(), 120000);
    assert_eq!(m.trades[0].size.units(), 99);
    // Equivalent synthetic events. Keep direction and native timestamp units
    // separate while checking matched IDs and exact price and size.
    let text=br#"{"action":"update","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"},"ts":777,"data":[{"i":"1","T":"123","p":"1200","v":"0.99","S":"sell"},{"i":"18446744073709551614","T":"123","p":"1200","v":"0.99","S":"sell"}]}"#;
    let j = json(
        Route {
            feed: Feed::BitgetTrade,
            ..COINS
        },
        text,
        &d,
        &d,
    )
    .unwrap();
    assert_eq!(j.trades.len(), m.trades.len());
    for (x, y) in j.trades.iter().zip(&m.trades) {
        let Id::Text(id) = x.id else { panic!() };
        assert_eq!(y.id, Id::Number(id.parse().unwrap()));
        assert_eq!((x.price, x.size), (y.price, y.size));
        assert_eq!(x.time, Time::Millis(123));
        assert_eq!(y.time, Time::BitgetMicros(123000));
        assert_eq!(x.direction, Direction::Side("sell"));
        assert_eq!(
            y.direction,
            Direction::Bitget {
                side: 1,
                rpi: false
            }
        );
    }
    #[cfg(feature = "normalize")]
    {
        use normalize::{Denomination::Base, Exchange, Instrument, Native, Settings, Side};
        let route = Route {
            feed: Feed::BitgetTrade,
            ..COINS
        };
        let i = Instrument {
            exchange: Exchange::Bitget,
            market: route.market,
            symbol: route.symbol,
            revision: 1,
            native: Base,
            contract: None,
        };
        let cfg = Settings::new(route, i, d, Native(d)).unwrap().detailed();
        let direct = cfg.binary(&plan, &b, None).unwrap();
        let by_step = cfg
            .native_binary(&plan, &b, None)
            .unwrap()
            .normalize()
            .unwrap();
        let j = cfg.json(text, None).unwrap();
        assert_eq!(direct.frame().trades, by_step.frame().trades);
        assert_eq!(direct.sent_ns, Some(777000));
        for (x, y) in direct.frame().trades.iter().zip(&j.frame().trades) {
            assert_eq!(
                (x.event_ns, x.side, x.price, x.quantity),
                (y.event_ns, Side::Sell, y.price, y.quantity)
            );
            assert_eq!(x.metadata.attributes.rpi, Some(false));
            assert_eq!(y.metadata.attributes.rpi, None);
        }
        let mismatched = Settings::new(
            Route {
                market: Market::Linear,
                ..route
            },
            Instrument {
                market: Market::Linear,
                ..i
            },
            d,
            Native(d),
        )
        .unwrap();
        assert!(mismatched.binary(&plan, &b, None).is_err());
        for (offset, invalid) in [(8, 127), (9, 128), (9, 253), (100, 2), (101, 2)] {
            let mut bad = b.clone();
            bad[offset] = invalid;
            assert!(cfg.binary(&plan, &bad, None).is_err());
        }
    }
    for limit in 0..b.len() {
        assert!(binary(&plan, &b[..limit], &d, &d).is_err())
    }
    for (pos, value) in [
        (0, 1),
        (2, 2),
        (4, 2),
        (6, 2),
        (8, 128),
        (9, 128),
        (8, 127),
        (24, 1),
        (26, 1),
        (100, 2),
        (101, 2),
    ] {
        let mut bad = b.clone();
        bad[pos] = value;
        assert!(binary(&plan, &bad, &d, &d).is_err());
    }
    for offset in [10, 68, 76, 84, 92] {
        let mut bad = b.clone();
        let null = if offset < 84 {
            [255; 8]
        } else {
            i64::MIN.to_le_bytes()
        };
        bad[offset..offset + 8].copy_from_slice(&null);
        assert!(binary(&plan, &bad, &d, &d).is_err());
    }
}

#[test]
fn gate_binary_signed_size_and_wire_nulls() {
    let plan = gate(&Catalog::load().unwrap(), "BTC_USDT").unwrap();
    let mut b = vec![11, 0, 2, 0, 1, 0, 1, 0];
    b.extend(501i64.to_le_bytes());
    b.extend([2, 0, 255, 32, 0, 1, 0]);
    b.extend(500i64.to_le_bytes());
    b.extend(3u64.to_le_bytes());
    b.extend((-90i64).to_le_bytes());
    b.extend(20i64.to_le_bytes());
    b.extend(b"\x0efutures.trades\x08BTC_USDT");
    let d = FixedPointDecoder::new(0, Domain::Signed).unwrap();
    let msg = binary(&plan, &b, &d, &d).unwrap();
    assert_eq!(msg.trades[0].price.units(), 20);
    assert_eq!(msg.trades[0].size.units(), -9);
    for offset in [8, 23, 31, 39, 47] {
        let mut bad = b.clone();
        let null = if offset == 31 {
            [255; 8]
        } else {
            i64::MIN.to_le_bytes()
        };
        bad[offset..offset + 8].copy_from_slice(&null);
        assert!(binary(&plan, &bad, &d, &d).is_err());
    }
}

#[test]
fn okx_grouped_and_individual_routes_are_distinct() {
    let d = DecimalDecoder::new(Domain::NonNegative);
    let frame=br#"{"arg":{"instId":"BTC-USDT","channel":"trades"},"data":[{"instId":"BTC-USDT","tradeId":"21","px":"10","sz":"11","side":"buy","ts":"90","count":"2","source":"1"}]}"#;
    let route = Route {
        symbol: "BTC-USDT",
        market: Market::Spot,
        feed: Feed::OkxTrades,
    };
    let msg = json(route, frame, &d, &d).unwrap();
    assert_eq!(
        msg.trades[0].group,
        Group::Okx {
            count: 2,
            source: Some("1")
        }
    );
    assert_eq!(msg.trades[0].sequence, None);
    assert!(
        json(
            Route {
                feed: Feed::OkxAll,
                ..route
            },
            frame,
            &d,
            &d
        )
        .is_err()
    );
}

#[test]
fn optional_row_identity_must_agree_with_the_request() {
    let d = DecimalDecoder::new(Domain::NonNegative);
    let route = Route {
        feed: Feed::BitgetTrade,
        ..COINS
    };
    let frame = r#"{"action":"update","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"},"data":[{"i":"1","p":"10","v":"1","S":"buy","T":"11"},{"i":"2","symbol":"BTCUSDT","p":"11","v":"2","S":"sell","T":"12"}],"ts":13}"#;
    assert_eq!(
        json(route, frame.as_bytes(), &d, &d).unwrap().trades.len(),
        2
    );
    let bad = frame.replace(r#""2","symbol":"BTCUSDT""#, r#""2","symbol":"ETHUSDT""#);
    assert!(matches!(
        json(route, bad.as_bytes(), &d, &d),
        Err(Error::Identity)
    ));
    let route = Route {
        feed: Feed::BinanceAggregates,
        market: Market::Inverse,
        symbol: "BTCUSD_PERP",
    };
    let page = r#"[{"a":1,"p":"10","q":"1","f":1,"l":2,"T":37,"m":true,"ps":"BTCUSD","st":2}]"#;
    assert_eq!(
        json(route, page.as_bytes(), &d, &d).unwrap().trades.len(),
        1
    );
    for bad in [
        page.replace("BTCUSD", "ETHUSD"),
        page.replace(r#""st":2"#, r#""st":1"#),
    ] {
        assert!(matches!(
            json(route, bad.as_bytes(), &d, &d),
            Err(Error::Identity)
        ));
    }
}

#[test]
fn bitget_named_trade_fields_only() {
    let d = DecimalDecoder::new(Domain::NonNegative);
    let wire=br#"{"action":"update","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"},"data":[[null,null,null,"1","10","1","11","buy"]],"ts":13}"#;
    assert!(
        json(
            Route {
                feed: Feed::BitgetTrade,
                ..COINS
            },
            wire,
            &d,
            &d
        )
        .is_err()
    );
}
#[test]
fn gate_escaped_identifiers_cannot_alias_opaque_ids() {
    let d = DecimalDecoder::new(Domain::Signed);
    let route = Route {
        feed: Feed::GateRecent,
        market: Market::Linear,
        symbol: "BTC_USDT",
    };
    let wire = r#"[{"contract":"BTC_USDT","id":"X01","price":"1","size":"2","create_time":0,"create_time_ms":"1"}]"#;
    assert_eq!(
        json(route, wire.as_bytes(), &d, &d).unwrap().trades[0].id,
        Id::Text("X01")
    );
    assert!(json(route, wire.replace("X01", r"X0\u0031").as_bytes(), &d, &d).is_err());
}
#[test]
fn gate_spot_rest_asset_scope() {
    let d = DecimalDecoder::new(Domain::NonNegative);
    let route = Route {
        feed: Feed::GateRecent,
        market: Market::Spot,
        symbol: "BTC_USDT",
    };
    let wire = r#"[{"id":12,"create_time":0,"create_time_ms":"10","side":"buy","currency_pair":"BTC_USDT","amount":"1","price":"4","money":"USDT","stock":"BTC","trade_mode":0}]"#;
    json(route, wire.as_bytes(), &d, &d).unwrap();
    for bad in [
        wire.replace("mode\":0", "mode\":2"),
        wire.replace("\"BTC\"", "\"ETH\""),
        wire.replace("\"USDT\"", "\"USD\""),
    ] {
        assert!(json(route, bad.as_bytes(), &d, &d).is_err());
    }
}

#[test]
fn bitget_rest_requires_named_rows() {
    let d = DecimalDecoder::new(Domain::NonNegative);
    for (feed, wire) in [
        (
            Feed::BitgetRecent,
            br#"{"code":"00000","data":[[null,null,"7",null,null,"2","1","buy","11"]]}"#.as_slice(),
        ),
        (
            Feed::BitgetHistorical,
            br#"{"code":"00000","data":[[null,null,null,"7","BTCUSDT","2","1","buy","11"]]}"#
                .as_slice(),
        ),
    ] {
        assert!(json(Route { feed, ..COINS }, wire, &d, &d).is_err());
    }
}

#[test]
fn binance_combined_envelope_must_agree_with_row_and_stream() {
    let d = DecimalDecoder::new(Domain::NonNegative);
    let route = Route {
        feed: Feed::BinanceCombinedAggregate,
        ..COINS
    };
    for hint in [
        r#""symbol":"ETHUSDT""#,
        r#""s":"ETHUSDT""#,
        r#""ps":"ETHUSDT""#,
        r#""st":2"#,
        r#""symbol":null"#,
    ] {
        let wire = format!(r#"{{"stream":"btcusdt@aggTrade",{hint},"data":{AGG}}}"#);
        assert!(json(route, wire.as_bytes(), &d, &d).is_err(), "{wire}");
    }
}
