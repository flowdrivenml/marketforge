//! Single disabled specialization for release inspection and peer verification.
#[path = "../live_trades.rs"]
pub mod live_trades;

use futures_util::{SinkExt, StreamExt};
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_subscription::Binance;
use marketforge_trades::{
    Feed, Market, Route,
    normalize::{Denomination, Exchange, Instrument, Native, Settings},
};
use marketforge_websocket::Message;
use std::time::Duration;
use tokio::{net::TcpListener, time::timeout};

#[tokio::test]
async fn disabled_preserves_frame_limit_and_receipt() {
    timeout(Duration::from_secs(8), async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let config = live_trades::Config {
            peer: Some(listener.local_addr().unwrap()),
            frame_limit: Some(1),
            ..Default::default()
        };
        let peer = async {
            let mut socket = tokio_tungstenite::accept_async(listener.accept().await.unwrap().0)
                .await.unwrap();
            let _ = socket.next().await.unwrap().unwrap();
            let data = r#"{"e":"aggTrade","s":"BTCUSDT","E":41,"T":37,"m":true,"p":"1.25","q":"2","a":10,"f":40,"l":43}"#;
            for text in [data, r#"{"id":1,"result":null}"#, data] {
                socket.send(Message::text(text)).await.unwrap();
            }
            assert!(socket.next().await.unwrap().unwrap().is_close());
            socket.flush().await.unwrap();
        };
        let route = Route { feed: Feed::BinanceAggregate, market: Market::Spot, symbol: "BTCUSDT" };
        let instrument = Instrument {
            exchange: Exchange::Binance, symbol: route.symbol, market: route.market, revision: 7,
            native: Denomination::Base, contract: None,
        };
        let field = DecimalDecoder::new(Domain::NonNegative);
        let settings = Settings::new(route, instrument, field, Native(field)).unwrap();
        let mut off = ();
        assert_eq!(size_of_val(&off), 0);
        let mut seen = 0;
        let client = live_trades::run_with::<Binance,_,_,1>(config, [settings], &mut off, |_,_,batch| {
            assert!(batch.received_ns.is_some());
            assert_eq!(batch.frame().trades[0].event_ns, 37_000_000);
            seen += 1;
            true
        });
        let ((), result) = tokio::join!(peer, client);
        result.unwrap();
        assert_eq!(seen, 1);
    }).await.unwrap()
}
