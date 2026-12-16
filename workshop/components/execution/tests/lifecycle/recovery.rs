//! Interactions between independent rejection reasons. Every observation
//! is synthetic and scoped to the same simulated placement.
use super::*;

fn partial() -> Tracker<'static> {
    let (mut t, p) = start(Limits::default());
    t.resolve(source(1), p, true).unwrap();
    t.fill(source(7), fill("F", "4"), "USDT").unwrap();
    t.report(source(7), report(PartiallyFilled, "4")).unwrap();
    t
}

#[test]
fn backdating_cannot_expose_a_price_hidden_by_a_quantity_veto() {
    for quote in ["10", "11", "12"] {
        for late in [false, true] {
            let mut t = partial();
            let a = audit_amend(&mut t, Some("3"), Some(quote));
            let b = audit_amend(&mut t, Some("7"), None);
            let c = audit_amend(&mut t, None, Some("12"));
            t.resolve(source(5), c, true).unwrap();
            if !late {
                assert_eq!(t.resolve(source(3), a, true), Err(Fault::Conflict));
                assert_eq!(t.view().price, Some(12.into()));
                assert_eq!(t.view().executable, Some(6.into()));
            }
            t.resolve(source(2), c, true).unwrap();
            t.resolve(source(4), b, true).unwrap();
            if late {
                t.resolve(source(3), a, true).unwrap();
                assert_eq!(
                    t.view().price,
                    Some(Decimal::from(quote.parse::<i32>().unwrap()))
                );
                assert_eq!(t.view().executable, Some(3.into()));
            } else {
                assert_eq!(t.view().order_gap, Some(Fault::Conflict));
                assert_eq!(t.view().executable, None);
            }
            let fresh = audit_amend(&mut t, None, Some("13"));
            t.resolve(source(6), fresh, true).unwrap();
            assert_eq!(t.view().price, Some(13.into()));
            assert_eq!(t.view().executable, Some(3.into()));
        }
    }
}

#[test]
fn rejected_backdate_survives_a_later_valid_total() {
    for late in [false, true] {
        let mut t = partial();
        let a = audit_amend(&mut t, Some("8"), Some("11"));
        let b = audit_amend(&mut t, Some("3"), Some("12"));
        let c = audit_amend(&mut t, Some("7"), None);
        t.resolve(source(5), a, true).unwrap();
        t.resolve(source(3), b, true).unwrap();
        if !late {
            assert_eq!(t.resolve(source(2), a, true), Err(Fault::Conflict));
        }
        t.resolve(source(4), c, true).unwrap();
        if late {
            t.resolve(source(2), a, true).unwrap();
        }
        t.resolve(source(6), a, true).unwrap();
        if late {
            assert_eq!(
                (t.view().executable, t.view().price),
                (Some(3.into()), Some(12.into()))
            );
        } else {
            assert_eq!(t.view().executable, None);
            assert_eq!(t.view().order_gap, Some(Fault::Conflict));
        }
    }
}

#[test]
fn positive_evidence_after_refusal_cannot_authorize_prior_terms() {
    for price in [false, true] {
        for by_reply in [false, true] {
            let (mut t, p) = start(Limits::default());
            t.resolve(source(1), p, true).unwrap();
            t.report(source(1), report(Live, "0")).unwrap();
            let a = audit_amend(&mut t, (!price).then_some("8"), price.then_some("8"));
            if by_reply {
                t.record(a, OWNER, None, 0, receipt(Decision::Rejected))
                    .unwrap();
            } else {
                t.resolve(source(3), a, false).unwrap();
            }
            assert_eq!(t.view().executable, Some(10.into()));
            for r in [2, 4, 2] {
                assert_eq!(t.resolve(source(r), a, true), Err(Fault::Conflict));
                assert!(t.action(a).unwrap().needs_lookup());
                assert_eq!(t.view().order_gap, Some(Fault::Conflict));
                assert_eq!(t.view().executable, None);
            }
            let fresh = audit_amend(&mut t, (!price).then_some("7"), price.then_some("7"));
            t.resolve(source(5), fresh, true).unwrap();
            assert_eq!(
                t.view().executable,
                Some(Decimal::from(if price { 10 } else { 7 }))
            );
            assert_eq!(
                t.view().price,
                Some(Decimal::from(if price { 7 } else { 10 }))
            );
        }
    }
}

