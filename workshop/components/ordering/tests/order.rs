use marketforge_merge_core::{HeadQueue, MergeKey, MergePoll};
use marketforge_ordering::*;
use marketforge_sdk::causal::{Availability, Precision, Stamp};

fn frame(source: usize, event: i128, ordinal: u64) -> Message<u64> {
    Message {
        source,
        generation: 0,
        ordinal,
        event: Stamp {
            ns: event,
            precision: Precision::Nanos,
        },
        available: Availability {
            ns: ordinal,
            ordinal: source as u64,
        },
        payload: ordinal,
    }
}

fn settings() -> Settings {
    Settings {
        basis: Basis::Event,
        tie: Tie::Rank,
        validate_time: true,
        gate: Gate::ActiveHeads,
        late: Late::Report,
        idle_ns: Some(5),
        max_wait_ns: None,
        per_source: 2,
        backing_limit: 0,
    }
}

#[test]
fn shared_and_independent_witness_agree_including_equal_keys_and_empty_sources() {
    let a = frame(0, 1, 1);
    let b = frame(1, 1, 0);
    let c = frame(0, 1, 2);
    let d = frame(1, 3, 1);
    let mut strict = Strict::new(3, Basis::Event, 0).unwrap();
    let mut shared = HeadQueue::new(3, true).unwrap();
    let mut window = Window::new(
        3,
        Settings {
            idle_ns: None,
            ..settings()
        },
        0,
    )
    .unwrap();
    let mut input = [
        vec![a, c].into_iter(),
        vec![b, d].into_iter(),
        vec![].into_iter(),
    ];
    let mut feed = vec![2, 1, 0];
    for expected in [a, c, b, d] {
        for source in feed.drain(..) {
            assert_eq!(strict.poll(), Ok(Delivery::Pending));
            if let Some(m) = input[source].next() {
                shared
                    .push(
                        source,
                        MergeKey::new(m.event.ns as i64, source as u32, 0, m.ordinal),
                        m,
                    )
                    .unwrap();
                strict.push(m).unwrap();
                window.push(2, m).unwrap();
            } else {
                shared.finish_source(source).unwrap();
                strict.finish(source).unwrap();
                window.finish(source).unwrap();
            }
        }
        let MergePoll::Ready(next) = shared.next_head().unwrap() else {
            panic!()
        };
        assert_eq!(next.event, expected);
        assert_eq!(strict.poll(), Ok(Delivery::Ready(expected)));
        assert_eq!(window.poll(2), Ok(Outcome::Ready(expected)));
        feed.push(expected.source);
    }
    strict.finish(1).unwrap();
    shared.finish_source(1).unwrap();
    window.finish(1).unwrap();
    assert!(matches!(shared.next_head(), Ok(MergePoll::Exhausted)));
    assert_eq!(strict.poll(), Ok(Delivery::Exhausted));
    assert_eq!(window.poll(2), Ok(Outcome::Exhausted));
}

#[test]
fn exact_projection_checked_before_admission() {
    assert!(matches!(
        Strict::<u64>::new(0, Basis::Event, 0),
        Err(Error::Configuration)
    ));
    let mut q = Strict::new(1, Basis::Event, 0).unwrap();
    for ns in [i64::MAX as i128 + 1, i64::MIN as i128 - 1] {
        let m = frame(0, ns, 0);
        assert_eq!(q.push(m), Err((Error::Range, m)));
    }
    let mut m = frame(0, 1, 0);
    m.event.precision = Precision::Millis;
    assert_eq!(q.push(m), Err((Error::Precision, m)));
    let a = frame(0, i64::MAX.into(), 0);
    q.push(a).unwrap();
    assert_eq!(q.poll(), Ok(Delivery::Ready(a)));
    let b = frame(0, 0, 1);
    assert_eq!(q.push(b), Err((Error::TimeRegression, b)));
    assert_eq!(q.push(a), Err((Error::IdentityRegression, a)));
    let mut newer = frame(0, a.event.ns, 0);
    newer.generation = 1;
    newer.available.ns = 1;
    q.push(newer).unwrap();
    assert_eq!(q.poll(), Ok(Delivery::Ready(newer)));
    assert_eq!(
        q.push(frame(0, a.event.ns, 2)).unwrap_err().0,
        Error::IdentityRegression
    );
    let mut q = Strict::new(1, Basis::Available, 0).unwrap();
    let late = frame(0, 0, u64::MAX);
    assert_eq!(q.push(late), Err((Error::Range, late)));
    for m in [a, b] {
        q.push(m).unwrap();
        assert_eq!(q.poll(), Ok(Delivery::Ready(m)));
    }
}

#[test]
fn full_backing_capacity_and_retry_without_advancing_state() {
    let m = frame(0, 2, 1).map(|_| Vec::<u8>::with_capacity(65));
    let capacity = m.payload.capacity();
    let mut strict = Strict::new(1, Basis::Event, capacity - 1).unwrap();
    let (err, m) = strict.push(m).unwrap_err();
    assert_eq!(err, Error::Capacity);
    let mut w = Window::new(
        2,
        Settings {
            backing_limit: capacity,
            ..settings()
        },
        0,
    )
    .unwrap();
    w.push(1, m).unwrap();
    let n = frame(1, 1, 2).map(|_| vec![1u8]);
    let (err, n) = w.push(2, n).unwrap_err();
    assert_eq!(err, Error::Capacity);
    assert_eq!(w.poll(1), Ok(Outcome::Pending));
    let Outcome::Ready(first) = w.poll(5).unwrap() else {
        panic!()
    };
    assert_eq!(first.payload.capacity(), capacity);
    w.push(6, n).unwrap();
    assert!(matches!(w.poll(6),Ok(Outcome::Late(x)) if x.payload==[1]));
}

