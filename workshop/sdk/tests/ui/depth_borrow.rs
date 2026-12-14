use marketforge_sdk::depth::{Best, Clear, Side};

fn clear_with_live_view<B: Best + Clear>(book: &mut B) {
    let inside = book.best(Side::Bid);
    book.clear();
    drop(inside);
}

fn main() {}
