use marketforge_depth::{
    Batch, Context, Coverage, Denomination, Flat, Header, Level, Sequence, Split,
};
use marketforge_numerical::{
    Decimal, DecimalDecoder, Domain, FixedPointDecoder, IntegerTickDecoder,
};
use marketforge_sdk::{
    depth::{
        Absolute, Observation, Relative,
        Side::{self, *},
        Snapshot, Visit,
    },
    numerical::DecodeNumber,
};
use std::cmp::Ordering;

fn first<B: Visit>(batch: &B) -> Option<(Side, &B::Level)> {
    let mut first = None;
    batch.visit(|side, level| {
        first.get_or_insert((side, level));
    });
    first
}

#[test]
fn exact_grids_and_independent_fields() {
    let quantum = Decimal::new(25, 2);
    let ticks = IntegerTickDecoder::new(Some(quantum), Domain::NonNegative).unwrap();
    let lots = FixedPointDecoder::new(3, Domain::NonNegative).unwrap();
    let fields = Context {
        instrument: ("venue", "spot", "symbol", 3),
        price: quantum,
        quantity: 3,
        denomination: Denomination::Base,
    };
    let p = ticks.decode_text(b"100.25").unwrap();
    let q = lots.decode_text(b"2.101").unwrap();
    let next = ticks.decode_text(b"100.50").unwrap();
    let header = Header {
        context: fields,
        coverage: Coverage::Bounded {
            bid_floor: Some(p),
            ask_ceiling: Some(next),
        },
        source_ns: Some(0),
        received_ns: None,
        sequence: Sequence {
            first: Some(0),
            last: Some(1),
            previous: Some(-1),
        },
        extra: ("depth", 123u32, b"100.2500" as &[u8]),
    };
    let msg = Batch::new(
        Snapshot,
        header,
        Split {
            bids: vec![Level {
                price: p,
                quantity: q,
                metadata: 3u32,
            }],
            asks: vec![Level {
                price: next,
                quantity: q,
                metadata: 4u32,
            }],
        },
    );
    let mut seen = vec![];
    msg.visit(|s, l| seen.push((s, l.price.ticks(), l.quantity.units(), l.metadata)));
    assert_eq!(seen, [(Bid, 401, 2101, 3), (Ask, 402, 2101, 4)]);
    assert_eq!(
        fields.compare(&p, &fields, &next, |x| x.ticks()),
        Some(Ordering::Less)
    );
    let other = Context {
        price: Decimal::new(5, 1),
        ..fields
    };
    assert_eq!(fields.compare(&p, &other, &next, |x| x.ticks()), None);
    assert!(
        !header
            .coverage
            .covers_by(Ask, &ticks.decode_text(b"101").unwrap(), |x, y| x
                .ticks()
                .cmp(&y.ticks()))
    );
    assert_eq!(msg.header().extra.2, b"100.2500");
    assert_eq!(msg.header().sequence.previous, Some(-1));
    assert_eq!(msg.header().source_ns, Some(0));
    assert_eq!(msg.header().received_ns, None);
}

#[test]
fn fixed_price_decimal_amount_and_signed_delta() {
    let price = FixedPointDecoder::new(2, Domain::NonNegative).unwrap();
    let quantity = DecimalDecoder::new(Domain::NonNegative);
    let delta = FixedPointDecoder::new(3, Domain::Signed).unwrap();
    let p = price.decode_text(b"123.45").unwrap();
    let fields = Context {
        instrument: "futures-v1",
        price: 2,
        quantity: "decimal",
        denomination: Denomination::Contracts,
    };
    let msg = Batch::new(
        Observation,
        fields,
        Flat(vec![(
            Ask,
            Level {
                price: p,
                quantity: quantity.decode_text(b"1.125").unwrap(),
                metadata: (),
            },
        )]),
    );
    let (_, l) = first(&msg).unwrap();
    assert_eq!(l.price.units(), 12345);
    assert_eq!(l.quantity, Decimal::new(1125, 3));
    let higher = price.decode_text(b"123.46").unwrap();
    assert_eq!(
        fields.compare(&p, &fields, &higher, |x| x.units()),
        Some(Ordering::Less)
    );
    assert_eq!(
        fields.compare(&p, &Context { price: 3, ..fields }, &higher, |x| x.units()),
        None
    );
    let deltas = Batch::new(
        Relative,
        Context {
            instrument: fields.instrument,
            price: 2,
            quantity: 3,
            denomination: fields.denomination,
        },
        Flat(vec![(
            Ask,
            Level {
                price: p,
                quantity: delta.decode_text(b"-0.125").unwrap(),
                metadata: (),
            },
        )]),
    );
    assert_eq!(first(&deltas).unwrap().1.quantity.units(), -125);
}

#[test]
fn borrowed_flat_batches_preserve_interleaving_and_release_the_buffer() {
    let mut rows = vec![(Ask, 10), (Bid, 11), (Ask, 12)];
    let start = rows.as_ptr();
    for n in 0..2 {
        let header = Header {
            context: Context {
                instrument: "spot#1",
                price: 0,
                quantity: 0,
                denomination: Denomination::Base,
            },
            coverage: Coverage::<i64>::Full,
            source_ns: Some(n),
            received_ns: Some(n + 1),
            sequence: Sequence {
                first: Some(n * 3),
                last: Some(n * 3 + 2),
                previous: None,
            },
            extra: (),
        };
        let batch = Batch::new(Absolute, header, Flat(rows.as_slice()));
        assert!(std::ptr::eq(first(&batch).unwrap().1, &rows[0].1));
        let mut visited = vec![];
        batch.visit(|side, v| visited.push((side, *v)));
        assert_eq!(visited, rows);
        assert_eq!(batch.header().sequence.last, Some(n * 3 + 2));
        rows.clear();
        rows.extend([(Bid, 20), (Bid, 21), (Ask, 22)]);
    }
    assert_eq!(rows.as_ptr(), start);
}
