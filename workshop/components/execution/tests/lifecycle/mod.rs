use super::*;
use Status::*;
use marketforge_execution::lifecycle::{
    Attempt, Decision, Fault, Intent, Limits, Owner, Receipt, Row, Scope, SendState, Source,
    Tracker, WIDTH,
};

const OWNER: Owner = Owner {
    physical: 1,
    generation: 1,
    namespace: 7,
};
fn source(revision: u64) -> Source<'static> {
    Source {
        owner: OWNER,
        order: Order {
            instrument: spot(BybitDemo).instrument,
            client_id: None,
            order_id: "123",
        },
        revision,
    }
}
fn placement() -> Intent<'static> {
    Intent::Place {
        client_id: None,
        side: Side::Buy,
        total: quantity("10", Base),
        price: Some("10"),
    }
}
fn start(limits: Limits) -> (Tracker<'static>, Attempt) {
    let mut tracker = Scope::default()
        .tracker(spot(BybitDemo), OWNER, limits)
        .unwrap();
    let a = tracker.reserve(0, placement()).unwrap();
    tracker.transmit(a, SendState::Uncertain).unwrap();
    tracker.associate(OWNER, a, source(1).order).unwrap();
    (tracker, a)
}
fn fill<'a>(key: &'a str, size: &'a str) -> Row<'a> {
    Fill {
        order: source(1).order,
        execution_id: key,
        time_ms: 42,
        side: Side::Buy,
        price: "10",
        incremental: quantity(size, Base),
        fee: Some(Fee {
            asset: "USDT",
            amount: "-0.1",
        }),
    }
}
fn report(status: Status, value: &str) -> Report<'_, &str> {
    Report {
        order: source(1).order,
        status,
        cumulative: quantity(value, Base),
        time_ms: 42,
        reason: None,
    }
}
fn receipt(decision: Decision) -> Receipt<'static> {
    Receipt {
        decision,
        timing: ReplyTime::Bybit { time_ms: Some(1) },
        time_ms: None,
        code: Some("0"),
        item_code: None,
        order_id: None,
    }
}
fn check(t: &Tracker<'_>, state: Option<(Status, i32)>, fills: usize, sum: i32, fee: i64) {
    let v = t.view();
    assert_eq!(v.status, state.map(|x| x.0));
    assert_eq!(
        v.cumulative,
        state.map(|x| Quantity {
            value: x.1.into(),
            unit: Base
        })
    );
    assert_eq!(v.fills, fills);
    assert_eq!(v.identified, Decimal::from(sum));
    assert_eq!(t.fee("USDT"), (fee != 0).then_some(Decimal::new(fee, 1)));
}
#[test]
fn lost_reply_reconnect_complete_join_and_late_fee() {
    let (mut t, a) = start(Limits::default());
    check(&t, None, 0, 0, 0);
    let mut first = fill("A", "3");
    first.fee = None;
    for _ in 0..2 {
        t.fill(source(1), first, "USDT").unwrap();
        check(&t, None, 1, 3, 0);
    }
    t.report(source(2), report(PartiallyFilled, "3")).unwrap();
    check(&t, Some((PartiallyFilled, 3)), 1, 3, 0);
    t.disconnect(OWNER).unwrap();
    let owner = Owner {
        physical: 2,
        ..OWNER
    };
    t.reconnect(owner).unwrap();
    assert_eq!(t.fill(source(3), first, "USDT"), Err(Fault::Stale));
    let mut s = Source { owner, ..source(3) };
    s.order.client_id = Some("later");
    let mut last = report(Filled, "10");
    last.order = s.order;
    t.snapshot(s, last).unwrap();
    check(&t, Some((Filled, 10)), 1, 3, 0);
    assert_eq!(t.view().order_gap, None);
    assert_eq!(t.view().execution_gap, Some(Fault::Disconnected));
    let mut b = fill("B", "7");
    b.fee = Some(Fee {
        asset: "BTC",
        amount: "0.25",
    });
    let page = [(fill("A", "3"), "USDT")];
    let scan = t.begin(Source { revision: 4, ..s }).unwrap();
    t.page(scan, 0, &page, true).unwrap();
    check(&t, Some((Filled, 10)), 1, 3, -1);
    assert_eq!(t.view().execution_gap, Some(Fault::Incomplete));
    for _ in 0..2 {
        let scan = t.begin(Source { revision: 5, ..s }).unwrap();
        t.page(scan, 0, &page, false).unwrap();
        assert!(t.view().execution_gap.is_some());
        t.page(scan, 1, &[(b, "BTC")], true).unwrap();
        check(&t, Some((Filled, 10)), 2, 10, -1);
        assert_eq!(t.fee("BTC"), Some(Decimal::new(25, 2)));
        assert_eq!(t.view().execution_gap, None);
    }
    assert_eq!(t.client_id(), Some("later"));
    assert_eq!(t.action(a).unwrap().reply, None);
    assert_eq!(t.action(a).unwrap().request, None);
    assert!(t.action(a).unwrap().needs_lookup());
    t.resolve(s, a, true).unwrap();
    assert!(!t.action(a).unwrap().needs_lookup());
}
#[test]
fn amendment_confirmation_is_independent_of_fills_and_cancel() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    t.report(source(2), report(Live, "0")).unwrap();
    check(&t, Some((Live, 0)), 0, 0, 0);
    t.fill(source(3), fill("A", "3"), "USDT").unwrap();
    check(&t, Some((Live, 0)), 1, 3, -1);
    assert!(t.view().executable.is_none());
    t.report(source(4), report(PartiallyFilled, "3")).unwrap();
    check(&t, Some((PartiallyFilled, 3)), 1, 3, -1);
    let amend = |q| Intent::Amend {
        amend_id: Some("amend"),
        total: Some(quantity(q, Base)),
        price: Some("11"),
        cancel_on_fail: true,
    };
    let m = t.reserve(2, amend("8")).unwrap();
    t.transmit(m, SendState::Written).unwrap();
    t.record(m, OWNER, None, 2, receipt(Decision::Acknowledged))
        .unwrap();
    assert_eq!(t.view().total.unwrap().value, Decimal::from(10));
    assert!(t.action(m).unwrap().needs_lookup());
    t.fill(source(5), fill("B", "2"), "USDT").unwrap();
    check(&t, Some((PartiallyFilled, 3)), 2, 5, -2);
    t.resolve(source(6), m, true).unwrap();
    assert_eq!(t.view().total.unwrap().value, Decimal::from(8));
    assert_eq!(t.view().price, Some(Decimal::from(11)));
    let bad = t.reserve(0, amend("4")).unwrap();
    t.transmit(bad, SendState::Written).unwrap();
    assert_eq!(t.resolve(source(7), bad, true), Err(Fault::Conflict));
    t.record(bad, OWNER, None, 0, receipt(Decision::Rejected))
        .unwrap();
    assert_eq!(t.view().total.unwrap().value, Decimal::from(8));
    let c = t.reserve(1, Intent::Cancel).unwrap();
    t.transmit(c, SendState::Written).unwrap();
    t.record(c, OWNER, None, 1, receipt(Decision::Acknowledged))
        .unwrap();
    assert!(t.action(c).unwrap().needs_lookup());
    check(&t, Some((PartiallyFilled, 3)), 2, 5, -2);
    t.report(source(8), report(PartiallyFilledCancelled, "5"))
        .unwrap();
    check(&t, Some((PartiallyFilledCancelled, 5)), 2, 5, -2);
    assert_eq!(t.view().unfilled, Some(Decimal::from(3)));
    assert_eq!(t.view().executable, Some(Decimal::ZERO));
    assert!(t.action(c).unwrap().needs_lookup());
}
#[test]
fn cancel_race_all_six_arrivals_preserve_terminal_and_fee() {
    for sequence in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let (mut t, a) = start(Limits::default());
        let c = t.reserve(0, Intent::Cancel).unwrap();
        t.transmit(c, SendState::Written).unwrap();
        let (mut done, mut executed, mut refused) = (None, 0, None);
        for event in sequence {
            match event {
                0 => {
                    t.fill(source(3), fill("A", "10"), "USDT").unwrap();
                    executed = 1;
                }
                1 => {
                    for _ in 0..2 {
                        t.report(source(4), report(Filled, "10")).unwrap();
                    }
                    done = Some((Filled, 10));
                }
                _ => {
                    t.record(c, OWNER, None, 0, receipt(Decision::Rejected))
                        .unwrap();
                    refused = Some(Decision::Rejected);
                }
            }
            check(&t, done, executed, executed as i32 * 10, -(executed as i64));
            assert_eq!(t.action(c).unwrap().reply, refused);
        }
        assert_eq!(t.report(source(2), report(Live, "0")), Err(Fault::Stale));
        t.record(a, OWNER, None, 0, receipt(Decision::Acknowledged))
            .unwrap();
        check(&t, Some((Filled, 10)), 1, 10, -1);
    }
}
#[test]
fn conflict_requires_strict_cutover_across_interruption() {
    let (mut t, _) = start(Limits::default());
    t.fill(source(1), fill("A", "3"), "USDT").unwrap();
    assert_eq!(
        t.fill(source(9), fill("A", "4"), "USDT"),
        Err(Fault::Conflict)
    );
    let scan = t.begin(source(10)).unwrap();
    t.interrupt(scan).unwrap();
    assert_eq!(t.begin(source(9)), Err(Fault::Stale));
    let scan = t.begin(source(10)).unwrap();
    t.page(scan, 0, &[(fill("A", "3"), "USDT")], true).unwrap();
    t.report(source(9), report(Filled, "10")).unwrap();
    for other in [Cancelled, Rejected, Live, PartiallyFilledCancelled] {
        let size = if matches!(other, Rejected | Live) {
            "0"
        } else {
            "3"
        };
        assert_eq!(
            t.report(source(9), report(other, size)),
            Err(Fault::Conflict)
        );
    }
    assert!(t.report(source(9), report(Filled, "bad")).is_err());
    assert_eq!(
        t.snapshot(source(9), report(Filled, "10")),
        Err(Fault::Stale)
    );
    assert_eq!(t.view().order_gap, Some(Fault::Conflict));
    t.snapshot(source(10), report(Filled, "10")).unwrap();
    assert_eq!(t.view().order_gap, None);
    check(&t, Some((Filled, 10)), 1, 3, -1);
}
#[test]
fn staged_pages_are_atomic_and_overlap_requires_a_join() {
    let (mut t, _) = start(Limits {
        staging: 2,
        overlap: 1,
        ..Limits::default()
    });
    let page = [(fill("A", "3"), "USDT")];
    let old = t.begin(source(2)).unwrap();
    t.page(old, 0, &page, false).unwrap();
    let scan = t.begin(source(3)).unwrap();
    assert_eq!(t.page(old, 1, &[], true), Err(Fault::Stale));
    assert_eq!(t.page(scan, 1, &page, true), Err(Fault::Incomplete));
    let scan = t.begin(source(3)).unwrap();
    t.page(scan, 0, &page, false).unwrap();
    assert_eq!(t.page(scan, 0, &page, true), Err(Fault::Incomplete));
    let scan = t.begin(source(3)).unwrap();
    assert!(
        t.page(scan, 0, &[page[0], (fill("", "1"), "USDT")], true)
            .is_err()
    );
    check(&t, None, 0, 0, 0);
    let scan = t.begin(source(4)).unwrap();
    t.fill(source(5), fill("B", "2"), "USDT").unwrap();
    t.page(scan, 0, &page, true).unwrap();
    check(&t, None, 2, 5, -2);
    let scan = t.begin(source(6)).unwrap();
    assert_eq!(t.page(scan, 0, &page, true), Err(Fault::Incomplete));
    let scan = t.begin(source(6)).unwrap();
    t.fill(source(7), fill("C", "1"), "USDT").unwrap();
    assert_eq!(
        t.fill(source(8), fill("D", "1"), "USDT"),
        Err(Fault::Capacity)
    );
    assert_eq!(t.page(scan, 0, &page, true), Err(Fault::Stale));
    check(&t, None, 3, 6, -3);
    assert_eq!(t.high_water().overlap, 1);
    let scan = t.begin(source(9)).unwrap();
    t.page(scan, 0, &[page[0], (fill("B", "2"), "USDT")], false)
        .unwrap();
    assert_eq!(
        t.page(scan, 1, &[(fill("C", "1"), "USDT")], true),
        Err(Fault::Capacity)
    );
    assert_eq!(t.high_water().staging, 2);
    check(&t, None, 3, 6, -3);
}
#[test]
fn reordered_term_proofs_commute_without_erasing_history() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    let mut amend = |q: Option<&str>, p| {
        let a = t
            .reserve(
                0,
                Intent::Amend {
                    amend_id: None,
                    cancel_on_fail: false,
                    price: p,
                    total: q.map(|value| quantity(value, Base)),
                },
            )
            .unwrap();
        t.transmit(a, SendState::Written).unwrap();
        a
    };
    let size = amend(Some("8"), None);
    let price = amend(None, Some("11"));
    let bad = amend(Some("9"), None);
    t.resolve(source(3), price, true).unwrap();
    t.resolve(source(2), size, true).unwrap();
    assert_eq!(t.resolve(source(2), bad, true), Err(Fault::Conflict));
    assert_eq!(t.view().price, Some(Decimal::from(11)));
    assert_eq!(t.view().total.unwrap().value, Decimal::from(8));
    assert!(t.action(bad).unwrap().dispute.is_some());
    assert_eq!(t.resolve(source(100), size, false), Err(Fault::Conflict));
    assert_eq!(t.resolve(source(3), size, true), Err(Fault::Stale));
    assert!(t.action(size).unwrap().needs_lookup());
    t.resolve(source(101), size, true).unwrap();
    assert!(!t.action(size).unwrap().needs_lookup());
}
#[test]
fn same_version_complete_membership_and_disjoint_scan_tokens() {
    let mut scope = Scope::default();
    let mut make = || {
        let mut t = scope
            .tracker(spot(BybitDemo), OWNER, Limits::default())
            .unwrap();
        let a = t.reserve(0, placement()).unwrap();
        t.transmit(a, SendState::Written).unwrap();
        t.associate(OWNER, a, source(1).order).unwrap();
        let scan = t.begin(source(5)).unwrap();
        (t, scan, a)
    };
    let (mut x, one, a) = make();
    let (mut y, two, b) = make();
    assert_ne!(a, b);
    assert_ne!(one, two);
    assert_eq!(y.page(one, 0, &[], true), Err(Fault::Stale));
    assert!(y.view().execution_gap.is_some());
    x.page(one, 0, &[(fill("A", "3"), "USDT")], true).unwrap();
    let scan = x.begin(source(5)).unwrap();
    assert_eq!(
        x.page(
            scan,
            0,
            &[(fill("A", "3"), "USDT"), (fill("B", "7"), "USDT")],
            true
        ),
        Err(Fault::Conflict)
    );
    check(&x, None, 1, 3, -1);
}
#[test]
fn limits_and_loss_fence_quantities() {
    let limits = Limits {
        attempts: 0,
        fills: 0,
        overlap: 0,
        staging: 0,
    };
    let mut scope = Scope::default();
    let mut empty = scope.tracker(spot(BybitDemo), OWNER, limits).unwrap();
    assert_eq!(empty.reserve(0, placement()), Err(Fault::Capacity));
    let (mut t, a) = start(Limits {
        attempts: 1,
        ..limits
    });
    assert_eq!(t.reserve(1, Intent::Cancel), Err(Fault::Capacity));
    t.resolve(source(1), a, true).unwrap();
    t.report(source(1), report(Live, "0")).unwrap();
    assert_eq!(t.view().executable, Some(Decimal::from(10)));
    assert_eq!(
        t.fill(source(2), fill("A", "1"), "USDT"),
        Err(Fault::Capacity)
    );
    assert_eq!(t.view().executable, None);
    let scan = t.begin(source(3)).unwrap();
    assert_eq!(
        t.page(scan, 0, &[(fill("A", "1"), "USDT")], true),
        Err(Fault::Capacity)
    );
    let (mut t, _) = start(Limits {
        fills: 1,
        ..Limits::default()
    });
    let max = "A".repeat(WIDTH);
    t.fill(source(1), fill(&max, "1"), "USDT").unwrap();
    assert_eq!(
        t.fill(source(2), fill("B", "1"), "USDT"),
        Err(Fault::Capacity)
    );
    assert_eq!(
        t.fill(source(2), fill(&"A".repeat(WIDTH + 1), "1"), "USDT"),
        Err(Fault::Capacity)
    );
    check(&t, None, 1, 1, -1);
    assert_eq!(t.high_water().fills, 1);
}
#[test]
fn malformed_identity_and_checked_fee_overflow_do_not_publish() {
    let (mut t, _) = start(Limits::default());
    let mut s = source(1);
    s.order.instrument.revision += 1;
    assert!(t.report(s, report(Live, "0")).is_err());
    let mut huge = fill("A", "3");
    huge.fee = Some(Fee {
        asset: "USDT",
        amount: "79228162514264337593543950335",
    });
    t.fill(source(1), huge, "USDT").unwrap();
    assert_eq!(
        t.fill(source(2), fill("B", "2"), "USDT"),
        Err(Fault::Overflow)
    );
    assert!(t.execution("B").is_none());
    assert_eq!(t.fee("USDT"), Some(Decimal::MAX));
    assert_eq!(t.view().identified, Decimal::from(3));
    assert!(t.fill(source(3), fill("", "1"), "USDT").is_err());
}
#[test]
fn refusal_proof_and_owner_fences() {
    let mut scope = Scope::default();
    let mut t = scope
        .tracker(spot(BybitDemo), OWNER, Limits::default())
        .unwrap();
    let a = t.reserve(0, placement()).unwrap();
    assert!(t.associate(OWNER, a, source(1).order).is_err());
    t.transmit(a, SendState::Uncertain).unwrap();
    t.source_gap(OWNER).unwrap();
    let owner = Owner {
        generation: 2,
        ..OWNER
    };
    t.reconnect(owner).unwrap();
    assert_eq!(
        t.record(a, OWNER, None, 0, receipt(Decision::Acknowledged)),
        Err(Fault::Stale)
    );
    t.refused(owner, a, source(1).order.instrument, 1).unwrap();
    assert!(!t.action(a).unwrap().needs_lookup());
    assert!(t.associate(owner, a, source(1).order).is_err());
    assert_eq!(t.view().status, None);
    let (mut t, a) = start(Limits::default());
    assert_eq!(
        t.record(a, OWNER, None, 0, receipt(Decision::Rejected)),
        Err(Fault::Conflict)
    );
    assert_eq!(t.resolve(source(1), a, false), Err(Fault::Conflict));
    assert!(t.action(a).unwrap().needs_lookup());
    assert_eq!(t.order_id(), Some("123"));
}
#[test]
fn quote_total_and_native_derivative_units() {
    for (terms, request, unit) in [
        (spot(BybitDemo), Quote, Base),
        (contract(BybitTestnet, true, false), Quote, Quote),
        (option(OkxDemo), Contracts, Contracts),
        (option(BybitDemo), Base, Base),
    ] {
        let mut t = Scope::default()
            .tracker(terms, OWNER, Limits::default())
            .unwrap();
        let a = t
            .reserve(
                0,
                Intent::Place {
                    client_id: Some("abc"),
                    side: Side::Buy,
                    total: quantity("10", request),
                    price: (terms.instrument.category != Category::Spot).then_some("10"),
                },
            )
            .unwrap();
        t.transmit(a, SendState::Written).unwrap();
        let mut s = source(1);
        s.order.instrument = terms.instrument;
        t.associate(OWNER, a, s.order).unwrap();
        t.resolve(s, a, true).unwrap();
        let mut r = fill("A", "3");
        r.order = s.order;
        r.incremental.unit = unit;
        t.fill(s, r, "USDT").unwrap();
        let mut state = report(PartiallyFilled, "3");
        state.order = s.order;
        state.cumulative.unit = unit;
        t.report(s, state).unwrap();
        assert_eq!(
            t.view().unfilled,
            (request == unit).then_some(Decimal::from(7))
        );
    }
}
#[test]
fn each_terminal_is_absorbing_and_cumulative_does_not_regress() {
    let states = [
        (Live, "0"),
        (PartiallyFilled, "2"),
        (PartiallyFilledCancelled, "2"),
        (Cancelled, "0"),
        (Rejected, "0"),
        (Filled, "10"),
    ];
    for &(from, q) in &states[2..] {
        for &(to, value) in &states {
            let (mut t, _) = start(Limits::default());
            t.report(source(1), report(from, q)).unwrap();
            let result = t.report(source(2), report(to, value));
            assert_eq!(
                result,
                if from == to {
                    Ok(())
                } else {
                    Err(Fault::Conflict)
                }
            );
            assert_eq!(t.view().status, Some(from));
            assert_eq!(t.view().executable, Some(Decimal::ZERO));
            assert_eq!(t.view().fills, 0);
        }
    }
    let (mut t, _) = start(Limits::default());
    t.report(source(1), report(PartiallyFilled, "2")).unwrap();
    assert_eq!(
        t.report(source(2), report(PartiallyFilled, "1")),
        Err(Fault::Conflict)
    );
    check(&t, Some((PartiallyFilled, 2)), 0, 0, 0);
}
#[test]
fn scoped_attempts_and_transport_ids_never_alias() {
    let mut scope = Scope::default();
    let owner = Owner {
        physical: 2,
        ..OWNER
    };
    let mut x = scope
        .tracker(spot(BybitDemo), OWNER, Limits::default())
        .unwrap();
    let mut y = scope
        .tracker(spot(BybitDemo), owner, Limits::default())
        .unwrap();
    let a = x.reserve(1, placement()).unwrap();
    let b = y.reserve(1, placement()).unwrap();
    let r = Request {
        account: source(1).order.instrument.account,
        generation: 1,
        id: "o1",
    };
    for (t, k) in [(&mut x, a), (&mut y, b)] {
        t.bind(k, r).unwrap();
        t.transmit(k, SendState::Written).unwrap();
    }
    let ack = receipt(Decision::Acknowledged);
    assert!(x.record(b, owner, Some(r), 1, ack).is_err());
    assert!(x.record(a, owner, Some(r), 1, ack).is_err());
    assert!(x.record(a, OWNER, Some(r), 0, ack).is_err());
    assert!(x.record(a, OWNER, None, 1, ack).is_err());
    assert!(
        x.record(a, OWNER, Some(Request { id: "o2", ..r }), 1, ack)
            .is_err()
    );
    assert_eq!(x.action(a).unwrap().reply, None);
    y.record(b, owner, Some(r), 1, ack).unwrap();
    assert_eq!(y.action(b).unwrap().reply, Some(Decision::Acknowledged));
    x.disconnect(OWNER).unwrap();
    x.reconnect(owner).unwrap();
    x.associate(owner, a, source(1).order).unwrap();
    let next = x.reserve(1, Intent::Cancel).unwrap();
    x.bind(next, r).unwrap();
    x.transmit(next, SendState::Written).unwrap();
    assert!(x.record(a, owner, Some(r), 1, ack).is_err());
    assert!(x.record(b, owner, Some(r), 1, ack).is_err());
    assert_eq!(x.action(next).unwrap().reply, None);
}
#[test]
fn checked_fee_join_uses_deterministic_first_seen_order() {
    let (mut t, _) = start(Limits::default());
    let mut rows = [
        (fill("A", "1"), "USDT"),
        (fill("B", "1"), "USDT"),
        (fill("C", "1"), "USDT"),
    ];
    let scan = t.begin(source(1)).unwrap();
    for ((r, asset), amount) in rows.iter_mut().zip([
        "79228162514264337593543950335",
        "-79228162514264337593543950335",
        "1",
    ]) {
        r.fee = Some(Fee {
            asset: "USDT",
            amount,
        });
        t.fill(source(2), *r, asset).unwrap();
        r.fee = None;
    }
    t.page(scan, 0, &rows, true).unwrap();
    for _ in 0..3 {
        let scan = t.begin(source(1)).unwrap();
        t.page(scan, 0, &rows, true).unwrap();
        assert_eq!(t.fee("USDT"), Some(Decimal::ONE));
        assert_eq!(t.view().fills, 3);
        assert_eq!(t.execution("A").unwrap().known_by, 1);
    }
}

