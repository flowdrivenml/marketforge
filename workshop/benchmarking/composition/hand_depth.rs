pub mod live_depth;
use live_depth::{Config, Event};
use marketforge_depth::{Context, Denomination};
use marketforge_depth_decoding::*;
use marketforge_subscription::VENUE;
fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let config = Config {
        id: marketforge_depth::StreamId {
            subscription: 0,
            generation: 1,
        },
        peer: Some(args[1].parse()?),
        ack_timeout: std::time::Duration::from_millis(args[2].parse()?),
        publication_limit: Some(args[3].parse()?),
        ..Default::default()
    };
    let catalog = Catalog::load().map_err(|_| "invalid catalog")?;
    let route = Decoder::websocket(
        &catalog,
        Exchange::VENUE,
        Market::Spot,
        Selection {
            name: "FEED",
            symbol: "X",
            depth: Some(DEPTH),
            interval_ms: Some(INTERVAL),
            product: None,
            encoding: Encoding::Json,
        },
    )?
    .route();
    let context = Context {
        instrument: Instrument {
            route,
            revision: 7,
            native: Denomination::Base,
            contract: None,
        },
        price: Fixed::new(2)?,
        quantity: Fixed::new(2)?,
        denomination: Denomination::Base,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    include!("sink.rs")
}
