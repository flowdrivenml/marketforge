//! Rejected observations cannot create contradictory actionable terms
//! or silently acquire authority as fee enrichment after a cutover.
use super::*;

#[test]
fn audit_cross_client_discarded_fee_replay() {
    for split in [false, true] {
        let (mut t, _) = start(Limits::default());
        let scan = t.begin(source(2)).unwrap();
        let mut b = fill("B", "2");
        b.order.client_id = Some("X");
        let a = fill("A", "3");
        let mut bad = bare_a("4");
        bad.order.client_id = Some("Y");
        let rows = [(a, "USDT"), (b, "USDT"), (bad, "USDT")];
        let offset = if split {
            t.page(scan, 0, &rows[..2], false).unwrap();
            2
        } else {
            0
        };
        assert_eq!(
            t.page(scan, u64::from(split), &rows[offset..], true),
            Err(Fault::Conflict)
        );
        let scan = t.begin(source(3)).unwrap();
        t.page(scan, 0, &[(bare_a("3"), "USDT")], true).unwrap();
        assert_eq!(t.fill(source(2), a, "USDT"), Err(Fault::Conflict));
        assert_eq!(t.execution("A").unwrap().fee, None);
        assert_eq!(t.execution("A").unwrap().known_by, 3);
        assert_eq!(t.view().execution_gap, None);
    }
}

#[test]
fn audit_total_veto_is_path_independent() {
    for history in [false, true] {
        let (mut t, p) = start(Limits::default());
        t.resolve(source(1), p, true).unwrap();
        let a = fill("A", "11");
        let result = if history {
            let scan = t.begin(source(2)).unwrap();
            t.page(scan, 0, &[(a, "USDT")], true)
        } else {
            t.fill(source(2), a, "USDT")
        };
        assert_eq!(result, Err(Fault::Conflict));
        let amend = audit_amend(&mut t, Some("12"), None);
        t.resolve(source(3), amend, true).unwrap();
        let scan = t.begin(source(4)).unwrap();
        t.page(scan, 0, &[(bare_a("11"), "USDT")], true).unwrap();
        assert_eq!(
            t.fill(source(2), a, "USDT"),
            Err(Fault::Conflict),
            "history={history}"
        );
        assert_eq!(t.execution("A").unwrap().known_by, 4);
        assert_eq!(t.execution("A").unwrap().fee, None);
        assert_eq!(t.view().execution_gap, None);
    }
}

#[test]
fn audit_reordered_lower_positive_does_not_depend_on_witness_arrival() {
    for price in [false, true] {
        for witness_first in [false, true] {
            let (mut t, p) = start(Limits::default());
            t.resolve(source(1), p, true).unwrap();
            t.report(source(1), report(Live, "0")).unwrap();
            let [a, b, c, d] = ["8", "9", "7", "6"]
                .map(|v| audit_amend(&mut t, (!price).then_some(v), price.then_some(v)));
            t.resolve(source(6), d, true).unwrap();
            assert_eq!(t.resolve(source(6), a, true), Err(Fault::Conflict));
            t.resolve(source(2), d, true).unwrap();
            if witness_first {
                t.resolve(source(3), b, true).unwrap();
            }
            assert_eq!(t.resolve(source(3), a, true), Err(Fault::Stale));
            if !witness_first {
                t.resolve(source(3), b, true).unwrap();
            }
            t.resolve(source(5), c, true).unwrap();
            t.resolve(source(8), a, true).unwrap();
            let before = t.view();
            assert_eq!(t.resolve(source(3), a, true), Err(Fault::Stale));
            assert_eq!(t.view(), before);
            assert_eq!(before.executable, None);
            assert_eq!(before.order_gap, Some(Fault::Conflict));
        }
    }
}