#[test]
fn earlier_duplicate_is_membership_evidence_across_cutover() {
    for enriched in [false, true] {
        let (mut t, _) = start(Limits::default());
        let a = fill("A", "3");
        let first = if enriched { Fill { fee: None, ..a } } else { a };
        t.fill(source(10), first, "USDT").unwrap();
        t.fill(source(4), a, "USDT").unwrap();
        assert_eq!(t.execution("A").unwrap().known_by, 4);
        let token = t.begin(source(5)).unwrap();
        assert_eq!(t.page(token, 0, &[], true), Err(Fault::Incomplete));
        check(&t, None, 1, 3, -1);

        let (mut t, _) = start(Limits::default());
        let token = t.begin(source(5)).unwrap();
        t.page(token, 0, &[], true).unwrap();
        t.fill(source(10), first, "USDT").unwrap();
        assert_eq!(t.fill(source(4), a, "USDT"), Err(Fault::Conflict));
        assert_eq!(t.execution("A").unwrap().known_by, 10);
        assert_eq!(t.execution("A").unwrap().fee.is_none(), enriched);
    }
}

#[test]
fn fee_enrichment_advances_disconnect_floor() {
    let (mut t, _) = start(Limits::default());
    let a = fill("A", "3");
    t.fill(source(1), Fill { fee: None, ..a }, "USDT").unwrap();
    t.fill(source(10), a, "USDT").unwrap();
    let token = t.begin(source(5)).unwrap();
    t.page(token, 0, &[(a, "USDT")], true).unwrap();
    t.disconnect(OWNER).unwrap();
    let owner = Owner {
        generation: 2,
        ..OWNER
    };
    t.reconnect(owner).unwrap();
    assert_eq!(t.begin(Source { owner, ..source(6) }), Err(Fault::Stale));
}

