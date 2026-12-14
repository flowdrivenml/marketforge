//! Bounded loopback executable for the independently selectable depth path.
use crate::live_depth::{Config, Event, run};
use marketforge_books::BTreeBook;
use marketforge_depth::{Context, Denomination::Native};
use marketforge_depth_decoding::{
    Catalog, Decoder, Encoding, Exchange, Fixed, Instrument, Market, Selection,
};
use marketforge_http::Response;
use marketforge_recovery::{Budget, Cost, Endpoint, Limits, Recovery};
use marketforge_sdk::depth::{Best, Side};
use marketforge_subscription::{Binance, Bitget, Bybit, GateIo, Okx};
use std::time::Duration;

struct Allowance(u16);
impl Budget for Allowance {
    fn reserve(&mut self, cost: Cost<'_>) -> bool {
        let Some(left) = self.0.checked_sub(cost.weight) else {
            return false;
        };
        self.0 = left;
        true
    }
    fn status(&mut self, _: Cost<'_>, _: u16) {}
    fn response(&mut self, _: Cost<'_>, _: &Response<Vec<u8>>) {}
}

pub fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os()
        .skip(2)
        .map(|s| s.into_string().map_err(|_| "non-UTF8 argument"))
        .collect::<Result<_, _>>()?;
    let [
        peer,
        venue,
        market,
        feed,
        depth,
        interval,
        format,
        instrument,
        price,
        size,
        cap,
        count,
        rest @ ..,
    ] = args.as_slice()
    else {
        return Err("expected depth WS VENUE MARKET FEED DEPTH INTERVAL ENCODING SYMBOL@REVISION PRICE_SCALE SIZE_SCALE CAPACITY PUBLICATIONS [HTTP LIMIT WEIGHT]".into());
    };
    let exchange = match venue.as_str() {
        "binance" => Exchange::Binance,
        "bitget" | "bitget-usdc" => Exchange::Bitget,
        "bybit" => Exchange::Bybit,
        "gate" => Exchange::GateIo,
        "okx" => Exchange::Okx,
        _ => return Err("unknown venue".into()),
    };
    let market = match market.as_str() {
        "spot" => Market::Spot,
        "linear" => Market::Linear,
        "inverse" => Market::Inverse,
        _ => return Err("unknown market".into()),
    };
    let encoding = match (format.as_str(), exchange) {
        ("json", _) => Encoding::Json,
        ("sbe", Exchange::Bitget) => Encoding::Sbe {
            schema_id: 1,
            version: 5,
        },
        ("sbe", Exchange::GateIo) => Encoding::Sbe {
            schema_id: 1,
            version: 1,
        },
        _ => return Err("incompatible encoding".into()),
    };
    let (symbol, revision) = instrument
        .split_once('@')
        .ok_or("expected SYMBOL@REVISION")?;
    let selection = Selection {
        name: feed,
        symbol,
        encoding,
        product: (venue == "bitget-usdc").then_some("usdc-futures"),
        depth: (depth != "-").then(|| depth.parse()).transpose()?,
        interval_ms: (interval != "-").then(|| interval.parse()).transpose()?,
    };
    let catalog = Catalog::load().map_err(|_| "invalid catalog")?;
    let route = Decoder::websocket(&catalog, exchange, market, selection)?.route();
    let context = Context {
        instrument: Instrument {
            route,
            revision: revision.parse()?,
            native: Native,
            contract: None,
        },
        price: Fixed::new(price.parse()?)?,
        quantity: Fixed::new(size.parse()?)?,
        denomination: Native,
    };
    let book = BTreeBook::<_, i64, i64, (), true>::bounded(context, cap.parse()?);
    let config = Config {
        peer: Some(peer.parse()?),
        publication_limit: Some(count.parse()?),
        ..Default::default()
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (mut owner, mut allowance) = match rest {
        [] => (None, Allowance(0)),
        [http, limit, weight] => (
            Some(Recovery::new(
                Endpoint::Loopback(http.parse()?),
                Default::default(),
                Limits {
                    depth: limit.parse()?,
                    frames: 128,
                    bytes: 8 << 20,
                    attempts: 1,
                    backoff: Duration::ZERO,
                    total: Duration::from_secs(10),
                },
            )?),
            Allowance(weight.parse()?),
        ),
        _ => return Err("expected HTTP LIMIT WEIGHT".into()),
    };
    // One static route emits either authoritative books or observations.
    // Copy bounded fields only and format the diagnostic after shutdown.
    let mut image = None;
    let mut observation = None;
    let mut invalidations = 0usize;
    let mut recoveries = 0usize;
    let mut unverified = 0usize;
    type Selected<'a> =
        BTreeBook<marketforge_integrity::Binding<'a, Fixed, Fixed>, i64, i64, (), true>;
    let consume = |event: Event<'_, Selected<'_>>| {
        match event {
            Event::Published {
                id,
                book,
                recovered,
                changes,
            } => {
                image = Some((
                    id,
                    recovered,
                    book.header()
                        .map(|h| marketforge_depth::Header { context, ..*h }),
                    book.best(Side::Bid),
                    book.best(Side::Ask),
                    changes.map(<[_]>::len),
                ));
            }
            Event::Observation {
                id,
                baseline,
                rows,
                received_ns,
            } => {
                observation = Some((
                    id,
                    baseline.last,
                    rows.len(),
                    received_ns,
                    rows.first().copied(),
                ));
            }
            Event::Unverified(id) => {
                debug_assert_eq!(id.subscription, 0);
                unverified += 1;
            }
            Event::Recovering(id) => {
                debug_assert_eq!(id.subscription, 0);
                recoveries += 1;
            }
            Event::Invalidated(id) => {
                debug_assert_eq!(id.subscription, 0);
                invalidations += 1;
            }
        }
        true
    };
    macro_rules! launch {
        ($venue:ty) => {
            runtime.block_on(run::<$venue, _, _, _, true>(
                config,
                book,
                owner.as_mut(),
                &mut allowance,
                consume,
            ))
        };
    }
    let published = match exchange {
        Exchange::Binance => launch!(Binance),
        Exchange::Bitget => launch!(Bitget),
        Exchange::GateIo => launch!(GateIo),
        Exchange::Bybit => launch!(Bybit),
        Exchange::Okx => launch!(Okx),
    }?;
    let last = match (image, observation) {
        (Some((id, recovered, header, bid, ask, changes)), None) => format!(
            "{id:?} recovered={recovered} header={header:?} bid={bid:?} ask={ask:?} changes={changes:?}"
        ),
        (None, Some((id, position, rows, received_ns, first))) => format!(
            "{id:?} observation={position} rows={rows} received_ns={received_ns} first={first:?}"
        ),
        _ => return Err("expected one depth publication family".into()),
    };
    println!(
        "published={published} recoveries={recoveries} unverified={unverified} invalidations={invalidations} last={last}"
    );
    Ok(())
}
