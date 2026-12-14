//! Bounded diagnostics. Consecutive increasing keys make the two retention
//! guarantees equivalent within this workload. No global performance claim.
use super::*;
use marketforge_measurement::{Latencies, LatencySummary};
use std::hint::black_box;
use std::time::{Duration, Instant};

const WIDTH: usize = 512;

fn measure(n: u64, mut run: impl FnMut(u64)) -> LatencySummary {
    let mut samples = Latencies::new(Duration::from_secs(1)).unwrap();
    for i in 0..n {
        let start = Instant::now();
        run(black_box(i));
        samples.record(start.elapsed()).unwrap();
    }
    let summary = samples.summary().unwrap();
    assert_eq!(summary.count, n);
    summary
}

fn profile<H: History<Proof = ()>>(mut history: H, heap_payload: impl Fn(&H) -> usize) {
    let width = WIDTH as u64;
    let insertion = measure(width, |id| history.remember(Key::Number(id), ()));
    let lookup = measure(width, |id| {
        assert_eq!(
            black_box(history.lookup(&Key::Number(id), &())),
            Membership::Duplicate
        )
    });
    let eviction = measure(width, |id| history.remember(Key::Number(id + width), ()));
    assert_eq!(
        history.lookup(&Key::Number(width - 1), &()),
        Membership::Unknown
    );
    assert_eq!(
        history.lookup(&Key::Number(width), &()),
        Membership::Duplicate
    );
    println!(
        "{} inline={} heap_payload={} insertion={insertion:?} lookup={lookup:?} insert_with_eviction={eviction:?}",
        std::any::type_name::<H>(),
        size_of::<H>(),
        heap_payload(&history)
    );
}

fn admission<H: History<Proof = ()>>(history: H) {
    let mut gate = Gate::new(
        1,
        Contract {
            identity: Kind::OrderedNumeric,
            sequence: Sequence::MarketRange,
            recovery: false,
        },
        0,
        16,
        history,
        MarketRange::default(),
        DiscardDuplicate,
    )
    .unwrap();
    let run = |i| {
        let first = i * 15;
        let results = gate
            .admit(
                &1,
                0,
                (0u32..16).map(|offset| {
                    let id = first + u64::from(offset.min(14));
                    Ok(Candidate {
                        identity: Identity::Number(id),
                        sequence: Some((id, id)),
                        proof: (),
                    })
                }),
            )
            .unwrap();
        assert_eq!(results[15].action, Action::Suppress);
        assert!(
            results[..15]
                .iter()
                .all(|result| result.action == Action::Accept)
        );
        black_box(results);
    };
    println!(
        "{} admission16={:?}",
        std::any::type_name::<H>(),
        measure(512, run)
    );
}

#[test]
fn equivalent_monotonic_workload() {
    let bitmap = || BitmapWindow::new(WIDTH).unwrap();
    let hash = || HashWindow::new(WIDTH, 8, Eviction::Fifo).unwrap();
    profile(bitmap(), |h| size_of_val(h.bits.as_slice()));
    profile(hash(), |h| {
        size_of::<Key>() * (h.entries.len() + h.queue.len())
    });
    admission(bitmap());
    admission(hash());
}