#[test]
fn audit_delayed_terminal_contradicts_later_active_report() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    t.report(source(5), report(Live, "0")).unwrap();
    assert_eq!(t.report(source(3), report(Live, "0")), Err(Fault::Stale));
    assert_eq!(t.view().executable, Some(Decimal::from(10)));

    let result = t.report(source(4), report(Cancelled, "0"));
    let v = t.view();
    assert_eq!(
        (result, v.status, v.order_gap, v.executable),
        (
            Err(Fault::Conflict),
            Some(Live),
            Some(Fault::Conflict),
            None
        )
    );
    assert_eq!(t.snapshot(source(5), report(Live, "0")), Err(Fault::Stale));
    t.snapshot(source(6), report(Live, "0")).unwrap();
    assert_eq!(t.view().executable, Some(Decimal::from(10)));
}

#[test]
fn audit_disputed_effective_size_fences_residuals() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    t.report(source(1), report(Live, "0")).unwrap();
    let amend = Intent::Amend {
        amend_id: None,
        total: Some(quantity("8", Base)),
        price: None,
        cancel_on_fail: false,
    };
    let m = t.reserve(0, amend).unwrap();
    t.transmit(m, SendState::Written).unwrap();
    t.resolve(source(2), m, true).unwrap();
    assert_eq!(t.view().executable, Some(Decimal::from(8)));
    assert_eq!(t.resolve(source(3), m, false), Err(Fault::Conflict));
    assert!(t.action(m).unwrap().needs_lookup());
    assert_eq!((t.view().unfilled, t.view().executable), (None, None));
    t.resolve(source(4), m, true).unwrap();
    assert_eq!(t.view().executable, Some(Decimal::from(8)));
}

