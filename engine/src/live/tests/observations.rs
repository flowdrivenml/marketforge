use marketforge_numerical::{DecimalDecoder, Domain, FixedPointDecoder};
use marketforge_observations::*;

#[test]
fn direct_bbo_without_depth_or_a_book() {
    let q = Route {
        exchange: Exchange::Binance,
        market: Market::Spot,
        symbol: "ETHUSDT",
        name: "bookTicker",
        rest: false,
        sbe: false,
    };
    let prices = FixedPointDecoder::new(2, Domain::NonNegative).unwrap();
    let sizes = DecimalDecoder::new(Domain::NonNegative);
    let rows = q
        .project::<BBO, _>(
            br#"{"u":7,"s":"ETHUSDT","b":"23.17","B":"4.90","a":"23.19","A":"2"}"#,
            |row| row.bbo(&prices, &sizes),
        )
        .unwrap();
    assert!(matches!(rows[0].bid,Value::Number(n) if n.units()==2317));
    assert!(matches!(rows[0].ask_size,Value::Number(n) if n==2.into()));
    assert_eq!(rows[0].unit, Denomination::Base);
}

#[test]
fn last_only_skips_unrequested_numerics() {
    let q = Route {
        exchange: Exchange::Bybit,
        market: Market::Linear,
        symbol: "BTCUSDT",
        name: "tickers",
        rest: false,
        sbe: false,
    };
    let d = FixedPointDecoder::new(1, Domain::NonNegative).unwrap();
    let values=q.project::<{Field::Last.mask()},_>(br#"{"type":"snapshot","topic":"tickers.BTCUSDT","ts":1,"data":{"symbol":"BTCUSDT","lastPrice":"59900.1","fundingRate":"-0.000098","markPrice":"59900.194877989899"}}"#, |r|r.ticker([Field::Last],&d)).unwrap();
    assert!(matches!(values[0].values[0].1,Value::Number(n) if n.units()==599001));
}
