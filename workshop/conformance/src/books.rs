//! Revision 1 D01 cases. Units are integer ticks and integer base amounts.
//! Each assertion uses independently specified rows in native traversal order.
use marketforge_depth::{Batch, Context, Coverage, Denomination, Flat, Header, Level, Sequence};
use marketforge_sdk::depth::{
    Absolute, Apply, Best, Clear, Exact, Initialized,
    Liquidity::{Absent, Present, Unknown},
    Ordered, PriceRange, Relative,
    Side::{self, Ask, Bid},
    Snapshot, Top, View, Window,
};
use std::ops::RangeInclusive;

pub type Fields = Context<&'static str, u8, u8>;
pub type Row = (Side, i64, i64);
pub type Entry = Level<i64, i64>;
pub type Message<O> = Batch<O, Header<Fields, i64>, Flat<Vec<(Side, Entry)>>>;
pub const UNITS: Fields = Fields {
    instrument: "test/spot/book/v1",
    price: 0,
    quantity: 0,
    denomination: Denomination::Base,
};
pub const IMAGE: &[Row] = &[(Bid, 97, 5), (Ask, 105, 4), (Bid, 100, 2), (Ask, 102, 3)];
pub const UPDATE: &[Row] = &[(Ask, 102, 0), (Bid, 100, 2), (Bid, 99, 4), (Ask, 104, 8)];
pub const DELTA: &[Row] = &[(Bid, 100, -2), (Ask, 105, 0), (Bid, 98, 1), (Ask, 104, -3)];

pub fn entry(price: i64, quantity: i64) -> Entry {
    Level {
        price,
        quantity,
        metadata: (),
    }
}

pub fn message<O>(operation: O, values: &[Row]) -> Message<O> {
    Batch::new(
        operation,
        Header {
            context: UNITS,
            coverage: Coverage::Full,
            sequence: Sequence::default(),
            source_ns: None,
            received_ns: None,
            extra: (),
        },
        Flat(values.iter().map(|&(s, p, q)| (s, entry(p, q))).collect()),
    )
}

fn check(window: Window<impl Iterator<Item = Entry>>, complete: bool, expected: &[(i64, i64)]) {
    assert_eq!(window.complete, complete);
    assert_eq!(
        window
            .levels
            .map(|l| (l.price, l.quantity))
            .collect::<Vec<_>>(),
        expected
    );
}

/// D06.1. Full coverage, including replacement and a known empty image.
pub fn replacement<B>(book: &mut B)
where
    B: Initialized
        + Clear
        + Best
        + Apply<Message<Snapshot>>
        + for<'a> View<Level<'a> = Entry>
        + 'static,
{
    book.clear();
    assert!(!book.initialized());
    assert_eq!(book.best(Bid), Unknown);
    assert!(book.apply(&message(Snapshot, IMAGE)).is_ok());
    assert_eq!(book.best(Bid), Present(entry(100, 2)));
    assert!(book.apply(&message(Snapshot, &[])).is_ok());
    assert!(book.initialized());
    for side in [Bid, Ask] {
        assert_eq!(book.best(side), Absent);
    }
    book.clear();
    assert_eq!(book.best(Ask), Unknown);
}

/// D06.2. The caller initialized IMAGE. This case only needs read capabilities.
pub fn traversal<B>(book: &B)
where
    B: Exact<i64> + Ordered + Top + PriceRange<i64> + for<'a> View<Level<'a> = Entry> + 'static,
{
    for (side, best, other) in [(Bid, (100, 2), (97, 5)), (Ask, (102, 3), (105, 4))] {
        assert_eq!(book.exact(side, &best.0), Present(entry(best.0, best.1)));
        assert_eq!(book.exact(side, &101), Absent);
        check(book.top(side, 0), true, &[]);
        check(book.top(side, 1), true, &[best]);
        check(book.top(side, 3), true, &[best, other]);
        check(book.range(side, 97..=105), true, &[best, other]);
        check(book.range(side, best.0..=best.0), true, &[best]);
        check(book.range(side, RangeInclusive::new(105, 97)), true, &[]);
        check(book.ordered(side), true, &[best, other]);
    }
}

