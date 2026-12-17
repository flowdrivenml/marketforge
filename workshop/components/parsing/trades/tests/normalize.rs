use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, FixedPointDecoder, IntegerTickDecoder,
};
use marketforge_trades::{
    normalize::{
        Denomination::{Base, Contracts, Quote},
        *,
    },
    *,
};

fn gate_route() -> (Route<'static>, Instrument<'static>) {
    let route = Route {
        feed: Feed::GateRecent,
        market: Market::Inverse,
        symbol: "BTC_USD",
    };
    let i = Instrument {
        exchange: Exchange::GateIo,
        market: route.market,
        symbol: route.symbol,
        revision: 17,
        native: Contracts,
        contract: Some(Contract {
            amount: 100.into(),
            unit: Quote,
        }),
    };
    (route, i)
}
fn gate_row(price: &str, size: &str) -> String {
    format!(
        r#"{{"contract":"BTC_USD","id":13,"size":{size},"price":"{price}","create_time":1599090000.1,"create_time_ms":1599090000.100}}"#
    )
}
fn exact() -> DecimalDecoder {
    DecimalDecoder::new(Domain::Signed)
}

#[test]
fn reject_mislabeled_instrument_or_unit_before_decoding() {
    let (r, i) = gate_route();
    let d = exact();
    for bad in [
        Instrument {
            symbol: "BTC_USDT",
            ..i
        },
        Instrument {
            exchange: Exchange::Bybit,
            ..i
        },
        Instrument {
            market: Market::Linear,
            ..i
        },
        Instrument { native: Base, ..i },
        Instrument {
            contract: Some(Contract {
                amount: Decimal::ONE,
                unit: Base,
            }),
            ..i
        },
        Instrument {
            contract: Some(Contract {
                amount: Decimal::ZERO,
                unit: Quote,
            }),
            ..i
        },
    ] {
        assert!(Settings::new(r, bad, d, Native(d)).is_err())
    }
    assert!(Settings::new(r, i, d, Native(DecimalDecoder::new(Domain::NonNegative))).is_err());
    let missing = Instrument {
        contract: None,
        ..i
    };
    assert!(Settings::new(r, missing, d, Native(d)).is_ok());
    assert!(Settings::new(r, missing, d, Converted(Destination(Base, d))).is_err());
    assert!(Settings::new(r, i, d, Converted(Destination(Denomination::Native, d))).is_err());
}

#[test]
fn inverse_denominations_are_exact_and_atomic() {
    let (r, i) = gate_route();
    let d = exact();
    let settings = Settings::new(
        r,
        i,
        d,
        Converted((
            Destination(Base, d),
            (Destination(Quote, d), Destination(Contracts, d)),
        )),
    )
    .unwrap();
    let first = gate_row("400", "-2");
    let page = format!("[{first}]");
    let direct = settings.json(page.as_bytes(), None).unwrap();
    let row = direct.frame().trades[0];
    assert_eq!(row.quantity, (Decimal::new(5, 1), (200.into(), 2.into())));
    assert_eq!(row.event_ns, 1_599_090_000_100_000_000);
    assert_eq!(row.side, Side::Sell);
    let late = format!("[{first},{}]", gate_row("3", "1"));
    assert!(settings.json(late.as_bytes(), None).is_err());
    let parsed = settings.native_json(late.as_bytes(), None).unwrap();
    assert_eq!(parsed.frame().trades.len(), 2);
    assert!(parsed.normalize().is_err());
    let malformed = late.replace("\"size\":1", "\"size\":0");
    assert!(settings.json(malformed.as_bytes(), None).is_err());
    assert!(settings.native_json(malformed.as_bytes(), None).is_err());
}

#[test]
fn checked_signed_magnitude_and_tick_boundaries() {
    let (r, i) = gate_route();
    let price = IntegerTickDecoder::new(Some(Decimal::new(25, 2)), Domain::NonNegative).unwrap();
    let size = FixedPointDecoder::new(0, Domain::Signed).unwrap();
    let settings = Settings::new(r, i, price, Native(size)).unwrap();
    let input = format!("[{}]", gate_row("0.25", "-9223372036854775808"));
    let parsed = settings.native_json(input.as_bytes(), None).unwrap();
    assert_eq!(parsed.frame().trades[0].size.units(), i64::MIN);
    assert!(parsed.normalize().is_err());
    assert!(settings.json(input.as_bytes(), None).is_err());
    let input = input.replace("5808", "5807");
    let row = settings
        .json(input.as_bytes(), None)
        .unwrap()
        .frame()
        .trades[0];
    assert_eq!(
        (row.price.ticks(), row.quantity.units(), row.side),
        (1, i64::MAX, Side::Sell)
    );
    assert!(
        settings
            .json(input.replace("0.25", "0.26").as_bytes(), None)
            .is_err()
    );
}

