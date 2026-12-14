use marketforge_books::{BTreeBook, DenseBook, Error, SortedVecBook};
use marketforge_depth::{
    Batch, Context, Coverage, Denomination, Flat, Header, Level, Sequence, Split,
};
use marketforge_sdk::depth::{
    Absolute, Apply, Best, Clear, Exact, Initialized,
    Liquidity::*,
    Ordered, PriceRange, Relative,
    Side::{self, Ask, Bid},
    Snapshot, Top,
};
use std::ops::RangeInclusive;

type Units = Context<(&'static str, u32), u8, u8>;
const UNITS: Units = Context {
    instrument: ("venue/market/asset/stream", 1),
    price: 2,
    quantity: 3,
    denomination: Denomination::Contracts,
};

fn header(last: i128) -> Header<Units, i64> {
    Header {
        context: UNITS,
        coverage: Coverage::Full,
        received_ns: Some(last),
        source_ns: Some(0),
        sequence: Sequence {
            last: Some(last),
            ..Sequence::default()
        },
        extra: (),
    }
}

fn level<Q>(price: i64, quantity: Q, metadata: u32) -> Level<i64, Q, u32> {
    Level {
        price,
        quantity,
        metadata,
    }
}

type Row<Q> = (Side, Level<i64, Q, u32>);
type Message<'a, O, Q> = Batch<O, Header<Units, i64>, Flat<&'a [Row<Q>]>>;
fn batch<O, Q>(op: O, last: i128, rows: &[Row<Q>]) -> Message<'_, O, Q> {
    Batch::new(op, header(last), Flat(rows))
}

#[test]
fn sparse_extremes_checked_unsigned_levels_and_signed_deltas() {
    let mut book = BTreeBook::<_, i64, u32, u32, true>::new(UNITS);
    assert_eq!(book.capacity_per_side(), None);
    let far = i64::MAX;
    let bids = [level(far, u32::MAX, 1), level(1, 2, 3)];
    let asks = [level(far, 4, 9)];
    let message = Batch::new(
        Snapshot,
        header(0),
        Split {
            bids: &bids[..],
            asks: &asks[..],
        },
    );
    let changes = book.apply(&message).unwrap();
    assert_eq!(changes.len(), 3);
    assert_eq!(book.best(Bid), Present(bids[0]));
    assert_eq!(book.best(Ask), Present(asks[0]));
    assert_eq!(book.exact(Bid, &2), Absent);
    assert!(
        book.range(Bid, RangeInclusive::new(far, 1))
            .levels
            .next()
            .is_none()
    );
    assert_eq!(
        book.range(Bid, 2..=far).levels.collect::<Vec<_>>(),
        [bids[0]]
    );
    let bad = [(Bid, level(1, -2, 0)), (Bid, level(far, 1, 1))];
    assert_eq!(
        book.apply(&batch(Relative, 1, &bad)),
        Err(Error::Arithmetic)
    );
    assert_eq!(book.header(), Some(&header(0)));
    assert_eq!(book.ordered(Bid).levels.collect::<Vec<_>>(), bids);
    let edits = [
        (Bid, level(1, 0, 42)),
        (Ask, level(far, -4, 0)),
        (Bid, level(far, i32::MIN, 2)),
    ];
    let changes = book.apply(&batch(Relative, 2, &edits)).unwrap();
    assert_eq!(changes.len(), 2);
    assert_eq!(changes[0].before, Some(asks[0]));
    assert_eq!(changes[0].after, None);
    assert_eq!(changes[1].after, Some(level(far, 2_147_483_647, 2)));
    assert_eq!(book.exact(Bid, &1), Present(bids[1]));
    assert_eq!(book.best(Ask), Absent);
    let replaced = book.apply(&batch(Snapshot, 3, &[])).unwrap();
    assert_eq!(
        replaced.iter().map(|c| c.price).collect::<Vec<_>>(),
        [far, 1]
    );
    assert!(book.initialized());
    assert_eq!(book.best(Bid), Absent);
}

