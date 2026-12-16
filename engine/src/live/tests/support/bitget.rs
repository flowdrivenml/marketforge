//! Shared C04 / C06 peer and E07 workload inputs.
use marketforge_exchanges::{Encoding, Exchange, Market};
use marketforge_numerical::{Domain, FixedPointDecoder};
use marketforge_trades::{
    Feed, Route,
    normalize::{Denomination::Base, Instrument, Native, Settings},
};
use marketforge_websocket::Message;
use serde_json::{Value, json};
pub fn setting(
    symbol: &str,
    scale: u32,
) -> Settings<'_, FixedPointDecoder, Native<FixedPointDecoder>> {
    let market = Market::Spot;
    Settings::new(
        Route {
            feed: Feed::BitgetTrade,
            symbol,
            market,
        },
        Instrument {
            exchange: Exchange::Bitget,
            symbol,
            market,
            revision: scale.into(),
            native: Base,
            contract: None,
        },
        FixedPointDecoder::new(scale, Domain::NonNegative).unwrap(),
        Native(FixedPointDecoder::new(scale + 1, Domain::NonNegative).unwrap()),
    )
    .unwrap()
}

pub fn arg(symbol: &str) -> Value {
    json!({"instType":"spot","topic":"publicTrade","symbol":symbol})
}

pub fn confirm(symbol: &str) -> Message {
    Message::text(json!({"event":"subscribe","arg":arg(symbol)}).to_string())
}

pub fn trade(symbol: &str, encoding: Encoding) -> Message {
    if encoding == Encoding::Json {
        return Message::text(
            json!({
                "action":"update","arg":arg(symbol),"ts":16,
                "data":[{"symbol":symbol,"i":"1","T":"14","p":"12.34","v":"0.123","S":"sell"},
                    {"symbol":symbol,"i":"2","T":"15","p":"12.35","v":"0.124","S":"buy"}]
            })
            .to_string(),
        );
    }
    let mut b = vec![16, 0, 235, 3, 1, 0, 5, 0, 254, 253];
    b.extend(16000u64.to_le_bytes());
    b.extend([0; 6]);
    b.extend([40, 0, 2, 0]);
    for i in [0u64, 1] {
        b.extend((14000 + i * 1000).to_le_bytes());
        b.extend((1 + i).to_le_bytes());
        b.extend((1234 + i).to_le_bytes());
        b.extend((123 + i).to_le_bytes());
        b.extend([1 - i as u8, 0, 0, 0, 0, 0, 0, 0]);
    }
    b.push(symbol.len() as u8);
    b.extend(symbol.as_bytes());
    Message::binary(b)
}
