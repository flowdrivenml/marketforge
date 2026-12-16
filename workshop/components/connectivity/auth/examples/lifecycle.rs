//! Single-threaded G04 measurements on synthetic spot events. No I/O in samples.
mod support;
use marketforge_execution::lifecycle::*;
use marketforge_sdk::execution::*;
use std::hint::black_box;
use support::*;

const OWNER: Owner = Owner {
    physical: 1,
    generation: 1,
    namespace: 1,
};
const LIMITS: Limits = Limits {
    attempts: 4,
    fills: 128,
    staging: 128,
    overlap: 4,
};

fn placed(scope: &mut Scope, p: &marketforge_auth::orders::Prepared<'_>) -> Tracker<'static> {
    let mut t = scope.tracker(terms(), OWNER, LIMITS).unwrap();
    let a = t
        .reserve(
            0,
            Intent::Place {
                client_id: Some(CLIENT),
                side: Side::Buy,
                total: quantity("1000"),
                price: None,
            },
        )
        .unwrap();
    t.transmit(a, SendState::Written).unwrap();
    let r = classify(p);
    let row = &r.items[0];
    t.record(
        a,
        OWNER,
        None,
        0,
        Receipt {
            decision: Decision::Acknowledged,
            order_id: row.order_id.as_deref(),
            code: r.code.as_deref(),
            item_code: row.code.as_deref(),
            time_ms: row.time_ms,
            timing: r.timing,
        },
    )
    .unwrap();
    assert_eq!(t.order_id(), Some(ORDER));
    t
}

fn source(revision: u64) -> Source<'static> {
    Source {
        owner: OWNER,
        order: Order {
            instrument: terms().instrument,
            order_id: ORDER,
            client_id: Some(CLIENT),
        },
        revision,
    }
}

fn workload(scope: &mut Scope, n: usize) {
    let p = prepared();
    let (mut t, traffic) = measured(|| placed(scope, &p));
    let ids: Vec<_> = (0..=LIMITS.fills).map(|i| format!("fill{i:08}")).collect();
    let rows: Vec<_> = ids
        .iter()
        .map(|id| {
            (
                Fill {
                    order: source(0).order,
                    execution_id: id.as_str(),
                    side: Side::Buy,
                    time_ms: 1,
                    price: "20.15",
                    incremental: quantity("1"),
                    fee: Some(Fee {
                        asset: "USDT",
                        amount: "-0.01",
                    }),
                },
                "USDT",
            )
        })
        .collect();
    let (_, seed) = measured(|| {
        for (fill, asset) in &rows[..n] {
            t.fill(source(1), *fill, asset).unwrap();
        }
    });
    println!(
        "{}",
        serde_json::json!({"case":"backing","occupancy":n,"owner_bytes":size_of_val(&t),"heap_bytes":traffic.allocated_bytes-traffic.released_bytes+seed.allocated_bytes-seed.released_bytes})
    );
    let cumulative = n.to_string();
    run("report", n, |i| {
        t.report(
            source(i as u64 + 2),
            Report {
                order: source(0).order,
                time_ms: i as u64 + 2,
                status: Status::PartiallyFilled,
                cumulative: quantity(&cumulative),
                reason: None,
            },
        )
        .unwrap();
        black_box(t.view().status);
    });
    run("duplicate", n, |i| {
        t.fill(source(1), rows[i % n].0, "USDT").unwrap();
    });
    run("scan", n, |i| {
        let scan = t.begin(source(10000 + i as u64)).unwrap();
        for (cursor, page) in rows[..n].chunks(8).enumerate() {
            t.page(scan, cursor as u64, page, cursor + 1 == n.div_ceil(8))
                .unwrap();
        }
        assert_eq!(t.view().fills, n);
    });
    run("conflict", n, |i| {
        let mut bad = rows[i % n].0;
        bad.price = "20.20";
        assert_eq!(t.fill(source(30000), bad, "USDT"), Err(Fault::Conflict));
    });
    assert_eq!(t.view().fills, n);
}

// Every timed proof moves an already applied amendment strictly earlier
// while keeping it above all predecessors. Exclude construction and I/O.
fn reconstruct(attempts: usize) {
    const INITIAL: u64 = 50000;
    let limits = Limits {
        attempts: attempts + 1, // Reserve one extra slot for the untimed check.
        ..LIMITS
    };
    let mut t = Scope::default().tracker(terms(), OWNER, limits).unwrap();
    let p = t
        .reserve(
            0,
            Intent::Place {
                client_id: Some(CLIENT),
                side: Side::Buy,
                total: quantity("1000"),
                price: None,
            },
        )
        .unwrap();
    t.transmit(p, SendState::Written).unwrap();
    t.associate(OWNER, p, source(1).order).unwrap();
    t.resolve(source(1), p, true).unwrap();
    let mut last = p;
    for i in 1..attempts {
        last = t
            .reserve(
                0,
                Intent::Amend {
                    amend_id: None,
                    total: Some(quantity("900")),
                    price: Some("20.15"),
                    cancel_on_fail: false,
                },
            )
            .unwrap();
        t.transmit(last, SendState::Written).unwrap();
        t.resolve(
            source(if i + 1 == attempts {
                INITIAL
            } else {
                i as u64 + 1
            }),
            last,
            true,
        )
        .unwrap();
    }
    let steps = run("reconstruct", attempts, |i| {
        t.resolve(source(INITIAL - 1 - i as u64), last, true)
            .unwrap();
        black_box(t.view().total);
    });
    assert_eq!(
        t.action(last).unwrap().resolution.unwrap().revision,
        INITIAL
    );

    // A conflicting total must tie at the final effective revision. Ignoring
    // earlier proofs would leave the confirmation intact but miss this tie.
    let probe = t
        .reserve(
            0,
            Intent::Amend {
                amend_id: None,
                total: Some(quantity("899")),
                price: None,
                cancel_on_fail: false,
            },
        )
        .unwrap();
    t.transmit(probe, SendState::Written).unwrap();
    assert_eq!(
        t.resolve(source(INITIAL - steps as u64), probe, true),
        Err(Fault::Conflict)
    );
}

fn main() {
    let p = prepared();
    let mut scope = Scope::default();
    run("clock", 0, |i| {
        black_box(i);
    });
    run("classify", 0, |_| drop(classify(&p)));
    run("track", 0, |_| drop(black_box(placed(&mut scope, &p))));
    for n in [8, 120] {
        workload(&mut scope, n);
    }
    let mut full = placed(&mut scope, &p);
    for _ in 1..LIMITS.attempts {
        let a = full.reserve(0, Intent::Cancel).unwrap();
        full.transmit(a, SendState::NotSent).unwrap();
    }
    run("refuse", LIMITS.attempts, |_| {
        assert_eq!(full.reserve(0, Intent::Cancel), Err(Fault::Capacity));
    });
    for attempts in [4, 32] {
        reconstruct(attempts)
    }
}
