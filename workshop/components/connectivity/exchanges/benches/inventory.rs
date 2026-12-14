use marketforge_exchanges::Catalog;
use std::{hint::black_box, time::Instant};

fn main() {
    let inventory = Catalog::load().unwrap();
    let feeds = inventory
        .profiles()
        .iter()
        .map(|p| p.feeds.len())
        .sum::<usize>();
    let repeats = 500;
    let start = Instant::now();
    for _ in 0..repeats {
        black_box(Catalog::load().unwrap());
    }
    let elapsed = start.elapsed();
    println!(
        "{repeats} full load, validate and drop iterations, {} profiles, {feeds} variants each, {elapsed:?} total",
        inventory.profiles().len()
    );
}
