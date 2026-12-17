use marketforge_admission::*;
use std::hash::{BuildHasherDefault, Hasher};

const ORDERED: Contract = Contract {
    identity: Kind::OrderedNumeric,
    sequence: Sequence::MarketRange,
    recovery: false,
};
const TEXT: Contract = Contract {
    identity: Kind::Arbitrary,
    sequence: Sequence::Cross,
    recovery: false,
};
fn nums(ids: &[u64]) -> impl ExactSizeIterator<Item = Result<Candidate<'static, ()>, Error>> + '_ {
    ids.iter().map(|&id| {
        Ok(Candidate {
            identity: Identity::Number(id),
            sequence: Some((id, id)),
            proof: (),
        })
    })
}
fn typed<'a, C>(
    identity: Identity<&'a str>,
    sequence: u64,
    proof: C,
) -> Result<Candidate<'a, C>, Error> {
    Ok(Candidate {
        identity,
        sequence: Some((sequence, sequence)),
        proof,
    })
}

// Same observable contract and expected outcomes for all numeric policies.
fn numeric<H: History<Proof = ()>>(h: H) {
    use Membership::*;
    let mut gate = Gate::new(
        1,
        ORDERED,
        0,
        4,
        h,
        MarketRange::default(),
        DiscardDuplicate,
    )
    .unwrap();
    let result = gate.admit(&1, 0, nums(&[0, 0, 7, 0])).unwrap();
    assert_eq!(
        result.iter().map(|r| r.action).collect::<Vec<_>>(),
        [
            Action::Accept,
            Action::Suppress,
            Action::Accept,
            Action::Suppress
        ]
    );
    assert_eq!(result[2].evidence.order, Order::SuspectedDiscontinuity);
    assert_eq!(gate.admit(&2, 0, nums(&[8])), Err(Error::Domain));
    gate.reconnect(1).unwrap();
    assert_eq!(gate.reconnect(1), Err(Error::Generation));
    assert_eq!(gate.admit(&1, 0, nums(&[8])), Err(Error::Generation));
    assert_eq!(gate.admit(&1, 2, nums(&[9])), Err(Error::Generation));
    assert_eq!(
        gate.admit(&1, 1, nums(&[7])).unwrap()[0]
            .evidence
            .membership,
        Duplicate
    );
    assert_eq!(
        gate.admit(&1, 1, nums(&[8])).unwrap()[0].evidence,
        Evidence {
            membership: Unseen,
            order: Order::Advanced
        }
    );
    let max = u64::MAX;
    let r = gate.admit(&1, 1, nums(&[max - 1, max, max])).unwrap();
    assert_eq!(r[1].evidence.order, Order::Advanced);
    assert_eq!(r[2].evidence.membership, Duplicate);
    assert_eq!(
        gate.admit(&1, 1, nums(&[4])).unwrap()[0].evidence.order,
        Order::Regression
    );
}

#[test]
fn numeric_conformance() {
    numeric(HighWaterMark::default());
    numeric(BitmapWindow::new(65).unwrap());
    numeric(HashWindow::new(8, 8, Eviction::Fifo).unwrap());
}

#[test]
fn bitmap_ring_and_outside_history() {
    use Membership::*;
    for width in [1, 2, 63, 64, 65, 191] {
        let mut h = BitmapWindow::new(width).unwrap();
        let mut accepted: std::collections::BTreeSet<u64> = std::collections::BTreeSet::new();
        for n in (0..256)
            .map(|i| (i * 41) % 257)
            .chain([263, 249, u64::MAX, u64::MAX - 1, 0])
        {
            let key = Identity::Number(n);
            let expected = if accepted
                .last()
                .is_some_and(|&high| high.saturating_sub(n) >= width as u64)
            {
                Unknown
            } else if accepted.contains(&n) {
                Duplicate
            } else {
                Unseen
            };
            assert_eq!(h.lookup(&key, &()), expected);
            h.remember(key, ());
            accepted.insert(n);
        }
    }
}

#[derive(Default)]
struct Collision;
impl Hasher for Collision {
    fn write(&mut self, _: &[u8]) {}
    fn finish(&self) -> u64 {
        0
    }
}