/// D06.3. Bounded coverage cannot supply an unknown delta baseline.
pub fn bounded<B>(book: &mut B)
where
    B: Best
        + Exact<i64>
        + Top
        + PriceRange<i64>
        + Apply<Message<Snapshot>>
        + Apply<Message<Relative>>
        + for<'a> View<Level<'a> = Entry>
        + 'static,
{
    let mut image = message(Snapshot, &[(Bid, 100, 5)]);
    image.header.coverage = Coverage::Bounded {
        bid_floor: Some(99),
        ask_ceiling: None,
    };
    assert!(book.apply(&image).is_ok());
    assert_eq!(book.best(Ask), Unknown);
    assert_eq!(book.exact(Bid, &99), Absent);
    assert_eq!(book.exact(Bid, &98), Unknown);
    check(book.top(Bid, 1), true, &[(100, 5)]);
    check(book.top(Bid, 2), false, &[(100, 5)]);
    check(book.range(Bid, 99..=100), true, &[(100, 5)]);
    check(book.range(Bid, 98..=100), false, &[(100, 5)]);
    let mut delta = message(Relative, &[(Bid, 100, -1), (Bid, 98, 1)]);
    delta.header.coverage = image.header.coverage;
    assert!(book.apply(&delta).is_err());
    assert_eq!(book.best(Bid), Present(entry(100, 5)));
    assert_eq!(book.exact(Bid, &98), Unknown);
    assert!(book.apply(&message(Relative, &[(Bid, 100, 1)])).is_err());
    assert_eq!(book.best(Bid), Present(entry(100, 5)));
}

/// D06.4. Every invalid message starts with a valid change. Inspect both
/// sides and the last committed header after *each* failure.
pub fn rejection<B>(book: &mut B, header: impl Fn(&B) -> Option<Header<Fields, i64>>)
where
    B: Ordered
        + Apply<Message<Snapshot>>
        + Apply<Message<Absolute>>
        + Apply<Message<Relative>>
        + for<'a> View<Level<'a> = Entry>
        + 'static,
{
    let mut image = message(Snapshot, &[(Bid, 100, 4), (Ask, 103, i64::MAX)]);
    image.header.sequence.last = Some(27);
    assert!(book.apply(&image).is_ok());
    let unchanged = |b: &B| {
        assert_eq!(header(b), Some(image.header));
        check(b.ordered(Bid), true, &[(100, 4)]);
        check(b.ordered(Ask), true, &[(103, i64::MAX)]);
    };
    for bad in [(Bid, 99, 1), (Ask, 102, -1), (Bid, 0, 1)] {
        assert!(
            book.apply(&message(Absolute, &[(Bid, 99, 2), bad]))
                .is_err()
        );
        unchanged(book);
    }
    for bad in [(Ask, 103, 1), (Bid, 100, i64::MIN), (Ask, 101, -1)] {
        assert!(
            book.apply(&message(Relative, &[(Bid, 99, 2), bad]))
                .is_err()
        );
        unchanged(book);
    }
    assert!(
        book.apply(&message(Snapshot, &[(Bid, 99, 2), (Ask, 102, 0)]))
            .is_err()
    );
    unchanged(book);
    for context in [
        Fields {
            instrument: "test/spot/rpi/v1",
            ..UNITS
        },
        Fields {
            instrument: "test/spot/book/v2",
            ..UNITS
        },
        Fields { price: 1, ..UNITS },
        Fields {
            quantity: 1,
            ..UNITS
        },
        Fields {
            denomination: Denomination::Contracts,
            ..UNITS
        },
    ] {
        let mut m = message(Absolute, &[(Bid, 99, 2)]);
        m.header.context = context;
        assert!(book.apply(&m).is_err());
        unchanged(book);
    }
}

