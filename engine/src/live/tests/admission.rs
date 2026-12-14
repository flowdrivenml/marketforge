use marketforge_admission::*;
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_trades::{
    Feed, Market, Route,
    normalize::{Denomination, Exchange, Instrument, Native, Settings},
};

#[test]
fn typed_public_trade_consumer_keeps_only_admitted_rows() {
    let route = Route {
        feed: Feed::BitgetTrade,
        market: Market::Spot,
        symbol: "BTCUSDT",
    };
    let instrument = Instrument {
        exchange: Exchange::Bitget,
        market: Market::Spot,
        symbol: route.symbol,
        revision: 7,
        native: Denomination::Base,
        contract: None,
    };
    let d = DecimalDecoder::new(Domain::NonNegative);
    let config = Settings::new(route, instrument, d, Native(d)).unwrap();
    let wire=br#"{"action":"update","arg":{"instType":"spot","topic":"publicTrade","symbol":"BTCUSDT"},"data":[{"i":"100","p":"100","v":"2","S":"buy","T":"3"},{"i":"100","p":"100","v":"2","S":"buy","T":"3"},{"i":"80","p":"200","v":"3","S":"sell","T":"4"}],"ts":8}"#;
    let mut disabled = TradeGate::new(
        route,
        instrument,
        3,
        3,
        NoDeduplication,
        Unordered,
        ReportAndContinue,
    )
    .unwrap();
    disabled
        .check(3, &config.json(wire, None).unwrap())
        .unwrap();
    let batch = config.detailed().json(wire, None).unwrap();
    assert!(
        disabled
            .admit(3, &batch)
            .unwrap()
            .iter()
            .all(|d| d.evidence.membership == Membership::Unchecked)
    );
    let mut gate = TradeGate::new(
        route,
        instrument,
        3,
        3,
        ContentAwareWindow::<TradeContent>::new(8, 64, Eviction::Fifo).unwrap(),
        Unordered,
        DiscardDuplicate,
    )
    .unwrap();
    let decisions = gate.admit(3, &batch).unwrap();
    let prices: Vec<_> = batch
        .frame()
        .trades
        .iter()
        .zip(decisions)
        .filter_map(|(trade, d)| (d.action == Action::Accept).then_some(trade.price))
        .collect();
    assert_eq!(prices, [100.into(), 200.into()]);
    gate.reconnect(4).unwrap();
    assert!(
        gate.admit(4, &batch)
            .unwrap()
            .iter()
            .all(|d| d.action == Action::Suppress)
    );
}