#[test]
fn stale_positive_bounds_time_even_without_an_accepted_effect() {
    for late in [false, true] {
        let (mut t, p) = start(Limits::default());
        let mut bound = source(1);
        bound.order.client_id = Some("X");
        t.resolve(bound, p, true).unwrap();
        t.report(source(1), report(Live, "0")).unwrap();
        let a = audit_amend(&mut t, Some("8"), None);
        let b = audit_amend(&mut t, Some("9"), None);
        let mut other = source(4);
        other.order.client_id = Some("Y");
        assert_eq!(t.resolve(other, a, true), Err(Fault::Conflict));
        // The bad client alone has no authority over the placement.
        assert_eq!(t.view().executable, Some(10.into()));
        if !late {
            assert_eq!(t.resolve(source(2), a, true), Err(Fault::Stale));
            assert_eq!(t.view().executable, None);
        }
        t.resolve(source(3), b, true).unwrap();
        t.resolve(source(5), a, true).unwrap();
        if late {
            assert_eq!(t.resolve(source(2), a, true), Err(Fault::Stale));
        }
        assert_eq!(t.view().order_gap, Some(Fault::Conflict));
        assert_eq!(t.view().executable, None);
        let replacement = audit_amend(&mut t, Some("6"), None);
        t.resolve(source(6), replacement, true).unwrap();
        assert_eq!(t.view().executable, Some(6.into()));
    }
}

#[test]
fn wrong_client_does_not_mask_an_over_total_fill() {
    for history in [false, true] {
        for occupied in [false, true] {
            let (mut t, p) = start(Limits::default());
            let mut bound = source(1);
            bound.order.client_id = Some("X");
            t.resolve(bound, p, true).unwrap();
            let b = fill("B", "2");
            if occupied {
                t.fill(source(1), b, "USDT").unwrap();
            }
            let size = if occupied { "9" } else { "11" };
            let a = fill("A", size);
            let mut bad = a;
            bad.order.client_id = Some("Y");
            let result = if history {
                let scan = t.begin(source(2)).unwrap();
                t.page(scan, 0, &[(bad, "USDT")], true)
            } else {
                let mut s = source(2);
                s.order = bad.order;
                t.fill(s, bad, "USDT")
            };
            assert_eq!(result, Err(Fault::Conflict));
            let amend = audit_amend(&mut t, Some("12"), None);
            t.resolve(source(3), amend, true).unwrap();
            let scan = t.begin(source(4)).unwrap();
            let rows = [(bare_a(size), "USDT"), (b, "USDT")];
            t.page(scan, 0, &rows[..1 + usize::from(occupied)], true)
                .unwrap();
            assert_eq!(t.fill(source(2), a, "USDT"), Err(Fault::Conflict));
            assert_eq!(t.execution("A").unwrap().fee, None);
            assert_eq!(t.execution("A").unwrap().known_by, 4);
            assert_eq!(t.view().execution_gap, None);
        }
    }
}

#[test]
fn pure_client_dispute_does_not_charge_a_duplicate_twice() {
    for history in [false, true] {
        let (mut t, p) = start(Limits::default());
        let mut bound = source(1);
        bound.order.client_id = Some("X");
        t.resolve(bound, p, true).unwrap();
        t.fill(source(1), bare_a("8"), "USDT").unwrap();
        let a = fill("A", "8");
        let mut bad = a;
        bad.order.client_id = Some("Y");
        let result = if history {
            let scan = t.begin(source(2)).unwrap();
            t.page(scan, 0, &[(bad, "USDT")], true)
        } else {
            let mut s = source(2);
            s.order = bad.order;
            t.fill(s, bad, "USDT")
        };
        assert_eq!(result, Err(Fault::Conflict));
        let scan = t.begin(source(3)).unwrap();
        t.page(scan, 0, &[(bare_a("8"), "USDT")], true).unwrap();
        t.fill(source(2), a, "USDT").unwrap();
        check(&t, None, 1, 8, -1);
        assert_eq!(t.view().execution_gap, None);
    }
}

