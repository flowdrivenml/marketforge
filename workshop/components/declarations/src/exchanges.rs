use crate::Declaration;
use marketforge_exchanges::{
    Catalog, Encoding, Error, Exchange, ExperimentalFeed, Market, REVISION,
};
use serde_json::{Value, json};

fn encoding(value: Encoding) -> Value {
    match value {
        Encoding::Json => json!({"format":"json"}),
        Encoding::Sbe { schema_id, version } => {
            json!({"format":"sbe","schema_id":schema_id,"version":version})
        }
    }
}

/// An exact experimental candidate. Native acceptance requires separate evidence.
pub fn feed<'a>(
    catalog: &'a Catalog,
    exchange: Exchange,
    market: Market,
    name: &str,
    data: Encoding,
    depth: Option<u16>,
    interval_ms: Option<u32>,
) -> Result<(Declaration, ExperimentalFeed<'a>), Error> {
    let selection = catalog.websocket(exchange, market, name, data, depth, interval_ms)?;
    let venue = match exchange {
        Exchange::Binance => "binance",
        Exchange::Bybit => "bybit",
        Exchange::Bitget => "bitget",
        Exchange::Okx => "okx",
        Exchange::GateIo => "gateio",
    };
    let market = match market {
        Market::Spot => "spot",
        Market::Linear => "linear",
        Market::Inverse => "inverse",
    };
    let declaration = Declaration {
        implementation: "marketforge-exchanges",
        version: "1",
        contract: "exchanges.websocket",
        revision: "1",
        requirements: &["B03.1"],
        representation: "experimental_feed",
        constraints: &[
            "exact documented variant",
            "instrument eligibility checked by caller",
        ],
        configuration: json!({
            "catalog_revision":REVISION,
            "exchange":venue,
            "market":market,
            "endpoint":selection.endpoint.id,
            "name":selection.feed.name,
            "depth":depth,
            "interval_ms":interval_ms,
            "data":encoding(data),
        }),
        capabilities: json!({
            "control":encoding(selection.endpoint.control),
            "template_id":selection.feed.template_id,
        }),
    };
    Ok((declaration, selection))
}
