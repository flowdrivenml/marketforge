use marketforge_numerical::{Decimal, Domain, FixedPointDecoder};
use marketforge_sdk::numerical::Denomination::{Base, Quote};
use marketforge_spectra::{
    Bars, Error, Footprint, Sampling::*, Side::*, Tick, cross_market, ladder,
};
use marketforge_trades::{
    Feed, Market, Route,
    normalize::{Exchange, Instrument, Native, Settings},
};
use std::num::NonZeroU64;

fn tick(time_ns: u64, price: i64, quantity: i64) -> Tick {
    Tick {
        time_ns,
        price,
        quantity,
        side: Buy,
    }
}
fn n(value: u64) -> NonZeroU64 {
    NonZeroU64::new(value).unwrap()
}

#[test]
fn same_execution_from_live_and_history() {
    let mut bars = Bars::new(Ticks, n(1));
    for (feed, data) in [
        (
            Feed::BinanceTrade,
            r#"{"e":"trade","E":9,"s":"BTCUSDT","t":17,"p":"12.34","q":"0.456","T":7,"m":true}"#,
        ),
        (
            Feed::BinanceHistorical,
            r#"[{"id":17,"price":"12.34","qty":"0.456","time":7,"isBuyerMaker":true}]"#,
        ),
        (
            Feed::BinanceAggregate,
            r#"{"e":"aggTrade","E":9,"s":"BTCUSDT","a":17,"f":16,"l":17,"p":"12.34","q":"0.456","T":7,"m":true}"#,
        ),
    ] {
        let route = Route {
            feed,
            market: Market::Spot,
            symbol: "BTCUSDT",
        };
        let instrument = Instrument {
            exchange: Exchange::Binance,
            symbol: route.symbol,
            market: route.market,
            revision: 1,
            native: Base,
            contract: None,
        };
        let settings = Settings::new(
            route,
            instrument,
            FixedPointDecoder::new(2, Domain::NonNegative).unwrap(),
            Native(FixedPointDecoder::new(3, Domain::NonNegative).unwrap()),
        )
        .unwrap();
        let data = settings.json(data.as_bytes(), None).unwrap();
        let row = &data.frame().trades[0];
        assert_eq!(Tick::from_execution(row, Quote), Err(Error::Units));
        if feed == Feed::BinanceAggregate {
            assert_eq!(Tick::from_execution(row, Base), Err(Error::Units));
            continue;
        }
        let trade = Tick::from_execution(row, Base).unwrap();
        assert_eq!(
            trade,
            Tick {
                side: Sell,
                ..tick(7_000_000, 1234, 456)
            }
        );
        let bar = bars.push(trade).unwrap().unwrap();
        assert_eq!((bar.delta, bar.notional), (-456, 562704));
    }
}

#[test]
fn threshold_and_ties_preserve_whole_trades() {
    let trades = [
        tick(1, 10, 3),
        Tick {
            side: Sell,
            ..tick(1, 11, 2)
        },
        tick(2, 9, 5),
    ];
    for (kind, threshold) in [
        (Ticks, 3),
        (Volume, 6),
        (Notional, 53),
        (TickImbalance, 2),
        (VolumeImbalance, 4),
        (NotionalImbalance, 31),
    ] {
        let mut bars = Bars::new(kind, n(threshold));
        assert_eq!(bars.push(trades[0]), Ok(None));
        assert_eq!(bars.push(trades[1]), Ok(None));
        let result = bars.push(trades[2]).unwrap();
        if kind == TickImbalance {
            assert!(result.is_none());
            assert_eq!(bars.push(tick(2, 10, 1)).unwrap().unwrap().ticks, 4);
            continue;
        }
        let bar = result.unwrap();
        assert_eq!((bar.open, bar.high, bar.low, bar.close), (10, 11, 9, 9));
        assert_eq!(
            (
                bar.volume,
                bar.delta,
                bar.notional,
                bar.buy_volume,
                bar.sell_volume
            ),
            (10, 6, 97, 8, 2)
        );
        assert_eq!(
            (bar.first_ns, bar.last_ns, bar.available_ns),
            (1, 2, Some(2))
        );
        assert!(bars.partial().is_none());
        assert_eq!(bars.push(tick(1, 10, 1)), Err(Error::Time));
    }
}