#[test]
fn independent_staged_quantity_survives_client_refusal() {
    for path in 0..3 {
        for size in ["8", "9"] {
            let (mut t, p) = start(Limits::default());
            let mut bound = source(1);
            bound.order.client_id = Some("X");
            t.resolve(bound, p, true).unwrap();
            let b = fill("B", "2");
            let mut wrong = fill("A", size);
            wrong.order.client_id = Some("Y");
            let scan = t.begin(source(2)).unwrap();
            let rows = [(b, "USDT"), (wrong, "USDT")];
            if path != 0 {
                t.page(scan, 0, &rows[..1], false).unwrap();
            }
            let rejected = match path {
                0 => t.page(scan, 0, &rows, true),
                1 => t.page(scan, 1, &rows[1..], true),
                _ => {
                    let mut s = source(2);
                    s.order = wrong.order;
                    t.fill(s, wrong, "USDT")
                }
            };
            assert_eq!(rejected, Err(Fault::Conflict));
            let amend = audit_amend(&mut t, Some("12"), None);
            t.resolve(source(3), amend, true).unwrap();
            let scan = t.begin(source(4)).unwrap();
            let mut bare = b;
            bare.fee = None;
            t.page(scan, 0, &[(bare, "USDT"), (bare_a(size), "USDT")], true)
                .unwrap();
            for row in [fill("A", size), b] {
                let result = t.fill(source(2), row, "USDT");
                if size == "9" {
                    assert_eq!(result, Err(Fault::Conflict), "path={path}");
                } else {
                    result.unwrap();
                }
            }
            for key in ["A", "B"] {
                let row = t.execution(key).unwrap();
                assert_eq!(row.known_by, if size == "9" { 4 } else { 2 });
                assert_eq!(row.fee.is_none(), size == "9");
            }
            assert_eq!(t.view().execution_gap, None);
        }
    }
}

#[test]
fn independent_cumulative_veto_before_fill_coverage() {
    let (mut t, p) = start(Limits::default());
    t.resolve(source(1), p, true).unwrap();
    t.report(source(7), report(PartiallyFilled, "4")).unwrap();
    let a = audit_amend(&mut t, Some("3"), Some("11"));
    let b = audit_amend(&mut t, Some("7"), None);
    let c = audit_amend(&mut t, None, Some("12"));
    t.resolve(source(5), c, true).unwrap();
    assert_eq!(t.resolve(source(3), a, true), Err(Fault::Conflict));
    t.resolve(source(2), c, true).unwrap();
    t.resolve(source(4), b, true).unwrap();
    t.fill(source(8), fill("F", "4"), "USDT").unwrap();
    assert_eq!(t.view().order_gap, Some(Fault::Conflict));
    assert_eq!(t.view().executable, None);
    let fresh = audit_amend(&mut t, None, Some("13"));
    t.resolve(source(9), fresh, true).unwrap();
    assert_eq!(t.view().executable, Some(3.into()));
}

#[test]
fn independent_refused_amendment_needs_both_replacements() {
    for price in [false, true] {
        let (mut t, p) = start(Limits::default());
        t.resolve(source(1), p, true).unwrap();
        t.report(source(1), report(Live, "0")).unwrap();
        let a = audit_amend(&mut t, Some("8"), Some("11"));
        t.resolve(source(2), a, false).unwrap();
        assert_eq!(t.resolve(source(3), a, true), Err(Fault::Conflict));
        for (r, field) in [(4, price), (5, !price)] {
            let x = audit_amend(&mut t, (!field).then_some("7"), field.then_some("12"));
            t.resolve(source(r), x, true).unwrap();
            assert_eq!(t.view().executable, (r == 5).then_some(7.into()));
        }
        assert_eq!(t.resolve(source(3), a, true), Err(Fault::Conflict));
        assert_eq!(t.view().executable, Some(7.into()));
        assert_eq!(t.view().price, Some(12.into()));
    }
}

