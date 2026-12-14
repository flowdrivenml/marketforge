//! Allocation evidence uses a separate executable from timing measurements.
#[path = "support/meter.rs"]
mod meter;
#[path = "../observe/mod.rs"]
mod observe;
use meter::measured;
use observe::{EXPECTED, Input, Runner, settings};
use serde_json::json;
use std::hint::black_box;

struct Check;
impl Runner for Check {
    fn run<M>(&mut self, label: &str, make: impl Fn() -> M, work: impl Fn(&mut M, &Input) -> i64) {
        let input = settings();
        let (mut metrics, init) = measured(make);
        let retained = init.allocated_bytes - init.released_bytes;
        let (_, cycle) = measured(|| {
            for _ in 0..64 {
                assert_eq!(work(black_box(&mut metrics), &input), EXPECTED);
            }
        });
        assert_eq!(cycle.allocated_bytes, cycle.released_bytes);
        let (_, teardown) = measured(|| drop(metrics));
        assert_eq!(teardown.released_bytes, retained + teardown.allocated_bytes);
        println!(
            "memory={}",
            json!({"case":label, "init":init, "inline":size_of::<M>(), "retained":retained, "frames64":cycle})
        );
    }
}

#[test]
fn verify_frames_and_memory() {
    observe::suite(&mut Check);
}