#[test]
fn inactive_is_not_exhausted_and_resumption_uses_original_coordinates() {
    for late in [Late::Reject, Late::Report] {
        let mut w = Window::new(2, Settings { late, ..settings() }, 0).unwrap();
        let a = frame(0, 10, 1);
        w.push(1, a).unwrap();
        assert_eq!(w.status(1), Ok(Status::Pending));
        assert_eq!(w.poll(4), Ok(Outcome::Pending));
        assert_eq!(w.poll(5), Ok(Outcome::Ready(a)));
        assert_eq!(w.status(1), Ok(Status::Inactive));
        w.advance(20).unwrap();
        assert_eq!(w.advance(19), Err(Error::Watermark));
        assert_eq!(w.poll(6), Ok(Outcome::Pending));
        let b = frame(1, 15, 6);
        w.push(6, b).unwrap();
        assert_eq!(w.status(1), Ok(Status::Buffered));
        assert_eq!(
            w.poll(6),
            Ok(if late == Late::Reject {
                Outcome::Rejected(b)
            } else {
                Outcome::Late(b)
            })
        );
        assert_eq!(w.status(1), Ok(Status::Pending));
        w.finish(1).unwrap();
        assert_eq!(w.push(7, b), Err((Error::Finished, b)));
        assert_eq!(w.poll(12), Ok(Outcome::Pending));
        w.finish(0).unwrap();
        assert_eq!(w.poll(12), Ok(Outcome::Exhausted));
    }
}

#[test]
fn watermark_excludes_equality_and_final_drain_never_sorts_inside_a_source() {
    let mut w = Window::new(
        1,
        Settings {
            gate: Gate::Watermark,
            validate_time: false,
            ..settings()
        },
        0,
    )
    .unwrap();
    let a = frame(0, 12, 1);
    let b = frame(0, 10, 2);
    let c = frame(0, 15, 3);
    w.push(1, a).unwrap();
    w.push(2, b).unwrap();
    assert_eq!(w.push(3, c), Err((Error::Capacity, c)));
    w.advance(12).unwrap();
    assert_eq!(w.poll(20), Ok(Outcome::Pending));
    w.advance(13).unwrap();
    assert_eq!(w.poll(20), Ok(Outcome::Ready(a)));
    w.push(20, c).unwrap();
    w.finish(0).unwrap();
    assert_eq!(w.poll(20), Ok(Outcome::Late(b)));
    assert_eq!(w.poll(20), Ok(Outcome::Ready(c)));
    assert_eq!(w.poll(20), Ok(Outcome::Exhausted));
}

#[test]
fn deadline_ties_favor_oldest_admission_and_clock_does_not_wrap() {
    let mut w = Window::new(
        2,
        Settings {
            gate: Gate::Watermark,
            max_wait_ns: Some(4),
            idle_ns: None,
            ..settings()
        },
        0,
    )
    .unwrap();
    let a = frame(1, 13, 1);
    let b = frame(0, 10, 2);
    assert_eq!(w.push(0, a), Err((Error::Clock, a)));
    w.push(2, a).unwrap();
    w.push(2, b).unwrap();
    assert_eq!(w.poll(5), Ok(Outcome::Pending));
    assert_eq!(w.poll(4), Err(Error::Clock));
    assert_eq!(w.poll(6), Ok(Outcome::Ready(a)));
    assert_eq!(w.poll(6), Ok(Outcome::Late(b)));
    let c = frame(0, 16, 3);
    assert_eq!(w.push(u64::MAX - 3, c), Err((Error::Clock, c)));
    w.push(u64::MAX - 4, c).unwrap();
    assert_eq!(w.poll(u64::MAX), Ok(Outcome::Ready(c)));
}

#[test]
fn head_ties_follow_declared_basis_and_tie_policy() {
    let a = frame(1, 5, 0);
    let b = frame(0, 5, 1);
    for (basis, tie, expected) in [
        (Basis::Event, Tie::Rank, b),
        (Basis::Event, Tie::Available, a),
        (Basis::Available, Tie::Rank, a),
    ] {
        let mut w = Window::new(
            2,
            Settings {
                basis,
                tie,
                ..settings()
            },
            0,
        )
        .unwrap();
        w.push(0, a).unwrap();
        w.push(1, b).unwrap();
        assert_eq!(w.poll(1), Ok(Outcome::Ready(expected)));
    }
    let mut w = Window::new(
        2,
        Settings {
            gate: Gate::Immediate,
            ..settings()
        },
        0,
    )
    .unwrap();
    w.push(0, a).unwrap();
    assert_eq!(w.poll(0), Ok(Outcome::Ready(a)));
    w.push(1, b).unwrap();
    assert_eq!(w.poll(1), Ok(Outcome::Late(b)));
}

#[test]
fn inactivity_deadlines_must_fit_at_start_and_on_resume() {
    assert!(matches!(
        Window::<u64>::new(1, settings(), u64::MAX - 4),
        Err(Error::Clock)
    ));
    let mut w = Window::new(1, settings(), 0).unwrap();
    assert_eq!(w.poll(5), Ok(Outcome::Pending));
    assert_eq!(w.status(0), Ok(Status::Inactive));
    let m = frame(0, 3, 1);
    assert_eq!(w.push(u64::MAX - 4, m), Err((Error::Clock, m)));
    assert_eq!(w.status(0), Ok(Status::Inactive));
    w.push(u64::MAX - 5, m).unwrap();
    assert_eq!(w.poll(u64::MAX - 5), Ok(Outcome::Ready(m)));
    assert_eq!(w.poll(u64::MAX), Ok(Outcome::Pending));
    assert_eq!(w.status(0), Ok(Status::Inactive));
}