fn vector_trace<const BINARY: bool>() {
    type Store<const B: bool> = SortedVecBook<Units, i64, i16, u32, B, true>;
    let mut book = Store::<BINARY>::new(UNITS, 3).unwrap();
    assert_eq!(book.capacity_per_side(), Some(3));
    let initial = [
        (Ask, level(5, 1, 1)),
        (Ask, level(3, 3, 3)),
        (Ask, level(7, 7, 7)),
    ];
    book.apply(&batch(Snapshot, 1, &initial)).unwrap();
    for (time, insert, remove) in [(2, 1, 3), (3, 4, 5), (4, 9, 7)] {
        let changes = book
            .apply(&batch(
                Absolute,
                time,
                &[
                    (Ask, level(insert, 2, insert as u32)),
                    (Ask, level(remove, 0, 0)),
                ],
            ))
            .unwrap();
        assert_eq!(
            changes.iter().map(|c| c.price).collect::<Vec<_>>(),
            [insert, remove]
        );
        assert!(
            book.ascending(Ask)
                .windows(2)
                .all(|p| p[0].price < p[1].price)
        );
    }
    let expected = [level(1, 2, 1), level(4, 2, 4), level(9, 2, 9)];
    assert_eq!(book.ascending(Ask), expected);
    assert_eq!(book.best(Ask), Present(expected[0]));
    for lo in 0..=10 {
        for hi in lo..=10 {
            let actual = book.range(Ask, lo..=hi).levels.collect::<Vec<_>>();
            assert_eq!(
                actual,
                expected
                    .into_iter()
                    .filter(|l| (lo..=hi).contains(&l.price))
                    .collect::<Vec<_>>()
            );
        }
    }
    let rejected = [
        (Ask, level(1, 0, 0)),
        (Ask, level(5, 5, 5)),
        (Ask, level(6, 1, 6)),
        (Bid, level(1, 1, 1)),
    ];
    assert_eq!(
        book.apply(&batch(Absolute, 5, &rejected)),
        Err(Error::Capacity)
    );
    assert_eq!(book.ascending(Ask), expected);
    assert_eq!(book.best(Bid), Absent);
    assert_eq!(book.header(), Some(&header(4)));
    let replacement = [
        (Ask, level(9, 1, 6)),
        (Ask, expected[1]),
        (Bid, level(7, 3, 1)),
    ];
    let changes = book.apply(&batch(Snapshot, 6, &replacement)).unwrap();
    assert_eq!(
        changes
            .iter()
            .map(|c| (c.side, c.price))
            .collect::<Vec<_>>(),
        [(Ask, 9), (Bid, 7), (Ask, 1)]
    );
    assert_eq!(book.ascending(Ask), [expected[1], replacement[0].1]);
    book.clear();
    assert!(book.ascending(Ask).is_empty());
    assert_eq!(book.header(), None);
}

#[test]
fn vector_linear_lookup_final_capacity_and_order() {
    vector_trace::<false>();
}

#[test]
fn vector_binary_lookup_final_capacity_and_order() {
    vector_trace::<true>();
}

#[test]
fn dense_rejects_bad_grids_and_preserves_a_single_high_tick() {
    for (min, max, tick) in [
        (1, 3, 0),
        (2, 1, 1),
        (0, 1, 1),
        (1, 4, 2),
        (2, 5, 2),
        (2, 4, -1),
    ] {
        assert!(matches!(
            DenseBook::<Units>::new(UNITS, min, max, tick),
            Err(Error::InvalidGrid)
        ));
    }
    assert!(matches!(
        DenseBook::<Units, i128>::new(UNITS, 1, i128::MAX, 1),
        Err(Error::Capacity)
    ));
    let mut single =
        DenseBook::<_, i64, i64, u32, true, true>::new(UNITS, i64::MAX, i64::MAX, 1).unwrap();
    let row = level(i64::MAX, 1, 2);
    single
        .apply(&batch(Snapshot, 1, &[(Bid, row), (Ask, row)]))
        .unwrap();
    assert_eq!(single.quantities(Ask), [1]);
    assert_eq!(single.best(Bid), Present(row));
    assert_eq!(
        single.range(Ask, i64::MIN..=i64::MAX).levels.next(),
        Some(row)
    );
    // The full snapshot asserts absence even beyond the physical array.
    assert_eq!(single.exact(Ask, &1), Absent);
    assert_eq!(
        single.apply(&batch(Absolute, 2, &[(Ask, level(1, 1, 2))])),
        Err(Error::OutsideSpan)
    );
    assert_eq!(single.apply(&batch(Snapshot, 3, &[])).unwrap().len(), 2);
}

