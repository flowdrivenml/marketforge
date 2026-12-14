use marketforge_conversion::{Contract, Denomination::*, causal::*};
use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, Error as Numeric, FixedPointDecoder, IntegerTickDecoder,
};

const BTC: Instrument<'_> = Instrument {
    exchange: Exchange::Binance,
    market: Market::Spot,
    revision: 3,
    symbol: "BTCUSDT",
    contract: None,
    base: "BTC",
    quote: "USDT",
};
const TRADE: Source<'_> = Source {
    instrument: BTC,
    stream: "BTCUSDT.trades",
    kind: Kind::Trade,
    basis: Basis::Event,
    precision: Precision::Nanos,
};
const THROUGH: Policy = Policy {
    boundary: Boundary::Through,
    max_age_ns: 100,
};
const BEFORE: Policy = Policy {
    boundary: Boundary::Before,
    ..THROUGH
};
fn at(ns: i128) -> Stamp {
    Stamp {
        ns,
        precision: Precision::Nanos,
    }
}
fn known(ns: u64) -> Availability {
    Availability { ns, ordinal: 0 }
}
fn as_of(event: i128, knowledge: u64) -> Decision {
    Decision {
        event: at(event),
        known: known(knowledge),
    }
}
fn observation(event: i128, available: u64, price: i64) -> Observation {
    Observation {
        event: at(event),
        available: known(available),
        price: Some(price.into()),
    }
}
fn decimal() -> DecimalDecoder {
    DecimalDecoder::new(Domain::NonNegative)
}

#[test]
fn execution_conversion_preserves_units_direction_and_precision() {
    let spot = BTC
        .execution(
            2.into(),
            Base,
            Quote,
            Decimal::new(125, 2),
            at(37),
            &decimal(),
        )
        .unwrap();
    assert_eq!(spot.value, Decimal::new(25, 1));
    assert_eq!(
        (spot.instrument, spot.from, spot.to, spot.provenance.event),
        (BTC, Base, Quote, at(37))
    );
    let fixed = FixedPointDecoder::new(3, Domain::NonNegative).unwrap();
    let linear = Instrument {
        market: Market::Linear,
        contract: Some(Contract {
            amount: Decimal::new(25, 3),
            unit: Base,
        }),
        ..BTC
    };
    // 3 lots * 0.025 BTC/lot * 400 USDT/BTC.
    assert_eq!(
        linear
            .execution(3.into(), Contracts, Quote, 400.into(), at(10), &fixed)
            .unwrap()
            .value
            .units(),
        30000
    );
    let inverse = Instrument {
        market: Market::Inverse,
        contract: Some(Contract {
            amount: 100.into(),
            unit: Quote,
        }),
        ..BTC
    };
    let ticks = IntegerTickDecoder::new(Some(Decimal::new(25, 2)), Domain::NonNegative).unwrap();
    assert_eq!(
        inverse
            .execution(3.into(), Contracts, Base, 400.into(), at(10), &ticks)
            .unwrap()
            .value
            .ticks(),
        3
    );
    assert_eq!(
        inverse
            .execution(
                Decimal::new(75, 2),
                Base,
                Contracts,
                400.into(),
                at(10),
                &decimal()
            )
            .unwrap()
            .value,
        3.into()
    );
    assert_eq!(
        BTC.execution(1.into(), Quote, Base, 10.into(), at(10), &ticks),
        Err(Error::Output(Numeric::Inexact))
    );
    assert_eq!(
        BTC.execution(Decimal::MAX, Base, Quote, 1.into(), at(10), &decimal())
            .unwrap()
            .value,
        Decimal::MAX
    );
}

