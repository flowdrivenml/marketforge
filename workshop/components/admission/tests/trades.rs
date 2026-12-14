#![cfg(feature = "trades")]
use marketforge_admission::*;
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_trades::{
    Feed, Market, Route,
    normalize::{Denomination, Exchange, Instrument, Native, Settings},
};

fn config(
    feed: Feed,
    exchange: Exchange,
    symbol: &'static str,
) -> Settings<'static, DecimalDecoder, Native<DecimalDecoder>> {
    let market = Market::Spot;
    let route = Route {
        feed,
        symbol,
        market,
    };
    let d = DecimalDecoder::new(Domain::NonNegative);
    Settings::new(
        route,
        Instrument {
            exchange,
            symbol,
            market,
            revision: 7,
            native: Denomination::Base,
            contract: None,
        },
        d,
        Native(d),
    )
    .unwrap()
}

#[test]
fn aggregate_ranges_and_ids_are_separate_from_fills() {
    let agg = config(Feed::BinanceAggregate, Exchange::Binance, "BTCUSDT").detailed();
    let mut gate = TradeGate::new(
        agg.route(),
        agg.instrument(),
        2,
        1,
        ContentAwareWindow::<TradeContent>::new(4, 64, Eviction::Fifo).unwrap(),
        Unordered,
        RejectInvalid,
    )
    .unwrap();
    let first=br#"{"e":"aggTrade","s":"BTCUSDT","E":41,"T":37,"m":true,"p":"1.25","q":"2","a":10,"f":40,"l":43}"#;
    let changed=br#"{"e":"aggTrade","s":"BTCUSDT","E":41,"T":37,"m":true,"p":"1.25","q":"2","a":10,"f":40,"l":44}"#;
    let later=br#"{"e":"aggTrade","s":"BTCUSDT","E":50,"T":48,"m":true,"p":"1.25","q":"2","a":34,"f":49,"l":56}"#;
    let trade = br#"{"e":"trade","s":"BTCUSDT","E":51,"T":48,"m":true,"p":"1.25","q":"2","t":10}"#;
    let batch = agg.json(first, None).unwrap();
    assert_eq!(gate.admit(2, &batch).unwrap()[0].action, Action::Accept);
    assert_eq!(
        gate.admit(2, &agg.json(later, None).unwrap()).unwrap()[0]
            .evidence
            .order,
        Order::Unverified
    );
    assert!(matches!(
        gate.admit(2, &agg.json(changed, None).unwrap()),
        Err(Error::Stopped {
            decision: Decision {
                evidence: Evidence {
                    membership: Membership::Conflict,
                    ..
                },
                ..
            },
            ..
        })
    ));
    let fill = config(Feed::BinanceTrade, Exchange::Binance, "BTCUSDT")
        .detailed()
        .json(trade, None)
        .unwrap();
    assert_eq!(gate.admit(2, &fill), Err(Error::Domain));
    let p = DecimalDecoder::new(Domain::NonNegative);
    let revised = Settings::new(
        agg.route(),
        Instrument {
            revision: 8,
            ..agg.instrument()
        },
        p,
        Native(p),
    )
    .unwrap()
    .detailed()
    .json(first, None)
    .unwrap();
    assert_eq!(gate.admit(2, &revised), Err(Error::Domain));
    gate.reconnect(3).unwrap();
    assert_eq!(gate.admit(3, &batch).unwrap()[0].action, Action::Suppress);
    let combined = config(Feed::BinanceCombinedAggregate, Exchange::Binance, "BTCUSDT").detailed();
    let combined_bytes = format!(
        r#"{{"stream":"btcusdt@aggTrade","data":{}}}"#,
        std::str::from_utf8(first).unwrap()
    );
    assert_eq!(
        gate.admit(3, &combined.json(combined_bytes.as_bytes(), None).unwrap())
            .unwrap()[0]
            .action,
        Action::Suppress
    );
    assert!(
        TradeGate::new(
            agg.route(),
            agg.instrument(),
            1,
            1,
            HighWaterMark::default(),
            Unordered,
            ReportAndContinue
        )
        .is_err()
    );
    assert!(
        TradeGate::new(
            agg.route(),
            agg.instrument(),
            1,
            1,
            BitmapWindow::new(4).unwrap(),
            Consecutive::default(),
            ReportAndContinue
        )
        .is_err()
    );
}

