mod live_trades;
use live_trades::{Config, run};
use marketforge_exchanges::{Encoding, Exchange, Market};
use marketforge_numerical::{Domain, FixedPointDecoder};
use marketforge_subscription::Bitget;
use marketforge_trades::{
    Feed, Route,
    normalize::{Denomination, Instrument, Native, Settings},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let config = Config {
        peer: Some(args[1].parse()?),
        ack_timeout: std::time::Duration::from_millis(args[2].parse()?),
        frame_limit: Some(args[3].parse()?),
        encoding: ENCODING,
        ..Default::default()
    };
    let symbol = "BTCUSDT";
    let market = Market::Spot;
    let settings = [Settings::new(
        Route {
            symbol,
            market,
            feed: Feed::BitgetTrade,
        },
        Instrument {
            symbol,
            market,
            exchange: Exchange::Bitget,
            revision: 2,
            native: Denomination::Base,
            contract: None,
        },
        FixedPointDecoder::new(2, Domain::NonNegative)?,
        Native(FixedPointDecoder::new(3, Domain::NonNegative)?),
    )?];
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    include!("sink.rs")
}
