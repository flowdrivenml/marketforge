//! Offline consumer. No HTTP, socket runtime or order-book storage required.
use marketforge_depth::Denomination;
use marketforge_depth_decoding::{
    Catalog, Decoder, Depth, Encoding, Exchange, Fixed, Market, Selection, Settings,
};

#[test]
fn consume_depth() {
    let catalog = Catalog::load().unwrap();
    let settings = Settings::new(
        1,
        Denomination::Base,
        Fixed::new(2).unwrap(),
        Fixed::new(6).unwrap(),
    );
    let json = Decoder::rest(
        &catalog,
        Exchange::Binance,
        Market::Spot,
        "depth",
        "BTCUSDT",
    )
    .unwrap();
    let bytes = br#"{"lastUpdateId":42,"bids":[["9.99","0.012345"]],"asks":[]}"#;
    let Depth::Snapshot(batch) = json.normalize(bytes, &settings).unwrap() else {
        panic!()
    };
    assert_eq!(batch.rows.0[0].1.quantity, 12345);
    assert_eq!(batch.header.sequence.last, Some(42));
    let binary = Decoder::websocket(
        &catalog,
        Exchange::Bitget,
        Market::Spot,
        Selection {
            depth: Some(50),
            interval_ms: Some(20),
            encoding: Encoding::Sbe {
                schema_id: 1,
                version: 5,
            },
            ..Selection::new("books50", "BTCUSDT")
        },
    )
    .unwrap();
    assert!(binary.decode(bytes).is_err());
    // Optional original B06 bodies, pinned and checked by the separate oracle.
    if let Some(directory) = std::env::var_os("MARKETFORGE_B04_DEPTH_RUN") {
        let root = std::path::Path::new(&directory);
        let b = std::fs::read(root.join("0105/1.bin")).unwrap();
        let Depth::Snapshot(x) = json.normalize(&b, &settings).unwrap() else {
            panic!()
        };
        assert_eq!(x.header.sequence.last, Some(105328959260));
        assert_eq!(
            (x.rows.0[0].1.price, x.rows.0[0].1.quantity),
            (4671796, 944910)
        );
        let b = std::fs::read(root.join("0051/2.bin")).unwrap();
        let Depth::Snapshot(x) = binary.normalize(&b, &settings).unwrap() else {
            panic!()
        };
        assert_eq!(x.header.sequence.last, Some(1138268939061));
        assert_eq!(
            (x.rows.0[0].1.price, x.rows.0[0].1.quantity),
            (4672613, 907067)
        );
        assert_eq!(x.rows.0.len(), 100);
    }
}