#[test]
fn gate_fractional_precision_and_inconsistent_units() {
    let (r, i) = gate_route();
    let s = Settings::new(r, i, exact(), Native(exact())).unwrap();
    let input = format!("[{}]", gate_row("0.25", "-1"));
    for bad in [
        input.replace(".100}", ".101}"),
        input.replace(".100}", ".1000000001}"),
        input
            .replace("0000.100}", "0000}")
            .replace("0000.1,", "0000,"),
    ] {
        assert!(s.json(bad.as_bytes(), None).is_err(), "{bad}")
    }
    let valid = input
        .replace("0000.100}", "0000123.123456}")
        .replace("0000.1,", "0000,");
    assert_eq!(
        s.json(valid.as_bytes(), None).unwrap().frame().trades[0].event_ns,
        1_599_090_000_123_123_456
    );
}

#[test]
fn bitget_link_request_time_rpi_and_unknown() {
    let route = Route {
        feed: Feed::BitgetRecent,
        symbol: "BTCUSD_CM",
        market: Market::Inverse,
    };
    let i = Instrument {
        exchange: Exchange::Bitget,
        symbol: route.symbol,
        market: route.market,
        revision: 7,
        native: Quote,
        contract: None,
    };
    let config = Settings::new(route, i, exact(), Native(exact()))
        .unwrap()
        .detailed();
    let wire = r#"{"code":"00000","requestTime":49,"data":[{"execId":"7","price":"2","size":"31","side":"buy","ts":"43","execLinkId":"8","isRPI":"YES"}]}"#;
    let b = config.json(wire.as_bytes(), Some(51_000_000)).unwrap();
    assert_eq!(
        (b.request_ns, b.sent_ns, b.received_ns),
        (Some(49_000_000), None, Some(51_000_000))
    );
    let t = b.frame().trades[0];
    assert_eq!(
        (
            t.event_ns,
            t.metadata.id,
            t.metadata.related_id,
            t.metadata.attributes.rpi
        ),
        (43_000_000, Id::Text("7"), Some(Id::Text("8")), Some(true))
    );
    assert_eq!(
        config
            .json(wire.replace(r#","isRPI":"YES""#, "").as_bytes(), None)
            .unwrap()
            .frame()
            .trades[0]
            .metadata
            .attributes
            .rpi,
        None
    );
    assert!(
        config
            .json(wire.replace("YES", "UNKNOWN").as_bytes(), None)
            .is_err()
    )
}

#[test]
fn quote_contract_does_not_narrow_unneeded_tick_price() {
    let (r, i) = gate_route();
    let tick = IntegerTickDecoder::new(Some(Decimal::MAX), Domain::NonNegative).unwrap();
    // Twice Decimal::MAX is an exact two-tick price. This conversion only
    // needs contract size, so the price must not pass through Decimal.
    let page = format!("[{}]", gate_row("158456325028528675187087900670", "-1"));
    let cfg = Settings::new(r, i, tick, Converted(Destination(Quote, exact())))
        .unwrap()
        .sequences();
    let out = cfg.json(page.as_bytes(), None).unwrap();
    assert_eq!(out.frame().trades[0].metadata, Sequence(None));
    assert_eq!(out.frame().trades[0].price.ticks(), 2);
    assert_eq!(out.frame().trades[0].quantity, Decimal::from(100));
    let crossing = Settings::new(r, i, tick, Converted(Destination(Base, exact()))).unwrap();
    assert!(crossing.json(page.as_bytes(), None).is_err());
}

#[test]
fn bitget_coin_history_and_recent_bind_different_units() {
    let i = Instrument {
        exchange: Exchange::Bitget,
        market: Market::Inverse,
        symbol: "BTCUSD_CM",
        native: Base,
        contract: None,
        revision: 1,
    };
    for (feed, unit) in [
        (Feed::BitgetHistorical, Base),
        (Feed::BitgetRecent, Quote),
        (Feed::BitgetTrade, Quote),
    ] {
        let r = Route {
            feed,
            symbol: i.symbol,
            market: i.market,
        };
        for native in [Base, Quote] {
            assert_eq!(
                Settings::new(r, Instrument { native, ..i }, exact(), Native(exact())).is_ok(),
                native == unit
            );
        }
    }
}

#[test]
fn contradictory_binance_rest_hints_reject_the_whole_page() {
    let route = Route {
        feed: Feed::BinanceRecent,
        market: Market::Linear,
        symbol: "BTCUSDT",
    };
    let fields = r#""id":1,"price":"42","qty":"2","time":7,"isBuyerMaker":false"#;
    let page = |hint: &str| format!("[{{{fields}}},{{{fields},{hint}}}]");
    let d = exact();
    assert!(
        json(
            route,
            page(r#""quoteQty":"84","ps":"BTCUSDT","st":1"#).as_bytes(),
            &d,
            &d
        )
        .is_ok()
    );
    for hint in [
        r#""symbol":"X""#,
        r#""s":"X""#,
        r#""ps":"X""#,
        r#""st":2"#,
        r#""baseQty":"0.2""#,
    ] {
        assert!(json(route, page(hint).as_bytes(), &d, &d).is_err());
    }
    let inverse = Route {
        market: Market::Inverse,
        symbol: "BTCUSD_PERP",
        ..route
    };
    assert!(json(inverse, page(r#""quoteQty":"84""#).as_bytes(), &d, &d).is_err());
}

#[test]
fn binance_individual_pages_reject_aggregate_fields_in_the_last_row() {
    let fields = r#""price":"42","qty":"2","time":7,"isBuyerMaker":false"#;
    let page = |extra: &str| format!(r#"[{{"id":1,{fields}}},{{"id":2,{fields},{extra}}}]"#);
    for feed in [Feed::BinanceHistorical, Feed::BinanceRecent] {
        let route = Route {
            feed,
            market: Market::Spot,
            symbol: "BTCUSDT",
        };
        let settings = Settings::new(
            route,
            Instrument {
                exchange: Exchange::Binance,
                market: route.market,
                symbol: route.symbol,
                revision: 1,
                native: Base,
                contract: None,
            },
            exact(),
            Native(exact()),
        )
        .unwrap();
        let valid = page(r#""isBestMatch":true"#);
        assert_eq!(
            settings
                .json(valid.as_bytes(), None)
                .unwrap()
                .frame()
                .trades
                .len(),
            2
        );
        for extra in [r#""a":9"#, r#""f":2"#, r#""l":3"#, r#""a":null"#] {
            let wire = page(extra);
            let bytes = wire.as_bytes();
            assert!(
                matches!(json(route, bytes, &exact(), &exact()), Err(Error::Json(_))),
                "{feed:?} {extra}"
            );
            assert!(
                matches!(settings.native_json(bytes, None), Err(Error::Json(_))),
                "{feed:?} {extra}"
            );
            assert!(
                matches!(settings.json(bytes, None), Err(Error::Json(_))),
                "{feed:?} {extra}"
            );
        }
    }
}

#[test]
fn positional_trade_shapes_reject_before_normalization() {
    let spot = r#"["BTC","USDT",0,null,12,"4",0,"10","BTC_USDT",null,"buy","1",null,null,null]"#;
    let gate =
        format!(r#"{{"channel":"spot.trades","event":"update","time_ms":10,"result":{spot}}}"#);
    let recent = format!("[{spot}]");
    let cases = [
        (
            Exchange::GateIo,
            Feed::GateTrades,
            "BTC_USDT",
            gate.as_str(),
        ),
        (
            Exchange::GateIo,
            Feed::GateRecent,
            "BTC_USDT",
            recent.as_str(),
        ),
        (
            Exchange::Binance,
            Feed::BinanceHistorical,
            "BTCUSDT",
            r#"[[null,null,null,null,null,null,1,"2","1",3,false,null]]"#,
        ),
        (
            Exchange::Bybit,
            Feed::BybitRecent,
            "BTCUSDT",
            r#"{"retCode":0,"result":{"category":"spot","list":[[null,null,"7","BTCUSDT","Buy","11","2","1",null]]}}"#,
        ),
        (
            Exchange::Bybit,
            Feed::BybitRecent,
            "BTCUSDT",
            r#"{"retCode":0,"result":["spot",[]]}"#,
        ),
        (
            Exchange::Bybit,
            Feed::BybitRecent,
            "BTCUSDT",
            r#"[0,null,{"category":"spot","list":[]}]"#,
        ),
        (
            Exchange::Bitget,
            Feed::BitgetTrade,
            "BTCUSDT",
            r#"{"action":"update","arg":["spot","publicTrade","BTCUSDT"],"data":[{"i":"1","p":"10","v":"1","T":"11","S":"buy"}],"ts":13}"#,
        ),
        (
            Exchange::Okx,
            Feed::OkxRecent,
            "BTC-USDT",
            r#"{"code":"0","data":[[null,"BTC-USDT","1","2","1","buy","11",null,null]]}"#,
        ),
        (
            Exchange::Okx,
            Feed::OkxAll,
            "BTC-USDT",
            r#"{"arg":["trades-all","BTC-USDT"],"data":[{"instId":"BTC-USDT","tradeId":"1","px":"2","sz":"1","side":"buy","ts":"11"}]}"#,
        ),
    ];
    for (exchange, feed, symbol, wire) in cases {
        let market = Market::Spot;
        let route = Route {
            feed,
            symbol,
            market,
        };
        let settings = Settings::new(
            route,
            Instrument {
                exchange,
                market,
                symbol,
                revision: 1,
                native: Base,
                contract: None,
            },
            exact(),
            Native(exact()),
        )
        .unwrap();
        let bytes = wire.as_bytes();
        assert!(
            matches!(json(route, bytes, &exact(), &exact()), Err(Error::Json(_))),
            "{feed:?}"
        );
        assert!(
            matches!(settings.native_json(bytes, None), Err(Error::Json(_))),
            "{feed:?}"
        );
        assert!(
            matches!(settings.json(bytes, None), Err(Error::Json(_))),
            "{feed:?}"
        );
    }
}

#[test]
fn conflicting_binance_aggregate_symbol_rejects_all_projections() {
    let symbol = "BTCUSD_PERP";
    let market = Market::Inverse;
    let fields = r#""p":"10","q":"1","f":1,"l":2,"T":37,"m":true,"ps":"BTCUSD","st":2"#;
    let mut accepted = vec![];
    for feed in [
        Feed::BinanceAggregate,
        Feed::BinanceCombinedAggregate,
        Feed::BinanceAggregates,
    ] {
        let route = Route {
            feed,
            market,
            symbol,
        };
        let settings = Settings::new(
            route,
            Instrument {
                exchange: Exchange::Binance,
                market,
                symbol,
                revision: 7,
                native: Contracts,
                contract: None,
            },
            exact(),
            Native(exact()),
        )
        .unwrap();
        let direct = format!(r#"{{"e":"aggTrade","s":"BTCUSD_PERP","E":41,"a":2,{fields}}}"#);
        let wire = match feed {
            Feed::BinanceAggregate => direct,
            Feed::BinanceCombinedAggregate => {
                format!(r#"{{"stream":"btcusd_perp@aggTrade","data":{direct}}}"#)
            }
            _ => format!("[{{\"a\":1,{fields}}},{{\"a\":2,{fields}}}]"),
        };
        for hint in ["BTCUSD_PERP", "ETHUSD_PERP"] {
            let frame = wire.replace(r#""a":2"#, &format!(r#""a":2,"symbol":"{hint}""#));
            let bytes = frame.as_bytes();
            let valid = hint == symbol;
            for (method, ok) in [
                ("native", json(route, bytes, &exact(), &exact()).is_ok()),
                ("separated", settings.native_json(bytes, None).is_ok()),
                ("fused", settings.json(bytes, None).is_ok()),
            ] {
                if ok != valid {
                    accepted.push((feed, method, hint));
                }
            }
            if feed == Feed::BinanceAggregate
                && text::<marketforge_subscription::Binance, _, _, 1>(&[settings], bytes, 1).is_ok()
                    != valid
            {
                accepted.push((feed, "socket", hint));
            }
        }
    }
    assert!(accepted.is_empty(), "{accepted:?}");
}
