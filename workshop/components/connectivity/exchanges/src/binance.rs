use super::{Delivery::*, *};

pub(super) fn profile(market: Market) -> Profile {
    let spot = market == Market::Spot;
    let (native_market, source, ws, rest_base, ms) = match market {
        Market::Spot => (
            "SPOT",
            "https://github.com/binance/binance-spot-api-docs/blob/master/web-socket-streams.md",
            "wss://stream.binance.com:9443",
            "https://api.binance.com",
            1000,
        ),
        Market::Linear => (
            "USD-M",
            "https://developers.binance.com/docs/derivatives/usds-margined-futures/websocket-market-streams",
            "wss://fstream.binance.com/public",
            "https://fapi.binance.com",
            2000,
        ),
        Market::Inverse => (
            "COIN-M",
            "https://developers.binance.com/docs/derivatives/coin-margined-futures/websocket-market-streams",
            "wss://dstream.binance.com",
            "https://dapi.binance.com",
            500,
        ),
    };
    let protocol = Protocol {
        subscription: "Append /ws/{stream} or /stream?streams=a/b using lowercase symbol@name. SUBSCRIBE params array, match id and null result",
        classification: "Combined stream/data or event and symbol. Check st and ps for merged markets",
        heartbeat: if spot {
            "Server Ping every 20s, matching Pong within 60s"
        } else {
            "Server Ping every 3min, matching Pong within 10min"
        },
        limits: if spot {
            "24h, 1024 streams, 5 messages/s including controls"
        } else {
            "24h, 1024 streams, 10 messages/s"
        },
    };
    let mut endpoints = vec![endpoint("public", ws, protocol, Encoding::Json)];
    let route = if market == Market::Linear {
        endpoints.push(endpoint(
            "market",
            "wss://fstream.binance.com/market",
            protocol,
            Encoding::Json,
        ));
        "market"
    } else {
        "public"
    };
    let mut feeds = vec![
        feed(
            "public",
            "bookTicker",
            Some(1),
            None,
            Snapshot,
            "Best bid and ask, on change",
        ),
        feed(
            route,
            "aggTrade",
            None,
            if spot { None } else { Some(100) },
            Events,
            "Spot aggregates by taker. Futures aggregate price and taker side, excluding insurance and ADL trades",
        ),
        feed(
            route,
            "ticker",
            None,
            Some(ms),
            Snapshot,
            "Rolling 24h statistics",
        ),
        feed(
            route,
            "miniTicker",
            None,
            Some(ms),
            Snapshot,
            "Rolling 24h reduced statistics",
        ),
    ];
    let mut gaps = vec![gap(
        "*",
        true,
        if spot {
            Access::Restricted
        } else {
            Access::Unresolved
        },
        "Spot SBE requires key, public futures SBE unresolved",
    )];
    let speeds: &[u32] = if spot { &[100, 1000] } else { &[100, 250, 500] };
    for &speed in speeds {
        feeds.push(feed("public","depth",None,Some(speed),Delta,
            "Absolute levels, zero deletes. Bridge REST lastUpdateId to U..u and check futures pu. Excludes RPI"));
        for depth in [5, 10, 20] {
            feeds.push(feed(
                "public",
                "partialDepth",
                Some(depth),
                Some(speed),
                Snapshot,
                "Top N only, depth{N}. No full book continuity guarantee",
            ));
        }
    }
    if spot {
        feeds.push(feed(
            "public",
            "trade",
            None,
            None,
            Events,
            "Individual fills",
        ));
        for name in ["markPrice", "forceOrder"] {
            gaps.push(gap(name, false, Access::Unsupported, "Futures only"));
        }
    } else {
        gaps.push(gap(
            "trade",
            false,
            Access::Unresolved,
            "No raw futures trade feed established",
        ));
        for speed in [1000, 3000] {
            feeds.push(feed(
                route,
                "markPrice",
                None,
                Some(speed),
                Snapshot,
                "Symbol mark and funding. 1s or default 3s",
            ));
        }
        feeds.push(feed(
            route,
            "forceOrder",
            None,
            Some(1000),
            Events,
            "Latest liquidation per second per symbol, incomplete",
        ));
    }
    if market == Market::Linear {
        feeds.push(feed(
            "public",
            "rpiDepth",
            None,
            Some(500),
            Delta,
            "Includes aggregated RPI, crossed RPI may be hidden",
        ));
    } else {
        gaps.push(gap(
            "rpiDepth",
            false,
            Access::Unresolved,
            "RPI depth only established for USD-M",
        ));
    }
    let (depth, trades, agg, info) = match market {
        Market::Spot => (
            "/api/v3/depth",
            "/api/v3/trades",
            "/api/v3/aggTrades",
            "/api/v3/exchangeInfo",
        ),
        Market::Linear => (
            "/fapi/v1/depth",
            "/fapi/v1/trades",
            "/fapi/v1/aggTrades",
            "/fapi/v1/exchangeInfo",
        ),
        Market::Inverse => (
            "/dapi/v1/depth",
            "/dapi/v1/trades",
            "/dapi/v1/aggTrades",
            "/dapi/v1/exchangeInfo",
        ),
    };
    let mut rest = vec![
        get(
            "depth",
            depth,
            "symbol",
            if spot {
                "limit<=5000"
            } else {
                "limit=5,10,20,50,100,500,1000"
            },
            "none",
            if spot {
                "weight 5/25/50/250 through 100/500/1000/5000"
            } else {
                "weight 2/5/10/20 through 50/100/500/1000"
            },
        ),
        get(
            "trades",
            trades,
            "symbol",
            "limit<=1000",
            "recent only",
            if spot { "weight 25" } else { "weight 5" },
        ),
        get(
            "aggTrades",
            agg,
            "symbol",
            "fromId,startTime,endTime,limit<=1000",
            "inclusive fromId, aggregated fills only",
            if spot { "weight 4" } else { "weight 20" },
        ),
        get(
            "exchangeInfo",
            info,
            "",
            if spot { "symbol,symbols" } else { "" },
            "none, symbol availability only",
            if spot { "weight 20" } else { "weight 1" },
        ),
    ];
    if market == Market::Linear {
        rest.push(get(
            "rpiDepth",
            "/fapi/v1/rpiDepth",
            "symbol",
            "limit=1000",
            "none, includes visible RPI",
            "weight 20",
        ));
    }
    Profile {
        exchange: Exchange::Binance,
        market,
        native_market,
        source,
        endpoints,
        feeds,
        gaps,
        rest_base,
        rest_status: "Inspect code/msg and HTTP 429. Read rateLimits from exchangeInfo",
        rest,
    }
}