#[test]
fn audit_history_total_conflict_preserves_joined_live_identity() {
    let (mut t, p) = start(Limits::default());
    t.resolve(source(1), p, true).unwrap();
    let b = fill("B", "2");
    let scan = t.begin(source(2)).unwrap();
    t.fill(source(3), b, "USDT").unwrap();
    let a = fill("A", "9");
    assert_eq!(t.page(scan, 0, &[(a, "USDT")], true), Err(Fault::Conflict));
    let amend = audit_amend(&mut t, Some("12"), None);
    t.resolve(source(4), amend, true).unwrap();
    let scan = t.begin(source(5)).unwrap();
    t.page(scan, 0, &[(bare_a("9"), "USDT"), (b, "USDT")], true)
        .unwrap();
    // B came from the live side of the rejected join.
    t.fill(source(3), b, "USDT").unwrap();
    assert_eq!(t.fill(source(2), a, "USDT"), Err(Fault::Conflict));
    assert_eq!(t.execution("A").unwrap().known_by, 5);
    assert_eq!(t.execution("A").unwrap().fee, None);
    assert_eq!(t.view().execution_gap, None);
}

#[test]
fn audit_intervening_denial_does_not_hide_earlier_positive() {
    let (mut t, p) = start(Limits::default());
    t.resolve(source(1), p, true).unwrap();
    t.report(source(1), report(Live, "0")).unwrap();
    let [a, b] = ["8", "9"].map(|v| audit_amend(&mut t, Some(v), None));
    t.resolve(source(4), a, true).unwrap();
    t.resolve(source(3), b, true).unwrap();
    assert_eq!(t.resolve(source(5), a, false), Err(Fault::Conflict));
    assert_eq!(t.resolve(source(2), a, true), Err(Fault::Stale));
    t.resolve(source(6), a, true).unwrap();
    assert_eq!(t.view().executable, None);
    assert_eq!(t.view().order_gap, Some(Fault::Conflict));
    // Once the denial is resolved, a valid earlier proof can be admitted.
    t.resolve(source(2), a, true).unwrap();
    assert_eq!(t.view().executable, Some(9.into()));
}

#[test]
fn audit_a_rejected_amendment_cannot_drop_its_other_field() {
    for price in [false, true] {
        let (mut t, p) = start(Limits::default());
        t.resolve(source(1), p, true).unwrap();
        t.report(source(1), report(Live, "0")).unwrap();
        let a = audit_amend(&mut t, (!price).then_some("8"), price.then_some("8"));
        let b = audit_amend(&mut t, Some("9"), Some("11"));
        let c = audit_amend(&mut t, (!price).then_some("7"), price.then_some("7"));
        t.resolve(source(2), a, true).unwrap();
        assert_eq!(t.resolve(source(2), b, true), Err(Fault::Conflict));
        t.resolve(source(3), c, true).unwrap();
        assert_eq!(t.view().order_gap, Some(Fault::Conflict));
        assert_eq!(t.view().executable, None);
        let d = audit_amend(&mut t, price.then_some("6"), (!price).then_some("6"));
        t.resolve(source(4), d, true).unwrap();
        assert_eq!(
            t.view().executable,
            Some(Decimal::from(if price { 6 } else { 7 }))
        );
        assert_eq!(
            t.view().price,
            Some(Decimal::from(if price { 7 } else { 6 }))
        );
    }
}

// For a fixed evidence set there may be an explicit conflict, but
// there must never be two different authoritative price/size pairs.
type Amendments<'a> = [(Option<&'a str>, Option<&'a str>); 3];
type Observation = (u64, usize);

