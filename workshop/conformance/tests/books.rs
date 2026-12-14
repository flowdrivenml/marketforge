//! D06 integration matrix. Test the actual stores directly without sorting
//! or otherwise repairing their reads or mutations.
use marketforge_books::{BTreeBook, DenseBook, SortedVecBook};
use marketforge_conformance::books::*;
use marketforge_engine::{
    book::{BookLevel, BookStore},
    canonical::BookSide,
};
use marketforge_sdk::depth::{
    Absolute, Apply, Best,
    Liquidity::Present,
    Ordered, Relative,
    Side::{Ask, Bid},
    Snapshot, View,
};

fn base(q: i64) -> BookLevel {
    BookLevel {
        quantity_base: Some(q.into()),
        quantity_quote: None,
        quantity_contracts: None,
        order_count: None,
    }
}

// Shared has its own historical peak limits. Use uncapped, whole-unit
// absolute batches here. Signed deltas use a hand-calculated oracle instead.
fn differential<B>(b: &mut B)
where
    B: Apply<Message<Snapshot>>
        + Apply<Message<Absolute>>
        + Ordered
        + for<'a> View<Level<'a> = Entry>
        + 'static,
{
    let mut shared = BookStore::default();
    let side = |s| {
        IMAGE
            .iter()
            .filter(|(k, _, _)| *k == s)
            .map(|&(_, p, q)| (p.into(), base(q)))
            .collect()
    };
    shared.replace_snapshot(side(Bid), side(Ask)).unwrap();
    assert!(b.apply(&message(Snapshot, IMAGE)).is_ok());
    let compare = |b: &B, shared: &BookStore| {
        let levels = |s| {
            b.ordered(s)
                .levels
                .map(|v| (v.price.into(), base(v.quantity)))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            levels(Bid),
            shared
                .bids()
                .iter()
                .rev()
                .map(|(p, l)| (*p, l.clone()))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            levels(Ask),
            shared
                .asks()
                .iter()
                .map(|(p, l)| (*p, l.clone()))
                .collect::<Vec<_>>()
        );
    };
    compare(b, &shared);
    for (rows, ok) in [
        (UPDATE, true),
        (&[(Ask, 104, 4), (Bid, 90, 1), (Ask, 104, 0)][..], false),
        (&[(Bid, 97, 0), (Bid, 100, 0), (Ask, 104, 0)][..], true),
    ] {
        let changes = rows
            .iter()
            .map(|&(s, p, q)| {
                (
                    if s == Bid {
                        BookSide::Bid
                    } else {
                        BookSide::Ask
                    },
                    p.into(),
                    base(q),
                )
            })
            .collect();
        assert_eq!(shared.apply_batch(changes).is_ok(), ok);
        assert_eq!(b.apply(&message(Absolute, rows)).is_ok(), ok);
        compare(b, &shared);
    }
}

macro_rules! policy {
    ($name:ident,$plain:expr,$emit:expr) => {
        #[test]
        fn $name() {
            let mut plain = $plain;
            preflight(&mut plain);
            rejection(&mut plain, |b| b.header().copied());
            differential(&mut plain);
            let mut enabled = $emit;
            preflight(&mut enabled);
            rejection(&mut enabled, |b| b.header().copied());
            enabled.apply(&message(Snapshot, IMAGE)).unwrap();
            let changes = enabled.apply(&message(Absolute, UPDATE)).unwrap();
            assert_eq!(
                changes
                    .iter()
                    .map(|c| (c.side, c.price, c.before, c.after))
                    .collect::<Vec<_>>(),
                [
                    (Ask, 102, Some(entry(102, 3)), None),
                    (Bid, 99, None, Some(entry(99, 4))),
                    (Ask, 104, None, Some(entry(104, 8)))
                ]
            );
            assert!(
                enabled
                    .apply(&message(Absolute, &[(Bid, 99, 1), (Ask, 104, -1)]))
                    .is_err()
            );
            let changes = enabled.apply(&message(Relative, DELTA)).unwrap();
            assert_eq!(
                changes
                    .iter()
                    .map(|c| (c.side, c.price, c.after))
                    .collect::<Vec<_>>(),
                [
                    (Bid, 100, None),
                    (Bid, 98, Some(entry(98, 1))),
                    (Ask, 104, Some(entry(104, 5)))
                ]
            );
            assert_eq!(enabled.best(Bid), Present(entry(99, 4)));
        }
    };
}

policy!(
    tree,
    BTreeBook::<Fields>::new(UNITS),
    BTreeBook::<Fields, i64, i64, (), true>::new(UNITS)
);
policy!(
    dense_linear,
    DenseBook::<Fields>::new(UNITS, 1, 200, 1).unwrap(),
    DenseBook::<Fields, i64, i64, (), false, true>::new(UNITS, 1, 200, 1).unwrap()
);
policy!(
    dense_bitmap,
    DenseBook::<Fields, i64, i64, (), true>::new(UNITS, 1, 200, 1).unwrap(),
    DenseBook::<Fields, i64, i64, (), true, true>::new(UNITS, 1, 200, 1).unwrap()
);
policy!(
    vec_linear,
    SortedVecBook::<Fields>::new(UNITS, 4).unwrap(),
    SortedVecBook::<Fields, i64, i64, (), false, true>::new(UNITS, 4).unwrap()
);
policy!(
    vec_binary,
    SortedVecBook::<Fields, i64, i64, (), true>::new(UNITS, 4).unwrap(),
    SortedVecBook::<Fields, i64, i64, (), true, true>::new(UNITS, 4).unwrap()
);

