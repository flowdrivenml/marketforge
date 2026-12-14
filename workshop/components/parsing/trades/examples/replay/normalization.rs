//! Additional assertions against the independently checked native fields.
use super::*;
use marketforge_numerical::DecimalDecoder;
use marketforge_subscription::{Bitget, GateIo, Plan};
use normalize::{
    Contract, Converted, Denomination::*, Destination, Exchange, Instrument, Native, Settings, Side,
};

fn multiplier(root: &Path, route: Route<'_>, exchange: Exchange) -> Option<Contract> {
    // The parent replay already verifies this matrix against the pinned index.
    let path = root.join("b04-19d8a39d");
    let matrix: Value =
        serde_json::from_slice(&fs::read(path.join("matrix.json")).unwrap()).unwrap();
    let m = matrix
        .as_array()
        .unwrap()
        .iter()
        .find(|r| {
            r["symbol"] == route.symbol
                && r["exchange"] == format!("{exchange:?}")
                && r["market"] == format!("{:?}", route.market)
                && matches!(
                    string(&r["name"]),
                    "exchangeInfo" | "instruments" | "contracts"
                )
        })
        .unwrap();
    let path = path.join(string(&m["connection"]));
    let manifest: Value = serde_json::from_slice(&checked(
        path.join("manifest.json"),
        string(&m["fixture_sha256"]),
    ))
    .unwrap();
    assert_eq!(manifest["status"], 200);
    let b = manifest["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["kind"] == "body")
        .unwrap();
    let body: Value = serde_json::from_slice(&checked(
        path.join(format!("{}.bin", b["ordinal"])),
        string(&b["sha256"]),
    ))
    .unwrap();
    let unit = if route.market == Market::Inverse {
        Quote
    } else {
        Base
    };
    let size = match exchange {
        Exchange::Binance => {
            let r = body["symbols"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["symbol"] == route.symbol)
                .unwrap();
            assert_eq!(r["quoteAsset"], "USD");
            token(&r["contractSize"])
        }
        Exchange::Okx => {
            let r = &body["data"][0];
            assert_eq!(r["instId"], route.symbol);
            assert_eq!(r["ctMult"], "1");
            assert_eq!(r["ctValCcy"], if unit == Base { "BTC" } else { "USD" });
            string(&r["ctVal"])
        }
        Exchange::GateIo => {
            assert_eq!(body["name"], route.symbol);
            assert_eq!(
                body["type"],
                if unit == Base { "direct" } else { "inverse" }
            );
            if unit == Quote {
                assert_eq!(body["quanto_multiplier"], "0");
                return None;
            }
            string(&body["quanto_multiplier"])
        }
        _ => panic!(),
    };
    Some(Contract {
        amount: Decimal::from_str_exact(size).unwrap(),
        unit,
    })
}

fn expected_ns(t: Time<'_>) -> i128 {
    match t {
        Time::Gate {
            create_time,
            create_time_ms,
        } => {
            let (field, units) = if create_time.contains('.') {
                (create_time, 1_000_000_000)
            } else {
                (create_time_ms, 1_000_000)
            };
            let d = Decimal::from_str_exact(field).unwrap() * Decimal::from(units);
            d.to_string().split('.').next().unwrap().parse().unwrap()
        }
        Time::Millis(v) => i128::from(v) * 1_000_000,
        Time::BitgetMicros(v) => i128::from(v) * 1000,
        Time::GateMicros(v) => i128::from(v) * 1000,
    }
}

pub(super) fn verify(
    root: &Path,
    x: &Value,
    route: Route<'_>,
    frames: &[Vec<u8>],
    bit: Option<&Plan<Bitget, 1>>,
    gate: Option<&Plan<GateIo, 1>>,
) {
    let exchange = match string(&x["exchange"]) {
        "Bitget" => Exchange::Bitget,
        "Binance" => Exchange::Binance,
        "Bybit" => Exchange::Bybit,
        "Okx" => Exchange::Okx,
        "GateIo" => Exchange::GateIo,
        _ => panic!(),
    };
    let native = match (route.market, exchange) {
        (Market::Spot, _) => Base,
        (Market::Inverse, Exchange::Bitget) if route.feed == Feed::BitgetHistorical => Base,
        (Market::Linear, Exchange::Binance | Exchange::Bybit | Exchange::Bitget) => Base,
        (Market::Inverse, Exchange::Bitget | Exchange::Bybit) => Quote,
        _ => Contracts,
    };
    let contract = if native == Contracts {
        multiplier(root, route, exchange)
    } else {
        None
    };
    let spec = Instrument {
        symbol: route.symbol,
        market: route.market,
        exchange,
        native,
        contract,
        revision: 0x6078157b665e3ca2,
    };
    let p = FixedPointDecoder::new(8, Domain::NonNegative).unwrap();
    let q = FixedPointDecoder::new(8, Domain::Signed).unwrap();
    let settings = Settings::new(route, spec, p, Native(q)).unwrap().detailed();
    let d = DecimalDecoder::new(Domain::NonNegative);
    let quote =
        Settings::new(route, spec, d, Converted(Destination(Quote, d))).map(Settings::identities);
    let decode = |b| {
        if let Some(plan) = bit {
            settings.native_binary(plan, b, None)
        } else if let Some(plan) = gate {
            settings.native_binary(plan, b, None)
        } else {
            settings.native_json(b, None)
        }
    };
    let fused = |b| {
        if let Some(plan) = bit {
            settings.binary(plan, b, None)
        } else if let Some(plan) = gate {
            settings.binary(plan, b, None)
        } else {
            settings.json(b, None)
        }
    };
    let mut native_inputs = vec![];
    let mut outputs = vec![];
    for b in frames {
        let input = decode(b).unwrap();
        let separated = input.normalize().unwrap();
        let direct = fused(b).unwrap();
        if x["request"]["ws"].is_string() {
            use marketforge_subscription::{Binance, Bybit, Okx};
            use normalize::{Packet, binary_selected, text};
            let bindings = [Settings::new(route, spec, p, Native(q)).unwrap()];
            let inspected = if let Some(plan) = bit {
                binary_selected(plan, &bindings, b, 123)
            } else if let Some(plan) = gate {
                binary_selected(plan, &bindings, b, 123)
            } else {
                match exchange {
                    Exchange::Binance => text::<Binance, _, _, 1>(&bindings, b, 123),
                    Exchange::Bybit => text::<Bybit, _, _, 1>(&bindings, b, 123),
                    Exchange::Okx => text::<Okx, _, _, 1>(&bindings, b, 123),
                    Exchange::Bitget => text::<Bitget, _, _, 1>(&bindings, b, 123),
                    Exchange::GateIo => text::<GateIo, _, _, 1>(&bindings, b, 123),
                }
            };
            if exchange == Exchange::GateIo && route.market != Market::Spot && gate.is_none() {
                // Older captures used the integer wire form. C03 verifies
                // those tokens. Live requires negotiated decimal sizes.
                assert!(matches!(
                    inspected,
                    Err(Error::Field("Gate decimal size string"))
                ));
            } else {
                let Packet::Data(0, batch) = inspected.unwrap() else {
                    panic!("expected trade frame")
                };
                assert_eq!(batch.frame().header, direct.frame().header);
                assert!(std::ptr::eq(batch.frame().bytes, b.as_slice()));
                assert_eq!(batch.settings().instrument(), spec);
                assert_eq!(batch.frame().trades, direct.frame().trades);
                assert_eq!(
                    (batch.sent_ns, batch.received_ns),
                    (direct.sent_ns, Some(123))
                );
            }
        }
        assert_eq!(direct.settings().instrument(), spec);
        assert_eq!(direct.settings().route(), route);
        assert_eq!(direct.frame().header, input.frame().header);
        assert!(std::ptr::eq(direct.frame().bytes, b.as_slice()));
        assert_eq!(direct.frame().trades, separated.frame().trades);
        assert_eq!(direct.frame().trades.len(), input.frame().trades.len());
        let times = match direct.frame().header {
            Header::Json {
                sent_ms,
                request_ms,
                ..
            } => (
                sent_ms.map(|v| i128::from(v) * 1_000_000),
                request_ms.map(|v| i128::from(v) * 1_000_000),
            ),
            Header::Sbe {
                timestamps: Timestamps::Bitget { sts, .. },
                ..
            } => (Some(i128::from(sts) * 1000), None),
            Header::Sbe {
                timestamps: Timestamps::Gate { time, .. },
                ..
            } => (Some(i128::from(time) * 1000), None),
        };
        assert_eq!((direct.sent_ns, direct.request_ns), times);
        let converted = if native == Contracts && contract.is_none() {
            assert!(quote.is_err());
            None
        } else {
            let s = quote.as_ref().unwrap();
            Some(
                if let Some(plan) = bit {
                    s.binary(plan, b, None)
                } else if let Some(plan) = gate {
                    s.binary(plan, b, None)
                } else {
                    s.json(b, None)
                }
                .unwrap(),
            )
        };
        for (i, (t, r)) in input
            .frame()
            .trades
            .iter()
            .zip(&direct.frame().trades)
            .enumerate()
        {
            let sell = match t.direction {
                Direction::BuyerMaker(maker) => maker,
                Direction::Side(s) => s.eq_ignore_ascii_case("sell"),
                Direction::SignedSize => t.size.units() < 0,
                Direction::Bitget { side, rpi } => {
                    assert_eq!(r.metadata.attributes.rpi, Some(rpi));
                    side == 1
                }
            };
            assert_eq!(r.side, if sell { Side::Sell } else { Side::Buy });
            assert_eq!(r.event_ns, expected_ns(t.time));
            assert_eq!(r.price, t.price);
            assert_eq!(r.quantity.units(), t.size.units().abs());
            assert_eq!(
                (
                    r.metadata.id,
                    r.group,
                    r.metadata.sequence,
                    r.metadata.related_id
                ),
                (t.id, t.group, t.sequence, t.related_id)
            );
            assert_eq!(
                (r.metadata.attributes, r.metadata.direction, r.metadata.time),
                (t.attributes, t.direction, t.time)
            );
            if let Some(c) = &converted {
                let v = &c.frame().trades[i];
                let price = Decimal::new(t.price.units(), 8);
                let mut expected = Decimal::new(t.size.units().abs(), 8);
                if let Some(c) = contract {
                    expected *= c.amount
                }
                if native == Base || contract.is_some_and(|c| c.unit == Base) {
                    expected *= price
                }
                assert_eq!(
                    (v.metadata, v.price, v.quantity, v.side, v.event_ns),
                    (r.metadata.id, price, expected, r.side, r.event_ns)
                );
            }
        }
        native_inputs.push(input);
        outputs.push(direct);
    }
    // Diagnostic only. Preload before timing, with no IO or reference checks.
    fn measure(len: usize, mut f: impl FnMut(usize)) -> u128 {
        let start = std::time::Instant::now();
        for _ in 0..8 {
            for i in 0..len {
                f(i)
            }
        }
        start.elapsed().as_nanos()
    }
    let transform = measure(frames.len(), |i| {
        black_box(native_inputs[i].normalize().unwrap());
    });
    let direct = measure(frames.len(), |i| {
        black_box(fused(black_box(&frames[i])).unwrap());
    });
    let consume = measure(frames.len(), |i| {
        black_box(
            outputs[i]
                .frame()
                .trades
                .iter()
                .map(|t| i128::from(t.quantity.units()))
                .sum::<i128>(),
        );
    });
    println!(
        "{} preload ns x8 transform={transform} fused={direct} consume={consume}",
        x["variant"]
    );
}