#[test]
fn time_bars_require_a_later_input_and_never_fill_gaps() {
    let mut bars = Bars::new(TimeNs, n(10));
    for time in [1, 10, 10] {
        assert_eq!(bars.push(tick(time, 2, 1)), Ok(None));
    }
    let first = bars.push(tick(11, 7, 2)).unwrap().unwrap();
    assert_eq!(
        (first.ticks, first.close, first.last_ns, first.available_ns),
        (3, 2, 10, Some(11))
    );
    assert_eq!(bars.push(tick(1000, 9, 1)).unwrap().unwrap().volume, 2);
    assert_eq!(bars.partial().unwrap().available_ns, None);
    assert_eq!(
        bars.push(tick(u64::MAX, 9, 1)).unwrap().unwrap().last_ns,
        1000
    );
}

#[test]
fn refusals_preserve_state() {
    let mut bars = Bars::new(Ticks, n(3));
    let large = tick(20, i64::MAX, i64::MAX);
    bars.push(large).unwrap();
    bars.push(large).unwrap();
    let before = bars.partial();
    assert_eq!(
        bars.push(Tick {
            time_ns: 30,
            ..large
        }),
        Err(Error::Overflow)
    );
    assert_eq!(bars.push(tick(22, 0, 1)), Err(Error::Values));
    assert_eq!(bars.push(tick(23, 1, -1)), Err(Error::Values));
    assert_eq!(bars.push(tick(19, 1, 1)), Err(Error::Time));
    assert_eq!(bars.partial(), before);
    assert_eq!(bars.push(tick(21, 1, 1)).unwrap().unwrap().ticks, 3);
}

#[test]
fn price_grid_preserves_net_volume_and_rejects_outside() {
    let mut profile = Footprint::<2>::new(100, n(5)).unwrap();
    profile.push(tick(1, 100, 3)).unwrap();
    profile
        .push(Tick {
            side: Sell,
            ..tick(2, 104, 4)
        })
        .unwrap();
    profile.push(tick(3, 105, 6)).unwrap();
    for p in [99, 110] {
        assert_eq!(profile.push(tick(4, p, 1)), Err(Error::Grid));
    }
    assert_eq!(profile.close(), [-1, 6]);
    assert_eq!(profile.close(), [0, 0]);
}

#[test]
fn spread_ladder_requires_both_sides_and_full_rank_coverage() {
    use marketforge_books::BTreeBook;
    use marketforge_depth::{Batch, Coverage, Flat, Header, Level, Sequence};
    use marketforge_sdk::depth::{
        Apply, Clear,
        Side::{Ask, Bid},
        Snapshot,
    };
    let mut book = BTreeBook::<()>::new(());
    let batch = |best| {
        Batch::new(
            Snapshot,
            Header {
                context: (),
                coverage: Coverage::Full,
                sequence: Sequence::default(),
                source_ns: None,
                received_ns: None,
                extra: (),
            },
            Flat(
                [(Ask, 105, 3), (Bid, 98, 2), (Ask, 102, 4), (Bid, best, 5)]
                    .map(|(side, price, quantity)| {
                        (
                            side,
                            Level {
                                price,
                                quantity,
                                metadata: (),
                            },
                        )
                    })
                    .to_vec(),
            ),
        )
    };
    book.apply(&batch(99)).unwrap();
    let view = ladder::<2>(&book).unwrap();
    assert_eq!(view.twice_mid, 201);
    assert_eq!(view.spread_bps_numerator, [60000, 140000]);
    assert_eq!((view.bids, view.asks), ([5, 2], [4, 3]));
    assert_eq!(ladder::<3>(&book), Err(Error::Depth));
    book.apply(&batch(103)).unwrap();
    assert_eq!(ladder::<1>(&book), Err(Error::Depth));
    book.clear();
    assert_eq!(ladder::<1>(&book), Err(Error::Depth));
}

