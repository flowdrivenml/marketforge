use Denomination::*;
use Exchange::*;
use Field::*;
use marketforge_numerical::{Decimal, DecimalDecoder, Domain, FixedPointDecoder};
use marketforge_observations::*;

fn route(exchange: Exchange, name: &'static str, symbol: &'static str) -> Route<'static> {
    Route {
        exchange,
        market: Market::Linear,
        name,
        symbol,
        rest: name.ends_with("-rest"),
        sbe: false,
    }
}
fn decimal() -> DecimalDecoder {
    DecimalDecoder::new(Domain::Signed)
}

#[test]
fn product_sampling_keeps_both_positions_and_symbols() {
    let r = route(Bitget, "liquidation", "*");
    let bytes =
        br#"{"action":"update","arg":{"instType":"usdt-futures","topic":"liquidation"},"ts":12,
 "data":[{"symbol":"A","side":"buy","price":"1.75","amount":"35.0","ts":"10"},
 {"symbol":"B","side":"sell","price":"2.5","amount":"20","ts":"11"}]}"#;
    let frame = r.decode(bytes).unwrap();
    assert_eq!(frame.rows[0].symbol, "A");
    assert_eq!(frame.rows[1].symbol, "B");
    let normalized = r
        .project::<{ Size.mask() | LiquidationPrice.mask() }, _>(bytes, |row| {
            row.liquidation(LiquidationPrice, &decimal(), &decimal())
        })
        .unwrap();
    assert_eq!((normalized[0].symbol, normalized[1].symbol), ("A", "B"));
    assert_eq!(normalized[1].observation_ns, Some(12_000_000));
    assert_eq!(normalized[0].position, Some(Position::Long));
    assert_eq!(normalized[1].position, Some(Position::Short));
    assert_eq!(normalized[0].unit, Quote);
    assert_eq!(normalized[0].quantity, Decimal::from(35));
    assert_eq!(normalized[0].order_side, None);
    assert_eq!(
        normalized[0].reporting,
        Reporting::LargestPerPositionPerSymbolPerSecond
    );
    assert_eq!(normalized[0].timestamp_ns, 10_000_000);
    assert_eq!(frame.rows[0].observation_ms, Some(12));
    assert!(Route { symbol: "A", ..r }.decode(bytes).is_err());
}
#[test]
fn nested_details_and_late_error() {
    let r = route(Okx, "liquidation-orders", "SWAP");
    let bytes=br#"{"arg":{"channel":"liquidation-orders","instType":"SWAP"},"data":[{"instId":"A","instType":"SWAP","details":[{"side":"buy","posSide":"short","ts":"2","bkPx":"0.02","sz":"11"},{"side":"sell","posSide":"net","ts":"3","bkPx":"0.001","sz":"14"}]}]}"#;
    let frame = r.decode(bytes).unwrap();
    assert_eq!(frame.rows.len(), 2);
    let item = frame.rows[0]
        .liquidation(LiquidationMark, &decimal(), &decimal())
        .unwrap();
    assert_eq!(item.order_side, Some(Side::Buy));
    assert_eq!(item.position, Some(Position::Short));
    assert_eq!(item.price, Decimal::new(2, 2));
    assert_eq!(item.unit, Contracts);
    assert!(
        frame.rows[0]
            .liquidation(BankruptcyPrice, &decimal(), &decimal())
            .is_err()
    );
    let p = FixedPointDecoder::new(2, Domain::NonNegative).unwrap();
    assert!(matches!(
        r.project::<{ LiquidationMark.mask() }, _>(bytes, |row| row.normalize(LiquidationMark, &p)),
        Err(Error::Numeric(_))
    ));
}
#[test]
fn order_and_fill_distinct_from_bankruptcy() {
    let r = route(Binance, "forceOrder", "ABC");
    let frame=r.decode(br#"{"e":"forceOrder","E":101,"o":{"s":"ABC","S":"SELL","p":"21","ap":"22","q":"5","z":"4","T":100}}"#).unwrap();
    let order = frame.rows[0]
        .liquidation(OrderPrice, &decimal(), &decimal())
        .unwrap();
    assert_eq!(order.quantity, Decimal::from(5));
    assert_eq!(order.order_side, Some(Side::Sell));
    assert_eq!(order.reporting, Reporting::LatestPerSymbolPerSecond);
    let fill = frame.rows[0]
        .liquidation(ExecutionPrice, &decimal(), &decimal())
        .unwrap();
    assert_eq!(fill.quantity, Decimal::from(4));
    assert_eq!(fill.price, Decimal::from(22));
    let r = route(Bybit, "allLiquidation", "ABC");
    let b=r.decode(br#"{"topic":"allLiquidation.ABC","type":"snapshot","ts":6,"data":[{"s":"ABC","v":"7","p":"19.91","T":5,"S":"Sell"}]}"#).unwrap();
    let position = b.rows[0]
        .liquidation(BankruptcyPrice, &decimal(), &decimal())
        .unwrap();
    assert_eq!(position.position, Some(Position::Short));
    assert_eq!(position.order_side, None);
}
#[test]
fn gate_liquidation_units_time_and_signed_position() {
    let r = route(GateIo, "liquidations-rest", "BTC_USDT");
    assert!(r.decode(b"[]").unwrap().rows.is_empty());
    let f=r.decode(br#"[{"contract":"BTC_USDT","order_size":"-40","size":"40","time":14,"order_price":"80","fill_price":"81"}]"#).unwrap();
    let row = &f.rows[0];
    assert_eq!(row.nanos(), Some(14_000_000_000));
    assert_eq!(row.get(Size), Value::Number(Number::Text("-40")));
    assert_eq!(row.get(PositionSize), Value::Number(Number::Text("40")));
    let w=route(GateIo,"public_liquidates","BTC_USDT").decode(br#"{"event":"update","channel":"futures.public_liquidates","time_ms":19,"result":[{"contract":"BTC_USDT","size":-15,"price":"12","time":18,"time_us":18123}]}"#).unwrap();
    assert_eq!(w.rows[0].nanos(), Some(18_123_000));
    assert_eq!(w.rows[0].unit(Size), Some(Contracts));
}
#[test]
fn signed_funding_forecast_settlement_and_interval_change() {
    let r = route(Okx, "funding-rate", "A");
    let bytes=br#"{"arg":{"channel":"funding-rate","instId":"A"},"data":[{"instId":"A","ts":"9","fundingRate":"-0.00013","prevFundingTime":"4","fundingTime":"12","nextFundingTime":"16","settState":"settled","settFundingRate":"0.00013"},{"instId":"A","ts":"13","fundingRate":"-0.00013","prevFundingTime":"12","fundingTime":"16","nextFundingTime":"24"}]}"#;
    let frame = r.decode(bytes).unwrap();
    let a = frame.rows[0].rate(Funding, &decimal()).unwrap();
    let b = frame.rows[1].rate(Funding, &decimal()).unwrap();
    assert_eq!(a.value, Value::Number(Decimal::new(-13, 5)));
    assert_eq!(a.kind, RateKind::Predicted);
    assert_eq!(a.interval_ms, Some(4));
    assert_eq!(b.interval_ms, Some(8));
    assert_ne!(a.settlement_ms, b.settlement_ms);
    assert_eq!(
        frame.rows[0]
            .rate(SettledFunding, &decimal())
            .unwrap()
            .settlement_ms,
        Some(4)
    );
}
#[test]
fn independent_mark_index_precision_and_percentage() {
    let r = route(Binance, "markPrice", "ABC");
    let bytes=br#"{"e":"markPriceUpdate","s":"ABC","E":4,"p":"1.22","i":"1.222222222222222222","r":"0","T":30}"#;
    let frame = r.decode(bytes).unwrap();
    let mark = FixedPointDecoder::new(2, Domain::NonNegative).unwrap();
    assert!(
        frame.rows[0]
            .reference(ReferenceKind::Index, &mark)
            .is_err()
    );
    assert_eq!(
        frame.rows[0]
            .reference(ReferenceKind::Index, &decimal())
            .unwrap()
            .price,
        Value::Number(Decimal::new(1222222222222222222, 18))
    );
    assert!(
        matches!(frame.rows[0].reference(ReferenceKind::Mark,&mark).unwrap().price,Value::Number(v) if v.units()==122)
    );
    let r = route(GateIo, "tickers", "ETH_USDT");
    let f=r.decode(br#"{"channel":"futures.tickers","event":"update","time_ms":1,"result":[{"contract":"ETH_USDT","last":"10","change_percentage":-2.4100e-1}]}"#).unwrap();
    assert_eq!(
        f.rows[0].get(ChangeRatio),
        Value::Number(Number::Text("-2.4100e-1"))
    );
    assert_eq!(
        f.rows[0].normalize(ChangeRatio, &decimal()).unwrap(),
        Value::Number(Decimal::new(-241, 5))
    );
}
#[test]
fn exact_conversions_require_instrument_multiplier_and_fresh_reference() {
    let r = route(Okx, "open-interest", "BTC-USDT-SWAP");
    let f=r.decode(br#"{"arg":{"channel":"open-interest","instId":"BTC-USDT-SWAP"},"data":[{"instId":"BTC-USDT-SWAP","ts":"10","oi":"20","oiCcy":"2","oiUsd":"16"}]}"#).unwrap();
    let row = &f.rows[0];
    assert!(row.exposure(Volume, &decimal()).is_err());
    assert_eq!(
        row.exposure(OpenInterest, &decimal()).unwrap().unit,
        Contracts
    );
    let i = Instrument {
        exchange: Okx,
        market: r.market,
        symbol: r.symbol,
        revision: 7,
        contract: Some(Contract {
            amount: Decimal::new(1, 1),
            unit: Base,
        }),
    };
    let p = Price {
        instrument: i,
        reference: Reference {
            kind: ReferenceKind::Index,
            price: 8.into(),
            timestamp_ns: Some(9_000_000),
        },
        max_age_ns: 1_000_000,
    };
    let convert = |i, p| row.quantity(OpenInterest, Quote, i, p, &decimal());
    assert_eq!(
        convert(i, Some(p)).unwrap(),
        Value::Number(Decimal::from(16))
    );
    assert!(convert(i, None).is_err());
    assert!(
        convert(
            i,
            Some(Price {
                max_age_ns: 50,
                ..p
            })
        )
        .is_err()
    );
    assert!(convert(Instrument { revision: 8, ..i }, Some(p)).is_err());
    assert!(
        convert(
            Instrument {
                contract: None,
                ..i
            },
            Some(p)
        )
        .is_err()
    );
    assert!(
        row.quantity(OpenInterestUsd, Quote, i, None, &decimal())
            .is_err()
    );
    let i = Instrument {
        contract: Some(Contract {
            amount: 3.into(),
            unit: Base,
        }),
        ..i
    };
    assert!(
        row.quantity(OpenInterestBase, Contracts, i, None, &decimal())
            .is_err()
    );
}

#[test]
fn product_scope_cannot_classify_contract_type() {
    let r = route(Okx, "liquidation-orders", "SWAP");
    let frame=r.decode(br#"{"arg":{"channel":"liquidation-orders","instType":"SWAP"},"data":[{"instId":"BTC-USD-SWAP","instType":"SWAP","details":[{"side":"sell","posSide":"long","ts":"2","bkPx":"53170","sz":"11"}]}]}"#).unwrap();
    let i = Instrument {
        exchange: Okx,
        market: r.market,
        symbol: "BTC-USD-SWAP",
        revision: 1,
        contract: Some(Contract {
            amount: 1.into(),
            unit: Base,
        }),
    };
    assert!(
        frame.rows[0]
            .quantity(Size, Base, i, None, &decimal())
            .is_err()
    );
}
#[test]
fn sparse_bybit_updates_are_atomic_and_require_an_ordered_baseline() {
    let r = route(Bybit, "tickers", "ETH");
    let mut state = State::new(
        r,
        [Last, Bid, Ask, Funding],
        FixedPointDecoder::new(1, Domain::Signed).unwrap(),
    );
    let snap=r.decode(br#"{"topic":"tickers.ETH","type":"snapshot","cs":5,"ts":101,"data":{"symbol":"ETH","lastPrice":"1","bid1Price":"0","fundingRate":""}}"#).unwrap();
    let patch=r.decode(br#"{"topic":"tickers.ETH","type":"delta","cs":8,"ts":104,"data":{"symbol":"ETH","bid1Price":null,"ask1Price":"2"}}"#).unwrap();
    let bad=r.decode(br#"{"topic":"tickers.ETH","type":"delta","cs":7,"ts":103,"data":{"symbol":"ETH","lastPrice":"10","ask1Price":"1.999"}}"#).unwrap();

    assert!(state.apply(&patch.rows[0], None).is_err());
    let values = state.apply(&snap.rows[0], None).unwrap();
    assert!(matches!(values[1],Value::Number(n) if n.units()==0));
    assert_eq!(values[2], Value::Absent);
    assert_eq!(values[3], Value::Unavailable);
    assert_eq!(patch.rows[0].get(Last), Value::Unchanged);
    assert!(state.apply(&bad.rows[0], None).is_err());
    assert!(state.apply(&patch.rows[0], Some((105_000_000, 1))).is_err());
    let next = state
        .apply(&patch.rows[0], Some((105_000_000, 1_000_000)))
        .unwrap();
    assert_eq!(next[0], values[0]);
    assert_eq!(next[1], Value::Unavailable);
    assert!(matches!(next[2],Value::Number(n) if n.units()==20));
    assert!(state.apply(&snap.rows[0], None).is_err());
}
#[test]
fn independent_depth_one_replacement_and_split_liquidity() {
    let r = route(Bitget, "rpi-books1", "BTCUSDT");
    let bytes=br#"{"arg":{"instType":"usdt-futures","topic":"rpi-books1","symbol":"BTCUSDT"},"action":"snapshot","data":[{"ts":"5","seq":4,"a":[],"b":[["50.29","1.1","3.75"]]}]}"#;
    let native = r.decode(bytes).unwrap();
    let row = &native.rows[0];
    let output = r
        .project::<BBO, _>(bytes, |row| row.bbo(&decimal(), &decimal()))
        .unwrap();
    assert_eq!(row.bbo(&decimal(), &decimal()).unwrap(), output[0]);
    assert_eq!(output[0].ask, Value::Absent);
    assert_eq!(output[0].bid_size, Value::Number(Decimal::new(11, 1)));
    assert_eq!(
        row.normalize(BidRpi, &decimal()).unwrap(),
        Value::Number(Decimal::new(375, 2))
    );
}
#[test]
fn controls_duplicates_malformed_and_wrong_identity_fail() {
    let r = route(Binance, "bookTicker", "ABC");
    for b in [
        r#"{"id":1,"result":null}"#,
        r#"{"s":"ABC","e":"bookTicker","E":1,"u":3,"b":"1","B":"1","a":"2","A":"3","A":"4"}"#,
        r#"{"s":"ABC","e":"bookTicker","E":1,"u":3,"b":"1","B":"1","a":"2","A":"1x"}"#,
        r#"{"s":"ABC","e":"bookTicker","E":1,"u":3,"b":"1","B":"1","a":"2","A":"-1"}"#,
        r#"{"s":"ETH","e":"bookTicker","E":1,"u":3,"b":"1","B":"1","a":"2","A":"1"}"#,
    ] {
        assert!(r.decode(b.as_bytes()).is_err(), "{b}")
    }
}
#[test]
fn gate_sbe_per_record_scales_symbol_order_and_late_error() {
    let a = Route {
        sbe: true,
        ..route(GateIo, "tickers", "BTC_USDT")
    };
    let b = Route {
        symbol: "ETH_USDT",
        ..a
    };
    let plan = BinaryPlan::new([a, b]).unwrap();
    let mut bytes = vec![9, 0, 9, 0, 1, 0, 1, 0];
    bytes.extend(17_000i64.to_le_bytes());
    bytes.extend([2, 122, 0, 2, 0]);
    for (symbol, exp) in [("ETH_USDT", -1i8), ("BTC_USDT", 1)] {
        let mut entry = [0u8; 122];
        entry[0..8].copy_from_slice(&16_478i64.to_le_bytes());
        entry[8] = exp as u8;
        entry[9..17].copy_from_slice(&237i64.to_le_bytes());
        entry[41] = (-2i8) as u8;
        entry[42..50].copy_from_slice(&128i64.to_le_bytes());
        entry[68] = (-5i8) as u8;
        entry[69..77].copy_from_slice(&(-7i64).to_le_bytes());
        bytes.extend(entry);
        bytes.push(symbol.len() as u8);
        bytes.extend(symbol.as_bytes());
        bytes.extend([0, 0, 3, b'2', b'4', b'h']);
    }
    bytes.extend(b"\x0ffutures.tickers");
    let project = |row: Row<'_>| {
        Ok((
            row.symbol.to_owned(),
            row.normalize(Last, &decimal())?,
            row.normalize(Mark, &decimal())?,
            row.normalize(Funding, &decimal())?,
            row.nanos(),
        ))
    };
    let rows = plan.project::<{ u64::MAX }, _>(&bytes, project).unwrap();
    assert_eq!(
        rows[0],
        (
            "ETH_USDT".into(),
            Value::Number(Decimal::new(237, 1)),
            Value::Number(Decimal::new(128, 2)),
            Value::Number(Decimal::new(-7, 5)),
            Some(16_478_000)
        )
    );
    assert_eq!(rows[1].1, Value::Number(Decimal::from(2370)));
    let second = 21 + 122 + 9 + 6;
    bytes[second + 8] = i8::MIN as u8;
    assert!(plan.project::<{ u64::MAX }, _>(&bytes, project).is_err());
    bytes.truncate(bytes.len() - 1);
    assert!(plan.project::<{ Last.mask() }, _>(&bytes, project).is_err());
}

#[test]
fn incompatible_multipliers_fail_even_for_native_requests() {
    for (market, wrong) in [(Market::Linear, Quote), (Market::Inverse, Base)] {
        let r = Route {
            market,
            ..route(Okx, "open-interest", "X")
        };
        let f=r.decode(br#"{"arg":{"channel":"open-interest","instId":"X"},"data":[{"instId":"X","ts":"10","oi":"20"}]}"#).unwrap();
        for (amount, unit) in [(2, wrong), (0, Base), (0, Quote)] {
            let i = Instrument {
                exchange: Okx,
                market,
                symbol: "X",
                revision: 1,
                contract: Some(Contract {
                    amount: amount.into(),
                    unit,
                }),
            };
            for target in [Native, wrong] {
                assert!(
                    f.rows[0]
                        .quantity(OpenInterest, target, i, None, &decimal())
                        .is_err()
                );
            }
        }
    }
}

#[test]
fn reject_conflicting_binance_pair_and_market() {
    let r = route(Binance, "bookTicker", "BTCUSDT");
    let frame = r#"{"e":"bookTicker","u":1,"s":"BTCUSDT","E":9,"b":"2","B":"1","a":"3","A":"2","ps":"BTCUSDT","st":1}"#;
    r.decode(frame.as_bytes()).unwrap();
    assert!(
        r.decode(frame.replace(r#""st":1"#, r#""st":2"#).as_bytes())
            .is_err()
    );
    let combined = format!(r#"{{"stream":"btcusdt@bookTicker","data":{frame}}}"#);
    assert!(
        r.decode(
            combined
                .replace(r#""ps":"BTCUSDT""#, r#""ps":"OTHER""#)
                .as_bytes()
        )
        .is_err()
    );
    assert!(route(Binance,"forceOrder","BTCUSDT").decode(br#"{"e":"forceOrder","E":9,"st":2,"o":{"s":"BTCUSDT","S":"SELL","p":"1","q":"2","T":8}}"#).is_err());
}

#[test]
fn fresh_bybit_restart_replaces_the_level_one_baseline() {
    let r = route(Bybit, "orderbook", "X");
    let mut state = State::new(r, [Bid], decimal());
    let mut apply = |id, seq, time| {
        let data = format!(
            r#"{{"topic":"orderbook.1.X","type":"snapshot","ts":{time},"data":{{"s":"X","u":{id},"seq":{seq},"a":[],"b":[["12","4"]]}}}}"#
        );
        let frame = r.decode(data.as_bytes()).unwrap();
        assert_eq!(frame.rows[0].cross_sequence, Some(seq));
        state.apply(&frame.rows[0], None)
    };
    apply(9, 30, 10).unwrap();
    assert!(apply(1, 29, 11).is_err());
    assert!(apply(1, 31, 9).is_err());
    apply(1, 31, 11).unwrap();
    apply(2, 32, 12).unwrap();
    assert!(apply(10, 30, 13).is_err());
}

#[test]
fn bybit_level_one_checks_service_and_engine_time_independently() {
    let r = route(Bybit, "orderbook", "X");
    let mut state = State::new(r, [Bid], decimal());
    let mut apply = |id, seq, cts, ts, price| {
        let bytes = format!(
            r#"{{"topic":"orderbook.1.X","type":"snapshot","ts":{ts},"cts":{cts},"data":{{"s":"X","u":{id},"seq":{seq},"a":[],"b":[["{price}","4"]]}}}}"#
        );
        let frame = r.decode(bytes.as_bytes()).unwrap();
        state.apply(&frame.rows[0], None)
    };
    let initial = apply(20, 80, 40, 50, 12).unwrap();
    assert_eq!(apply(20, 81, 40, 55, 12).unwrap(), initial);
    for (id, seq, cts, ts) in [
        (19, 82, 41, 56),
        (1, 80, 41, 56),
        (1, 81, 41, 56),
        (1, 82, 39, 56),
        (1, 82, 41, 54),
    ] {
        assert!(matches!(apply(id, seq, cts, ts, 14), Err(Error::State)));
    }
    assert!(matches!(apply(20, 100, 60, 65, 14), Err(Error::State)));
    let reset = apply(1, 82, 40, 55, 13).unwrap();
    assert_eq!(reset, [Value::Number(Decimal::from(13))]);
    assert!(matches!(apply(1, 82, 40, 60, 14), Err(Error::State)));
    assert_eq!(apply(1, 82, 40, 56, 13).unwrap(), reset);
    assert_eq!(
        apply(1, 83, 41, 57, 15).unwrap(),
        [Value::Number(Decimal::from(15))]
    );
    apply(2, 90, 43, 59, 16).unwrap();
    assert!(apply(20, 81, 40, 55, 12).is_err());
}