#[test]
fn independent_overlap_conflict_survives_aggregate_veto() {
    for live in [true, false] {
        let (mut t, p) = start(Limits::default());
        let mut bound = source(1);
        bound.order.client_id = Some("X");
        t.resolve(bound, p, true).unwrap();
        t.fill(source(1), bare_a("8"), "USDT").unwrap();
        let a = fill("A", "8");
        let scan = t.begin(source(2)).unwrap();
        t.page(scan, 0, &[(a, "USDT"), (fill("B", "3"), "USDT")], false)
            .unwrap();
        let mut wrong = a;
        wrong.order.client_id = Some("Y");
        wrong.price = "9";
        let result = if live {
            let mut s = source(2);
            s.order = wrong.order;
            t.fill(s, wrong, "USDT")
        } else {
            t.page(scan, 1, &[(wrong, "USDT")], true)
        };
        assert_eq!(result, Err(Fault::Conflict));
        let scan = t.begin(source(3)).unwrap();
        t.page(scan, 0, &[(bare_a("8"), "USDT")], true).unwrap();
        assert_eq!(t.fill(source(2), a, "USDT"), Err(Fault::Conflict));
        assert_eq!(t.execution("A").unwrap().fee, None);
        assert_eq!(t.view().execution_gap, None);
    }
}

#[test]
fn independent_smaller_row_cannot_hide_staged_excess() {
    let (mut t, p) = start(Limits::default());
    let mut bound = source(1);
    bound.order.client_id = Some("X");
    t.resolve(bound, p, true).unwrap();
    let b = fill("B", "2");
    let mut smaller = bare_a("8");
    smaller.order.client_id = Some("Y");
    let scan = t.begin(source(2)).unwrap();
    assert_eq!(
        t.page(
            scan,
            0,
            &[(bare_a("9"), "USDT"), (b, "USDT"), (smaller, "USDT")],
            true
        ),
        Err(Fault::Conflict)
    );
    let mut bare = b;
    bare.fee = None;
    let scan = t.begin(source(3)).unwrap();
    t.page(scan, 0, &[(bare_a("8"), "USDT"), (bare, "USDT")], true)
        .unwrap();
    assert_eq!(t.fill(source(2), b, "USDT"), Err(Fault::Conflict));
    assert_eq!(t.execution("B").unwrap().fee, None);
    assert_eq!(t.view().execution_gap, None);
}

#[test]
fn agreeing_veto_cannot_settle_an_intervening_price() {
    for late in [false, true] {
        let mut t = partial();
        let a = audit_amend(&mut t, Some("8"), Some("11"));
        let b = audit_amend(&mut t, Some("3"), Some("10"));
        let c = audit_amend(&mut t, Some("7"), None);
        if late {
            t.resolve(source(3), a, true).unwrap();
            assert_eq!(t.resolve(source(3), c, true), Err(Fault::Conflict));
            t.resolve(source(5), c, true).unwrap();
            t.resolve(source(2), b, true).unwrap();
            t.resolve(source(4), b, true).unwrap();
            assert_eq!(t.view().price, Some(11.into()));
            assert_eq!(t.view().executable, Some(3.into()));
        } else {
            assert_eq!(t.resolve(source(2), b, true), Err(Fault::Conflict));
            t.resolve(source(3), c, true).unwrap();
            assert_eq!(t.resolve(source(4), b, true), Err(Fault::Conflict));
            assert_eq!(t.view().executable, Some(3.into()));
            // The total tie also challenges the price between the accepted
            // placement and the later agreeing veto. C confirms only size.
            assert_eq!(t.resolve(source(3), a, true), Err(Fault::Conflict));
            t.resolve(source(5), c, true).unwrap();
            assert_eq!(t.view().order_gap, Some(Fault::Conflict));
            assert_eq!(t.view().executable, None);
        }
        let fresh = audit_amend(&mut t, None, Some("12"));
        t.resolve(source(6), fresh, true).unwrap();
        assert_eq!(t.view().price, Some(12.into()));
        assert_eq!(t.view().executable, Some(3.into()));
    }
}

#[test]
fn agreeing_vetoes_preserve_the_same_price_witness() {
    let mut t = partial();
    let a = audit_amend(&mut t, Some("3"), Some("10"));
    let b = audit_amend(&mut t, Some("2"), Some("10"));
    for (revision, amendment) in [(4, a), (3, b)] {
        assert_eq!(
            t.resolve(source(revision), amendment, true),
            Err(Fault::Conflict)
        );
        assert_eq!(t.view().price, Some(10.into()));
        assert_eq!(t.view().executable, Some(6.into()));
    }
}