#[test]
fn audit_bound_client_conflict_fences_fills_and_pending_scan() {
    for scanning in [false, true] {
        let (mut t, a) = start(Limits::default());
        let mut s = source(1);
        s.order.client_id = Some("A");
        t.resolve(s, a, true).unwrap();
        t.report(source(2), report(Live, "0")).unwrap();
        assert_eq!(t.view().executable, Some(Decimal::from(10)));
        let scan = scanning.then(|| t.begin(source(2)).unwrap());
        let mut other = source(3);
        other.order.client_id = Some("B");
        let mut row = fill("X", "3");
        row.order = other.order;
        assert_eq!(t.fill(other, row, "USDT"), Err(Fault::Conflict));
        if let Some(scan) = scan {
            assert_eq!(t.page(scan, 0, &[], true), Err(Fault::Stale));
        }
        assert_eq!(t.client_id(), Some("A"));
        let v = t.view();
        assert_eq!(
            (v.execution_gap, v.fills, v.executable),
            (Some(Fault::Conflict), 0, None)
        );
        assert_eq!(t.begin(source(3)), Err(Fault::Stale));
        let next = t.begin(source(4)).unwrap();
        t.page(next, 0, &[], true).unwrap();
        assert_eq!(t.view().executable, Some(Decimal::from(10)));
    }
}

