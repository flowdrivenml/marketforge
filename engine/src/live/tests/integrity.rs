//! Offline, catalog-bound D02 and D08 composition.
use marketforge_books::BTreeBook;
use marketforge_depth::Denomination;
use marketforge_depth_decoding::{
    Catalog, Decoder, Depth, Exchange, Fixed, Market, Selection, Settings,
};
use marketforge_integrity::{Current, Decision, Error, Status, Stream};
use marketforge_sdk::depth::{Exact, Liquidity, Side};

#[test]
fn linked_okx_update_and_rejection() {
    let d = Decoder::websocket(
        &Catalog::load().unwrap(),
        Exchange::Okx,
        Market::Spot,
        Selection {
            depth: Some(400),
            interval_ms: Some(100),
            ..Selection::new("books", "BTC-USDT")
        },
    )
    .unwrap();
    let image=br#"{"arg":{"instId":"BTC-USDT","channel":"books"},"action":"snapshot","data":[{"asks":[],"bids":[["10","2","0","4"]],"ts":"7","seqId":10,"prevSeqId":-1,"checksum":0}]}"#;
    let update=br#"{"arg":{"instId":"BTC-USDT","channel":"books"},"action":"update","data":[{"asks":[],"bids":[["10","4","0","3"]],"ts":"8","seqId":14,"prevSeqId":10,"checksum":0}]}"#;
    let lost=br#"{"arg":{"instId":"BTC-USDT","channel":"books"},"action":"update","data":[{"asks":[],"bids":[["10","0","0","0"]],"ts":"9","seqId":18,"prevSeqId":17,"checksum":0}]}"#;
    let settings = Settings::new(
        2,
        Denomination::Base,
        Fixed::new(2).unwrap(),
        Fixed::new(4).unwrap(),
    );
    let Depth::Snapshot(b) = d.normalize(image, &settings).unwrap() else {
        panic!()
    };
    let c = b.header.context;
    let mut s = Stream::<_, _, _, Current>::new(BTreeBook::<_>::new(c), c, 3).unwrap();
    assert_eq!(s.receive(3, d.decode(image), 1), Ok(Decision::Image));
    assert_eq!(s.receive(3, d.decode(update), 2), Ok(Decision::Update));
    assert!(
        matches!(s.authoritative().unwrap().exact(Side::Bid,&1000),Liquidity::Present(l) if l.quantity==40000)
    );
    assert_eq!(s.receive(3, d.decode(lost), 3), Err(Error::Gap));
    assert_eq!(s.status(), Status::Invalid(Error::Gap));
    assert_eq!(s.baseline().unwrap().last, 14);
    assert!(s.authoritative().is_none());
}
