//! One loopback subscription feeding the offline recovery owner inline.
//! Loss signals come from the caller, independently of trade IDs.
use crate::live_trades::{self, Config};
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_subscription::Binance;
use marketforge_trade_recovery::{Error, Live};
use marketforge_trades::{
    Feed, Market, Route,
    normalize::{Instrument, Native, Settings},
};
use std::net::SocketAddr;

/// Use the existing Live session for dispatch, acknowledgements, heartbeat
/// and receipt time. Retire the session if the consumer refuses an input.
pub async fn individual_trades<'d>(
    peer: SocketAddr,
    instrument: Instrument<'d>,
    generation: u64,
    mut consume: impl FnMut(Result<Live<'d>, Error>) -> bool,
) -> Result<live_trades::Report, live_trades::Error> {
    let field = DecimalDecoder::new(Domain::NonNegative);
    let route = Route {
        feed: Feed::BinanceTrade,
        symbol: instrument.symbol,
        market: Market::Spot,
    };
    let settings = Settings::new(route, instrument, field, Native(field))?;
    let config = Config {
        peer: Some(peer),
        generation,
        ..Config::default()
    };
    live_trades::run::<Binance, _, _, 1>(config, [settings], |generation, _, batch| {
        consume(Live::from_batch(instrument, generation, batch))
    })
    .await
}
