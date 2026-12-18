#![cfg(feature = "paper")]

use marketforge_execution::paper::*;
use std::io::Write;
use std::process::{Command, Stdio};

const PLAN: Plan = Plan {
    goal: 10,
    max_position: 10,
    max_price: 110,
    latency_ms: 1,
    fee_bps: 10,
};
fn quote(time_ms: u64, ask: u32, size: u32) -> Event {
    Event {
        time_ms,
        available_ms: time_ms,
        ask,
        size,
        signal: Signal::Quote,
    }
}
fn signal(t: u64, signal: Signal) -> Event {
    Event {
        signal,
        ..quote(t, 100, 10)
    }
}
fn race() -> [Event; 4] {
    [
        quote(0, 100, 2),
        quote(1, 99, 3),
        quote(2, 100, 2),
        quote(3, 100, 6),
    ]
}

#[test]
fn cancel_race_has_one_reservation_and_a_smaller_replacement() {
    let r = replay(PLAN, Reprice, &race()).unwrap();
    assert_eq!(
        (r.status, r.filled, r.spent, r.fee_1e4, r.reserved),
        (State::Filled, 10, 997, 9970, 0)
    );
    use Action::*;
    let rows = r
        .trace
        .iter()
        .map(|x| (x.action, x.order, x.quantity, x.reserved))
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        [
            (Place, Some(1), 10, 10),
            (Fill, Some(1), 3, 7),
            (Cancel, Some(1), 7, 7),
            (Fill, Some(1), 2, 5),
            (Cancelled, Some(1), 5, 0),
            (Place, Some(3), 5, 5),
            (Fill, Some(3), 5, 0)
        ]
    );
    let direct = replay(PLAN, Direct, &race()).unwrap();
    assert_eq!(direct.trace.len(), 4);
    assert_eq!(direct.filled, 10);
    assert_eq!(direct.spent, 997);
}

#[test]
fn cancel_outcomes_and_price_rejection() {
    let mut rows = race();
    rows[2].size = 9;
    let r = replay(PLAN, Reprice, &rows).unwrap();
    assert_eq!(r.status, State::Filled);
    assert_eq!(r.trace.len(), 4);
    rows[2] = quote(4, 111, 10);
    let r = replay(PLAN, Reprice, &rows[..3]).unwrap();
    assert_eq!((r.status, r.filled, r.reserved), (State::Refused, 3, 0));
    let r = replay(
        Plan {
            max_position: 9,
            ..PLAN
        },
        Direct,
        &rows[..2],
    )
    .unwrap();
    assert_eq!(r.reserved, 0);
    assert!(r.trace.iter().all(|x| x.action == Action::Refused));
}

#[test]
fn lost_reply_never_releases_exposure_or_retries() {
    let r = replay(
        PLAN,
        Direct,
        &[
            signal(0, Signal::LosePlacement),
            quote(1, 99, 20),
            signal(2, Signal::Gap),
            signal(3, Signal::Resume),
        ],
    )
    .unwrap();
    assert_eq!((r.status, r.filled, r.reserved), (State::Uncertain, 0, 10));
    assert_eq!(r.trace.len(), 2);
    assert_eq!(r.trace[1].action, Action::Uncertain);
}

#[test]
fn invalidation_gates_until_explicit_resume_and_stop_is_final() {
    let r = replay(
        PLAN,
        Direct,
        &[
            quote(0, 100, 10),
            quote(1, 100, 4),
            signal(2, Signal::Gap),
            quote(3, 99, 9),
            signal(4, Signal::Resume),
            quote(5, 98, 1),
            signal(6, Signal::Stop),
            quote(7, 99, 9),
        ],
    )
    .unwrap();
    assert_eq!(
        (r.status, r.filled, r.reserved, r.spent),
        (State::Stopped, 5, 0, 498)
    );
    assert_eq!(
        r.trace
            .iter()
            .filter(|x| x.action == Action::Place)
            .map(|x| (x.available_ms, x.quantity))
            .collect::<Vec<_>>(),
        [(0, 10), (4, 6)]
    );
}

#[test]
fn no_lookahead_and_no_reuse_of_stale_liquidity() {
    let events = [
        Event {
            available_ms: 3,
            ..quote(0, 100, 99)
        },
        Event {
            available_ms: 4,
            ..quote(2, 90, 10)
        },
        quote(4, 98, 1),
    ];
    let mut paper = Paper::new(PLAN, Direct).unwrap();
    for (i, &e) in events.iter().enumerate() {
        paper = paper.admit(e).unwrap();
        assert_eq!(
            *paper.outcome(),
            replay(PLAN, Direct, &events[..=i]).unwrap()
        );
    }
    assert_eq!(paper.outcome().spent, 98);
    assert_eq!(paper.outcome().reserved, 9);
}

#[test]
fn only_policy_changes_for_custom_pricing() {
    struct Improve;
    impl Policy for Improve {
        fn limit(&mut self, quote: Quote, current: Option<u32>) -> u32 {
            current.unwrap_or(quote.ask.saturating_sub(1))
        }
    }
    let r = replay(PLAN, Improve, &race()).unwrap();
    assert_eq!((r.status, r.spent, r.reserved), (State::Working, 297, 7));
}