#[test]
fn price_difference_requires_one_decision_and_common_units() {
    use marketforge_conversion::causal::*;
    let at = |ns| Stamp {
        ns,
        precision: Precision::Nanos,
    };
    let select = |exchange, quote, known, price| {
        let source = Source {
            instrument: Instrument {
                exchange,
                market: Market::Spot,
                symbol: "BTC",
                revision: 1,
                contract: None,
                base: "BTC",
                quote,
            },
            stream: "trades",
            kind: Kind::Trade,
            basis: Basis::Event,
            precision: Precision::Nanos,
        };
        let mut history = History::new(source, 2).unwrap();
        for (ns, p) in [(1, price), (5, Decimal::new(999, 0))] {
            history
                .observe(
                    source,
                    Observation {
                        event: at(1),
                        available: Availability { ns, ordinal: 1 },
                        price: Some(p),
                    },
                )
                .unwrap();
        }
        history
            .select(
                source,
                Decision {
                    event: at(2),
                    known: Availability {
                        ns: known,
                        ordinal: 0,
                    },
                },
                Policy {
                    boundary: Boundary::Before,
                    max_age_ns: 1,
                },
            )
            .unwrap()
    };
    let a = select(Exchange::Binance, "USD", 5, Decimal::new(201, 1));
    let b = select(Exchange::Bybit, "USD", 5, Decimal::new(2025, 2));
    assert_eq!(cross_market(a, b), Ok((-15, 2)));
    assert_eq!(cross_market(b, a), Ok((15, 2)));
    assert_eq!(
        cross_market(a, a),
        Err(marketforge_spectra::Error::Reference)
    );
    assert_eq!(
        cross_market(a, select(Exchange::Bybit, "USD", 6, 2.into())),
        Err(marketforge_spectra::Error::Reference)
    );
    assert_eq!(
        cross_market(a, select(Exchange::Bybit, "EUR", 5, 2.into())),
        Err(marketforge_spectra::Error::Reference)
    );
}

#[test]
fn irregular_snapshot_exposure_and_transitions_are_separate() {
    let mut state = marketforge_spectra::LiquidityState::new(1, [10, 20], [2, 1]).unwrap();
    assert_eq!(state.advance(1, [0, 0], [0, 0]), Err(Error::Time));
    let first = state.advance(4, [8, 40], [3, 5]).unwrap();
    assert_eq!(first.exposure, [30, 60]);
    assert_eq!(first.withdrawal, [3, 0]);
    assert_eq!(first.provision, [0, 16]);
    let second = state.advance(5, [0, 0], [0, 0]).unwrap();
    assert_eq!(second.exposure, [8, 40]);
    assert_eq!(second.withdrawal, [5, 35]);
    assert_eq!(second.duration_ns + first.duration_ns, 4);
}

#[test]
fn arrival_rate_uses_elapsed_warmup_and_clamped_gaps() {
    use marketforge_spectra::ArrivalRate;
    let second = 1_000_000_000;
    let mut intensity = ArrivalRate::new(n(second), n(second / 2));
    assert_eq!(intensity.observe(0), Ok(None));
    for i in 1..5 {
        let result = intensity.observe(i * second).unwrap().unwrap();
        assert_eq!(result.estimate, None);
        assert_eq!(result.instantaneous, 1.0);
    }
    assert_eq!(intensity.observe(0), Err(Error::Time));
    let rate = intensity.observe(5 * second).unwrap().unwrap();
    // Five half-life transitions from zero to one. Allow a few ULPs for exp.
    assert!((rate.estimate.unwrap() - 31.0 / 32.0).abs() < 8.0 * f64::EPSILON);
    let tied = intensity.observe(5 * second).unwrap().unwrap();
    assert_eq!((tied.gap_ns, tied.instantaneous), (0, 2.0));
    let expected = 2.0 - (2.0 - 31.0 / 32.0) / 2.0_f64.sqrt();
    assert!((tied.estimate.unwrap() - expected).abs() < 8.0 * f64::EPSILON);
}

#[test]
fn candles_require_closure_and_mask_flat_ranges() {
    let mut bars = Bars::new(Ticks, n(4));
    for price in [990, 1020, 980] {
        bars.push(tick(10, price, 1)).unwrap();
    }
    assert!(bars.partial().unwrap().candle().is_none());
    let closed = bars.push(tick(11, 985, 1)).unwrap().unwrap();
    let candle = closed.candle().unwrap();
    assert_eq!(
        (
            candle.range,
            candle.body,
            candle.upper_wick,
            candle.lower_wick
        ),
        (40, -5, 30, 5)
    );
    assert_eq!(candle.denominator(), Some(n(40)));
    for _ in 0..3 {
        bars.push(tick(12, 1010, 1)).unwrap();
    }
    let flat = bars
        .push(tick(12, 1010, 1))
        .unwrap()
        .unwrap()
        .candle()
        .unwrap();
    assert_eq!((flat.range, flat.denominator()), (0, None));
    assert_eq!(closed.candle(), Some(candle));
}
