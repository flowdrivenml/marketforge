#![cfg(feature = "liquidations")]
use marketforge_admission::*;
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_observations::{Exchange, Field, Instrument, Market, Reporting, Route};

#[test]
fn wildcard_resolves_each_actual_instrument_and_keeps_equal_samples() {
    let r = Route {
        exchange: Exchange::Bitget,
        market: Market::Linear,
        name: "liquidation",
        symbol: "*",
        rest: false,
        sbe: false,
    };
    let mut gate = LiquidationGate::new(r, 0, 3).unwrap();
    let data=br#"{"action":"update","arg":{"instType":"usdt-futures","topic":"liquidation"},"data":[{"symbol":"AUSDT","side":"buy","price":"2","amount":"1","ts":"10"},{"symbol":"BUSDT","side":"buy","price":"2","amount":"1","ts":"10"},{"symbol":"AUSDT","side":"buy","price":"2","amount":"1","ts":"10"}],"ts":11}"#;
    let frame = r.decode(data).unwrap();
    let d = DecimalDecoder::new(Domain::NonNegative);
    let a = Instrument {
        exchange: Exchange::Bitget,
        market: Market::Linear,
        symbol: "AUSDT",
        revision: 1,
        contract: None,
    };
    let b = Instrument {
        symbol: "BUSDT",
        revision: 2,
        ..a
    };
    let resolve = |s: &str| match s {
        "AUSDT" => Some(a),
        "BUSDT" => Some(b),
        _ => None,
    };
    let kind = Field::LiquidationPrice;
    assert!(matches!(
        gate.admit(0, &frame, kind, &d, &d, |_| Some(a)),
        Err(Error::Domain)
    ));
    let results = gate.admit(0, &frame, kind, &d, &d, resolve).unwrap();
    assert_eq!(
        results.iter().map(|r| r.instrument).collect::<Vec<_>>(),
        [a, b, a]
    );
    for item in results {
        assert_eq!(
            item.observation.reporting,
            Reporting::LargestPerPositionPerSymbolPerSecond
        );
        assert_eq!(
            item.decision,
            Decision {
                action: Action::Accept,
                evidence: Evidence {
                    membership: Membership::Unidentified,
                    order: Order::Unverified
                }
            }
        );
    }
    gate.reconnect(1).unwrap();
    assert!(matches!(
        gate.admit(0, &frame, kind, &d, &d, resolve),
        Err(Error::Generation)
    ));
    assert_eq!(
        gate.admit(1, &frame, kind, &d, &d, resolve).unwrap().len(),
        3
    );
    assert!(matches!(
        LiquidationGate::new(r, 1, 2)
            .unwrap()
            .admit(1, &frame, kind, &d, &d, resolve),
        Err(Error::Limit)
    ));
    assert!(
        LiquidationGate::new(
            Route {
                name: "ticker",
                ..r
            },
            0,
            1
        )
        .is_err()
    );
}
