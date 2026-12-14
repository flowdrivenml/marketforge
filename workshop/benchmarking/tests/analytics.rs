//! Meter only the verification executable.
#[path = "../analytics/mod.rs"]
mod analytics;
#[path = "../books/mod.rs"]
pub mod books;
#[path = "support/meter.rs"]
mod meter;

use meter::measured;
use serde_json::json;
use std::hint::black_box;

struct Check(usize);

impl analytics::Runner for Check {
    fn measure<T>(&mut self, label: &str, mut work: impl FnMut() -> T) {
        self.0 += 1;
        black_box(work());
        let (output, traffic) = measured(|| black_box(work()));
        let retained = traffic
            .allocated_bytes
            .checked_sub(traffic.released_bytes)
            .unwrap();
        let (_, teardown) = measured(|| drop(output));
        assert_eq!(teardown.released_bytes, retained + teardown.allocated_bytes);
        if label.ends_with("-query") {
            assert_eq!(traffic.allocations, 0);
        }
        if !label.ends_with("-build") {
            assert_eq!(retained, 0);
        }
        println!(
            "analytics_memory={}",
            json!({"id":label,"traffic":traffic,"retained":retained,"inline":size_of::<T>()})
        );
    }
}

#[test]
fn verify_analytics_and_memory() {
    let mut check = Check(0);
    analytics::suite(&mut check);
    assert_eq!(check.0, 48);
}

#[test]
fn no_auxiliary_allocations_for_direct_binding_and_reads() {
    let probe = analytics::direct_probe();
    let (results, traffic) = measured(probe);
    assert_eq!(traffic.allocations, 0);
    assert_eq!(results[0].occupied, 8);
    assert_eq!(results[1].quantity, 21);
    assert_eq!(results[2].quantity, 10);
}