#[test]
fn collision_safe_conflicts_and_atomicity() {
    use Identity::*;
    let window = ContentAwareWindow::with_hasher(
        2,
        8,
        Eviction::Fifo,
        BuildHasherDefault::<Collision>::default(),
    )
    .unwrap();
    let mut gate = Gate::new(
        1,
        TEXT,
        4,
        8,
        window,
        CrossSequence::default(),
        RejectInvalid,
    )
    .unwrap();
    let a = Composite("a", "bc");
    let b = Composite("ab", "c");
    let c = Text("abc");
    let r = gate
        .admit(
            &1,
            4,
            [typed(a, 5, 8), typed(b, 5, 8), typed(a, 5, 8)].into_iter(),
        )
        .unwrap();
    assert_eq!(
        r[1],
        Decision {
            action: Action::Accept,
            evidence: Evidence {
                order: Order::Equal,
                membership: Membership::Unseen
            }
        }
    );
    assert_eq!(r[2].action, Action::Suppress);
    for last in [typed(a, 7, 1), typed(c, 7, 0)] {
        assert!(matches!(
            gate.admit(
                &1,
                4,
                [typed(c, 7, 9), typed(Text("d"), 7, 3), last].into_iter()
            ),
            Err(Error::Stopped {
                ordinal: 2,
                decision: Decision {
                    action: Action::Reject,
                    evidence: Evidence {
                        membership: Membership::Conflict,
                        ..
                    }
                }
            })
        ));
    }
    let r = gate
        .admit(&1, 4, [typed(a, 5, 8), typed(c, 6, 9)].into_iter())
        .unwrap();
    assert_eq!(r[0].action, Action::Suppress);
    assert_eq!(
        r[1].evidence,
        Evidence {
            order: Order::Advanced,
            membership: Membership::Unseen
        }
    );
    let later = gate.admit(&1, 4, [typed(a, 8, 1)].into_iter()).unwrap();
    assert_eq!(later[0].evidence.membership, Membership::Unknown);
}

#[test]
fn fifo_does_not_reinsert_evicted_duplicate_on_commit() {
    for (eviction, expected) in [
        (Eviction::Fifo, Membership::Unknown),
        (Eviction::LeastRecentlyAccepted, Membership::Duplicate),
    ] {
        let mut gate = Gate::new(
            1,
            ORDERED,
            0,
            2,
            HashWindow::new(1, 8, eviction).unwrap(),
            Unordered,
            ReportAndContinue,
        )
        .unwrap();
        gate.admit(&1, 0, nums(&[1])).unwrap();
        let r = gate.admit(&1, 0, nums(&[2, 1])).unwrap();
        assert_eq!(r[1].evidence.membership, Membership::Duplicate);
        assert_eq!(
            gate.admit(&1, 0, nums(&[1])).unwrap()[0]
                .evidence
                .membership,
            expected
        );
    }
}

#[test]
fn suspension_and_requests_require_explicit_authority() {
    for (recovery, action) in [(true, Action::RequestRecovery), (false, Action::Suspend)] {
        // Scripted consecutive test source only. No C03 feed claims this guarantee.
        let contract = Contract {
            sequence: Sequence::Consecutive,
            recovery,
            ..ORDERED
        };
        let mut gate = Gate::new(
            "x",
            contract,
            1,
            4,
            HighWaterMark::default(),
            Consecutive::default(),
            RequestRecovery,
        )
        .unwrap();
        gate.admit(&"x", 1, nums(&[11])).unwrap();
        let failed = gate.admit(&"x", 1, nums(&[12, 14]));
        assert_eq!(
            failed,
            Err(Error::Stopped {
                ordinal: 1,
                decision: Decision {
                    action,
                    evidence: Evidence {
                        membership: Membership::Unseen,
                        order: Order::ConfirmedGap
                    }
                }
            })
        );
        gate.reconnect(2).unwrap();
        assert_eq!(gate.resume(1), Err(Error::Generation));
        assert_eq!(gate.admit(&"x", 2, nums(&[12])), Err(Error::Suspended));
        gate.resume(2).unwrap();
        assert_eq!(
            gate.admit(&"x", 2, nums(&[12])).unwrap()[0].evidence,
            Evidence {
                membership: Membership::Unseen,
                order: Order::Continuous
            }
        );
    }
    let mut gate = Gate::new(
        1,
        ORDERED,
        0,
        2,
        HighWaterMark::default(),
        MarketRange::default(),
        SuspendAdmission,
    )
    .unwrap();
    gate.admit(&1, 0, nums(&[6])).unwrap();
    assert!(matches!(
        gate.admit(&1, 0, nums(&[5])),
        Err(Error::Stopped {
            decision: Decision {
                action: Action::Suspend,
                evidence: Evidence {
                    membership: Membership::Unknown,
                    order: Order::Regression
                }
            },
            ..
        })
    ));
}

#[test]
fn disabled_still_validates_scope_and_identity() {
    use Identity::*;
    assert_eq!(size_of::<NoDeduplication>(), 0);
    assert_eq!(size_of::<Unordered>(), 0);
    let mut gate = Gate::new(
        1,
        ORDERED,
        0,
        1,
        NoDeduplication,
        Unordered,
        ReportAndContinue,
    )
    .unwrap();
    for invalid in [Absent, Text("x"), Composite("x", "y")] {
        assert_eq!(
            gate.admit(&1, 0, [typed(invalid, 1, ())].into_iter()),
            Err(Error::Identity)
        );
    }
    assert_eq!(gate.admit(&1, 0, nums(&[1, 1])), Err(Error::Limit));
    assert_eq!(gate.admit(&2, 0, nums(&[1])), Err(Error::Domain));
    let mut gate = Gate::new(1, TEXT, 0, 1, NoDeduplication, Unordered, ReportAndContinue).unwrap();
    for invalid in [Text(""), Composite("", "a"), Absent] {
        assert_eq!(
            gate.admit(&1, 0, [typed(invalid, 1, ())].into_iter()),
            Err(Error::Identity)
        );
    }
    for _ in 0..2 {
        assert_eq!(
            gate.admit(&1, 0, [typed(Text("x"), 1, ())].into_iter())
                .unwrap()[0]
                .evidence
                .membership,
            Membership::Unchecked
        );
    }
}