#[derive(Clone, Copy, Debug)]
enum Scenario {
    Positive,
    Denial,
    Partial,
}
fn replay(
    terms: Amendments<'_>,
    order: &[Observation],
    scenario: Scenario,
) -> Option<(Decimal, Decimal)> {
    let (mut t, p) = start(Limits {
        attempts: 4,
        fills: usize::from(matches!(scenario, Scenario::Partial)),
        ..Limits::default()
    });
    t.resolve(source(1), p, true).unwrap();
    if matches!(scenario, Scenario::Partial) {
        t.fill(source(7), fill("F", "4"), "USDT").unwrap();
        t.report(source(7), report(PartiallyFilled, "4")).unwrap();
    } else {
        t.report(source(1), report(Live, "0")).unwrap();
    }
    let actions = terms.map(|(size, price)| audit_amend(&mut t, size, price));
    for &(revision, index) in order {
        let denied = matches!(scenario, Scenario::Denial) && index == 0 && revision == 3;
        assert!(matches!(
            t.resolve(source(revision), actions[index], !denied),
            Ok(()) | Err(Fault::Conflict | Fault::Stale)
        ));
    }
    let view = t.view();
    if let Some(size) = view.executable {
        Some((size, view.price.unwrap()))
    } else {
        assert!(
            view.order_gap == Some(Fault::Conflict)
                || actions
                    .iter()
                    .any(|&a| t.action(a).unwrap().dispute.is_some())
        );
        None
    }
}

fn permute<T>(input: &mut [T], start: usize, visit: &mut impl FnMut(&[T])) {
    if start == input.len() {
        visit(input);
        return;
    }
    for i in start..input.len() {
        input.swap(start, i);
        permute(input, start + 1, visit);
        input.swap(start, i);
    }
}

fn check_positive_deliveries<const N: usize>(
    terms: Amendments<'_>,
    mut facts: [Observation; N],
    expected: (i32, i32),
) {
    let mut decisions = std::collections::BTreeSet::new();
    let mut count = 0usize;
    permute(&mut facts, 0, &mut |order| {
        if let Some(pair) = replay(terms, order, Scenario::Positive) {
            decisions.insert(pair);
        }
        count += 1;
    });
    assert_eq!(count, (1..=N).product::<usize>());
    assert_eq!(
        decisions,
        [(Decimal::from(expected.0), Decimal::from(expected.1))].into(),
        "{facts:?}"
    );
}

#[test]
fn audit_backdated_tie_permutations() {
    let size = [(Some("8"), None), (Some("9"), None), (Some("7"), None)];
    let price = size.map(|(s, p)| (p, s));
    // A at 2 has additional proof at 3 and 4. B at 3 can win.
    let tie = [(2, 0), (3, 1), (3, 0), (4, 0)];
    check_positive_deliveries(size, tie, (9, 10));
    check_positive_deliveries(price, tie, (10, 9));
    // B's refresh at 5 cannot resolve C's later effective claim at 4.
    let later = [(3, 1), (4, 0), (4, 2), (2, 0), (5, 1)];
    check_positive_deliveries(size, later, (7, 10));
    check_positive_deliveries(price, later, (10, 7));
    // A at 5 is backdated to 2. C was effective at 3, not at 6.
    // Proving C again cannot settle B at 5.
    let nested = [(5, 0), (5, 1), (2, 0), (3, 2), (4, 2), (6, 2)];
    check_positive_deliveries(size, nested, (9, 10));
    // Same issue when the competing amendment supplies both fields.
    check_positive_deliveries(
        [
            (Some("8"), None),
            (Some("9"), Some("11")),
            (Some("7"), None),
        ],
        [(2, 0), (2, 1), (3, 2)],
        (7, 11),
    );
}

// Three actions, each observed at any subset of four revisions. Exhaust
// every permutation per set. Run through six facts on explicit opt-in.
#[test]
fn bounded_delivery_orders() {
    let size = [(Some("8"), None), (Some("9"), None), (Some("7"), None)];
    let mixed = [size[0], (Some("9"), Some("11")), size[2]];
    let independent = [size[0], mixed[1], (None, Some("12"))];
    sweep(Scenario::Positive, &[size, mixed, independent]);
}

#[test]
fn bounded_delivery_orders_with_denial() {
    // When present, A at revision 3 is a denial. No other observation changes.
    sweep(
        Scenario::Denial,
        &[[
            (Some("8"), None),
            (Some("9"), Some("11")),
            (Some("7"), None),
        ]],
    );
}