#[test]
fn audit_prior_absence_survives_later_inclusive_scan() {
    let (mut t, _) = start(Limits::default());
    let scan = t.begin(source(5)).unwrap();
    t.page(scan, 0, &[], true).unwrap();
    let a = fill("A", "3");
    let bare = Fill { fee: None, ..a };
    t.fill(source(10), bare, "USDT").unwrap();
    let scan = t.begin(source(11)).unwrap();
    t.page(scan, 0, &[(bare, "USDT")], true).unwrap();

    let result = t.fill(source(4), a, "USDT");
    let known = t.execution("A").unwrap().known_by;
    assert_eq!(
        (result, known, t.fee("USDT")),
        (Err(Fault::Conflict), 10, None)
    );
    assert_eq!(t.view().execution_gap, Some(Fault::Conflict));
}

#[test]
fn audit_replayed_refusal_cannot_clear_late_ack_dispute() {
    for revision in [9, 10] {
        let terms = spot(BybitDemo);
        let mut t = Scope::default()
            .tracker(terms, OWNER, Limits::default())
            .unwrap();
        let a = t.reserve(0, placement()).unwrap();
        t.transmit(a, SendState::Written).unwrap();
        t.refused(OWNER, a, terms.instrument, 10).unwrap();
        let mut ack = receipt(Decision::Acknowledged);
        ack.order_id = Some("123");
        assert_eq!(t.record(a, OWNER, None, 0, ack), Err(Fault::Conflict));
        assert!(t.action(a).unwrap().needs_lookup());
        let result = t.refused(OWNER, a, terms.instrument, revision);
        let state = t.action(a).unwrap();
        assert_eq!(
            (
                result,
                state.resolution.unwrap().revision,
                state.needs_lookup()
            ),
            (Err(Fault::Stale), 10, true)
        );
        t.refused(OWNER, a, terms.instrument, 11).unwrap();
        assert!(!t.action(a).unwrap().needs_lookup());
    }
}

#[test]
fn audit_conflicting_lookup_preserves_binding_and_disputes_placement() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    assert!(!t.action(a).unwrap().needs_lookup());
    let mut other = source(2).order;
    other.order_id = "456";
    assert_eq!(t.associate(OWNER, a, other), Err(Fault::Conflict));
    assert_eq!(t.order_id(), Some("123"));
    assert!(t.action(a).unwrap().needs_lookup());
}

#[test]
fn audit_unrepresentable_residual_has_an_explicit_fault() {
    let mut terms = spot(BybitDemo);
    terms.lot = Decimal::new(100000000001, 11);
    let mut t = Scope::default()
        .tracker(terms, OWNER, Limits::default())
        .unwrap();
    let place = Intent::Place {
        client_id: None,
        side: Side::Buy,
        total: quantity("1000000000010000000", Base),
        price: Some("10"),
    };
    let a = t.reserve(0, place).unwrap();
    t.transmit(a, SendState::Written).unwrap();
    t.associate(OWNER, a, source(1).order).unwrap();
    t.resolve(source(1), a, true).unwrap();
    t.fill(source(2), fill("A", "1.00000000001"), "USDT")
        .unwrap();
    let result = t.report(source(3), report(PartiallyFilled, "1.00000000001"));
    let v = t.view();
    assert!(
        result == Err(Fault::Overflow)
            || v.order_gap == Some(Fault::Overflow)
            || v.execution_gap == Some(Fault::Overflow),
        "report={result:?}, view={v:?}"
    );
    assert_eq!(v.executable, None);
}

#[test]
fn refreshed_proof_fences_replay_without_reapplying_terms() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    let amend = t
        .reserve(
            0,
            Intent::Amend {
                amend_id: None,
                total: Some(quantity("8", Base)),
                price: None,
                cancel_on_fail: false,
            },
        )
        .unwrap();
    t.transmit(amend, SendState::Written).unwrap();
    t.resolve(source(2), amend, true).unwrap();
    t.resolve(source(10), a, true).unwrap();
    let other = Order {
        order_id: "789",
        ..source(1).order
    };
    assert_eq!(t.associate(OWNER, a, other), Err(Fault::Conflict));
    assert_eq!(t.resolve(source(9), a, true), Err(Fault::Stale));
    assert_eq!(t.resolve(source(10), a, true), Err(Fault::Stale));
    t.resolve(source(11), a, true).unwrap();
    assert_eq!(t.view().total.unwrap().value, Decimal::from(8));
}

#[test]
fn snapshot_only_membership_retains_last_exclusion() {
    let (mut t, _) = start(Limits::default());
    let a = fill("A", "3");
    for revision in [2, 5] {
        let scan = t.begin(source(revision)).unwrap();
        t.page(scan, 0, &[], true).unwrap();
    }
    for revision in [8, 10] {
        let scan = t.begin(source(revision)).unwrap();
        t.page(scan, 0, &[(a, "USDT")], true).unwrap();
    }
    t.fill(source(6), a, "USDT").unwrap();
    assert_eq!(t.fill(source(5), a, "USDT"), Err(Fault::Conflict));
    assert_eq!(t.execution("A").unwrap().known_by, 6);
    assert_eq!(t.begin(source(10)), Err(Fault::Stale));
    check(&t, None, 1, 3, -1);
}