fn dense_trace<const BITMAP: bool>() {
    let mut book = DenseBook::<_, i64, i64, u32, BITMAP, true>::new(UNITS, 2, 262, 2).unwrap();
    assert_eq!(book.capacity_per_side(), Some(131));
    let mut levels = vec![2, 124, 128, 130, 256, 258, 262];
    let initial: Vec<_> = levels
        .iter()
        .flat_map(|&p| [Bid, Ask].map(|s| (s, level(p, p, 7))))
        .collect();
    book.apply(&batch(Snapshot, 1, &initial)).unwrap();
    for (p, error) in [
        (125, Error::InvalidPrice),
        (264, Error::OutsideSpan),
        (128, Error::Duplicate),
    ] {
        let edits = [(Bid, level(128, 0, 0)), (Bid, level(p, 12, 2))];
        assert_eq!(book.apply(&batch(Absolute, 2, &edits)), Err(error));
        assert_eq!(book.header(), Some(&header(1)));
        assert_eq!(book.quantities(Bid)[63], 128);
    }
    for p in [128, 130, 2, 124, 262, 256, 258] {
        let removed = [(Bid, level(p, 0, 0)), (Ask, level(p, 0, 0))];
        assert_eq!(
            book.apply(&batch(Absolute, p.into(), &removed))
                .unwrap()
                .len(),
            2
        );
        levels.retain(|&v| v != p);
        for side in [Bid, Ask] {
            for lo in [1, 2, 3, 126, 127, 128, 129, 130, 256, 259, 262, 264] {
                for hi in [1, 2, 125, 127, 128, 129, 130, 131, 256, 257, 260, 262, 265] {
                    let mut expected: Vec<_> = levels
                        .iter()
                        .copied()
                        .filter(|p| (lo..=hi).contains(p))
                        .collect();
                    if side == Bid {
                        expected.reverse();
                    }
                    assert_eq!(
                        book.range(side, lo..=hi)
                            .levels
                            .map(|l| l.price)
                            .collect::<Vec<_>>(),
                        expected
                    );
                }
            }
        }
        assert_eq!(
            book.top(Bid, 1).levels.next().map(|l| l.price),
            levels.last().copied()
        );
    }
    assert_eq!(book.best(Ask), Absent);
    book.apply(&batch(Snapshot, 7, &initial)).unwrap();
    let coverage = Coverage::Bounded {
        bid_floor: Some(128),
        ask_ceiling: None,
    };
    let mut image = batch(Snapshot, 8, &initial[4..5]);
    image.header.coverage = coverage;
    book.apply(&image).unwrap();
    assert_eq!(book.exact(Bid, &126), Unknown);
    assert_eq!(book.exact(Bid, &130), Absent);
    assert_eq!(book.exact(Ask, &130), Unknown);
    assert_eq!(book.best(Ask), Unknown);
    assert!(book.top(Bid, 1).complete);
    assert!(!book.top(Bid, 2).complete);
    let mut update = batch(Relative, 9, &initial[..1]);
    update.header.coverage = coverage;
    assert_eq!(book.apply(&update), Err(Error::Coverage));
    book.clear();
    assert_eq!(book.best(Bid), Unknown);
    assert!(book.quantities(Bid).iter().all(|n| *n == 0));
}

#[test]
fn dense_linear_gaps_and_coverage() {
    dense_trace::<false>();
}

#[test]
fn dense_bitmap_gaps_and_coverage() {
    dense_trace::<true>();
}

#[test]
fn dense_releases_validation_slots_on_a_duplicate_after_a_full_image() {
    let mut book = DenseBook::<_, i64, i64, u32, true, true>::new(UNITS, 1, 65, 1).unwrap();
    let mut image: Vec<_> = (1..=65)
        .flat_map(|p| [Bid, Ask].map(|s| (s, level(p, 1, 0))))
        .collect();
    image.push(image[0]);
    assert_eq!(
        book.apply(&batch(Snapshot, 1, &image)),
        Err(Error::Duplicate)
    );
    assert_eq!(book.header(), None);
    image.pop();
    assert_eq!(book.apply(&batch(Snapshot, 2, &image)).unwrap().len(), 130);
    assert_eq!(book.apply(&batch(Snapshot, 3, &[])).unwrap().len(), 130);
    assert_eq!(book.best(Bid), Absent);
    assert_eq!(book.best(Ask), Absent);
}