#[test]
fn invalid_terms_and_failed_arithmetic_are_explicit() {
    for i in [
        BTC,
        Instrument {
            market: Market::Inverse,
            ..BTC
        },
        Instrument {
            market: Market::Linear,
            contract: Some(Contract {
                unit: Quote,
                amount: 1.into(),
            }),
            ..BTC
        },
        Instrument {
            market: Market::Inverse,
            contract: Some(Contract {
                unit: Base,
                amount: 1.into(),
            }),
            ..BTC
        },
        Instrument {
            market: Market::Linear,
            contract: Some(Contract {
                unit: Base,
                amount: 0.into(),
            }),
            ..BTC
        },
        Instrument {
            contract: Some(Contract {
                unit: Base,
                amount: 1.into(),
            }),
            ..BTC
        },
    ] {
        assert_eq!(
            i.execution(1.into(), Contracts, Base, 3.into(), at(1), &decimal()),
            Err(Error::InvalidTerms)
        );
    }
    for (quantity, unit, price, expected) in [
        (1.into(), Native, 1.into(), Error::InvalidTerms),
        ((-1).into(), Base, 1.into(), Error::InvalidTerms),
        (1.into(), Base, 0.into(), Error::InvalidPrice),
        (Decimal::MAX, Base, Decimal::MAX, Error::Overflow),
        (1.into(), Quote, 3.into(), Error::Inexact),
    ] {
        let target = if unit == Quote { Base } else { Quote };
        assert_eq!(
            BTC.execution(quantity, unit, target, price, at(1), &decimal()),
            Err(expected)
        );
    }
}

#[test]
fn late_knowledge_and_future_events_cannot_rewrite_a_decision() {
    let mut h = History::new(TRADE, 8).unwrap();
    h.observe(TRADE, observation(100, 50, 5)).unwrap();
    let d = as_of(130, 90);
    let first = h.select(TRADE, d, BEFORE).unwrap();
    assert_eq!(first.price(), 5.into());
    assert_eq!(
        h.observe(TRADE, observation(120, 89, 6)),
        Err(Error::Backdated)
    );
    h.observe(TRADE, observation(140, 91, 7)).unwrap();
    h.observe(TRADE, observation(120, 92, 8)).unwrap();
    assert_eq!(first, h.select(TRADE, d, BEFORE).unwrap());
    assert_eq!(first.available(), known(50));
    assert_eq!(first.event(), at(100));
    assert_eq!(first.policy(), BEFORE);
    assert_eq!(
        h.select(TRADE, as_of(150, 92), BEFORE).unwrap().price(),
        7.into()
    );
    assert_eq!(
        h.select(TRADE, as_of(130, 92), BEFORE).unwrap().price(),
        8.into()
    );
    assert_eq!(
        h.select(TRADE, as_of(130, 91), BEFORE).unwrap().price(),
        5.into()
    );
    assert_eq!(h.select(TRADE, as_of(130, 49), BEFORE), Err(Error::Missing));
    assert_eq!(h.select(TRADE, as_of(99, 51), BEFORE), Err(Error::Future));
    assert_eq!(
        h.select(TRADE, as_of(200, 50), BEFORE).unwrap().price(),
        5.into()
    );
    assert_eq!(h.select(TRADE, as_of(201, 50), BEFORE), Err(Error::Stale));
    assert_eq!(h.select(TRADE, d, BEFORE).unwrap(), first);
}

#[test]
fn a_failed_query_also_seals_its_knowledge_boundary() {
    let mut h = History::new(TRADE, 2).unwrap();
    assert_eq!(h.select(TRADE, as_of(5, 100), THROUGH), Err(Error::Missing));
    assert_eq!(
        h.observe(TRADE, observation(3, 100, 1)),
        Err(Error::Backdated)
    );
    h.observe(TRADE, observation(3, 101, 2)).unwrap();
    assert_eq!(h.select(TRADE, as_of(5, 100), THROUGH), Err(Error::Missing));
}

