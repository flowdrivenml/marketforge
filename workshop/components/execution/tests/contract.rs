use marketforge_conversion::Contract;
use marketforge_execution::*;
use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain::*, Error as Numeric, FixedPointDecoder, IntegerTickDecoder,
};
use marketforge_sdk::execution::{Environment::*, *};
use marketforge_sdk::numerical::{Denomination, Denomination::*};

const ENVIRONMENTS: [Environment; 3] = [BybitDemo, BybitTestnet, OkxDemo];

fn quantity(value: &str, unit: Denomination) -> Quantity<&str> {
    Quantity { value, unit }
}

fn spot(env: Environment) -> Terms<'static> {
    Terms {
        instrument: Instrument {
            account: Account {
                environment: env,
                id: "A",
            },
            category: Category::Spot,
            symbol: if env == OkxDemo {
                "BTC-USDT"
            } else {
                "BTCUSDT"
            },
            revision: 7,
        },
        mode: if env == OkxDemo {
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

fn contract(env: Environment, inverse: bool, expiry: bool) -> Terms<'static> {
    let mut terms = spot(env);
    terms.instrument.category = if inverse {
        Category::Inverse
    } else {
        Category::Linear
    };
    terms.instrument.symbol = match (inverse, expiry) {
        (true, true) => "INVERSE-EXPIRY",
        (false, true) => "LINEAR-EXPIRY",
        (true, false) => "INVERSE-PERP",
        (false, false) => "LINEAR-PERP",
    };
    if inverse {
        terms.quote = "USD";
    }
    let settlement = Settlement {
        asset: if inverse { "BTC" } else { "USDT" },
        multiplier: Contract {
            amount: if env == OkxDemo && inverse {
                Decimal::from(100)
            } else {
                Decimal::ONE
            },
            unit: if inverse { Quote } else { Base },
        },
    };
    terms.lot = Decimal::ONE;
    terms.product = if expiry {
        Product::Future {
            settlement,
            expiry_ms: 1_900_000_000_000,
        }
    } else {
        Product::Perpetual(settlement)
    };
    terms
}

fn option(env: Environment) -> Terms<'static> {
    let mut terms = spot(env);
    terms.instrument.category = Category::Option;
    terms.instrument.symbol = "CALL-50000";
    terms.quote = "USD";
    terms.product = Product::Option {
        settlement: Settlement {
            asset: if env == OkxDemo { "BTC" } else { "USDT" },
            multiplier: Contract {
                amount: Decimal::new(1, 2),
                unit: Base,
            },
        },
        expiry_ms: 1_900_000_000_000,
        strike: Decimal::from(50000),
        right: Right::Call,
    };
    terms
}

fn bybit(
    terms: Terms<'static>,
    unit: Denomination,
) -> BybitIntent<'static, &'static str, &'static str> {
    BybitIntent {
        instrument: terms.instrument,
        order_link_id: Some("link-1"),
        side: Side::Buy,
        pricing: Pricing::Limit {
            price: "20.15",
            policy: LimitPolicy::GoodTillCancelled,
        },
        quantity: quantity("2", unit),
        reduce_only: false,
    }
}

fn okx(
    terms: Terms<'static>,
    unit: Denomination,
) -> OkxIntent<'static, &'static str, &'static str> {
    OkxIntent {
        instrument: terms.instrument,
        client_order_id: Some("link1"),
        side: Side::Buy,
        trade_mode: if matches!(terms.product, Product::Spot { .. }) {
            TradeMode::Cash
        } else {
            TradeMode::Cross
        },
        pricing: Pricing::Limit {
            price: "20.15",
            policy: LimitPolicy::PostOnly,
        },
        quantity: quantity("2", unit),
        reduce_only: false,
        ban_amend: false,
    }
}