fn replay_after_retirement(t: &mut Tracker<'_>, size: &'static str, veto: bool) {
    let a = audit_amend(t, Some("12"), None);
    t.resolve(source(4), a, true).unwrap();
    let b = fill("B", "2");
    let bare_b = Row { fee: None, ..b };
    let scan = t.begin(source(5)).unwrap();
    t.page(scan, 0, &[(bare_a(size), "USDT"), (bare_b, "USDT")], true)
        .unwrap();
    let before = *t.execution("B").unwrap();
    let result = t.fill(source(2), b, "USDT");
    if veto {
        assert_eq!(result, Err(Fault::Conflict));
        assert_eq!(t.execution("B"), Some(&before));
        assert_eq!(t.fee("USDT"), None);
    } else {
        result.unwrap();
        assert_eq!(t.execution("B").unwrap().known_by, 2);
        assert_eq!(t.fee("USDT"), Some(Decimal::new(-1, 1)));
    }
    assert_eq!(t.view().execution_gap, None);
}

#[test]
fn late_client_binding_cannot_hide_staged_excess() {
    for size in ["8", "9"] {
        for finish in [true, false] {
            let (mut t, p) = start(Limits::default());
            t.resolve(source(1), p, true).unwrap();
            let scan = t.begin(source(2)).unwrap();
            let mut a = fill("A", size);
            a.order.client_id = Some("Y");
            t.page(scan, 0, &[(a, "USDT"), (fill("B", "2"), "USDT")], false)
                .unwrap();
            let mut bound = source(3);
            bound.order.client_id = Some("X");
            t.resolve(bound, p, true).unwrap();
            if finish {
                assert_eq!(t.page(scan, 1, &[], true), Err(Fault::Conflict));
            } else {
                t.interrupt(scan).unwrap();
            }
            replay_after_retirement(&mut t, size, size == "9");
            let result = t.fill(source(2), fill("A", size), "USDT");
            if size == "9" {
                assert_eq!(result, Err(Fault::Conflict));
                assert_eq!(t.execution("A").unwrap().known_by, 5);
            } else {
                result.unwrap();
            }
        }
    }
}

#[test]
fn either_conflicting_quantity_can_exceed_the_join_limit() {
    for (first, second, veto) in [("9", "8", true), ("8", "9", true), ("8", "7", false)] {
        let (mut t, p) = start(Limits::default());
        t.resolve(source(1), p, true).unwrap();
        let scan = t.begin(source(2)).unwrap();
        t.page(
            scan,
            0,
            &[(bare_a(first), "USDT"), (fill("B", "2"), "USDT")],
            false,
        )
        .unwrap();
        assert_eq!(
            t.page(scan, 1, &[(bare_a(second), "USDT")], true),
            Err(Fault::Conflict)
        );
        replay_after_retirement(&mut t, "8", veto);
    }
}

#[test]
fn a_smaller_live_row_cannot_hide_staged_excess() {
    for size in ["9", "7"] {
        let (mut t, p) = start(Limits::default());
        t.resolve(source(1), p, true).unwrap();
        let scan = t.begin(source(2)).unwrap();
        t.page(
            scan,
            0,
            &[(bare_a(size), "USDT"), (fill("B", "2"), "USDT")],
            false,
        )
        .unwrap();
        t.fill(source(3), bare_a("8"), "USDT").unwrap();
        assert_eq!(t.page(scan, 1, &[], true), Err(Fault::Conflict));
        replay_after_retirement(&mut t, "8", size == "9");
    }
}

#[test]
fn stale_restart_does_not_consume_an_over_limit_walk() {
    let (mut t, p) = start(Limits::default());
    t.resolve(source(1), p, true).unwrap();
    let scan = t.begin(source(2)).unwrap();
    t.page(
        scan,
        0,
        &[(bare_a("9"), "USDT"), (fill("B", "2"), "USDT")],
        false,
    )
    .unwrap();
    assert_eq!(t.begin(source(2)), Err(Fault::Stale));
    assert_eq!(t.page(scan, 1, &[], true), Err(Fault::Conflict));
    replay_after_retirement(&mut t, "9", true);
}