#[test]
fn bounded_delivery_orders_after_partial_fill() {
    // Four filled. A total of three is admissible only as a historical
    // loser. An agreeing price can also hide a quantity veto.
    let later = (Some("7"), None);
    let price = (None, Some("12"));
    sweep(
        Scenario::Partial,
        &[
            [(Some("3"), Some("11")), later, price],
            [(Some("3"), Some("10")), later, price],
            [(Some("8"), Some("11")), (Some("3"), Some("12")), later],
            [(Some("8"), Some("11")), (Some("3"), Some("10")), later],
        ],
    );
}

fn sweep(scenario: Scenario, cases: &[Amendments<'_>]) {
    let extended = std::env::var_os("MARKETFORGE_G04_EXTENDED").is_some();
    let maximum = if extended { 6 } else { 4 };
    let mut discrepancies = Vec::new();
    for &terms in cases {
        let mut total = 0usize;
        let mut available = 0usize;
        let mut sets = 0usize;
        let mut split = 0usize;
        let mut first = None;
        for mask in 0u16..(1 << 12) {
            if !(3..=maximum).contains(&mask.count_ones()) {
                continue;
            }
            let mut facts: Vec<Observation> = (0..12)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| (2 + (i / 3) as u64, i % 3))
                .collect();
            let mut winner = None;
            let mut conflict = false;
            permute(&mut facts, 0, &mut |order| {
                total += 1;
                if let Some(pair) = replay(terms, order, scenario) {
                    available += 1;
                    if *winner.get_or_insert(pair) != pair {
                        conflict = true;
                    }
                }
            });
            sets += 1;
            if conflict {
                split += 1;
                first.get_or_insert(facts);
            }
        }
        assert_eq!(
            (sets, total),
            if extended {
                (2431, 773520)
            } else {
                (715, 13200)
            }
        );
        assert!(available > 0);
        eprintln!(
            "{scenario:?} {terms:?} sets={sets} deliveries={total} available={available} split={split}"
        );
        if let Some(first) = first {
            discrepancies.push((terms, split, first));
        }
    }
    assert!(
        discrepancies.is_empty(),
        "inconsistent sets (terms, count, first example): {discrepancies:?}"
    );
}

#[test]
fn additional_quantity_veto_fences_companion_price() {
    for reverse in [true, false] {
        let (mut t, p) = start(Limits::default());
        t.resolve(source(1), p, true).unwrap();
        let a = audit_amend(&mut t, Some("3"), Some("11"));
        let b = audit_amend(&mut t, Some("7"), None);
        t.fill(source(4), fill("F", "4"), "USDT").unwrap();
        t.report(source(4), report(PartiallyFilled, "4")).unwrap();
        if reverse {
            t.resolve(source(3), b, true).unwrap();
            t.resolve(source(2), a, true).unwrap();
            assert_eq!(t.view().price, Some(11.into()));
            assert_eq!(t.view().executable, Some(3.into()));
        } else {
            assert_eq!(t.resolve(source(2), a, true), Err(Fault::Conflict));
            t.resolve(source(3), b, true).unwrap();
            assert_eq!(t.view().executable, None);
        }
        let replacement = audit_amend(&mut t, None, Some("12"));
        t.resolve(source(5), replacement, true).unwrap();
        assert_eq!(t.view().price, Some(12.into()));
        assert_eq!(t.view().executable, Some(3.into()));
    }
}

#[test]
fn additional_incoming_conflict_without_client() {
    for path in 0..3 {
        let (mut t, _) = start(Limits::default());
        let mut b = fill("B", "2");
        b.order.client_id = Some("X");
        let mut bad = fill("A", "3");
        bad.order.client_id = Some("Y");
        let mut bound = source(1);
        bound.order.client_id = Some("X");
        if path != 0 {
            let mut state = report(Live, "0");
            state.order = bound.order;
            t.report(bound, state).unwrap();
        }
        let scan = t.begin(source(2)).unwrap();
        t.page(scan, 0, &[(bare_a("4"), "USDT"), (b, "USDT")], false)
            .unwrap();
        let result = if path == 2 {
            let mut s = source(2);
            s.order = bad.order;
            t.fill(s, bad, "USDT")
        } else {
            t.page(scan, 1, &[(bad, "USDT")], true)
        };
        assert_eq!(result, Err(Fault::Conflict));
        let scan = t.begin(source(3)).unwrap();
        t.page(scan, 0, &[(bare_a("3"), "USDT")], true).unwrap();
        assert_eq!(
            t.fill(source(2), fill("A", "3"), "USDT"),
            Err(Fault::Conflict),
            "path {path}"
        );
        assert_eq!(t.execution("A").unwrap().fee, None);
        assert_eq!(t.execution("A").unwrap().known_by, 3);
        assert_eq!(t.view().execution_gap, None);
    }
}

