//! Exercise the same socket and typed batch under each independent feature selection.
#[path = "../live_trades.rs"]
pub mod live_trades;

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
#[cfg(feature = "admission")]
use marketforge_admission::{Action, DiscardDuplicate, Eviction, HashWindow, TradeGate, Unordered};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain};
use marketforge_subscription::Binance;
use marketforge_trades::{
    Feed, Group, Id, Market, Route,
    normalize::{Denomination, Exchange, Instrument, Native, Settings, Side},
};
use marketforge_websocket::Message;
use tokio::{net::TcpListener, time::timeout};

#[tokio::test]
async fn repeated_aggregate_reaches_the_selected_consumer() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let config = live_trades::Config {
        peer: Some(listener.local_addr().unwrap()),
        ..Default::default()
    };
    let peer = async {
        let mut ws = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0)
            .await
            .unwrap();
        let subscribe = ws.next().await.unwrap().unwrap();
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&subscribe.into_data()).unwrap(),
            serde_json::json!({"method":"SUBSCRIBE","params":["btcusdt@aggTrade"],"id":1})
        );
        ws.send(Message::text(r#"{"id":1,"result":null}"#))
            .await
            .unwrap();
        for _ in 0..2 {
            ws.send(Message::text(
                r#"{"e":"aggTrade","s":"BTCUSDT","E":41,"T":37,"m":true,"p":"1.25","q":"2","a":10,"f":40,"l":43}"#
            )).await.unwrap();
        }
        ws.close(None).await.unwrap();
    };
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
        native: Denomination::Base,
        contract: None,
    };
    let field = DecimalDecoder::new(Domain::NonNegative);
    let settings = Settings::new(route, instrument, field, Native(field)).unwrap();
    #[cfg(feature = "admission")]
    let mut gate = TradeGate::new(
        route,
        instrument,
        0,
        8,
        HashWindow::new(8, 128, Eviction::Fifo).unwrap(),
        Unordered,
        DiscardDuplicate,
    )
    .unwrap();

    let mut batches = 0;
    let mut accepted = 0;
    let client =
        live_trades::run::<Binance, _, _, 1>(config, [settings], |generation, index, batch| {
            assert_eq!((generation, index), (0, 0));
            assert_eq!(batch.settings().instrument(), instrument);
            let [row] = batch.frame().trades.as_slice() else {
                panic!("expected one aggregate")
            };
            assert_eq!(row.metadata.id, Id::Number(10));
            assert_eq!(
                row.group,
                Group::Binance {
                    first: 40,
                    last: 43
                }
            );
            assert_eq!((row.event_ns, row.side), (37_000_000, Side::Sell));
            assert_eq!(
                (row.price, row.quantity),
                (Decimal::new(125, 2), Decimal::new(2, 0))
            );
            batches += 1;
            #[cfg(feature = "admission")]
            {
                let decisions = gate.admit(generation, batch).unwrap();
                assert_eq!(decisions.len(), 1);
                if batches == 2 {
                    assert_eq!(decisions[0].action, Action::Suppress);
                    return true;
                }
                assert_eq!(decisions[0].action, Action::Accept);
            }
            #[cfg(feature = "causal")]
            {
                use marketforge_conversion::causal::{Instrument as Pair, Precision, Stamp};
                let pair = Pair {
                    exchange: instrument.exchange,
                    market: instrument.market,
                    symbol: instrument.symbol,
                    revision: instrument.revision,
                    contract: instrument.contract,
                    base: "BTC",
                    quote: "USDT",
                };
                let at = Stamp {
                    ns: row.event_ns,
                    precision: Precision::Millis,
                };
                let converted = pair
                    .execution(
                        row.quantity,
                        instrument.native,
                        Denomination::Quote,
                        row.price,
                        at,
                        &field,
                    )
                    .unwrap();
                assert_eq!(converted.value, Decimal::new(25, 1));
            }
            accepted += 1;
            true
        });
    let (_, outcome) = timeout(Duration::from_secs(5), async { tokio::join!(peer, client) })
        .await
        .unwrap();
    outcome.unwrap();
    assert_eq!(batches, 2);
    assert_eq!(accepted, if cfg!(feature = "admission") { 1 } else { 2 });
}
