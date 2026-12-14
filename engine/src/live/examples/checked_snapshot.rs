//! Offline composition check for the pinned B06 Binance spot depth page.
//! The caller verifies the capture manifest, request, status and body hash.
use marketforge_books::{BTreeBook, DenseBook, SortedVecBook};
use marketforge_depth::{Batch, Coverage, Denomination, Flat, Header, Level};
use marketforge_depth_decoding::{Catalog, Decoder, Depth, Exchange, Fixed, Market, Settings};
use marketforge_sdk::depth::{
    Absolute, Apply, Best, Exact,
    Liquidity::{Present, Unknown},
    Ordered,
    Side::{Ask, Bid},
};
use std::io::Read;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected b04-19d8a39d/0105/1.bin")?;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(65537)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 65536 {
        return Err("unexpected snapshot size".into());
    }
    let catalog = Catalog::load().map_err(|e| format!("catalog {e:?}"))?;
    let decoder = Decoder::rest(
        &catalog,
        Exchange::Binance,
        Market::Spot,
        "depth",
        "BTCUSDT",
    )?;
    let settings = Settings::new(1, Denomination::Base, Fixed::new(2)?, Fixed::new(8)?);
    let Depth::Snapshot(image) = decoder.normalize(&bytes, &settings)? else {
        return Err("expected snapshot".into());
    };
    assert_eq!(image.header.sequence.last, Some(105328959260));
    assert_eq!(
        image.header.coverage,
        Coverage::Bounded {
            bid_floor: Some(4671050),
            ask_ceiling: Some(4672418)
        }
    );
    let context = image.header.context;
    let header = Header {
        context,
        coverage: image.header.coverage,
        sequence: Default::default(),
        received_ns: None,
        source_ns: None,
        extra: (),
    };
    let level = |price, quantity| Level {
        price,
        quantity,
        metadata: (),
    };
    // Synthetic continuations only. No stream synchronization is implied.
    let delete = Batch::new(
        Absolute,
        header,
        Flat(vec![(Bid, level(4671796_i64, 0_i64))]),
    );
    let invalid = Batch::new(
        Absolute,
        header,
        Flat(vec![
            (Ask, level(4671797_i64, 0_i64)),
            (Bid, level(4671049, 1)),
        ]),
    );
    macro_rules! check {
        ($instance:expr) => {{
            let mut store = $instance;
            store.apply(&image).map_err(|e| format!("snapshot {e:?}"))?;
            // Independent sums of price cents and base quantity units from
            // the raw decimal strings. Include every row in the comparison.
            for (side, total, weighted) in [
                (Bid, 263208000, 1229568928661000_i64),
                (Ask, 501104000, 2341147896649000),
            ] {
                let view = store.ordered(side);
                assert!(!view.complete);
                let actual = view.levels.fold((0, 0, 0), |(n, q, w), row| {
                    (n + 1, q + row.quantity, w + row.price * row.quantity)
                });
                assert_eq!(actual, (50, total, weighted));
            }
            assert_eq!(store.exact(Bid, &4671049), Unknown);
            assert!(store.apply(&invalid).is_err());
            assert_eq!(store.best(Ask), Present(level(4671797, 158014000)));
            store.apply(&delete).unwrap();
            assert_eq!(store.best(Bid), Present(level(4671795, 78000)));
        }};
    }
    check!(BTreeBook::<_>::new(context));
    check!(DenseBook::<_>::new(context, 4671000, 4672500, 1).unwrap());
    check!(DenseBook::<_, i64, i64, (), true>::new(context, 4671000, 4672500, 1).unwrap());
    check!(SortedVecBook::<_>::new(context, 50).unwrap());
    check!(SortedVecBook::<_, i64, i64, (), true>::new(context, 50).unwrap());
    println!("Verified 100 captured levels and controlled batches on five storage policies");
    Ok(())
}
