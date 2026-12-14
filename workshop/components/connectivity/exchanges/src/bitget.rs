use super::{Delivery::*, *};

pub(super) fn profile(market: Market) -> Profile {
    let native_market = match market {
        Market::Spot => "spot",
        Market::Linear => "usdt-futures or usdc-futures",
        Market::Inverse => "coin-futures",
    };
    let protocol = Protocol {
        subscription: "op=subscribe, args=[{instType,topic,symbol}]. Confirm event=subscribe for each arg",
        classification: "arg, action, data or SBE template and instrument",
        heartbeat: "Text ping every 30s, expect pong. Idle disconnect after 2 min",
        limits: "240 subscription requests/hour, 1000 channels, 50 subscribe messages/5s per connection",
    };
    let mut feeds = vec![
        feed("json", "publicTrade", None, None, Events, "Trade updates"),
        feed("json", "ticker", None, Some(200), Snapshot, "On change"),
    ];
    for (name, depth, ms, delivery) in [
        ("books1", Some(1), 1, Snapshot),
        ("books5", Some(5), 10, Snapshot),
        ("books50", Some(50), 20, SnapshotDelta),
        ("books", None, 50, SnapshotDelta),
        ("rpi-books1", Some(1), 10, Snapshot),
        ("rpi-books5", Some(5), 100, Snapshot),
        ("rpi-books50", Some(50), 100, Snapshot),
        ("rpi-books", None, 100, SnapshotDelta),
    ] {
        feeds.push(feed("json",name,depth,Some(ms),delivery,
            "Chain pseq to prior seq for deltas, replace snapshots. RPI uses independent sequencing and symbol eligibility"));
    }
    for (template, name, depth, ms, delivery) in [
        (1001, "books50", Some(50), Some(20), SnapshotDelta),
        (1002, "books1", Some(1), None, Snapshot),
        (1003, "publicTrade", None, None, Events),
    ] {
        feeds.push(Feed{template_id:Some(template),..feed("sbe",name,depth,ms,delivery,
            "Little endian. Microsecond fields have millisecond precision. Check instrument eligibility")});
    }
    let mut gaps = Vec::new();
    if market == Market::Spot {
        gaps.push(gap(
            "liquidation",
            false,
            Access::Unsupported,
            "Futures only",
        ));
    } else {
        feeds.push(feed(
            "json",
            "liquidation",
            None,
            Some(1000),
            Events,
            "Largest quantity per side and symbol, incomplete",
        ));
    }
    Profile {
        exchange: Exchange::Bitget,
        market,
        native_market,
        source: "https://www.bitget.com/docs/uta/quick-start",
        endpoints: vec![
            endpoint(
                "json",
                "wss://ws.bitget.com/v3/ws/public",
                protocol,
                Encoding::Json,
            ),
            endpoint(
                "sbe",
                "wss://ws.bitget.com/v3/ws/public/sbe",
                protocol,
                Encoding::Sbe {
                    schema_id: 1,
                    version: 5,
                },
            ),
        ],
        feeds,
        gaps,
        rest_base: "https://api.bitget.com",
        rest_status: "code=00000, otherwise inspect msg. Use uppercase category",
        rest: vec![
            get(
                "orderbook",
                "/api/v3/market/orderbook",
                "category,symbol",
                "limit<=1000",
                "none",
                "20/s/IP",
            ),
            get(
                "rpi-orderbook",
                "/api/v3/market/rpi-orderbook",
                "category,symbol",
                "limit<=1000",
                "none",
                "10/s/IP",
            ),
            get(
                "fills",
                "/api/v3/market/fills",
                "category,symbol",
                "limit<=100",
                "recent only",
                "20/s/IP",
            ),
            get(
                "instruments",
                "/api/v3/market/instruments",
                "category",
                "symbol",
                "none",
                "20/s/IP",
            ),
        ],
    }
}