#[test]
fn equal_event_times_use_explicit_policy_and_arrival_ordinal() {
    let mut h = History::new(TRADE, 5).unwrap();
    h.observe(TRADE, observation(10, 1, 1)).unwrap();
    let second = observation(20, 2, 2);
    h.observe(TRADE, second).unwrap();
    let later = Availability { ns: 2, ordinal: 1 };
    let third = Observation {
        available: later,
        ..observation(20, 2, 3)
    };
    h.observe(TRADE, third).unwrap();
    assert_eq!(h.observe(TRADE, third), Err(Error::Backdated));
    assert_eq!(
        h.select(TRADE, as_of(20, 2), THROUGH).unwrap().price(),
        2.into()
    );
    let d = Decision {
        event: at(20),
        known: later,
    };
    assert_eq!(h.select(TRADE, d, THROUGH).unwrap().price(), 3.into());
    assert_eq!(h.select(TRADE, d, BEFORE).unwrap().price(), 1.into());
    h.observe(
        TRADE,
        Observation {
            price: None,
            ..observation(20, 3, 0)
        },
    )
    .unwrap();
    assert_eq!(
        h.select(TRADE, as_of(21, 3), THROUGH),
        Err(Error::Unavailable)
    );
    assert_eq!(h.select(TRADE, d, THROUGH).unwrap().price(), 3.into());
}

#[test]
fn eviction_never_substitutes_a_later_arrival_or_older_rate() {
    assert!(matches!(History::new(TRADE, 0), Err(Error::Capacity)));
    assert!(matches!(
        History::new(TRADE, usize::MAX),
        Err(Error::Capacity)
    ));
    let mut h = History::new(TRADE, 2).unwrap();
    let a = observation(10, 1, 1);
    let b = observation(20, 2, 2);
    h.observe(TRADE, a).unwrap();
    h.observe(TRADE, b).unwrap();
    let old = h.select(TRADE, as_of(20, 2), THROUGH).unwrap();
    assert_eq!(h.observe(TRADE, observation(30, 3, 3)).unwrap(), Some(a));
    let late = observation(5, 4, 4);
    assert_eq!(h.observe(TRADE, late).unwrap(), Some(late));
    assert_eq!(h.select(TRADE, as_of(20, 2), THROUGH).unwrap(), old);
    assert_eq!(h.select(TRADE, as_of(20, 1), THROUGH), Err(Error::Evicted));
    assert_eq!(h.observe(TRADE, observation(20, 5, 5)).unwrap(), Some(b));
    assert_eq!(h.select(TRADE, as_of(20, 2), THROUGH), Err(Error::Evicted));
    assert_eq!(
        h.select(TRADE, as_of(20, 5), THROUGH).unwrap().price(),
        5.into()
    );
}

#[test]
fn source_revision_timestamp_and_terms_are_bound() {
    let mut h = History::new(TRADE, 1).unwrap();
    let row = observation(100, 10, 7);
    let d = as_of(150, 20);
    assert_eq!(
        h.observe(
            TRADE,
            Observation {
                event: Stamp {
                    ns: 100,
                    precision: Precision::Millis
                },
                ..row
            }
        ),
        Err(Error::InvalidTime)
    );
    assert_eq!(
        h.observe(TRADE, observation(-1, 10, 7)),
        Err(Error::InvalidTime)
    );
    assert_eq!(
        h.observe(TRADE, observation(1, 10, 0)),
        Err(Error::InvalidPrice)
    );
    assert_eq!(
        h.observe(TRADE, observation(1, 10, -1)),
        Err(Error::InvalidPrice)
    );
    h.observe(TRADE, row).unwrap();
    let selected = Reference {
        source: TRADE,
        policy: THROUGH,
        selected: h.select(TRADE, d, THROUGH).unwrap(),
    };
    for other in [
        Source {
            stream: "elsewhere",
            ..TRADE
        },
        Source {
            kind: Kind::Mark,
            ..TRADE
        },
        Source {
            basis: Basis::Service,
            ..TRADE
        },
        Source {
            precision: Precision::Micros,
            ..TRADE
        },
    ] {
        assert_eq!(h.select(other, d, THROUGH), Err(Error::Identity));
        assert_eq!(h.observe(other, row), Err(Error::Identity));
    }
    for i in [
        Instrument {
            quote: "USD",
            ..BTC
        },
        Instrument { revision: 4, ..BTC },
        Instrument {
            exchange: Exchange::Bybit,
            ..BTC
        },
        Instrument {
            symbol: "ETHUSDT",
            ..BTC
        },
        Instrument {
            market: Market::Inverse,
            ..BTC
        },
    ] {
        assert_eq!(
            h.select(
                Source {
                    instrument: i,
                    ..TRADE
                },
                d,
                THROUGH
            ),
            Err(Error::Identity)
        );
        assert_eq!(
            i.reference(1.into(), Base, Quote, selected, d, &decimal()),
            Err(Error::Identity)
        );
    }
    assert_eq!(
        BTC.reference(1.into(), Base, Quote, selected, as_of(150, 19), &decimal()),
        Err(Error::Identity)
    );
}

