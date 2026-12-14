use marketforge_sdk::Transmission;
use marketforge_sdk::execution::{Balance, Fill, Reply, Report};

fn reply(_: Reply<'_>) {}
fn fill(_: Fill<'_, i64, u32, i128>) {}

fn confuse(
    ack: Reply<'_>,
    cumulative: Report<'_, u32>,
    wallet: Balance<'_, i128>,
    wrong_units: Fill<'_, u32, i64, i128>,
) {
    reply(Transmission::Uncertain);
    fill(ack);
    fill(cumulative);
    fill(wallet);
    fill(wrong_units);
}

fn main() {}