#[test]
fn incompatible_bindings_and_limits() {
    assert!(BitmapWindow::new(0).is_err());
    assert!(HashWindow::new(1, 0, Eviction::Fifo).is_err());
    assert!(
        Gate::new(
            1,
            TEXT,
            0,
            1,
            BitmapWindow::new(4).unwrap(),
            Unordered,
            ReportAndContinue
        )
        .is_err()
    );
    assert!(
        Gate::new(
            1,
            ORDERED,
            0,
            1,
            NoDeduplication,
            Consecutive::default(),
            ReportAndContinue
        )
        .is_err()
    );
    let mut window = HashWindow::new(1, 8, Eviction::Fifo).unwrap();
    window.remember(Identity::Number(1), ());
    assert!(Gate::new(1, TEXT, 0, 1, window, Unordered, ReportAndContinue).is_err());
    let mut gate = Gate::new(
        1,
        TEXT,
        0,
        2,
        HashWindow::new(2, 3, Eviction::Fifo).unwrap(),
        CrossSequence::default(),
        ReportAndContinue,
    )
    .unwrap();
    for key in [Identity::Composite("ab", "cd"), Identity::Text("abcd")] {
        assert_eq!(
            gate.admit(
                &1,
                0,
                [typed(Identity::Text("a"), 1, ()), typed(key, 2, ())].into_iter()
            ),
            Err(Error::Identity)
        );
    }
    let r = gate
        .admit(&1, 0, [typed(Identity::Text("a"), 1, ())].into_iter())
        .unwrap();
    assert_eq!(
        r[0].evidence,
        Evidence {
            order: Order::Baseline,
            membership: Membership::Unseen
        }
    );
}

#[test]
fn report_preserves_authoritative_content_and_baseline() {
    let mut gate = Gate::new(
        1,
        TEXT,
        0,
        3,
        ContentAwareWindow::new(4, 64, Eviction::Fifo).unwrap(),
        CrossSequence::default(),
        ReportAndContinue,
    )
    .unwrap();
    let first = Identity::Text("x");
    let r = gate
        .admit(
            &1,
            0,
            [
                typed(first, 10, 1),
                typed(first, 100, 2),
                typed(Identity::Text("y"), 11, 3),
            ]
            .into_iter(),
        )
        .unwrap();
    assert_eq!(r[1].action, Action::Accept);
    assert_eq!(r[1].evidence.membership, Membership::Conflict);
    assert_eq!(r[2].evidence.order, Order::Advanced);
    let r = gate
        .admit(
            &1,
            0,
            [typed(first, 10, 1), typed(Identity::Text("z"), 9, 4)].into_iter(),
        )
        .unwrap();
    assert_eq!(r[0].evidence.membership, Membership::Duplicate);
    assert_eq!(
        r[1].evidence,
        Evidence {
            membership: Membership::Unseen,
            order: Order::Regression
        }
    );
}

#[test]
fn anonymous_contract_cannot_bind_deduplication_or_reinterpret_ids() {
    let contract = Contract {
        identity: Kind::Anonymous,
        sequence: Sequence::None,
        recovery: false,
    };
    assert!(
        Gate::new(
            1,
            contract,
            0,
            2,
            HashWindow::new(4, 8, Eviction::Fifo).unwrap(),
            Unordered,
            DiscardDuplicate
        )
        .is_err()
    );
    let mut gate = Gate::new(
        1,
        contract,
        0,
        2,
        NoDeduplication,
        Unordered,
        DiscardDuplicate,
    )
    .unwrap();
    assert_eq!(gate.admit(&1, 0, nums(&[7])), Err(Error::Identity));
    let row = typed(Identity::Absent, 0, ());
    let r = gate.admit(&1, 0, [row, row].into_iter()).unwrap();
    assert!(
        r.iter().all(
            |d| d.action == Action::Accept && d.evidence.membership == Membership::Unidentified
        )
    );
}

#[test]
fn external_interruption_preserves_the_original_gate_during_staging() {
    let mut gate = Gate::new(
        1,
        ORDERED,
        3,
        2,
        HashWindow::new(4, 8, Eviction::Fifo).unwrap(),
        MarketRange::default(),
        RequestRecovery,
    )
    .unwrap();
    assert_eq!(gate.suspend(2), Err(Error::Generation));
    gate.admit(&1, 3, nums(&[11])).unwrap();
    gate.suspend(3).unwrap();
    let mut staged = gate.clone();
    staged.resume(3).unwrap();
    staged.admit(&1, 3, nums(&[12, 13])).unwrap();
    assert_eq!(gate.admit(&1, 3, nums(&[12])), Err(Error::Suspended));
    gate.resume(3).unwrap();
    let decision = gate.admit(&1, 3, nums(&[12])).unwrap()[0];
    assert_eq!(decision.action, Action::Accept);
    assert_eq!(decision.evidence.membership, Membership::Unseen);
    assert_eq!(decision.evidence.order, Order::Advanced);
}