/// D06.5. Shared deterministic preflight. Use an isolated instance with
/// UNITS, capacity >=4 per side and prices 1..=200 on a unit grid.
pub fn preflight<B>(book: &mut B)
where
    B: Initialized
        + Clear
        + Best
        + Exact<i64>
        + Ordered
        + Top
        + PriceRange<i64>
        + Apply<Message<Snapshot>>
        + Apply<Message<Absolute>>
        + Apply<Message<Relative>>
        + for<'a> View<Level<'a> = Entry>
        + 'static,
{
    replacement(book);
    assert!(book.apply(&message(Absolute, UPDATE)).is_err());
    assert!(book.apply(&message(Snapshot, IMAGE)).is_ok());
    traversal(book);
    assert!(book.apply(&message(Absolute, UPDATE)).is_ok());
    check(book.ordered(Bid), true, &[(100, 2), (99, 4), (97, 5)]);
    check(book.ordered(Ask), true, &[(104, 8), (105, 4)]);
    assert!(book.apply(&message(Relative, DELTA)).is_ok());
    check(book.ordered(Bid), true, &[(99, 4), (98, 1), (97, 5)]);
    check(book.ordered(Ask), true, &[(104, 5), (105, 4)]);
    assert_eq!(book.best(Bid), Present(entry(99, 4)));
    bounded(book);
    book.clear();
}

pub type CountedEntry = Level<i64, i64, Option<u32>>;
pub type Counted<O> = Batch<O, Header<Fields, i64>, Flat<Vec<(Side, CountedEntry)>>>;

fn counted<O>(operation: O, values: &[(i64, i64, Option<u32>)]) -> Counted<O> {
    let rows = values
        .iter()
        .map(|&(price, quantity, metadata)| {
            (
                Bid,
                Level {
                    price,
                    quantity,
                    metadata,
                },
            )
        })
        .collect();
    Batch::new(operation, message(Snapshot, &[]).header, Flat(rows))
}

/// D06.9. Count metadata is part of an effective edit. The inspector
/// projects the store's changes in their original order.
pub fn counts<B>(
    book: &mut B,
    inspect: impl for<'a> Fn(
        <B as Apply<Counted<Absolute>>>::Changes<'a>,
    ) -> Vec<(Option<CountedEntry>, Option<CountedEntry>)>,
) where
    B: Best
        + Exact<i64>
        + Top
        + PriceRange<i64>
        + Apply<Counted<Snapshot>>
        + Apply<Counted<Absolute>>
        + Apply<Counted<Relative>>
        + for<'a> View<Level<'a> = CountedEntry>
        + 'static,
{
    let level = |metadata| Level {
        price: 100,
        quantity: 8,
        metadata,
    };
    assert!(book.apply(&counted(Snapshot, &[(100, 8, None)])).is_ok());
    let edit = counted(Absolute, &[(100, 8, Some(3))]);
    let Ok(changes) = book.apply(&edit) else {
        panic!("valid count change rejected")
    };
    assert_eq!(
        inspect(changes),
        [(Some(level(None)), Some(level(Some(3))))]
    );
    assert!(book.apply(&counted(Relative, &[(100, 0, Some(0))])).is_ok());
    assert_eq!(book.best(Bid), Present(level(Some(3))));
    assert!(
        book.apply(&counted(Absolute, &[(100, 8, None), (99, -1, Some(4))]))
            .is_err()
    );
    assert_eq!(book.best(Bid), Present(level(Some(3))));
    assert_eq!(book.exact(Bid, &100), Present(level(Some(3))));
    assert_eq!(book.exact(Bid, &99), Absent);
    let top = book.top(Bid, 2);
    let range = book.range(Bid, 99..=100);
    assert!(top.complete && range.complete);
    assert_eq!(top.levels.collect::<Vec<_>>(), [level(Some(3))]);
    assert_eq!(range.levels.collect::<Vec<_>>(), [level(Some(3))]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[should_panic(expected = "left == right")]
    fn incomplete_window_cannot_pass_as_complete() {
        check(
            Window {
                levels: std::iter::once(entry(100, 1)),
                complete: false,
            },
            true,
            &[(100, 1)],
        );
    }
}
