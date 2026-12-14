//! Static consumer with a single selected quantity and no auxiliary row fields.
use marketforge_numerical::{
    Decimal, Domain, FixedPoint, FixedPointDecoder, IntegerTickDecoder, TickIndex,
};
use marketforge_trades::{
    Feed, Group, Market, Route,
    normalize::{
        Converted, Denomination::*, Destination, Exchange, Execution, Instrument, Settings, Side,
    },
};

fn consume(row: &Execution<'_, TickIndex, FixedPoint, ()>) -> (i64, i64, Side) {
    (row.price.ticks(), row.quantity.units(), row.side)
}

#[test]
fn quote_consumer_keeps_group_and_time_boundaries() {
    let route = Route {
        feed: Feed::BinanceAggregate,
        market: Market::Spot,
        symbol: "BTCUSDT",
    };
    let instrument = Instrument {
        exchange: Exchange::Binance,
        symbol: route.symbol,
        market: route.market,
        revision: 7,
        native: Base,
        contract: None,
    };
    let p = IntegerTickDecoder::new(Some(Decimal::new(25, 2)), Domain::NonNegative).unwrap();
    let q = FixedPointDecoder::new(2, Domain::NonNegative).unwrap();
    let config = Settings::new(route, instrument, p, Converted(Destination(Quote, q))).unwrap();
    let wire=br#"{"e":"aggTrade","s":"BTCUSDT","E":41,"T":37,"m":true,"p":"1.25","q":"2","a":10,"f":40,"l":43}"#;
    let direct = config.json(wire, Some(43_000_000)).unwrap();
    let row = &direct.frame().trades[0];
    assert_eq!(direct.frame().trades.len(), 1);
    assert_eq!(consume(row), (5, 250, Side::Sell));
    assert_eq!(
        row.group,
        Group::Binance {
            first: 40,
            last: 43
        }
    );
    assert_eq!(
        (
            row.event_ns,
            direct.sent_ns,
            direct.request_ns,
            direct.received_ns
        ),
        (37_000_000, Some(41_000_000), None, Some(43_000_000))
    );
    assert_eq!(
        config
            .native_json(wire, None)
            .unwrap()
            .normalize()
            .unwrap()
            .frame()
            .trades,
        direct.frame().trades
    );
}