#[test]
fn revision_equal_size_conflicts_fence_both_arrival_orders() {
    let residuals = [false, true].map(|reverse| {
        let (mut t, place) = start(Limits::default());
        t.resolve(source(1), place, true).unwrap();
        t.report(source(1), report(Live, "0")).unwrap();
        let mut amendments = ["8", "9"].map(|size| {
            let a = t
                .reserve(
                    0,
                    Intent::Amend {
                        amend_id: None,
                        total: Some(quantity(size, Base)),
                        price: None,
                        cancel_on_fail: false,
                    },
                )
                .unwrap();
            t.transmit(a, SendState::Written).unwrap();
            a
        });
        if reverse {
            amendments.reverse();
        }
        let [first, second] = amendments;
        t.resolve(source(2), first, true).unwrap();
        let last = t.view().total;
        assert_eq!(t.resolve(source(2), second, true), Err(Fault::Conflict));
        let v = t.view();
        assert_eq!(v.total, last);
        (v.unfilled, v.executable)
    });
    assert_eq!(residuals, [(None, None); 2]);
}

#[test]
fn revision_omitted_fee_cannot_adjudicate_conflicting_fees() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    let first = fill("A", "3");
    t.fill(source(1), first, "USDT").unwrap();
    t.report(source(1), report(PartiallyFilled, "3")).unwrap();
    let mut other = first;
    other.fee = Some(Fee {
        asset: "USDT",
        amount: "-0.2",
    });
    assert_eq!(t.fill(source(2), other, "USDT"), Err(Fault::Conflict));
    assert_eq!(t.view().execution_gap, Some(Fault::Conflict));
    let scan = t.begin(source(3)).unwrap();
    let bare = Fill { fee: None, ..first };
    let _ = t.page(scan, 0, &[(bare, "USDT")], true);
    check(&t, Some((PartiallyFilled, 3)), 1, 3, -1);
    let v = t.view();
    assert!(v.execution_gap.is_some() && v.executable.is_none(), "{v:?}");
    let scan = t.begin(source(4)).unwrap();
    t.page(scan, 0, &[(first, "USDT")], true).unwrap();
    assert_eq!(t.view().execution_gap, None);
    assert_eq!(t.view().executable, Some(Decimal::from(7)));
    check(&t, Some((PartiallyFilled, 3)), 1, 3, -1);
}

#[test]
fn revision_exact_association_after_refusal_requires_lookup() {
    let terms = spot(BybitDemo);
    let mut t = Scope::default()
        .tracker(terms, OWNER, Limits::default())
        .unwrap();
    let a = t.reserve(0, placement()).unwrap();
    t.transmit(a, SendState::Uncertain).unwrap();
    t.refused(OWNER, a, terms.instrument, 10).unwrap();
    assert!(!t.action(a).unwrap().needs_lookup());
    assert!(t.associate(OWNER, a, source(1).order).is_err());
    assert_eq!(t.order_id(), None);
    assert!(t.action(a).unwrap().needs_lookup());
    assert_eq!(t.refused(OWNER, a, terms.instrument, 10), Err(Fault::Stale));
    t.refused(OWNER, a, terms.instrument, 11).unwrap();
    assert!(!t.action(a).unwrap().needs_lookup());
}

#[test]
fn revision_oversize_conflicting_association_fences_placement() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    t.report(source(1), report(Live, "0")).unwrap();
    let id = "X".repeat(WIDTH + 1);
    let other = Order {
        order_id: &id,
        ..source(1).order
    };
    assert!(t.associate(OWNER, a, other).is_err());
    assert_eq!(t.order_id(), Some("123"));
    assert_eq!(
        (t.action(a).unwrap().needs_lookup(), t.view().executable),
        (true, None)
    );
    t.resolve(source(2), a, true).unwrap();
    assert_eq!(t.view().executable, Some(Decimal::from(10)));
}

#[test]
fn revision_order_reconciliation_converges_on_replay() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    t.report(source(5), report(Live, "0")).unwrap();
    assert_eq!(
        t.report(source(4), report(Cancelled, "0")),
        Err(Fault::Conflict)
    );
    t.snapshot(source(6), report(Live, "0")).unwrap();
    let reconciled = t.view();
    assert_eq!(reconciled.executable, Some(Decimal::from(10)));
    let _ = t.report(source(4), report(Cancelled, "0"));
    let _ = t.snapshot(source(6), report(Live, "0"));
    assert_eq!(t.view(), reconciled);
    assert_eq!(t.report(source(7), report(Filled, "10")), Ok(()));
}

#[test]
fn revision_action_reconciliation_converges_on_replay() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    t.report(source(1), report(Live, "0")).unwrap();
    let m = t
        .reserve(
            0,
            Intent::Amend {
                amend_id: None,
                total: Some(quantity("8", Base)),
                price: None,
                cancel_on_fail: false,
            },
        )
        .unwrap();
    t.transmit(m, SendState::Written).unwrap();
    t.resolve(source(2), m, true).unwrap();
    assert_eq!(t.resolve(source(3), m, false), Err(Fault::Conflict));
    t.resolve(source(4), m, true).unwrap();
    assert_eq!(t.view().executable, Some(Decimal::from(8)));
    let _ = t.resolve(source(3), m, false);
    let _ = t.resolve(source(4), m, true);
    assert_eq!(
        (t.action(m).unwrap().needs_lookup(), t.view().executable),
        (false, Some(Decimal::from(8)))
    );
    assert_eq!(t.resolve(source(5), m, false), Err(Fault::Conflict));
    assert!(t.action(m).unwrap().needs_lookup());
}

#[test]
fn price_tie_cannot_be_laundered_by_equal_terms() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    t.report(source(1), report(Live, "0")).unwrap();
    let [first, second, third] = ["11", "12", "11"].map(|price| {
        let m = t
            .reserve(
                0,
                Intent::Amend {
                    amend_id: None,
                    total: None,
                    price: Some(price),
                    cancel_on_fail: false,
                },
            )
            .unwrap();
        t.transmit(m, SendState::Written).unwrap();
        m
    });
    t.resolve(source(2), first, true).unwrap();
    assert_eq!(t.resolve(source(2), second, true), Err(Fault::Conflict));
    t.resolve(source(2), third, true).unwrap();
    assert_eq!(t.view().unfilled, None);
    t.resolve(source(3), first, true).unwrap();
    assert_eq!(t.view().executable, Some(Decimal::TEN));
}

#[test]
fn adjudication_keys_distinguish_new_contradictions() {
    let (mut t, a) = start(Limits::default());
    t.resolve(source(1), a, true).unwrap();
    t.report(source(5), report(Live, "0")).unwrap();
    for reason in ["one", "two"] {
        let r = Report {
            reason: Some(reason),
            ..report(Cancelled, "0")
        };
        assert_eq!(t.report(source(4), r), Err(Fault::Conflict));
        assert_eq!(t.view().order_gap, Some(Fault::Conflict));
        t.snapshot(
            source(if reason == "one" { 6 } else { 7 }),
            report(Live, "0"),
        )
        .unwrap();
        assert_eq!(t.report(source(4), r), Err(Fault::Conflict));
        assert_eq!(t.view().order_gap, None);
    }
    for key in ["456", "789"] {
        let o = Order {
            order_id: key,
            ..source(1).order
        };
        assert_eq!(t.associate(OWNER, a, o), Err(Fault::Conflict));
        assert!(t.action(a).unwrap().needs_lookup());
        t.resolve(source(if key == "456" { 8 } else { 9 }), a, true)
            .unwrap();
        assert_eq!(t.associate(OWNER, a, o), Err(Fault::Conflict));
        assert!(!t.action(a).unwrap().needs_lookup());
    }
}

