#![cfg(feature = "orders")]
use marketforge_auth::{Budget, Error, orders::*};
use marketforge_conversion::Contract;
use marketforge_execution::*;
use marketforge_numerical::{Decimal, DecimalDecoder, Domain::*};
use marketforge_sdk::{
    execution::{Environment::*, *},
    numerical::Denomination::*,
};
use tokio::time::{Duration, advance};

fn terms(environment: Environment, symbol: &'static str) -> Terms<'static> {
    Terms {
        instrument: Instrument {
            account: Account {
                environment,
                id: "A",
            },
            category: Category::Spot,
            symbol,
            revision: 7,
        },
        mode: if environment == OkxDemo {
            AccountMode::OkxFutures
        } else {
            AccountMode::BybitUnified
        },
        base: "BTC",
        quote: "USDT",
        tick: Decimal::new(5, 2),
        lot: Decimal::new(1, 3),
        product: Product::Spot {
            quote_step: Decimal::new(1, 2),
        },
    }
}

fn binding(t: Terms<'static>) -> Binding<'static, DecimalDecoder, DecimalDecoder> {
    Binding::new(
        t,
        DecimalDecoder::new(NonNegative),
        DecimalDecoder::new(Signed),
    )
    .unwrap()
}

fn cancel(instrument: Instrument<'static>, id: &'static str) -> Action<'static> {
    Action::Cancel {
        instrument,
        target: Target::Client(id),
    }
}

#[test]
fn metadata_and_target_checks_precede_reservation() {
    let t = terms(OkxDemo, "BTC-USDT");
    let b = binding(t);
    let i = t.instrument;
    let stale = Instrument { revision: 6, ..i };
    let other = Instrument {
        symbol: "ETH-USDT",
        ..i
    };
    let a = cancel(i, "client1");
    for map in [
        vec![],
        vec![(i, 0)],
        vec![(stale, 7)],
        vec![(i, 7), (other, 7)],
        vec![(i, 7), (i, 8)],
    ] {
        assert!(matches!(
            Prepared::new(&b, Route::WebSocket(&map), false, &[a]),
            Err(Error::InvalidRequest)
        ));
    }
    for actions in [
        vec![cancel(stale, "client1")],
        vec![a, a],
        vec![
            a,
            Action::Cancel {
                instrument: i,
                target: Target::Venue("42"),
            },
        ],
        vec![Action::Cancel {
            instrument: i,
            target: Target::Venue("client1"),
        }],
        vec![cancel(i, "")],
        vec![cancel(i, "x\",\"sz\":1")],
    ] {
        assert!(Prepared::new(&b, Route::Rest, true, &actions).is_err());
    }
    let ws = Prepared::new(&b, Route::WebSocket(&[(i, 123)]), false, &[a]).unwrap();
    let initial = ws.unresolved();
    assert_eq!(initial.items.len(), 1);
    assert_eq!(initial.items[0].outcome, Outcome::Unresolved);
    assert!(initial.code.is_none() && initial.items[0].code.is_none());
    assert_eq!(ws.bytes(), br#"[{"clOrdId":"client1","instIdCode":123}]"#);
    let rest = Prepared::new(&b, Route::Rest, false, &[a]).unwrap();
    assert_eq!(
        rest.bytes(),
        br#"{"clOrdId":"client1","instId":"BTC-USDT"}"#
    );
}

#[test]
fn amendment_size_is_native_nonzero_and_distinct_from_omission() {
    let t = terms(OkxDemo, "BTC-USDT");
    let b = binding(t);
    let amend = |price, size| Action::Amend {
        instrument: t.instrument,
        target: Target::Venue("123"),
        price,
        size,
        amendment_id: Some("r1"),
        cancel_on_fail: false,
    };
    for a in [
        amend(None, None),
        amend(Some("10.03"), None),
        amend(
            None,
            Some(Quantity {
                value: "0",
                unit: Base,
            }),
        ),
        amend(
            None,
            Some(Quantity {
                value: "2",
                unit: Quote,
            }),
        ),
    ] {
        assert!(Prepared::new(&b, Route::Rest, false, &[a]).is_err());
    }
    let p = Prepared::new(&b, Route::Rest, false, &[amend(Some("10.05"), None)]).unwrap();
    assert_eq!(
        p.bytes(),
        br#"{"cxlOnFail":false,"instId":"BTC-USDT","newPx":"10.05","ordId":"123","reqId":"r1"}"#
    );
}

fn cancellations(t: Terms<'static>, batch: bool, ws: bool, pair: bool) -> Prepared<'static> {
    let i = t.instrument;
    let actions = [cancel(i, "A"), cancel(i, "B")];
    let codes = [(i, 101)];
    let route = if ws {
        Route::WebSocket(if i.account.environment == OkxDemo {
            &codes
        } else {
            &[]
        })
    } else {
        Route::Rest
    };
    Prepared::new(
        &binding(t),
        route,
        batch,
        &actions[..if pair { 2 } else { 1 }],
    )
    .unwrap()
}

#[tokio::test(start_paused = true)]
async fn shared_windows_count_items_and_route_single_item_batches_to_single_limits() {
    let mut budget = Budget::default();
    let t = terms(OkxDemo, "BTC-USDT");
    let single = cancellations(t, false, false, false);
    let one = cancellations(t, true, true, false);
    for _ in 0..59 {
        budget.reserve_order(&single).unwrap();
    }
    budget.reserve_order(&one).unwrap();
    assert_eq!(budget.reserve_order(&single), Err(Error::Quota));
    let pair = cancellations(t, true, true, true);
    for _ in 0..150 {
        budget.reserve_order(&pair).unwrap();
    }
    assert_eq!(
        budget.reserve_order(&cancellations(t, true, false, true)),
        Err(Error::Quota)
    );
    let mut other = t;
    other.instrument.symbol = "BTC-USDC";
    other.quote = "USDC";
    budget
        .reserve_order(&cancellations(other, false, false, false))
        .unwrap();
    let amend = Action::Amend {
        instrument: t.instrument,
        target: Target::Venue("1"),
        price: Some("1"),
        size: None,
        amendment_id: None,
        cancel_on_fail: false,
    };
    budget
        .reserve_order(&Prepared::new(&binding(t), Route::Rest, false, &[amend]).unwrap())
        .unwrap();
    advance(Duration::from_millis(1999)).await;
    assert_eq!(budget.reserve_order(&one), Err(Error::Quota));
    advance(Duration::from_millis(1)).await;
    budget.reserve_order(&single).unwrap();
    budget.reserve_order(&pair).unwrap();
}

#[tokio::test(start_paused = true)]
async fn option_strikes_share_family_and_bybit_spot_uses_one_second() {
    let mut budget = Budget::default();
    let mut t = terms(OkxDemo, "BTC-USD-300101-50000-C");
    t.instrument.category = Category::Option;
    t.quote = "USD";
    t.product = Product::Option {
        settlement: Settlement {
            asset: "BTC",
            multiplier: Contract {
                amount: Decimal::new(1, 2),
                unit: Base,
            },
        },
        expiry_ms: 1_900_000_000_000,
        strike: Decimal::from(50000),
        right: Right::Call,
    };
    let first = cancellations(t, false, false, false);
    for _ in 0..60 {
        budget.reserve_order(&first).unwrap();
    }
    t.instrument.symbol = "BTC-USD-300101-60000-C";
    if let Product::Option { strike, .. } = &mut t.product {
        *strike = Decimal::from(60000);
    }
    assert_eq!(
        budget.reserve_order(&cancellations(t, false, false, false)),
        Err(Error::Quota)
    );
    let spot = terms(BybitTestnet, "BTCUSDT");
    let request = cancellations(spot, false, false, false);
    for _ in 0..20 {
        budget.reserve_order(&request).unwrap();
    }
    assert_eq!(
        budget.reserve_order(&cancellations(spot, false, true, false)),
        Err(Error::Quota)
    );
    advance(Duration::from_secs(1)).await;
    budget.reserve_order(&request).unwrap();
}

#[test]
fn explicit_spot_market_units_are_carried_to_native_fields() {
    for env in [BybitDemo, BybitTestnet, OkxDemo] {
        let t = terms(
            env,
            if env == OkxDemo {
                "BTC-USDT"
            } else {
                "BTCUSDT"
            },
        );
        let b = binding(t);
        for unit in [Base, Quote, Contracts] {
            let quantity = Quantity { value: "10", unit };
            let action = if env == OkxDemo {
                Action::Okx(OkxIntent {
                    instrument: t.instrument,
                    trade_mode: TradeMode::Cash,
                    side: Side::Buy,
                    pricing: Pricing::Market,
                    quantity,
                    client_order_id: Some("c1"),
                    reduce_only: false,
                    ban_amend: true,
                })
            } else {
                Action::Bybit(BybitIntent {
                    instrument: t.instrument,
                    order_link_id: Some("c1"),
                    side: Side::Buy,
                    pricing: Pricing::Market,
                    quantity,
                    reduce_only: false,
                })
            };
            let p = Prepared::new(&b, Route::Rest, false, &[action]);
            if unit == Contracts {
                assert!(p.is_err());
                continue;
            }
            let row: serde_json::Value = serde_json::from_slice(p.unwrap().bytes()).unwrap();
            if env == OkxDemo {
                assert_eq!(
                    row["tgtCcy"],
                    if unit == Base {
                        "base_ccy"
                    } else {
                        "quote_ccy"
                    }
                );
                assert_eq!(row["banAmend"], true);
            } else {
                assert_eq!(
                    row["marketUnit"],
                    if unit == Base {
                        "baseCoin"
                    } else {
                        "quoteCoin"
                    }
                );
            }
        }
    }
}

#[test]
fn inverse_limit_rejects_base_and_preserves_contract_or_quote_size() {
    for env in [BybitDemo, BybitTestnet, OkxDemo] {
        let okx = env == OkxDemo;
        let mut t = terms(env, if okx { "BTC-USD-SWAP" } else { "BTCUSD" });
        t.instrument.category = Category::Inverse;
        t.quote = "USD";
        t.lot = Decimal::ONE;
        t.product = Product::Perpetual(Settlement {
            asset: "BTC",
            multiplier: Contract {
                amount: Decimal::from(if okx { 100 } else { 1 }),
                unit: Quote,
            },
        });
        let b = binding(t);
        for unit in [Quote, Base, Contracts] {
            let quantity = Quantity { unit, value: "2" };
            let pricing = Pricing::Limit {
                price: "100.10",
                policy: LimitPolicy::PostOnly,
            };
            let action = if okx {
                Action::Okx(OkxIntent {
                    instrument: t.instrument,
                    client_order_id: Some("D1"),
                    side: Side::Sell,
                    trade_mode: TradeMode::Cross,
                    pricing,
                    quantity,
                    reduce_only: true,
                    ban_amend: false,
                })
            } else {
                Action::Bybit(BybitIntent {
                    instrument: t.instrument,
                    order_link_id: Some("D1"),
                    side: Side::Sell,
                    pricing,
                    quantity,
                    reduce_only: true,
                })
            };
            let request = Prepared::new(&b, Route::Rest, false, &[action]);
            if unit != if okx { Contracts } else { Quote } {
                assert!(matches!(request, Err(Error::InvalidRequest)));
                continue;
            }
            let request = request.unwrap();
            let order: serde_json::Value = serde_json::from_slice(request.bytes()).unwrap();
            assert_eq!(order["reduceOnly"], true);
            if okx {
                assert_eq!(order["ordType"], "post_only");
                assert_eq!(order["tdMode"], "cross");
                assert_eq!(order["sz"], "2");
            } else {
                assert_eq!(order["category"], "inverse");
                assert_eq!(order["timeInForce"], "PostOnly");
                assert_eq!(order["qty"], "2");
            }
        }
    }
}

#[tokio::test(start_paused = true)]
async fn bybit_batch_costs_distinguish_option_requests_and_spot_items() {
    let mut budget = Budget::default();
    let mut options = terms(BybitTestnet, "BTC-30DEC30-50000-C");
    options.instrument.category = Category::Option;
    options.quote = "USD";
    options.product = Product::Option {
        settlement: Settlement {
            asset: "USDT",
            multiplier: Contract {
                amount: Decimal::ONE,
                unit: Base,
            },
        },
        expiry_ms: 1_900_000_000_000,
        strike: Decimal::from(50000),
        right: Right::Call,
    };
    let actions = ["A", "B", "C", "D", "E", "F"].map(|id| cancel(options.instrument, id));
    let b = binding(options);
    assert!(Prepared::new(&b, Route::Rest, true, &actions).is_err());
    let five = Prepared::new(&b, Route::Rest, true, &actions[..5]).unwrap();
    let spot = terms(BybitTestnet, "BTCUSDT");
    let pair = cancellations(spot, true, false, true);
    for _ in 0..10 {
        budget.reserve_order(&five).unwrap();
        budget.reserve_order(&pair).unwrap();
    }
    for t in [spot, options] {
        assert_eq!(
            budget.reserve_order(&cancellations(t, true, true, true)),
            Err(Error::Quota)
        );
        budget
            .reserve_order(&cancellations(t, false, true, false))
            .unwrap();
    }
}
