use super::{Delivery::*, *};

pub(super) fn profile(market: Market) -> Profile {
    let (native_market, url) = match market {
        Market::Spot => ("spot", "wss://stream.bybit.com/v5/public/spot"),
        Market::Linear => ("linear", "wss://stream.bybit.com/v5/public/linear"),
        Market::Inverse => ("inverse", "wss://stream.bybit.com/v5/public/inverse"),
    };
    let spot = market == Market::Spot;
    let protocol = Protocol {
        subscription: "op=subscribe, args=[topic], req_id. Match success, op, req_id and ret_msg",
        classification: "topic, symbol and type. Use topic.{symbol} or orderbook.{depth}.{symbol}",
        heartbeat: "JSON op=ping every 20 s. Expect ret_msg=pong or op=pong",
        limits: "21000 argument characters/connection, spot 10 topics/request. 500 connections per 5 min/domain, 1000 market connections/IP/category",
    };
    let mut feeds = vec![
        feed(
            "public",
            "publicTrade",
            None,
            None,
            Events,
            "Up to 1024 trades, seq can repeat across messages",
        ),
        feed(
            "public",
            "tickers",
            None,
            Some(if spot { 50 } else { 100 }),
            if spot { Snapshot } else { SnapshotDelta },
            "Derivative updates are sparse",
        ),
        feed(
            "public",
            "orderbook.full",
            None,
            Some(200),
            Delta,
            "Excludes RPI. Bootstrap via full_orderbook, resync on u=1",
        ),
        feed(
            "public",
            "orderbook.rpi",
            Some(50),
            Some(100),
            SnapshotDelta,
            "Separate ordinary and RPI sizes. Crossing RPI hidden",
        ),
    ];
    for (depth, ms) in [(1, 10), (50, 20), (200, 100), (1000, 200)] {
        feeds.push(feed(
            "public",
            "orderbook",
            Some(depth),
            Some(ms),
            if depth == 1 { Snapshot } else { SnapshotDelta },
            "Excludes RPI. Replace on snapshot, zero removes. Level 1 can repeat u after 3s idle",
        ));
    }
    let mut gaps = vec![gap(
        "*",
        true,
        Access::Restricted,
        "SBE requires MMWS/Primary WS",
    )];
    if spot {
        gaps.push(gap(
            "allLiquidation",
            false,
            Access::Unsupported,
            "Derivatives only",
        ));
    } else {
        feeds.push(feed(
            "public",
            "allLiquidation",
            None,
            Some(500),
            Events,
            "Liquidations grouped per delivery",
        ));
    }
    let limit = "Default 600/5s/IP. Confirm route-specific limits";
    Profile {
        exchange: Exchange::Bybit,
        market,
        native_market,
        source: "https://bybit-exchange.github.io/docs/v5/ws/connect",
        endpoints: vec![endpoint("public", url, protocol, Encoding::Json)],
        feeds,
        gaps,
        rest_base: "https://api.bybit.com",
        rest_status: "retCode=0, otherwise inspect retMsg",
        rest: vec![
            get(
                "orderbook",
                "/v5/market/orderbook",
                "category,symbol",
                "limit=1..1000",
                "none",
                limit,
            ),
            get(
                "full_orderbook",
                "/v5/market/full_orderbook",
                "category,symbol",
                "",
                "none, up to 10000 levels/side",
                limit,
            ),
            get(
                "recent-trade",
                "/v5/market/recent-trade",
                "category,symbol",
                if spot { "limit<=60" } else { "limit<=1000" },
                "recent only",
                limit,
            ),
            get(
                "instruments-info",
                "/v5/market/instruments-info",
                "category",
                if spot {
                    "symbol"
                } else {
                    "symbol,limit<=1000,cursor"
                },
                if spot { "none" } else { "nextPageCursor" },
                limit,
            ),
            get(
                "status",
                "/v5/system/status",
                "",
                "",
                "none, short interruptions may be omitted",
                limit,
            ),
        ],
    }
}
