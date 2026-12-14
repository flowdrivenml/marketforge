//! Bounded, deterministic four-source workload. Run in an isolated release build.
use marketforge_measurement::Latencies;
use marketforge_ordering::*;
use marketforge_sdk::causal::{Availability, Precision, Stamp};
use std::{
    hint::black_box,
    time::{Duration, Instant},
};

const SOURCES: usize = 4;
const ROUNDS: u64 = 25_000;
type Frame = Message<[u64; 2]>;

fn frame(i: u64) -> Frame {
    Message {
        source: i as usize % SOURCES,
        generation: 1,
        ordinal: i / SOURCES as u64,
        event: Stamp {
            ns: (i / 2).into(),
            precision: Precision::Nanos,
        },
        available: Availability { ns: i, ordinal: 0 },
        payload: [i, i + 1],
    }
}

fn measure<Q>(
    label: &str,
    mut q: Q,
    mut push: impl FnMut(&mut Q, Frame),
    mut poll: impl FnMut(&mut Q, u64) -> Frame,
) {
    for i in 0..SOURCES as u64 - 1 {
        push(&mut q, frame(i));
    }
    for isolated in [true, false] {
        let mut h = Latencies::new(Duration::from_secs(1)).unwrap();
        let base = if isolated { 0 } else { ROUNDS };
        for round in 0..ROUNDS {
            let index = round + base;
            let now = index + SOURCES as u64 - 1;
            let next = black_box(frame(now));
            let start = if isolated {
                push(&mut q, next);
                Instant::now()
            } else {
                let t = Instant::now();
                push(&mut q, next);
                t
            };
            let output = black_box(poll(&mut q, now));
            h.record(start.elapsed()).unwrap();
            assert_eq!(output, frame(index));
        }
        println!("{label} select_only={isolated} {:?}", h.summary().unwrap());
    }
}

fn main() {
    measure(
        "strict",
        Strict::new(SOURCES, Basis::Event, 0).unwrap(),
        |q, m| q.push(m).unwrap(),
        |q, _| {
            let Delivery::Ready(m) = q.poll().unwrap() else {
                panic!()
            };
            m
        },
    );
    let config = Settings {
        basis: Basis::Event,
        tie: Tie::Rank,
        validate_time: true,
        gate: Gate::ActiveHeads,
        late: Late::Reject,
        idle_ns: None,
        max_wait_ns: None,
        per_source: 1,
        backing_limit: 0,
    };
    measure(
        "window",
        Window::new(SOURCES, config, 0).unwrap(),
        |q, m| q.push(m.available.ns, m).unwrap(),
        |q, now| {
            let Outcome::Ready(m) = q.poll(now).unwrap() else {
                panic!()
            };
            m
        },
    );
}
