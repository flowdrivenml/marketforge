use marketforge_sdk::Transmission;
use marketforge_sdk::execution::{Balance, Fill, Reply, Report};

fn delivery(_: Transmission) {}
fn reply(_: Reply<'_>) {}
fn fill(_: Fill<'_, i64, u32, i128>) {}
fn report(_: Report<'_, u32>) {}
fn account(_: Balance<'_, i128>) {}

fn main() {
    delivery(Transmission::Uncertain);
    let _ = (reply, fill, report, account);
}