fn exact(terms: Terms<'static>) -> Binding<'static, DecimalDecoder, DecimalDecoder> {
    Binding::new(
        terms,
        DecimalDecoder::new(NonNegative),
        DecimalDecoder::new(Signed),
    )
    .unwrap()
}

// G02.1 Every category and its own native size, independent of price or fee units.
fn category(terms: Terms<'static>, unit: Denomination) {
    let binding = exact(terms);
    let output = if terms.instrument.account.environment == OkxDemo {
        let v = binding.validate(okx(terms, unit)).unwrap();
        assert_eq!(
            binding.validate(bybit(terms, unit)),
            Err(Error::Unsupported)
        );
        (v.pricing, v.quantity)
    } else {
        let v = binding.validate(bybit(terms, unit)).unwrap();
        assert_eq!(binding.validate(okx(terms, unit)), Err(Error::Unsupported));
        (v.pricing, v.quantity)
    };
    let Pricing::Limit { price, .. } = output.0 else {
        panic!()
    };
    assert_eq!(price, Decimal::new(2015, 2));
    assert_eq!(
        output.1,
        Quantity {
            value: Decimal::from(2),
            unit
        }
    );
    assert_eq!(binding.terms(), terms);
}

#[test]
fn product_matrix() {
    for env in ENVIRONMENTS {
        category(spot(env), Base);
        category(option(env), if env == OkxDemo { Contracts } else { Base });
        for expiry in [false, true] {
            category(
                contract(env, false, expiry),
                if env == OkxDemo { Contracts } else { Base },
            );
            category(
                contract(env, true, expiry),
                if env == OkxDemo { Contracts } else { Quote },
            );
        }
    }
}

#[test]
fn spot_sizing_and_venue_limits() {
    for env in ENVIRONMENTS {
        let terms = spot(env);
        let b = exact(terms);
        for unit in [Base, Quote] {
            for side in [Side::Buy, Side::Sell] {
                if env == OkxDemo {
                    let i = OkxIntent {
                        side,
                        pricing: Pricing::Market,
                        ban_amend: true,
                        ..okx(terms, unit)
                    };
                    assert_eq!(b.validate(i).unwrap().quantity.unit, unit);
                    assert_eq!(
                        b.validate(OkxIntent {
                            client_order_id: Some("bad-id"),
                            ..i
                        }),
                        Err(Error::Identity)
                    );
                    assert_eq!(
                        b.validate(OkxIntent {
                            reduce_only: true,
                            ..i
                        }),
                        Err(Error::Unsupported)
                    );
                } else {
                    let i = BybitIntent {
                        side,
                        pricing: Pricing::Market,
                        ..bybit(terms, unit)
                    };
                    assert_eq!(b.validate(i).unwrap().quantity.unit, unit);
                    assert_eq!(
                        b.validate(BybitIntent {
                            order_link_id: Some("37characters01234567890123456789012345"),
                            ..i
                        }),
                        Err(Error::Identity)
                    );
                    assert_eq!(
                        b.validate(BybitIntent {
                            reduce_only: true,
                            ..i
                        }),
                        Err(Error::Unsupported)
                    );
                }
            }
        }
        if env == OkxDemo {
            assert_eq!(b.validate(okx(terms, Quote)), Err(Error::Unit));
            assert_eq!(
                b.validate(OkxIntent {
                    ban_amend: true,
                    ..okx(terms, Base)
                }),
                Err(Error::Unsupported)
            );
        } else {
            assert_eq!(b.validate(bybit(terms, Quote)), Err(Error::Unit));
            assert_eq!(
                b.validate(BybitIntent {
                    quantity: quantity("1.001", Quote),
                    pricing: Pricing::Market,
                    ..bybit(terms, Base)
                }),
                Err(Error::Numeric(Numeric::Inexact))
            );
        }
    }
}

#[test]
fn option_and_account_constraints() {
    for env in [BybitDemo, BybitTestnet] {
        let terms = option(env);
        let i = bybit(terms, Base);
        assert_eq!(
            exact(terms).validate(BybitIntent {
                order_link_id: None,
                ..i
            }),
            Err(Error::Unsupported)
        );
    }
    let mut terms = option(OkxDemo);
    let i = okx(terms, Contracts);
    assert_eq!(
        exact(terms).validate(OkxIntent {
            pricing: Pricing::Market,
            ..i
        }),
        Err(Error::Unsupported)
    );
    assert_eq!(
        exact(terms).validate(OkxIntent {
            reduce_only: true,
            ..i
        }),
        Err(Error::Unsupported)
    );
    terms.mode = AccountMode::OkxSpot;
    let cash = OkxIntent {
        trade_mode: TradeMode::Cash,
        ..i
    };
    assert!(exact(terms).validate(cash).is_ok());
    assert_eq!(
        exact(terms).validate(OkxIntent {
            side: Side::Sell,
            ..cash
        }),
        Err(Error::Unsupported)
    );
    let mut swap = contract(OkxDemo, true, false);
    let hedge = OkxIntent {
        reduce_only: true,
        ..okx(swap, Contracts)
    };
    for mode in [AccountMode::OkxFutures, AccountMode::OkxMultiCurrency] {
        swap.mode = mode;
        assert!(exact(swap).validate(hedge).is_ok());
    }
    swap.mode = AccountMode::OkxPortfolio;
    assert_eq!(exact(swap).validate(hedge), Err(Error::Unsupported));
    swap.mode = AccountMode::OkxSpot;
    assert_eq!(Binding::new(swap, (), ()).unwrap_err(), Error::Unsupported);
}

#[test]
fn terms_and_identity_are_binding() {
    let mut terms = contract(BybitDemo, true, false);
    let binding = exact(terms);
    assert_eq!(binding.validate(bybit(terms, Contracts)), Err(Error::Unit));
    for id in [
        Instrument {
            category: Category::Spot,
            ..terms.instrument
        },
        Instrument {
            revision: 8,
            ..terms.instrument
        },
        Instrument {
            symbol: "OTHER",
            ..terms.instrument
        },
        Instrument {
            account: Account {
                id: "B",
                ..terms.instrument.account
            },
            ..terms.instrument
        },
        Instrument {
            account: Account {
                environment: BybitTestnet,
                ..terms.instrument.account
            },
            ..terms.instrument
        },
    ] {
        assert_eq!(
            binding.validate(BybitIntent {
                instrument: id,
                ..bybit(terms, Quote)
            }),
            Err(Error::Identity)
        );
    }
    terms.quote = "USDT";
    assert_eq!(Binding::new(terms, (), ()).unwrap_err(), Error::Terms);
    let mut option = option(OkxDemo);
    let Product::Option { ref mut strike, .. } = option.product else {
        panic!()
    };
    *strike = Decimal::ZERO;
    assert_eq!(Binding::new(option, (), ()).unwrap_err(), Error::Terms);
    assert_eq!(
        Binding::new(
            Terms {
                mode: AccountMode::BybitUnified,
                ..spot(OkxDemo)
            },
            (),
            ()
        )
        .unwrap_err(),
        Error::Unsupported
    );
}

// G02.2 Independent exact storage and grid validation. Native fee signs survive.
#[test]
fn fills_and_repeated_reports() {
    for env in ENVIRONMENTS {
        let terms = spot(env);
        let b = Binding::new(
            terms,
            IntegerTickDecoder::new(Some(terms.tick), NonNegative).unwrap(),
            FixedPointDecoder::new(3, NonNegative).unwrap(),
        )
        .unwrap();
        let money = FixedPointDecoder::new(5, Signed).unwrap();
        let order = Order {
            instrument: terms.instrument,
            order_id: "00051",
            client_id: Some("X"),
        };
        let native = Fill {
            order,
            execution_id: "0014",
            time_ms: 1740000000000,
            side: Side::Buy,
            price: "21.35",
            incremental: quantity("0.375", Base),
            fee: Some(Fee {
                asset: "USDT",
                amount: if env == OkxDemo {
                    "-0.00013"
                } else {
                    "0.00013"
                },
            }),
        };
        for asset in ["usd", "USD ", "A-B", "€"] {
            let fee = Some(Fee { asset, amount: "1" });
            assert_eq!(
                b.fill(Fill { fee, ..native }, asset, &money),
                Err(Error::Currency)
            );
        }
        let fill = b.fill(native, "USDT", &money).unwrap();
        assert_eq!(fill.price.ticks(), 427);
        assert_eq!(fill.incremental.value.units(), 375);
        assert_eq!(
            fill.fee.unwrap().amount.units(),
            if env == OkxDemo { -13 } else { 13 }
        );
        assert_eq!(fill.execution_id, "0014");
        assert_eq!(fill.order.order_id, "00051");
        assert_eq!(b.fill(native, "BTC", &money), Err(Error::Currency));
        assert_eq!(
            b.fill(
                Fill {
                    execution_id: "",
                    ..native
                },
                "USDT",
                &money
            ),
            Err(Error::Identity)
        );
        assert_eq!(
            b.fill(
                Fill {
                    incremental: quantity("0", Base),
                    ..native
                },
                "USDT",
                &money
            ),
            Err(Error::NonPositive)
        );
        assert_eq!(
            b.fill(
                Fill {
                    incremental: quantity("10", Quote),
                    ..native
                },
                "USDT",
                &money
            ),
            Err(Error::Unit)
        );
        let next = Fill {
            execution_id: "0015",
            incremental: quantity("0.625", Base),
            fee: None,
            ..native
        };
        let last = b.fill(next, "USDT", &money).unwrap();
        assert_eq!(last.incremental.value.units(), 625);
        assert_eq!(last.fee, None);
        let partial = Report {
            order,
            time_ms: 1740000000001,
            status: Status::PartiallyFilled,
            cumulative: quantity("0.375", Base),
            reason: None,
        };
        let done = Report {
            time_ms: 1740000000002,
            status: Status::Filled,
            cumulative: quantity("1", Base),
            ..partial
        };
        let frame = Message {
            id: Some("A"),
            time_ms: Some(1740000000003),
            rows: &[partial, done, done],
        };
        let totals: Vec<_> = frame
            .rows
            .iter()
            .map(|r| b.report(*r).unwrap().cumulative.value.units())
            .collect();
        assert_eq!(totals, [375, 1000, 1000]);
        assert_eq!(
            b.report(Report {
                status: Status::Rejected,
                ..partial
            }),
            Err(Error::Status)
        );
    }
}

#[test]
fn precision_and_overflow_fail_closed() {
    let terms = spot(BybitDemo);
    let b = Binding::new(
        terms,
        FixedPointDecoder::new(1, Signed).unwrap(),
        DecimalDecoder::new(Signed),
    )
    .unwrap();
    let input = bybit(terms, Base);
    assert_eq!(b.validate(input), Err(Error::Numeric(Numeric::Inexact)));
    for (price, error) in [
        ("20.17", Numeric::Inexact),
        ("9223372036854775808", Numeric::Overflow),
        ("-1", Numeric::Negative),
    ] {
        assert_eq!(
            exact(terms).validate(BybitIntent {
                pricing: Pricing::Limit {
                    price,
                    policy: LimitPolicy::FillOrKill
                },
                ..input
            }),
            Err(Error::Numeric(error))
        );
    }
    assert_eq!(
        exact(terms).validate(BybitIntent {
            quantity: quantity("0", Base),
            ..input
        }),
        Err(Error::NonPositive)
    );
}

// G02.3 Request outcomes and account facts remain independent.
#[test]
fn mixed_envelope_and_fencing() {
    for environment in ENVIRONMENTS {
        let account = Account {
            environment,
            id: "A",
        };
        let expected = Request {
            account,
            generation: 7,
            id: "r1",
        };
        let okx = environment == OkxDemo;
        let timeout = if okx { "50004" } else { "170146" };
        let first = Item {
            time_ms: okx.then_some(1000),
            category: Category::Spot,
            symbol: "BTC",
            client_id: Some("001"),
            result: ItemResult::Acknowledged { order_id: "00005" },
        };
        let second = Item {
            time_ms: okx.then_some(1001),
            client_id: Some("002"),
            result: ItemResult::Rejected {
                code: if okx { "51008" } else { "170131" },
                reason: "insufficient",
            },
            ..first
        };
        let third = Item {
            time_ms: None,
            client_id: Some("003"),
            result: ItemResult::Unresolved {
                code: timeout,
                reason: "timeout",
            },
            ..first
        };
        let reply = Reply {
            request: expected,
            timing: if okx {
                ReplyTime::Okx {
                    in_us: Some(999_999),
                    out_us: Some(1_001_123),
                }
            } else {
                ReplyTime::Bybit {
                    time_ms: Some(1001),
                }
            },
            code: if environment == OkxDemo { "2" } else { "0" },
            items: &[first, second, third],
        };
        check_reply(expected, &reply).unwrap();
        assert_eq!(reply.items, [first, second, third]);
        if let ReplyTime::Okx { in_us, out_us } = reply.timing {
            assert_eq!((in_us, out_us), (Some(999_999), Some(1_001_123)));
            assert_eq!(
                [first, second, third].map(|i| i.time_ms),
                [Some(1000), Some(1001), None]
            );
        }
        for result in [
            ItemResult::Rejected {
                code: timeout,
                reason: "timeout",
            },
            ItemResult::Unresolved {
                code: "0",
                reason: "",
            },
        ] {
            let items = [Item { result, ..third }];
            assert_eq!(
                check_reply(
                    expected,
                    &Reply {
                        items: &items,
                        ..reply
                    }
                ),
                Err(Error::Status)
            );
        }
        assert_eq!(
            check_reply(
                expected,
                &Reply {
                    code: timeout,
                    ..reply
                }
            ),
            Err(Error::Status)
        );
        assert_eq!(
            check_reply(
                expected,
                &Reply {
                    timing: if okx {
                        ReplyTime::Bybit { time_ms: None }
                    } else {
                        ReplyTime::Okx {
                            in_us: None,
                            out_us: None,
                        }
                    },
                    ..reply
                }
            ),
            Err(Error::Identity)
        );
        for bad in [
            Request {
                generation: 8,
                ..expected
            },
            Request {
                id: "r2",
                ..expected
            },
            Request {
                account: Account { id: "B", ..account },
                ..expected
            },
        ] {
            assert_eq!(check_reply(bad, &reply), Err(Error::Identity));
        }
    }
}

#[test]
fn sparse_account_facts_and_signed_positions() {
    use Change::*;
    let d = DecimalDecoder::new(Signed);
    for env in ENVIRONMENTS {
        let terms = contract(env, false, true);
        let account = terms.instrument.account;
        let wallet = Balance {
            account,
            time_ms: 1,
            kind: Update::Delta,
            asset: "USDT",
            total: Absent,
            available: Value("0"),
        };
        let row = balance(account, "USDT", wallet, &d).unwrap();
        assert_eq!(
            (row.total, row.available, row.kind),
            (Absent, Value(Decimal::ZERO), Update::Delta)
        );
        assert_eq!(balance(account, "USDC", wallet, &d), Err(Error::Currency));
        let delta = Margin {
            account,
            time_ms: 2,
            kind: Update::Delta,
            asset: "USD",
            initial: Unchanged,
            maintenance: Value("1.234"),
        };
        for asset in ["usd", " USD", "A.B", "ü"] {
            assert_eq!(
                balance(account, asset, Balance { asset, ..wallet }, &d),
                Err(Error::Currency)
            );
            assert_eq!(
                margin(account, asset, Margin { asset, ..delta }, &d),
                Err(Error::Currency)
            );
        }
        let m = margin(account, "USD", delta, &d).unwrap();
        assert_eq!(
            (m.initial, m.maintenance),
            (Unchanged, Value(Decimal::new(1234, 3)))
        );
        let p = Position {
            instrument: terms.instrument,
            time_ms: 3,
            kind: Update::Snapshot,
            side: if env == OkxDemo {
                PositionSide::Net
            } else {
                PositionSide::Short
            },
            size: Value(if env == OkxDemo {
                quantity("-3", Contracts)
            } else {
                quantity("3", Base)
            }),
        };
        let row = exact(terms).position(p).unwrap();
        let Value(q) = row.size else { panic!() };
        assert_eq!(q.value, Decimal::from(if env == OkxDemo { -3 } else { 3 }));
        assert_eq!(
            exact(terms).position(Position {
                size: Value(quantity("1", Quote)),
                ..p
            }),
            Err(Error::Unit)
        );
        assert_eq!(
            exact(spot(env)).position(Position {
                instrument: spot(env).instrument,
                ..p
            }),
            Err(Error::Unsupported)
        );
    }
}

#[test]
fn option_settlement_and_derivative_units() {
    for env in ENVIRONMENTS {
        let mut bad = option(env);
        let Product::Option {
            ref mut settlement, ..
        } = bad.product
        else {
            panic!()
        };
        settlement.asset = if env == OkxDemo { "USD" } else { "BTC" };
        assert_eq!(Binding::new(bad, (), ()).unwrap_err(), Error::Terms);

        let terms = contract(env, false, false);
        let mut wrong = terms;
        wrong.instrument.category = Category::Inverse;
        assert_eq!(Binding::new(wrong, (), ()).unwrap_err(), Error::Terms);
        let order = Order {
            instrument: terms.instrument,
            order_id: "812",
            client_id: None,
        };
        let native = Fill {
            order,
            execution_id: "797",
            time_ms: 1740000000000,
            side: Side::Sell,
            price: "21.35",
            incremental: quantity("2", if env == OkxDemo { Contracts } else { Base }),
            fee: Some(Fee {
                asset: "USDT",
                amount: "0.001",
            }),
        };
        let amount = FixedPointDecoder::new(2, Signed).unwrap();
        let b = exact(terms);
        assert_eq!(
            b.fill(native, "USDT", &amount),
            Err(Error::Numeric(Numeric::Inexact))
        );
        let fill = b
            .fill(native, "USDT", &DecimalDecoder::new(Signed))
            .unwrap();
        assert_eq!(fill.incremental.value, Decimal::from(2));
        assert_eq!(fill.fee.unwrap().amount, Decimal::new(1, 3));
    }
}

#[test]
fn reject_malformed_reply_without_rewriting_items() {
    let request = Request {
        account: spot(OkxDemo).instrument.account,
        generation: 1,
        id: "Q1",
    };
    let item = Item {
        time_ms: None,
        category: Category::Spot,
        symbol: "BTC-USDT",
        client_id: None,
        result: ItemResult::Acknowledged { order_id: "" },
    };
    let mut reply = Reply {
        request,
        timing: ReplyTime::Okx {
            in_us: None,
            out_us: None,
        },
        code: "0",
        items: &[item],
    };
    assert_eq!(check_reply(request, &reply), Err(Error::Identity));
    let items = [Item {
        result: ItemResult::Rejected {
            code: "0",
            reason: "",
        },
        ..item
    }];
    reply.items = &items;
    assert_eq!(check_reply(request, &reply), Err(Error::Status));
}

#[test]
fn linear_settlement_is_a_supported_stablecoin_pair() {
    for env in ENVIRONMENTS {
        for expiry in [true, false] {
            for (quote, asset, allowed) in [
                ("ETH", "ETH", false),
                ("USD", "USD", false),
                ("USDT", "USDC", false),
                ("USDC", "USDC", true),
                ("USD", "USDC", env == OkxDemo),
                ("USD", "USDG", env == OkxDemo),
            ] {
                let mut terms = contract(env, false, expiry);
                terms.quote = quote;
                match &mut terms.product {
                    Product::Perpetual(s) | Product::Future { settlement: s, .. } => {
                        s.asset = asset
                    }
                    _ => unreachable!(),
                }
                assert_eq!(Binding::new(terms, (), ()).is_ok(), allowed, "{terms:?}");
            }
        }
    }
}

fn check_items(
    environment: Environment,
    code: &str,
    results: &[ItemResult<'_>],
) -> Result<(), Error> {
    let instrument = spot(environment).instrument;
    let request = Request {
        account: instrument.account,
        generation: 1,
        id: "Q1",
    };
    let items: Vec<_> = results
        .iter()
        .map(|&result| Item {
            time_ms: None,
            category: instrument.category,
            symbol: instrument.symbol,
            client_id: None,
            result,
        })
        .collect();
    let timing = if environment == OkxDemo {
        ReplyTime::Okx {
            in_us: None,
            out_us: None,
        }
    } else {
        ReplyTime::Bybit { time_ms: None }
    };
    check_reply(
        request,
        &Reply {
            request,
            timing,
            code,
            items: &items,
        },
    )
}

const ACK: ItemResult<'static> = ItemResult::Acknowledged { order_id: "001" };
const REFUSAL: ItemResult<'static> = ItemResult::Rejected {
    code: "51008",
    reason: "insufficient",
};

fn timeout_cases(environment: Environment, codes: &[&str]) {
    for &code in codes {
        let unresolved = ItemResult::Unresolved {
            code,
            reason: "timeout",
        };
        let rejected = ItemResult::Rejected {
            code,
            reason: "timeout",
        };
        let outer = if environment == OkxDemo { "1" } else { "0" };
        assert_eq!(check_items(environment, outer, &[unresolved]), Ok(()));
        assert_eq!(check_items(environment, code, &[unresolved]), Ok(()));
        assert_eq!(check_items(environment, code, &[]), Ok(()));
        let refusal = if environment == OkxDemo {
            REFUSAL
        } else {
            ItemResult::Rejected {
                code: "170131",
                reason: "insufficient",
            }
        };
        assert_eq!(
            [
                check_items(environment, outer, &[rejected]),
                check_items(environment, code, &[ACK]),
                check_items(environment, code, &[refusal]),
            ],
            [Err(Error::Status); 3],
            "{environment:?} item and envelope {code}"
        );
    }
}

#[test]
fn bybit_demo_timeouts_are_indeterminate() {
    timeout_cases(
        BybitDemo,
        &["10000", "170007", "170146", "170147", "170310"],
    );
}

#[test]
fn bybit_testnet_timeouts_are_indeterminate() {
    timeout_cases(
        BybitTestnet,
        &["10000", "170007", "170146", "170147", "170310"],
    );
}

#[test]
fn bybit_service_interruptions_are_indeterminate() {
    for env in [BybitDemo, BybitTestnet] {
        for code in ["10016", "10019"] {
            assert!(!is_timeout(env, code));
            let bad = ItemResult::Rejected {
                code,
                reason: "interrupted",
            };
            let unknown = ItemResult::Unresolved {
                code,
                reason: "interrupted",
            };
            for outer in ["0", code] {
                assert_eq!(check_items(env, outer, &[bad]), Err(Error::Status));
                assert_eq!(check_items(env, outer, &[unknown]), Ok(()));
            }
        }
    }
}

#[test]
fn okx_timeouts_do_not_establish_outcomes() {
    timeout_cases(OkxDemo, &["50004", "51149", "51054"]);
}

#[test]
fn okx_definitive_envelopes_must_agree_with_items() {
    let unresolved = ItemResult::Unresolved {
        code: "50004",
        reason: "timeout",
    };
    for code in ["0", "1", "2", "51008"] {
        assert_eq!(check_items(OkxDemo, code, &[]), Ok(()));
        assert_eq!(check_items(OkxDemo, code, &[unresolved]), Ok(()));
    }
    assert_eq!(check_items(OkxDemo, "0", &[ACK]), Ok(()));
    assert_eq!(check_items(OkxDemo, "1", &[REFUSAL]), Ok(()));
    assert_eq!(check_items(OkxDemo, "2", &[ACK, REFUSAL]), Ok(()));
    assert_eq!(check_items(OkxDemo, "2", &[ACK, unresolved]), Ok(()));
    assert_eq!(check_items(OkxDemo, "2", &[unresolved, REFUSAL]), Ok(()));
    assert_eq!(
        [
            check_items(OkxDemo, "0", &[ACK, REFUSAL]),
            check_items(OkxDemo, "1", &[REFUSAL, ACK]),
            check_items(OkxDemo, "51008", &[ACK]),
            check_items(OkxDemo, "2", &[ACK, ACK]),
            check_items(OkxDemo, "2", &[REFUSAL, REFUSAL]),
        ],
        [Err(Error::Status); 5]
    );
}

#[test]
fn currency_codes_match_shared() {
    for env in ENVIRONMENTS {
        for asset in ["btc", "USD ", "A-B", "é"] {
            for t in [
                Terms {
                    base: asset,
                    ..spot(env)
                },
                Terms {
                    quote: asset,
                    ..spot(env)
                },
            ] {
                assert!(matches!(
                    Binding::new(t, DecimalDecoder::new(Signed), DecimalDecoder::new(Signed)),
                    Err(Error::Currency)
                ));
            }
        }
        exact(Terms {
            base: "1INCH",
            ..spot(env)
        });
    }
}
#[test]
fn bybit_explicit_flat_requires_net() {
    use Change::*;
    for env in [BybitDemo, BybitTestnet] {
        let t = contract(env, false, true);
        for side in [PositionSide::Long, PositionSide::Short, PositionSide::Net] {
            for size in [
                Absent,
                Unchanged,
                Value(quantity("0", Base)),
                Value(quantity("1", Base)),
            ] {
                let p = Position {
                    instrument: t.instrument,
                    time_ms: 1,
                    kind: Update::Delta,
                    side,
                    size,
                };
                let valid = match size {
                    Value(q) => (q.value == "0") == (side == PositionSide::Net),
                    _ => true,
                };
                assert_eq!(exact(t).position(p).is_ok(), valid);
            }
        }
    }
}

#[path = "lifecycle/mod.rs"]
mod lifecycle;

#[test]
fn bybit_failure_envelopes_cannot_acknowledge_items() {
    for env in [BybitDemo, BybitTestnet] {
        assert_eq!(check_items(env, "10001", &[ACK]), Err(Error::Status));
        assert_eq!(check_items(env, "0", &[ACK, REFUSAL]), Ok(()));
    }
}

#[test]
fn definitive_codes_cannot_disguise_service_interruptions() {
    for env in [BybitDemo, BybitTestnet] {
        for code in ["10019 ", "010019", "+10016", "-0"] {
            let refused = ItemResult::Rejected {
                code,
                reason: "invalid",
            };
            assert_eq!(check_items(env, "0", &[refused]), Err(Error::Status));
        }
    }
    let refused = ItemResult::Rejected {
        code: "51412",
        reason: "ambiguous envelope",
    };
    assert_eq!(
        check_items(OkxDemo, "51412", &[refused]),
        Err(Error::Status)
    );
}

#[test]
fn okx_triggered_cancellation_refusal_requires_a_compatible_envelope() {
    let refusal = ItemResult::Rejected {
        code: "51412",
        reason: "The order has been triggered and can't be canceled.",
    };
    assert_eq!(check_items(OkxDemo, "1", &[refusal]), Ok(()));
    assert_eq!(check_items(OkxDemo, "2", &[refusal, ACK]), Ok(()));
    assert_eq!(
        check_items(OkxDemo, "51008", &[refusal]),
        Err(Error::Status)
    );
}
