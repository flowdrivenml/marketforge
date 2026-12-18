//! Receipt clock validation is independent of request and order correlation.
use super::*;

fn pending(env: Environment) -> (Tracker<'static>, Attempt) {
    let mut t = Scope::default()
        .tracker(spot(env), OWNER, Limits::default())
        .unwrap();
    let a = t.reserve(0, placement()).unwrap();
    t.transmit(a, SendState::Written).unwrap();
    (t, a)
}

fn acknowledgment(env: Environment) -> Receipt<'static> {
    let (timing, time_ms) = match env {
        BybitDemo | BybitTestnet => (ReplyTime::Bybit { time_ms: Some(5) }, None),
        OkxDemo => (
            ReplyTime::Okx {
                in_us: Some(4800),
                out_us: Some(5400),
            },
            Some(5),
        ),
    };
    Receipt {
        timing,
        time_ms,
        item_code: Some("0"),
        order_id: Some("123"),
        ..receipt(Decision::Acknowledged)
    }
}

fn malformed(env: Environment) -> Receipt<'static> {
    let mut item = acknowledgment(env);
    match env {
        BybitDemo | BybitTestnet => item.time_ms = Some(5),
        OkxDemo => {
            item.timing = ReplyTime::Okx {
                in_us: Some(5400),
                out_us: Some(4800),
            }
        }
    }
    item
}

fn crossed(env: Environment) -> Receipt<'static> {
    let other = match env {
        BybitDemo | BybitTestnet => OkxDemo,
        OkxDemo => BybitDemo,
    };
    Receipt {
        time_ms: None,
        ..acknowledgment(other)
    }
}

#[test]
fn invalid_receipts_cannot_bind_or_consume_the_attempt() {
    for env in ENVIRONMENTS {
        let good = acknowledgment(env);
        let (mut reference, valid) = pending(env);
        reference.record(valid, OWNER, None, 0, good).unwrap();
        assert_eq!(reference.order_id(), Some("123"));
        for bad in [malformed(env), crossed(env)] {
            let (mut t, a) = pending(env);
            let before = *t.action(a).unwrap();
            for decision in [Decision::Acknowledged, Decision::Rejected] {
                let item = Receipt { decision, ..bad };
                assert!(t.record(a, OWNER, None, 0, item).is_err());
                assert_eq!(t.order_id(), None);
                assert_eq!(*t.action(a).unwrap(), before);
            }
            // The first valid observation must have the same receipt ordinal.
            t.record(a, OWNER, None, 0, good).unwrap();
            assert_eq!(t.action(a), reference.action(valid));
            assert_eq!(t.view(), reference.view());
        }
    }
}

#[test]
fn foreign_clock_cannot_dispute_an_established_order() {
    for env in ENVIRONMENTS {
        let (mut t, a) = pending(env);
        let good = acknowledgment(env);
        t.record(a, OWNER, None, 0, good).unwrap();
        let mut s = source(1);
        s.order.instrument = spot(env).instrument;
        t.resolve(s, a, true).unwrap();
        t.report(
            s,
            Report {
                order: s.order,
                ..report(Live, "0")
            },
        )
        .unwrap();
        let prior = *t.action(a).unwrap();
        let view = t.view();
        assert_eq!(view.executable, Some(Decimal::TEN));
        for bad in [
            crossed(env),
            Receipt {
                decision: Decision::Unresolved,
                ..crossed(env)
            },
            malformed(env),
        ] {
            assert!(t.record(a, OWNER, None, 0, bad).is_err());
            assert_eq!(*t.action(a).unwrap(), prior);
            assert_eq!(t.view(), view);
        }
        // A valid clock plus contradictory order identity is still a real dispute.
        let other = Receipt {
            order_id: Some("456"),
            ..good
        };
        assert_eq!(t.record(a, OWNER, None, 0, other), Err(Fault::Conflict));
        assert_eq!(t.order_id(), Some("123"));
        assert!(t.action(a).unwrap().needs_lookup());
        assert_eq!(t.view().executable, None);
    }
}

#[test]
fn unresolved_same_family_keeps_clock_diagnostics_without_association() {
    for env in ENVIRONMENTS {
        let (mut t, a) = pending(env);
        let item = Receipt {
            decision: Decision::Unresolved,
            ..malformed(env)
        };
        t.record(a, OWNER, None, 0, item).unwrap();
        let state = t.action(a).unwrap();
        assert_eq!(state.reply, Some(Decision::Unresolved));
        assert_eq!(state.timing, Some(item.timing));
        assert_eq!(state.time_ms, item.time_ms);
        assert_eq!(state.order_id.as_deref(), item.order_id);
        assert!(state.needs_lookup());
        assert_eq!(t.order_id(), None);
        assert_eq!(t.view().association, None);
    }
}

#[test]
fn explicit_timeout_never_binds_an_order_or_decides_the_item() {
    for env in ENVIRONMENTS {
        let timeout = match env {
            BybitDemo | BybitTestnet => "170146",
            OkxDemo => "50004",
        };
        let good = acknowledgment(env);
        for bad in [
            Receipt {
                code: Some(timeout),
                ..good
            },
            Receipt {
                item_code: Some(timeout),
                ..good
            },
        ] {
            let (mut t, a) = pending(env);
            let before = *t.action(a).unwrap();
            for decision in [Decision::Acknowledged, Decision::Rejected] {
                assert!(
                    t.record(a, OWNER, None, 0, Receipt { decision, ..bad })
                        .is_err()
                );
                assert_eq!(*t.action(a).unwrap(), before);
                assert_eq!(t.order_id(), None);
            }
            t.record(
                a,
                OWNER,
                None,
                0,
                Receipt {
                    decision: Decision::Unresolved,
                    ..bad
                },
            )
            .unwrap();
            let state = t.action(a).unwrap();
            assert_eq!(state.code.as_deref(), bad.code);
            assert_eq!(state.item_code.as_deref(), bad.item_code);
            assert!(state.needs_lookup());
            assert_eq!(t.order_id(), None);
        }
    }
}

