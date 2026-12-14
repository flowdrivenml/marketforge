//! Correctness and allocation checks only. This allocator cannot affect bench timing.
#[path = "../books/mod.rs"]
mod books;

use books::{Runner, Store, Trace};
#[path = "support/meter.rs"]
mod meter;
use meter::measured;
use serde_json::json;
use std::{fmt::Debug, hint::black_box};

#[test]
fn meter_distinguishes_growth_and_release() {
    let (buffer, init) = measured(|| black_box(Vec::<u8>::with_capacity(257)));
    assert_eq!(init.allocated_bytes, 257);
    assert_eq!(init.peak_extra_bytes, 257);
    let (_, released) = measured(|| drop(black_box(buffer)));
    assert_eq!(released.released_bytes, 257);
    let (_, temporary) = measured(|| drop(black_box(vec![0u8; 100])));
    assert_eq!(temporary.allocated_bytes, temporary.released_bytes);
    assert_eq!(temporary.peak_extra_bytes, 100);
}

struct Verify;

impl Runner for Verify {
    fn run<Q, B>(&mut self, trace: Trace<Q>, make: impl Fn() -> B)
    where
        Q: Copy + From<i16> + Debug + Eq,
        B: Store<Q>,
    {
        let (mut book, initialization) = measured(|| {
            let mut book = make();
            trace.initialize(&mut book);
            book
        });
        let (_, warmup) = measured(|| trace.cycle::<true>(&mut book));
        let (_, cycle) = measured(|| trace.cycle::<false>(&mut book));
        if matches!(trace.case.policy, "dense" | "bitmap") {
            assert_eq!(warmup.allocations, 0);
            assert_eq!(cycle.allocations, 0);
        }
        let retained = [initialization, warmup, cycle]
            .into_iter()
            .fold(0, |live, phase| {
                live + phase.allocated_bytes - phase.released_bytes
            });
        let (_, teardown) = measured(|| drop(book));
        assert_eq!(teardown.released_bytes, retained + teardown.allocated_bytes);
        println!(
            "book_memory={}",
            json!({
                "case": trace.case, "id": trace.case.id(),
                "initialization": initialization, "warmup": warmup, "cycle": cycle,
                "retained_heap_bytes": retained, "inline_bytes": size_of::<B>()
            })
        );
    }
}

#[test]
fn verified_traces() {
    books::suite(&mut Verify);
}

#[test]
#[should_panic(expected = "rejected operation")]
fn rejected_operation_aborts() {
    use marketforge_books::BTreeBook;
    use marketforge_conformance::books::{Fields, UNITS, UPDATE, message};
    books::commit(
        &mut BTreeBook::<Fields>::new(UNITS),
        &message(marketforge_sdk::depth::Absolute, UPDATE),
    );
}

#[test]
#[should_panic(expected = "left == right")]
fn incorrect_read_aborts() {
    use marketforge_conformance::books::entry;
    use marketforge_sdk::depth::{Side, Window};
    books::consume::<true, _>(
        Window {
            levels: std::iter::once(entry(42, 4)),
            complete: true,
        },
        &[(Side::Ask, entry(42, 5))],
    );
}
