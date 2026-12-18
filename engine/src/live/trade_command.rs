//! Small handwritten deployment selections. Resolve once before dialing.
use crate::live_trades::{Config, Profile, run};
use marketforge_exchanges::{Encoding, Exchange, Market};
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_subscription::{Binance, Bitget, Bybit, GateIo, Okx};
use marketforge_trades::{
    Feed, Route,
    normalize::{Denomination::*, Details, Instrument, Native, Output, Settings},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn execute() -> Result<()> {
    let args: Vec<_> = std::env::args_os()
        .skip(2)
        .map(|s| s.into_string().map_err(|_| "non-UTF8 argument"))
        .collect::<std::result::Result<_, _>>()?;
    let (destination, args) = match args.as_slice() {
        [flag, path, rest @ ..] if cfg!(feature = "observability") && flag == "--reports" => {
            (Some(std::path::Path::new(path)), rest)
        }
        other => (None, other),
    };
    let [peer, feed, market, encoding, limit, symbols @ ..] = args else {
        return Err("expected trades PEER FEED MARKET ENCODING FRAME_LIMIT SYMBOL@REVISION [SYMBOL@REVISION]".into());
    };
    let peer = if peer == "catalog" {
        None
    } else {
        Some(peer.parse()?)
    };
    let market = match market.as_str() {
        "spot" => Market::Spot,
        "linear" => Market::Linear,
        "inverse" => Market::Inverse,
        _ => return Err("unknown market".into()),
    };
    let encoding = match (feed.as_str(), encoding.as_str()) {
        (_, "json") => Encoding::Json,
        ("bitget" | "bitget-usdc", "sbe") => Encoding::Sbe {
            schema_id: 1,
            version: 5,
        },
        ("gate", "sbe") => Encoding::Sbe {
            schema_id: 1,
            version: 1,
        },
        _ => return Err("incompatible encoding".into()),
    };
    let config = Config {
        peer,
        encoding,
        frame_limit: Some(limit.parse()?),
        ..Default::default()
    };
    macro_rules! launch {
        ($venue:ty,$feed:expr) => {
            match symbols {
                [one] => start::<$venue, 1>(config, market, $feed, [one], destination),
                [one, two] => start::<$venue, 2>(config, market, $feed, [one, two], destination),
                _ => Err("expected one or two symbols".into()),
            }
        };
    }
    match feed.as_str() {
        "binance-trade" => launch!(Binance, Feed::BinanceTrade),
        "binance-aggregate" => launch!(Binance, Feed::BinanceAggregate),
        "bybit" => launch!(Bybit, Feed::BybitTrade),
        "bitget" => launch!(Bitget, Feed::BitgetTrade),
        "bitget-usdc" => launch!(Bitget, Feed::BitgetUsdcTrade),
        "okx" => launch!(Okx, Feed::OkxTrades),
        "okx-all" => launch!(Okx, Feed::OkxAll),
        "gate" => launch!(GateIo, Feed::GateTrades),
        _ => Err("unknown feed".into()),
    }
}

fn start<V: Profile, const N: usize>(
    config: Config,
    market: Market,
    feed: Feed,
    symbols: [&str; N],
    destination: Option<&std::path::Path>,
) -> Result<()> {
    let native = match (V::EXCHANGE, market) {
        (_, Market::Spot) => Base,
        (Exchange::GateIo | Exchange::Okx, _) | (Exchange::Binance, Market::Inverse) => Contracts,
        (_, Market::Inverse) => Quote,
        (_, Market::Linear) => Base,
    };
    let settings = symbols
        .iter()
        .map(|s| -> Result<_> {
            let (symbol, revision) = s.split_once('@').ok_or("expected SYMBOL@REVISION")?;
            let instrument = Instrument {
                symbol,
                revision: revision.parse()?,
                market,
                exchange: V::EXCHANGE,
                native,
                contract: None,
            };
            Ok(Settings::new(
                Route {
                    feed,
                    symbol,
                    market,
                },
                instrument,
                DecimalDecoder::new(Domain::NonNegative),
                Native(DecimalDecoder::new(Domain::Signed)),
            )?)
        })
        .collect::<Result<Vec<_>>>()?
        .try_into()
        .map_err(|_| "invalid subscription count")?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    // Only keep the first execution per subscription and count subsequent
    // events. Printing and peer delays stay out of the measured path.
    let mut first = [None; N];
    let mut counts = [0usize; N];
    type Trades<'a> = Output<'a, DecimalDecoder, Native<DecimalDecoder>, Details<'a>>;
    let capture = |_: u64, index: usize, batch: &Trades<'_>| {
        let rows = &batch.frame().trades;
        if let Some(row) = rows.first() {
            first[index].get_or_insert((row.price, row.quantity, row.side, row.event_ns));
        }
        counts[index] = counts[index].saturating_add(rows.len());
        true
    };
    let report = match destination {
        #[cfg(feature = "observability")]
        Some(root) => {
            use crate::operational::{Outputs, Session};
            let mut observer = Session::start(root, Outputs::trades())?;
            let result = runtime.block_on(crate::live_trades::run_with::<V, _, _, N>(
                config,
                settings,
                &mut observer,
                capture,
            ));
            match (result, observer.finish()) {
                (Err(session), Err(writer)) => {
                    return Err(format!("{session}. Report drain failed: {writer}").into());
                }
                (Err(session), _) => return Err(session.into()),
                (Ok(()), written) => written?,
            }
        }
        _ => runtime.block_on(run::<V, _, _, N>(config, settings, capture))?,
    };
    for (i, symbol) in symbols.iter().enumerate() {
        print!("{symbol} {native:?} rows={} first=", counts[i]);
        match first[i] {
            Some((price, quantity, side, event_ns)) => println!(
                "price: {price:?}, quantity: {quantity:?}, side: {side:?}, event_ns: {event_ns}"
            ),
            None => println!("none"),
        }
    }
    println!(
        "frames={} rows={} early_rows={} processing_ns={}",
        report.frames,
        report.rows,
        report.early_rows,
        report.processing.as_nanos()
    );
    Ok(())
}