#[test]
fn staged_and_live_disputed_fees_need_explicit_proof_per_id() {
    let (mut t, _) = start(Limits::default());
    let first = fill("A", "3");
    let bare = Fill { fee: None, ..first };
    let other = Fill {
        fee: Some(Fee {
            asset: "USDT",
            amount: "-0.2",
        }),
        ..first
    };
    let scan = t.begin(source(1)).unwrap();
    t.page(scan, 0, &[(first, "USDT")], false).unwrap();
    assert_eq!(
        t.page(scan, 1, &[(other, "USDT")], true),
        Err(Fault::Conflict)
    );
    let scan = t.begin(source(2)).unwrap();
    assert_eq!(
        t.page(scan, 0, &[(bare, "USDT"), (fill("B", "2"), "USDT")], true),
        Err(Fault::Incomplete)
    );
    let scan = t.begin(source(3)).unwrap();
    t.page(scan, 0, &[(first, "USDT")], true).unwrap();
    assert_eq!(t.fill(source(4), other, "USDT"), Err(Fault::Conflict));
    let scan = t.begin(source(5)).unwrap();
    t.page(scan, 0, &[(first, "USDT")], true).unwrap();
    let scan = t.begin(source(6)).unwrap();
    assert_eq!(t.fill(source(4), other, "USDT"), Err(Fault::Conflict));
    t.page(scan, 0, &[(first, "USDT")], true).unwrap();
    assert_eq!(t.view().execution_gap, None);
    assert_eq!(t.fill(source(7), other, "USDT"), Err(Fault::Conflict));
    assert_eq!(t.view().execution_gap, Some(Fault::Conflict));
}

#[test]
fn conflicting_client_replay_does_not_interrupt_recovery() {
    let (mut t, a) = start(Limits::default());
    let mut s = source(1);
    s.order.client_id = Some("A");
    t.resolve(s, a, true).unwrap();
    s.order.client_id = Some("B");
    let row = Fill {
        order: s.order,
        ..fill("X", "1")
    };
    assert_eq!(t.fill(s, row, "USDT"), Err(Fault::Conflict));
    let scan = t.begin(source(2)).unwrap();
    assert_eq!(t.fill(s, row, "USDT"), Err(Fault::Conflict));
    t.page(scan, 0, &[], true).unwrap();
    assert_eq!(t.view().execution_gap, None);
    let other = Fill {
        execution_id: "Y",
        ..row
    };
    assert_eq!(t.fill(s, other, "USDT"), Err(Fault::Conflict));
    assert_eq!(t.view().execution_gap, Some(Fault::Conflict));
}

#[test]
fn full_replay_index_never_evicts_or_guesses() {
    let (mut t, a) = start(Limits {
        attempts: 1,
        fills: 0,
        ..Limits::default()
    });
    t.resolve(source(1), a, true).unwrap();
    t.report(source(1), report(Live, "0")).unwrap();
    for revision in 2..=4 {
        assert_eq!(t.resolve(source(revision), a, false), Err(Fault::Conflict));
        assert!(t.action(a).unwrap().needs_lookup());
    }
    t.resolve(source(5), a, true).unwrap();
    for revision in [2, 3] {
        assert_eq!(t.resolve(source(revision), a, false), Err(Fault::Conflict));
        assert!(!t.action(a).unwrap().needs_lookup());
    }
    assert_eq!(t.resolve(source(4), a, false), Err(Fault::Conflict));
    assert_eq!(t.view().unfilled, None);
}

#[test]
fn audit_equal_term_proofs_are_permutation_invariant_after_one_is_disputed() {
    let results = [false, true].map(|price_only| {
        [false, true].map(|reverse| {
            let (mut t, place) = start(Limits::default());
            t.resolve(source(1), place, true).unwrap();
            t.report(source(1), report(Live, "0")).unwrap();
            let [a, b] = ["A", "B"].map(|key| {
                let intent = Intent::Amend {
                    amend_id: Some(key),
                    total: (!price_only).then(|| quantity("8", Base)),
                    price: price_only.then_some("11"),
                    cancel_on_fail: false,
                };
                let m = t.reserve(0, intent).unwrap();
                t.transmit(m, SendState::Written).unwrap();
                m
            });
            for m in if reverse { [b, a] } else { [a, b] } {
                t.resolve(source(2), m, true).unwrap();
            }
            let expected = Decimal::from(if price_only { 10 } else { 8 });
            assert_eq!(t.view().executable, Some(expected));
            // Same two actions, transmission order, effective revision and later denial.
            assert_eq!(t.resolve(source(3), a, false), Err(Fault::Conflict));
            assert!(t.action(a).unwrap().needs_lookup());
            let v = t.view();
            t.resolve(source(4), a, true).unwrap();
            assert_eq!(t.view().executable, Some(expected));
            (v.unfilled, v.executable)
        })
    });
    let [[size_ab, size_ba], [price_ab, price_ba]] = results;
    assert_eq!((size_ab, price_ab), (size_ba, price_ba));
}

#[test]
fn audit_rejected_fill_replay_preserves_saturated_scan() {
    let (mut t, _) = start(Limits {
        overlap: 1,
        ..Limits::default()
    });
    let accepted = Fill {
        fee: None,
        ..fill("A", "3")
    };
    let rejected = fill("A", "4");
    t.fill(source(1), accepted, "USDT").unwrap();
    assert_eq!(t.fill(source(2), rejected, "USDT"), Err(Fault::Conflict));
    let page = [(accepted, "USDT")];
    let scan = t.begin(source(3)).unwrap();
    t.page(scan, 0, &page, true).unwrap();
    let scan = t.begin(source(4)).unwrap();
    t.fill(source(5), fill("B", "2"), "USDT").unwrap();
    assert_eq!(t.high_water().overlap, 1);
    // A changed quantity makes this an exact replay of a rejected fact,
    // even though the row also carries a fee missing from the accepted fill.
    let replay = t.fill(source(2), rejected, "USDT");
    let join = t.page(scan, 0, &page, true);
    assert_eq!((replay, join), (Err(Fault::Conflict), Ok(())));
    assert_eq!(t.view().execution_gap, None);
    assert_eq!(t.execution("A").unwrap().fee, None);
    check(&t, None, 2, 5, -1);
}

