use marketforge_depth_decoding::*;
use serde::Deserialize;
#[derive(Deserialize)]
pub struct Request {
    pub get: Option<String>,
    pub template: Option<u16>,
    pub depth: Option<u16>,
    pub interval_ms: Option<u32>,
    pub product: Option<String>,
}
#[derive(Deserialize)]
pub struct Source {
    pub variant: String,
    pub exchange: String,
    pub market: String,
    pub name: String,
    pub symbol: String,
    pub request: Request,
}

pub fn decoder<'a>(c: &Catalog, src: &'a Source) -> Decoder<'a> {
    let market = match src.market.as_str() {
        "Spot" => Market::Spot,
        "Linear" => Market::Linear,
        "Inverse" => Market::Inverse,
        _ => panic!("unknown market"),
    };
    let venue = match src.exchange.as_str() {
        "Binance" => Exchange::Binance,
        "Bybit" => Exchange::Bybit,
        "GateIo" => Exchange::GateIo,
        "Bitget" => Exchange::Bitget,
        "Okx" => Exchange::Okx,
        _ => panic!("unknown venue"),
    };
    let req = &src.request;
    if req.get.is_some() {
        return Decoder::rest(c, venue, market, &src.name, &src.symbol).unwrap();
    }
    let encoding = match req.template {
        Some(1001 | 1002) => Encoding::Sbe {
            schema_id: 1,
            version: 5,
        },
        Some(3..=5) => Encoding::Sbe {
            schema_id: 1,
            version: 1,
        },
        None => Encoding::Json,
        _ => panic!("unexpected template"),
    };
    Decoder::websocket(
        c,
        venue,
        market,
        Selection {
            depth: req.depth,
            interval_ms: req.interval_ms,
            product: req.product.as_deref(),
            encoding,
            ..Selection::new(&src.name, &src.symbol)
        },
    )
    .unwrap()
}