#[test]
fn reject_invalid_clocks_and_resource_exhaustion() {
    for events in [
        vec![],
        vec![quote(1, 0, 1)],
        vec![quote(1, 1, 1); 2],
        vec![Event {
            available_ms: 1,
            ..quote(2, 2, 2)
        }],
        vec![
            Event {
                available_ms: 3,
                ..quote(1, 2, 2)
            },
            quote(2, 1, 1),
        ],
        vec![signal(0, Signal::Resume)],
    ] {
        assert_eq!(replay(PLAN, Direct, &events), Err(Error::Observation));
    }
    assert_eq!(
        replay(PLAN, Direct, &[quote(u64::MAX, 1, 1)]),
        Err(Error::Overflow)
    );
    let rows = (0..=MAX_EVENTS)
        .map(|i| quote(i as u64, 100, 1))
        .collect::<Vec<_>>();
    assert_eq!(replay(PLAN, Direct, &rows), Err(Error::Capacity));
    assert_eq!(
        replay(
            Plan {
                goal: 130,
                max_position: 130,
                ..PLAN
            },
            Direct,
            &rows[..130]
        ),
        Err(Error::Lifecycle(
            marketforge_execution::lifecycle::Fault::Capacity
        ))
    );
    for p in [
        Plan { goal: 0, ..PLAN },
        Plan {
            max_price: 0,
            ..PLAN
        },
        Plan {
            fee_bps: 10001,
            ..PLAN
        },
    ] {
        assert_eq!(replay(p, Direct, &race()), Err(Error::Configuration));
    }
}

#[test]
fn exact_extremes() {
    let events = [quote(0, u32::MAX, 1), quote(1, u32::MAX, u32::MAX)];
    for fee_bps in [0, 10000] {
        let r = replay(
            Plan {
                goal: u32::MAX,
                max_position: u32::MAX,
                max_price: u32::MAX,
                fee_bps,
                ..PLAN
            },
            Direct,
            &events,
        )
        .unwrap();
        assert_eq!(r.spent, u64::from(u32::MAX).pow(2));
        assert_eq!(r.fee_1e4, u128::from(r.spent) * u128::from(fee_bps));
    }
}

fn process(input: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_marketforge-paper"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn recorded_and_streaming_executables_agree_and_refuse_unknown_fields() {
    let sample = include_str!("../examples/paper.json");
    let run = |request: &str| {
        let result = process(request);
        assert!(result.status.success(), "{:?}", result.stderr);
        serde_json::from_slice::<serde_json::Value>(&result.stdout).unwrap()
    };
    let mut recorded = run(sample);
    assert_eq!(recorded["spent"], 997);
    assert_eq!(recorded["fee_1e4"], 9970);
    assert_eq!(recorded["mode"], "replay");
    recorded["mode"] = "paper".into();
    assert_eq!(recorded, run(&sample.replace("replay", "paper")));
    let mut positional: serde_json::Value = serde_json::from_str(sample).unwrap();
    positional["events"][0] = serde_json::json!([0, 0, 100, 2, "quote"]);
    for request in [
        sample.replace("replay", "live"),
        sample.replace(r#""replay""#, r#"{"replay":null}"#),
        sample.replace(r#""reprice""#, r#"{"reprice":null}"#),
        sample.replacen(r#""ask": 100"#, r#""signal":{"quote":null},"ask": 100"#, 1),
        sample.replacen('{', "{\"endpoint\":\"invalid\",", 1),
        sample.replace("\"version\": 1", "\"version\": 2"),
        format!("{sample} null"),
        r#"[1,"replay","direct",10,10,110,1,1,[{"time_ms":0,"available_ms":0,"ask":100,"size":2}]]"#.to_string(),
        positional.to_string(),
        sample.replacen('{',r#"{"version":1,"#,1),
    ] {
        let result = process(&request);
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
    }
}

#[test]
fn emergency_stop_does_not_schedule_a_future_timer() {
    let events = [quote(0, 100, 10), signal(u64::MAX, Signal::Stop)];
    let result = replay(PLAN, Direct, &events).unwrap();
    assert_eq!(
        (result.status, result.reserved, result.spent),
        (State::Stopped, 0, 0)
    );
}

#[test]
fn retain_terminal_proof_and_bound_child_ownership() {
    use marketforge_sdk::execution::Status;
    let mut session = Paper::new(PLAN, Reprice).unwrap();
    for event in race() {
        session = session.admit(event).unwrap();
    }
    let first = session.tracker(1).unwrap();
    assert_eq!(first.view().status, Some(Status::PartiallyFilledCancelled));
    assert_eq!(first.view().fills, 2);
    assert_eq!(first.actions().len(), 2);
    assert!(first.actions().iter().all(|a| !a.needs_lookup()));
    assert_eq!(
        session.tracker(3).unwrap().view().status,
        Some(Status::Filled)
    );
    let events = (0..=2 * MAX_ORDERS)
        .map(|t| quote(t as u64, 100 + (t % 2) as u32, 0))
        .collect::<Vec<_>>();
    assert_eq!(replay(PLAN, Reprice, &events), Err(Error::Capacity));
}