#[test]
fn over_limit_history_cannot_hide_behind_missing_membership() {
    for size in ["8", "9"] {
        let (mut t, p) = start(Limits::default());
        t.resolve(source(1), p, true).unwrap();
        t.fill(source(1), bare_a(size), "USDT").unwrap();
        let scan = t.begin(source(2)).unwrap();
        // Missing A hides a contradiction when A and B exceed the limit.
        let result = t.page(scan, 0, &[(fill("B", "2"), "USDT")], true);
        assert!(matches!(result, Err(Fault::Incomplete | Fault::Conflict)));
        replay_after_retirement(&mut t, size, size == "9");
    }
}

#[test]
fn independent_partial_denial_survives_agreeing_veto_and_replay() {
    // At four filled, a proposed total of three cannot take effect.
    // Its agreeing price at five must not obscure the disputed price at three.
    for veto_first in [false, true] {
        for price_first in [false, true] {
            let mut t = partial();
            let a = audit_amend(&mut t, Some("8"), Some("11"));
            let veto = audit_amend(&mut t, Some("3"), Some("10"));
            t.resolve(source(2), a, false).unwrap();
            if veto_first {
                assert_eq!(t.resolve(source(5), veto, true), Err(Fault::Conflict));
                assert_eq!(t.view().executable, Some(6.into()));
            }
            assert_eq!(t.resolve(source(3), a, true), Err(Fault::Conflict));
            if !veto_first {
                assert_eq!(t.resolve(source(5), veto, true), Err(Fault::Conflict));
            }
            assert_eq!(t.view().executable, None);
            for (at, price) in [(8, price_first), (9, !price_first)] {
                let fresh = audit_amend(&mut t, (!price).then_some("7"), price.then_some("12"));
                t.resolve(source(at), fresh, true).unwrap();
                let expected = (at == 9).then_some(3.into());
                assert_eq!(t.view().executable, expected);
                t.resolve(source(at), fresh, true).unwrap();
                assert_eq!(t.resolve(source(3), a, true), Err(Fault::Conflict));
                assert_eq!(t.resolve(source(5), veto, true), Err(Fault::Stale));
                assert_eq!(t.view().executable, expected);
            }
            assert_eq!(t.view().price, Some(12.into()));
            assert_eq!(t.view().unfilled, Some(3.into()));
        }
    }
}

#[test]
fn capacity_does_not_hide_a_decoded_quantity_veto() {
    for live in [false, true] {
        for size in ["8", "9"] {
            let (mut t, p) = start(Limits {
                staging: 1,
                fills: 2,
                overlap: 0,
                ..Limits::default()
            });
            t.resolve(source(1), p, true).unwrap();
            let b = fill("B", "2");
            let scan = t.begin(source(2)).unwrap();
            t.page(scan, 0, &[(b, "USDT")], false).unwrap();
            let refusal = if live {
                t.fill(source(3), bare_a(size), "USDT")
            } else {
                t.page(scan, 1, &[(bare_a(size), "USDT")], true)
            };
            assert_eq!(refusal, Err(Fault::Capacity));
            let same = t.begin(source(if live { 3 } else { 2 }));
            if size == "9" {
                assert_eq!(same, Err(Fault::Stale));
            } else {
                t.interrupt(same.unwrap()).unwrap();
            }
            let amend = audit_amend(&mut t, Some("12"), None);
            t.resolve(source(4), amend, true).unwrap();
            let mut bare = b;
            bare.fee = None;
            let scan = t.begin(source(5)).unwrap();
            t.page(scan, 0, &[(bare, "USDT")], true).unwrap();
            let replay = t.fill(source(2), b, "USDT");
            if size == "9" {
                assert_eq!(replay, Err(Fault::Conflict), "live={live}");
                assert_eq!(t.execution("B").unwrap().known_by, 5);
                assert_eq!(t.execution("B").unwrap().fee, None);
            } else {
                replay.unwrap();
                assert_eq!(t.execution("B").unwrap().known_by, 2);
                assert!(t.execution("B").unwrap().fee.is_some());
            }
            assert_eq!(t.view().execution_gap, None);
        }
    }
}