#[test]
fn audit_history_fee_conflict_then_equivalent_live_replay() {
    let (mut t, place) = start(Limits::default());
    t.resolve(source(1), place, true).unwrap();
    let accepted = fill("A", "3");
    let rejected = Fill {
        fee: Some(Fee {
            asset: "USDT",
            amount: "-0.2",
        }),
        ..accepted
    };
    t.fill(source(1), accepted, "USDT").unwrap();
    t.report(source(1), report(PartiallyFilled, "3")).unwrap();
    let scan = t.begin(source(2)).unwrap();
    assert_eq!(
        t.page(scan, 0, &[(rejected, "USDT")], true),
        Err(Fault::Conflict)
    );
    let scan = t.begin(source(3)).unwrap();
    t.page(scan, 0, &[(accepted, "USDT")], true).unwrap();
    assert_eq!(t.view().executable, Some(Decimal::from(7)));
    // Both adapters supply the same financial revision in this fixture.
    assert_eq!(t.fill(source(2), rejected, "USDT"), Err(Fault::Conflict));
    assert_eq!(
        (t.view().execution_gap, t.view().executable),
        (None, Some(Decimal::from(7)))
    );
    check(&t, Some((PartiallyFilled, 3)), 1, 3, -1);
    assert_eq!(t.fill(source(4), rejected, "USDT"), Err(Fault::Conflict));
    assert_eq!(t.view().execution_gap, Some(Fault::Conflict));
}

#[test]
fn equal_proof_disputes_survive_partial_reconfirmation_and_field_replacement() {
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let (mut t, a) = start(Limits::default());
        t.resolve(source(1), a, true).unwrap();
        t.report(source(1), report(Live, "0")).unwrap();
        let proofs = [
            (Some("8"), Some("11")),
            (Some("8"), None),
            (None, Some("11")),
            (Some("9"), None),
        ]
        .map(|(size, price)| {
            let m = t
                .reserve(
                    0,
                    Intent::Amend {
                        amend_id: None,
                        total: size.map(|q| quantity(q, Base)),
                        price,
                        cancel_on_fail: false,
                    },
                )
                .unwrap();
            t.transmit(m, SendState::Written).unwrap();
            m
        });
        for i in order {
            t.resolve(source(2), proofs[i], true).unwrap()
        }
        for p in &proofs[..3] {
            assert_eq!(t.resolve(source(3), *p, false), Err(Fault::Conflict));
            assert_eq!(t.view().unfilled, None);
        }
        t.resolve(source(4), proofs[3], true).unwrap();
        t.resolve(source(5), proofs[0], true).unwrap();
        assert_eq!(t.view().unfilled, None);
        t.resolve(source(5), proofs[2], true).unwrap();
        assert_eq!(t.view().executable, Some(Decimal::from(9)));
        assert!(t.action(proofs[1]).unwrap().needs_lookup());
        assert_eq!(t.resolve(source(6), proofs[2], false), Err(Fault::Conflict));
        assert_eq!(t.view().executable, None);
    }
}

#[test]
fn history_and_live_conflicts_share_only_exact_financial_identity() {
    for delayed in [true, false] {
        let (mut t, _) = start(Limits::default());
        let good = fill("A", "2");
        let bad = fill("A", "3");
        if !delayed {
            t.fill(source(1), good, "USDT").unwrap()
        }
        let scan = t.begin(source(2)).unwrap();
        if delayed {
            t.page(scan, 0, &[(bad, "USDT")], false).unwrap();
            t.fill(source(3), good, "USDT").unwrap();
            assert_eq!(t.page(scan, 1, &[], true), Err(Fault::Conflict));
        } else {
            assert_eq!(
                t.page(scan, 0, &[(bad, "USDT")], true),
                Err(Fault::Conflict)
            );
        }
        let scan = t.begin(source(4)).unwrap();
        t.page(scan, 0, &[(good, "USDT")], true).unwrap();
        let mut s = source(2);
        s.order.client_id = Some("later");
        let replay = Fill {
            order: s.order,
            ..bad
        };
        assert_eq!(t.fill(s, replay, "USDT"), Err(Fault::Conflict));
        assert_eq!(t.view().execution_gap, None);
        assert_eq!(
            t.fill(
                s,
                Fill {
                    price: "11",
                    ..replay
                },
                "USDT"
            ),
            Err(Fault::Conflict)
        );
        assert_eq!(t.view().execution_gap, Some(Fault::Conflict));
    }
}

#[test]
fn comparable_order_sources_preserve_rejection_but_new_payload_disputes() {
    for snapshot_first in [true, false] {
        let (mut t, _) = start(Limits::default());
        t.report(source(5), report(Live, "0")).unwrap();
        let bad = report(Cancelled, "0");
        for first in [true, false] {
            let result = if first == snapshot_first {
                t.snapshot(source(4), bad)
            } else {
                t.report(source(4), bad)
            };
            assert_eq!(result, Err(Fault::Conflict));
            if first {
                t.snapshot(source(6), report(Live, "0")).unwrap()
            }
            assert_eq!(t.view().order_gap, None);
        }
        assert_eq!(
            t.snapshot(
                source(4),
                Report {
                    reason: Some("different"),
                    ..bad
                }
            ),
            Err(Fault::Conflict)
        );
        assert_eq!(t.view().order_gap, Some(Fault::Conflict));
    }
}

#[test]
fn zero_overlap_distinguishes_conflict_from_valid_enrichment() {
    for conflicting in [true, false] {
        let (mut t, _) = start(Limits {
            overlap: 0,
            ..Limits::default()
        });
        t.fill(
            source(1),
            Fill {
                fee: None,
                ..fill("A", "2")
            },
            "USDT",
        )
        .unwrap();
        let scan = t.begin(source(2)).unwrap();
        let changed = fill("A", if conflicting { "3" } else { "2" });
        let fault = if conflicting {
            Fault::Conflict
        } else {
            Fault::Capacity
        };
        assert_eq!(t.fill(source(3), changed, "USDT"), Err(fault));
        assert_eq!(t.view().execution_gap, Some(fault));
        assert_eq!(t.page(scan, 0, &[], true), Err(Fault::Stale));
        assert_eq!(t.execution("A").unwrap().fee, None);
        assert_eq!(t.high_water().overlap, 0);
    }
}

#[test]
fn rejected_history_client_and_absence_survive_live_replay() {
    for wrong_client in [true, false] {
        let (mut t, a) = start(Limits::default());
        let mut s = source(1);
        s.order.client_id = Some("accepted");
        t.resolve(s, a, true).unwrap();
        let scan = t.begin(source(2)).unwrap();
        t.page(scan, 0, &[], true).unwrap();
        let mut incoming = source(2);
        if wrong_client {
            incoming.order.client_id = Some("different")
        }
        let row = Fill {
            order: incoming.order,
            ..fill("A", "1")
        };
        let scan = t.begin(source(2)).unwrap();
        assert_eq!(
            t.page(scan, 0, &[(row, "USDT")], true),
            Err(Fault::Conflict)
        );
        let scan = t.begin(source(3)).unwrap();
        t.page(scan, 0, &[], true).unwrap();
        assert_eq!(t.fill(incoming, row, "USDT"), Err(Fault::Conflict));
        assert_eq!(t.view().execution_gap, None);
        assert_eq!(
            t.fill(incoming, Fill { price: "11", ..row }, "USDT"),
            Err(Fault::Conflict)
        );
        assert_eq!(t.view().execution_gap, Some(Fault::Conflict));
    }
}