#[test]
fn contradictory_codes_cannot_consume_a_receipt() {
    for env in ENVIRONMENTS {
        let good = acknowledgment(env);
        let (outer, mixed) = match env {
            BybitDemo | BybitTestnet => ("10001", "0"),
            OkxDemo => ("1", "2"),
        };
        let (mut t, a) = pending(env);
        let before = *t.action(a).unwrap();
        for bad in [
            Receipt {
                code: Some(outer),
                ..good
            },
            Receipt {
                item_code: Some("10001"),
                ..good
            },
            Receipt {
                decision: Decision::Rejected,
                code: Some(mixed),
                ..good
            },
        ] {
            assert!(t.record(a, OWNER, None, 0, bad).is_err());
            assert_eq!(t.order_id(), None);
            assert_eq!(*t.action(a).unwrap(), before);
        }
        let refused = Receipt {
            decision: Decision::Rejected,
            code: Some(mixed),
            item_code: Some("10001"),
            order_id: None,
            ..good
        };
        if env == OkxDemo {
            assert!(
                t.record(
                    a,
                    OWNER,
                    None,
                    0,
                    Receipt {
                        code: Some("0"),
                        ..refused
                    }
                )
                .is_err()
            );
            assert_eq!(*t.action(a).unwrap(), before);
        }
        t.record(a, OWNER, None, 0, refused).unwrap();
        assert_eq!(t.action(a).unwrap().reply, Some(Decision::Rejected));
        let (mut t, a) = pending(env);
        t.record(
            a,
            OWNER,
            None,
            0,
            Receipt {
                code: Some(mixed),
                ..good
            },
        )
        .unwrap();
        assert_eq!(t.order_id(), Some("123"));
    }
}

#[test]
fn bybit_service_interruptions_cannot_clear_lookup() {
    for env in [BybitDemo, BybitTestnet] {
        for code in ["10016", "10019"] {
            for (outer, item_code) in [(code, None), (code, Some(code)), ("0", Some(code))] {
                let (mut t, a) = pending(env);
                let before = *t.action(a).unwrap();
                let bad = Receipt {
                    decision: Decision::Rejected,
                    code: Some(outer),
                    item_code,
                    order_id: None,
                    ..acknowledgment(env)
                };
                assert!(t.record(a, OWNER, None, 0, bad).is_err());
                assert_eq!(*t.action(a).unwrap(), before);
                t.record(
                    a,
                    OWNER,
                    None,
                    0,
                    Receipt {
                        decision: Decision::Unresolved,
                        ..bad
                    },
                )
                .unwrap();
                let state = t.action(a).unwrap();
                assert!(state.needs_lookup());
                assert_eq!(state.code.as_deref(), Some(outer));
                assert_eq!(state.item_code.as_deref(), item_code);
                assert_eq!(t.order_id(), None);
            }
        }
    }
}

#[test]
fn okx_triggered_cancellation_refusal_cannot_close_a_different_operation() {
    let (mut t, place) = pending(OkxDemo);
    let rejected = Receipt {
        decision: Decision::Rejected,
        code: Some("1"),
        item_code: Some("51412"),
        order_id: None,
        ..acknowledgment(OkxDemo)
    };
    let before = *t.action(place).unwrap();
    assert_eq!(
        t.record(place, OWNER, None, 0, rejected),
        Err(Fault::Invalid(Error::Status))
    );
    assert_eq!(*t.action(place).unwrap(), before);
    assert!(t.action(place).unwrap().needs_lookup());
    t.record(place, OWNER, None, 0, acknowledgment(OkxDemo))
        .unwrap();
    let amend = t
        .reserve(
            0,
            Intent::Amend {
                amend_id: Some("amend"),
                total: None,
                price: Some("11"),
                cancel_on_fail: true,
            },
        )
        .unwrap();
    t.transmit(amend, SendState::Written).unwrap();
    assert_eq!(
        t.record(amend, OWNER, None, 0, rejected),
        Err(Fault::Invalid(Error::Status))
    );
    let ambiguous = Receipt {
        decision: Decision::Unresolved,
        ..rejected
    };
    t.record(amend, OWNER, None, 0, ambiguous).unwrap();
    assert!(t.action(amend).unwrap().needs_lookup());

    let cancel = t.reserve(0, Intent::Cancel).unwrap();
    t.transmit(cancel, SendState::Written).unwrap();
    for code in [None, Some("51008")] {
        assert_eq!(
            t.record(cancel, OWNER, None, 0, Receipt { code, ..rejected }),
            Err(Fault::Invalid(Error::Status))
        );
        assert!(t.action(cancel).unwrap().needs_lookup());
    }
    t.record(cancel, OWNER, None, 0, rejected).unwrap();
    assert!(!t.action(cancel).unwrap().needs_lookup());
    assert_eq!(t.order_id(), Some("123"));
}
