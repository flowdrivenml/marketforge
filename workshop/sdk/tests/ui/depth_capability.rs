use marketforge_sdk::depth::{Apply, Best};

fn update<B: Best, M>(book: &mut B, batch: &M) {
    let _ = book.apply(batch);
}

fn main() {}