#[test]
fn bybit_equal_sequences_do_not_imply_duplicate_ids() {
    let cfg = config(Feed::BybitTrade, Exchange::Bybit, "BTCUSDT").detailed();
    let mut gate = TradeGate::new(
        cfg.route(),
        cfg.instrument(),
        1,
        4,
        ContentAwareWindow::<TradeContent>::new(8, 128, Eviction::Fifo).unwrap(),
        CrossSequence::default(),
        RejectInvalid,
    )
    .unwrap();
    let wire=br#"{"topic":"publicTrade.BTCUSDT","type":"snapshot","ts":1,"data":[{"s":"BTCUSDT","T":0,"i":"a-b","S":"Buy","p":"100","v":"1","seq":5},{"s":"BTCUSDT","T":0,"i":"a-c","S":"Buy","p":"100","v":"1","seq":5}]}"#;
    let result = gate.admit(1, &cfg.json(wire, None).unwrap()).unwrap();
    assert_eq!(
        result[1],
        Decision {
            action: Action::Accept,
            evidence: Evidence {
                membership: Membership::Unseen,
                order: Order::Equal
            }
        }
    );
    let broken=br#"{"topic":"publicTrade.BTCUSDT","type":"snapshot","ts":1,"data":[{"s":"BTCUSDT","T":0,"i":"a-d","S":"Buy","p":"100","v":"1","seq":7},{"s":"BTCUSDT","T":0,"i":"a-c","S":"Buy","p":"100","v":"2","seq":7}]}"#;
    assert!(matches!(
        gate.admit(1, &cfg.json(broken, None).unwrap()),
        Err(Error::Stopped {
            ordinal: 1,
            decision: Decision {
                evidence: Evidence {
                    membership: Membership::Conflict,
                    ..
                },
                ..
            }
        })
    ));
    let next=br#"{"topic":"publicTrade.BTCUSDT","type":"snapshot","ts":1,"data":[{"s":"BTCUSDT","T":0,"i":"a-d","S":"Buy","p":"100","v":"1","seq":6}]}"#;
    let result = gate.admit(1, &cfg.json(next, None).unwrap()).unwrap();
    assert_eq!(result[0].action, Action::Accept);
    let missing=br#"{"topic":"publicTrade.BTCUSDT","type":"snapshot","ts":1,"data":[{"s":"BTCUSDT","T":0,"i":"a-e","S":"Buy","p":"100","v":"1"}]}"#;
    assert_eq!(
        gate.admit(1, &cfg.json(missing, None).unwrap()),
        Err(Error::Sequence)
    );
}

#[test]
fn gate_market_growth_and_range_are_only_local_evidence() {
    let cfg = config(Feed::GateTrades, Exchange::GateIo, "BTC_USDT").detailed();
    let mut gate = TradeGate::new(
        cfg.route(),
        cfg.instrument(),
        1,
        1,
        HighWaterMark::default(),
        MarketRange::default(),
        RequestRecovery,
    )
    .unwrap();
    let frame = |id: u64, market: u64, range: &str| {
        format!(
            r#"{{"time_ms":10,"channel":"spot.trades","event":"update","result":{{"id":{id},"id_market":{market},"create_time":0,"create_time_ms":"10","side":"buy","currency_pair":"BTC_USDT","amount":"1","price":"4","range":"{range}"}}}}"#
        )
    };
    for (id, m, r, order) in [
        (12, 1, "1-1", Order::Baseline),
        (999, 3, "2-3", Order::Advanced),
    ] {
        let bytes = frame(id, m, r);
        assert_eq!(
            gate.admit(1, &cfg.json(bytes.as_bytes(), None).unwrap())
                .unwrap()[0]
                .evidence
                .order,
            order
        );
    }
    let missing = frame(1001, 8, "6-8");
    assert!(matches!(
        gate.admit(1, &cfg.json(missing.as_bytes(), None).unwrap()),
        Err(Error::Stopped {
            decision: Decision {
                action: Action::Suspend,
                evidence: Evidence {
                    order: Order::SuspectedDiscontinuity,
                    ..
                }
            },
            ..
        })
    ));
}