#[test]
fn additional_financial_replay_after_client_binding() {
    let (mut t, p) = start(Limits::default());
    t.resolve(source(1), p, true).unwrap();
    let mut a = fill("A", "11");
    a.order.client_id = Some("X");
    let scan = t.begin(source(2)).unwrap();
    assert_eq!(t.page(scan, 0, &[(a, "USDT")], true), Err(Fault::Conflict));
    let amend = audit_amend(&mut t, Some("12"), None);
    t.resolve(source(3), amend, true).unwrap();
    let mut accepted = bare_a("11");
    accepted.order.client_id = Some("Y");
    let scan = t.begin(source(4)).unwrap();
    t.page(scan, 0, &[(accepted, "USDT")], true).unwrap();
    let mut s = source(2);
    s.order = a.order;
    assert_eq!(t.fill(s, a, "USDT"), Err(Fault::Conflict));
    assert_eq!(t.view().execution_gap, None);
    assert_eq!(t.execution("A").unwrap().known_by, 4);
    assert_eq!(t.execution("A").unwrap().fee, None);
}

#[test]
fn additional_same_price_veto_preserves_precedence() {
    for late in [false, true] {
        let (mut t, p) = start(Limits::default());
        t.resolve(source(1), p, true).unwrap();
        let a = audit_amend(&mut t, Some("3"), Some("10"));
        let b = audit_amend(&mut t, Some("7"), None);
        let c = audit_amend(&mut t, None, Some("12"));
        t.fill(source(5), fill("F", "4"), "USDT").unwrap();
        t.report(source(5), report(PartiallyFilled, "4")).unwrap();
        if late {
            assert_eq!(t.resolve(source(3), a, true), Err(Fault::Conflict));
            assert_eq!(t.view().executable, Some(6.into()));
            t.resolve(source(2), c, true).unwrap();
            t.resolve(source(4), b, true).unwrap();
            assert_eq!(t.view().executable, None);
        } else {
            t.resolve(source(4), b, true).unwrap();
            t.resolve(source(2), c, true).unwrap();
            t.resolve(source(3), a, true).unwrap();
            assert_eq!(t.view().price, Some(10.into()));
            assert_eq!(t.view().executable, Some(3.into()));
        }
    }
}

#[test]
fn additional_client_disagreement_with_committed_fee() {
    for history in [false, true] {
        let (mut t, _) = start(Limits::default());
        let mut a = fill("A", "3");
        a.order.client_id = Some("X");
        let mut s = source(1);
        s.order = a.order;
        t.fill(s, a, "USDT").unwrap();
        let mut bad = changed_fee("3");
        bad.order.client_id = Some("Y");
        let rejected = if history {
            let scan = t.begin(source(2)).unwrap();
            t.page(scan, 0, &[(bad, "USDT")], true)
        } else {
            let mut s = source(2);
            s.order = bad.order;
            t.fill(s, bad, "USDT")
        };
        assert_eq!(rejected, Err(Fault::Conflict));
        let scan = t.begin(source(3)).unwrap();
        t.page(scan, 0, &[(a, "USDT")], true).unwrap();
        assert_eq!(t.view().execution_gap, None);
        assert_eq!(
            t.fill(source(2), changed_fee("3"), "USDT"),
            Err(Fault::Conflict)
        );
        assert_eq!(t.view().execution_gap, None);
        check(&t, None, 1, 3, -1);
    }
}