fn leg(source: Source<'static>, price: Decimal, direction: Direction, d: Decision) -> Leg<'static> {
    let mut h = History::new(source, 1).unwrap();
    h.observe(
        source,
        Observation {
            price: Some(price),
            ..observation(100, 101, 1)
        },
    )
    .unwrap();
    Leg {
        reference: Reference {
            source,
            policy: BEFORE,
            selected: h.select(source, d, BEFORE).unwrap(),
        },
        direction,
    }
}

#[test]
fn shared_conversion_cases_keep_every_leg_and_fail_closed() {
    let d = as_of(200, 200);
    let eth = Source {
        instrument: Instrument {
            symbol: "ETHBTC",
            base: "ETH",
            quote: "BTC",
            ..BTC
        },
        stream: "ETHBTC.trades",
        ..TRADE
    };
    let one = leg(eth, Decimal::new(5, 2), Direction::Direct, d);
    let two = leg(TRADE, 60000.into(), Direction::Direct, d);
    let exact = path(1.into(), "ETH", "USDT", d, [one, two], &decimal()).unwrap();
    assert_eq!(exact.value, 3000.into());
    assert_eq!(exact.legs[0].reference.selected.source(), eth);
    assert_eq!(exact.legs[1].reference.selected.source(), TRADE);
    assert_eq!(exact.legs[1].reference.selected.available(), known(101));
    let inverse = leg(TRADE, 2.into(), Direction::Inverse, d);
    assert_eq!(
        path(1.into(), "USDT", "BTC", d, [inverse], &decimal())
            .unwrap()
            .value,
        Decimal::new(5, 1)
    );
    assert_eq!(
        path(1.into(), "ETH", "USDT", d, [one, inverse], &decimal()),
        Err(Error::Path(1))
    );
    assert_eq!(
        path(1.into(), "BTC", "BTC", d, [two, inverse], &decimal()),
        Err(Error::Path(1))
    );
    let outdated = leg(TRADE, 60000.into(), Direction::Direct, as_of(199, 200));
    assert_eq!(
        path(1.into(), "ETH", "USDT", d, [one, outdated], &decimal()),
        Err(Error::Path(1))
    );
    assert_eq!(
        path(1.into(), "BTC", "BTC", d, [], &decimal())
            .unwrap()
            .value,
        1.into()
    );
    assert_eq!(
        path(1.into(), "BTC", "USDT", d, [], &decimal()),
        Err(Error::Path(0))
    );
}

#[test]
fn intermediate_reciprocals_are_never_rounded() {
    let d = as_of(200, 200);
    let eth = Source {
        instrument: Instrument {
            symbol: "ETHBTC",
            base: "ETH",
            quote: "BTC",
            ..BTC
        },
        stream: "ETHBTC.trades",
        ..TRADE
    };
    let inverse = leg(eth, 3.into(), Direction::Inverse, d);
    assert_eq!(
        path(1.into(), "BTC", "ETH", d, [inverse], &decimal()),
        Err(Error::Inexact)
    );
    let usd = Source {
        instrument: Instrument {
            symbol: "ETHUSD",
            base: "ETH",
            quote: "USD",
            ..BTC
        },
        stream: "ETHUSD.trades",
        ..TRADE
    };
    let direct = leg(usd, 6.into(), Direction::Direct, d);
    assert_eq!(
        path(1.into(), "BTC", "USD", d, [inverse, direct], &decimal())
            .unwrap()
            .value,
        2.into()
    );
}

#[test]
fn same_decision_still_requires_current_revision_source_and_policy() {
    let d = as_of(200, 200);
    let direct = leg(TRADE, 7.into(), Direction::Direct, d);
    for changed in [
        Reference {
            source: Source {
                instrument: Instrument { revision: 4, ..BTC },
                ..TRADE
            },
            ..direct.reference
        },
        Reference {
            source: Source {
                kind: Kind::Index,
                ..TRADE
            },
            ..direct.reference
        },
        Reference {
            source: Source {
                stream: "alternate",
                ..TRADE
            },
            ..direct.reference
        },
        Reference {
            policy: Policy {
                max_age_ns: 99,
                ..BEFORE
            },
            ..direct.reference
        },
    ] {
        let old = Leg {
            reference: changed,
            ..direct
        };
        assert_eq!(
            path(1.into(), "BTC", "USDT", d, [old], &decimal()),
            Err(Error::Path(0))
        );
        assert_eq!(
            BTC.reference(1.into(), Base, Quote, changed, d, &decimal()),
            Err(Error::Identity)
        );
    }
    assert_eq!(
        BTC.execution(1.into(), Contracts, Contracts, 7.into(), at(10), &decimal()),
        Err(Error::InvalidTerms)
    );
    assert_eq!(
        marketforge_conversion::convert(1.into(), Native, Native, None, None).unwrap(),
        "1e-0"
    );
}

#[test]
fn bounded_selection_matches_visible_prefix_of_arrival_log() {
    // All cutoffs of a non-monotone stream, including repeated event times.
    let log: Vec<_> = [9, 2, 4, 8, 2, 3, 7, 5, 7, 2, 5, 9]
        .into_iter()
        .enumerate()
        .map(|(index, event)| observation(event, index as u64 + 1, index as i64 + 1))
        .collect();
    for capacity in 1..=log.len() {
        let mut h = History::new(TRADE, capacity).unwrap();
        let mut lost = Vec::new();
        for row in &log {
            lost.extend(h.observe(TRADE, *row).unwrap());
        }
        for knowledge in (0..=log.len()).rev() {
            for event in 0..=10 {
                for policy in [THROUGH, BEFORE] {
                    let d = as_of(event, knowledge as u64);
                    let expected = log[..knowledge]
                        .iter()
                        .filter(|o| {
                            o.event.ns < event || (o.event.ns == event && policy == THROUGH)
                        })
                        .max_by_key(|o| o.event.ns);
                    let actual = h.select(TRADE, d, policy);
                    match expected {
                        Some(row) if lost.contains(row) => assert_eq!(actual, Err(Error::Evicted)),
                        Some(row) => assert_eq!(Some(actual.unwrap().price()), row.price),
                        None if knowledge == 0 => assert_eq!(actual, Err(Error::Missing)),
                        None => assert!(matches!(actual, Err(Error::Future | Error::Evicted))),
                    }
                }
            }
        }
    }
}

#[test]
fn pairs_and_identity_paths_require_canonical_currency_codes() {
    let d = as_of(3, 5);
    for code in ["", "BTC ", " BTC", "btc", "B-TC", "ＢTC"] {
        for pair in [
            Instrument { base: code, ..BTC },
            Instrument { quote: code, ..BTC },
        ] {
            assert_eq!(
                pair.execution(1.into(), Base, Quote, 2.into(), d.event, &decimal()),
                Err(Error::InvalidTerms)
            );
        }
        assert_eq!(
            path(1.into(), code, code, d, [], &decimal()),
            Err(Error::Path(0))
        );
    }
    let valid = Instrument {
        base: "1INCH",
        symbol: "1INCHUSDT",
        ..BTC
    };
    assert_eq!(
        valid
            .execution(1.into(), Base, Quote, 2.into(), d.event, &decimal())
            .unwrap()
            .value,
        Decimal::TWO
    );
    assert_eq!(
        path(1.into(), "1INCH", "1INCH", d, [], &decimal())
            .unwrap()
            .value,
        Decimal::ONE
    );
}
