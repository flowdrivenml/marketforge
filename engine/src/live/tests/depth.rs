//! Handwritten static consumer of an independent price grid and quantity scale.
use marketforge_depth::{Batch, Context, Coverage, Denomination, Header, Level, Sequence, Split};
use marketforge_numerical::{Decimal, Domain, Error, FixedPointDecoder, IntegerTickDecoder};
use marketforge_sdk::{
    depth::{Side, Snapshot, Visit},
    numerical::DecodeNumber,
};

#[test]
fn bounded_image_preserves_the_field_contracts() -> Result<(), Error> {
    let tick = Decimal::new(5, 2);
    let scale = 3;
    let price = IntegerTickDecoder::new(Some(tick), Domain::NonNegative)?;
    let quantity = FixedPointDecoder::new(scale, Domain::NonNegative)?;
    let header = Header {
        context: Context {
            instrument: ("test", "spot", "ABC-XYZ", 1),
            price: tick,
            quantity: scale,
            denomination: Denomination::Base,
        },
        coverage: Coverage::Bounded {
            bid_floor: Some(price.decode_text(b"12.30")?),
            ask_ceiling: None,
        },
        source_ns: Some(0),
        received_ns: Some(23),
        sequence: Sequence {
            first: Some(4),
            last: Some(6),
            previous: Some(3),
        },
        extra: (),
    };
    let bids = [Level {
        price: price.decode_text(b"12.35")?,
        quantity: quantity.decode_text(b"1.012")?,
        metadata: (),
    }];
    let batch = Batch::new(
        Snapshot,
        header,
        Split {
            bids: &bids[..],
            asks: &[][..],
        },
    );
    let mut observed = None;
    batch.visit(|side, level| {
        observed = Some((side, level.price.ticks(), level.quantity.units()));
    });
    assert_eq!(observed, Some((Side::Bid, 247, 1012)));
    let image = batch.header();
    assert_eq!(image.sequence.last, Some(6));
    let px = price.decode_text(b"12.25")?;
    assert!(
        !image
            .coverage
            .covers_by(Side::Bid, &px, |a, b| a.ticks().cmp(&b.ticks()))
    );
    let mut altered = image.context;
    altered.quantity = 2;
    assert_eq!(
        image.context.compare(&px, &altered, &px, |x| x.ticks()),
        None
    );
    Ok(())
}
