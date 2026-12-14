//! Static D01 consumer. Storage needs no runtime, parser or discovery service.
use marketforge_books::{BTreeBook, DenseBook, SortedVecBook};
use marketforge_depth::{Batch, Context, Coverage, Denomination, Header, Level, Sequence, Split};
use marketforge_sdk::depth::{
    Apply, Best,
    Liquidity::{Absent, Present},
    Relative,
    Side::Bid,
    Snapshot,
};

#[test]
fn same_consumer_with_signed_deltas_and_unsigned_resting_size() {
    let context = Context {
        instrument: "spot/book/v1",
        price: 2,
        quantity: 3,
        denomination: Denomination::Base,
    };
    let header = Header {
        context,
        coverage: Coverage::Full,
        source_ns: None,
        received_ns: None,
        sequence: Sequence::default(),
        extra: (),
    };
    let level = Level {
        price: 1200_i64,
        quantity: 500_u32,
        metadata: 1_u16,
    };
    let image = Batch::new(
        Snapshot,
        header,
        Split {
            bids: vec![level],
            asks: vec![],
        },
    );
    let delta = Batch::new(
        Relative,
        header,
        Split {
            bids: vec![Level {
                price: 1200_i64,
                quantity: -500_i32,
                metadata: 0_u16,
            }],
            asks: vec![],
        },
    );
    macro_rules! exercise {
        ($instance:expr) => {{
            let mut store = $instance;
            store.apply(&image).unwrap();
            assert_eq!(store.best(Bid), Present(level));
            store.apply(&delta).unwrap();
            assert_eq!(store.best(Bid), Absent);
        }};
    }
    exercise!(BTreeBook::<_, i64, u32, u16>::new(context));
    exercise!(DenseBook::<_, i64, u32, u16, true>::new(context, 1100, 1300, 5).unwrap());
    exercise!(SortedVecBook::<_, i64, u32, u16, true>::new(context, 1).unwrap());
}
