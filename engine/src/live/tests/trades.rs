//! Offline Live composition. Keep connection identity outside the borrowed
//! message and instantiate field decoders once for the selected instrument.
use marketforge_numerical::{Domain, FixedPointDecoder};
use marketforge_trades::{Catalog, Feed, Header, Id, Market, Route, binary, bitget, json};
use std::path::PathBuf;

#[test]
fn borrowed_public_trades() {
    let price = FixedPointDecoder::new(2, Domain::NonNegative).unwrap();
    let size = FixedPointDecoder::new(6, Domain::NonNegative).unwrap();
    let route = Route {
        market: Market::Spot,
        symbol: "BTCUSDT",
        feed: Feed::BitgetTrade,
    };
    let plan = bitget(&Catalog::load().unwrap(), Market::Linear, "BTCUSDT", None).unwrap();
    let (text, wire) = if let Some(root) = std::env::var_os("MARKETFORGE_B04_FIXTURES") {
        // B06 record checksums and full independent expectations are
        // verified separately by the marketforge-trades replay example.
        let run = PathBuf::from(root).join("b04-19d8a39d");
        (
            std::fs::read(run.join("0007/2.bin")).unwrap(),
            std::fs::read(run.join("0001/2.bin")).unwrap(),
        )
    } else {
        // Synthetic projections with the same selected fields as B06.
        let text=br#"{"action":"update","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"},"data":[{"i":"1516442810061668356","p":"46724.82","v":"0.007829","S":"buy","T":"1797274060740"},{"i":"1516442810061668354","p":"46724.82","v":"0.004583","S":"buy","T":"1797274060740"},{"i":"1516442810061668352","p":"46724.82","v":"0.004588","S":"buy","T":"1797274060740"}],"ts":1797274060741}"#;
        let mut b = vec![16, 0, 235, 3, 1, 0, 5, 0, 255, 252];
        b.extend(1797274044812246u64.to_le_bytes());
        b.extend([1, 0, 0, 0, 0, 0, 40, 0, 2, 0]);
        for id in [1516442743250632706u64, 1516442743250632704] {
            b.extend(1797274044811000u64.to_le_bytes());
            b.extend(id.to_le_bytes());
            b.extend(466980i64.to_le_bytes());
            b.extend(2i64.to_le_bytes());
            b.extend([0; 8]);
        }
        b.extend(b"\x07BTCUSDT");
        (text.to_vec(), b)
    };
    let m = json(route, &text, &price, &size).unwrap();
    assert!(std::ptr::eq(m.bytes, text.as_slice()));
    assert!(matches!(
        m.header,
        Header::Json {
            sent_ms: Some(1797274060741),
            ..
        }
    ));
    assert_eq!(m.trades.len(), 3);
    assert_eq!(m.trades[0].id, Id::Text("1516442810061668356"));
    assert_eq!(m.trades[0].price.units(), 4672482);
    assert_eq!(m.trades[0].size.units(), 7829);
    assert_eq!(m.trades[2].size.units(), 4588);
    let s = binary(&plan, &wire, &price, &size).unwrap();
    assert!(std::ptr::eq(s.bytes, wire.as_slice()));
    assert_eq!(s.trades.len(), 2);
    assert_eq!(s.trades[1].id, Id::Number(1516442743250632704));
    assert_eq!(s.trades[1].price.units(), 4669800);
    assert_eq!(s.trades[1].size.units(), 200);
}