#[test]
fn physical_limits_and_final_occupancy() {
    fn limited<const BINARY: bool>() {
        let mut b = SortedVecBook::<Fields, i64, i64, (), BINARY, true>::new(UNITS, 2).unwrap();
        b.apply(&message(Snapshot, IMAGE)).unwrap();
        // Both sides fill their capacity. Insertions precede their freeing deletes.
        let changes = b
            .apply(&message(
                Absolute,
                &[(Bid, 99, 1), (Ask, 103, 7), (Ask, 102, 0), (Bid, 100, 0)],
            ))
            .unwrap();
        assert_eq!(
            changes.iter().map(|c| c.price).collect::<Vec<_>>(),
            [99, 103, 102, 100]
        );
        assert!(
            b.apply(&message(Absolute, &[(Ask, 105, 0), (Bid, 101, 1)]))
                .is_err()
        );
        assert_eq!(
            b.ordered(Ask).levels.collect::<Vec<_>>(),
            [entry(103, 7), entry(105, 4)]
        );
        assert_eq!(
            b.ordered(Bid).levels.collect::<Vec<_>>(),
            [entry(99, 1), entry(97, 5)]
        );
    }
    limited::<false>();
    limited::<true>();
    let mut b = DenseBook::<Fields>::new(UNITS, 97, 105, 1).unwrap();
    b.apply(&message(Snapshot, IMAGE)).unwrap();
    assert!(
        b.apply(&message(Absolute, &[(Bid, 100, 0), (Ask, 106, 4)]))
            .is_err()
    );
    traversal(&b);
}

// An exact, finite state oracle. Vary insert order independently of the
// expected ranks and include holes on both sides of bitmap word boundaries.
fn transitions<B>(mut b: B)
where
    B: Apply<Message<Snapshot>>
        + Apply<Message<Absolute>>
        + Apply<Message<Relative>>
        + Ordered
        + Best
        + for<'a> View<Level<'a> = Entry>
        + 'static,
{
    let image: Vec<_> = (0..129).map(|i| (Bid, 1 + (i * 17) % 129, 7)).collect();
    assert!(b.apply(&message(Snapshot, &image)).is_ok());
    let mut expected = [7_i64; 129];
    for start in 0..129 {
        let index = (start * 31) % 129;
        let price = 1 + index as i64;
        let amount = if index % 3 == 0 { 0 } else { price };
        assert!(b.apply(&message(Absolute, &[(Bid, price, amount)])).is_ok());
        expected[index] = amount;
        if index % 5 == 1 {
            assert!(b.apply(&message(Relative, &[(Bid, price, 3)])).is_ok());
            expected[index] += 3;
        }
        let levels: Vec<_> = expected
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, q)| **q > 0)
            .map(|(i, &q)| entry(1 + i as i64, q))
            .collect();
        assert_eq!(b.best(Bid), Present(levels[0]));
        assert_eq!(b.ordered(Bid).levels.collect::<Vec<_>>(), levels);
    }
}

#[test]
fn permuted_grid() {
    transitions(BTreeBook::<Fields>::new(UNITS));
    transitions(DenseBook::<Fields>::new(UNITS, 1, 129, 1).unwrap());
    transitions(DenseBook::<Fields, i64, i64, (), true>::new(UNITS, 1, 129, 1).unwrap());
    transitions(SortedVecBook::<Fields>::new(UNITS, 129).unwrap());
    transitions(SortedVecBook::<Fields, i64, i64, (), true>::new(UNITS, 129).unwrap());
}

#[test]
fn optional_counts() {
    type Count = Option<u32>;
    let project = |edits: &[marketforge_books::Change<i64, i64, Count>]| {
        edits
            .iter()
            .map(|c| (c.before, c.after))
            .collect::<Vec<_>>()
    };
    counts(
        &mut BTreeBook::<Fields, i64, i64, Count, true>::new(UNITS),
        project,
    );
    counts(
        &mut DenseBook::<Fields, i64, i64, Count, false, true>::new(UNITS, 1, 200, 1).unwrap(),
        project,
    );
    counts(
        &mut DenseBook::<Fields, i64, i64, Count, true, true>::new(UNITS, 1, 200, 1).unwrap(),
        project,
    );
    counts(
        &mut SortedVecBook::<Fields, i64, i64, Count, false, true>::new(UNITS, 4).unwrap(),
        project,
    );
    counts(
        &mut SortedVecBook::<Fields, i64, i64, Count, true, true>::new(UNITS, 4).unwrap(),
        project,
    );
}
