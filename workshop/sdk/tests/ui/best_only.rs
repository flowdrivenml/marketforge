use marketforge_sdk::depth::{Best, Liquidity, Side, View};

struct Bid<'a>(&'a str);

impl View for Bid<'_> {
    type Level<'a>
        = &'a str
    where
        Self: 'a;
}

impl Best for Bid<'_> {
    fn best(&self, side: Side) -> Liquidity<&str> {
        match side {
            Side::Bid => Liquidity::Present(self.0),
            Side::Ask => Liquidity::Unknown,
        }
    }
}

fn inside<B: Best>(book: &B) -> Liquidity<B::Level<'_>> {
    book.best(Side::Bid)
}

fn main() {
    let price = String::from("12.34");
    assert_eq!(inside(&Bid(&price)), Liquidity::Present("12.34"));
}
