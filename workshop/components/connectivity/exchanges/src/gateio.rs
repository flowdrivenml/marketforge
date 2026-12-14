use super::{Delivery::*, *};

pub(super) fn profile(market: Market) -> Profile {
    let spot = market == Market::Spot;
    let (native_market, ws, order_book, trades, metadata) = match market {
        Market::Spot => (
            "spot.",
            "wss://api.gateio.ws/ws/v4/",
            "/api/v4/spot/order_book",
            "/api/v4/spot/trades",
            "/api/v4/spot/currency_pairs",
        ),
        Market::Linear => (
            "futures. settle=usdt",
            "wss://fx-ws.gateio.ws/v4/ws/usdt",
            "/api/v4/futures/usdt/order_book",
            "/api/v4/futures/usdt/trades",
            "/api/v4/futures/usdt/contracts",
        ),
        Market::Inverse => (
            "futures. settle=btc",
            "wss://fx-ws.gateio.ws/v4/ws/btc",
            "/api/v4/futures/btc/order_book",
            "/api/v4/futures/btc/trades",
            "/api/v4/futures/btc/contracts",
        ),
    };
    let protocol = Protocol {
        subscription: "time in seconds, namespaced channel, event=subscribe, payload, optional id. Check result.status=success or error",
        classification: "channel, event update/all, instrument or SBE template and instrument",
        heartbeat: if market == Market::Spot {
            HeartbeatRule::GateSpot
        } else {
            HeartbeatRule::GateFutures
        },
        limits: "Connection quotas and batch ceilings unresolved",
    };
    let mut endpoints = vec![endpoint("json", ws, protocol, Encoding::Json)];
    let mut feeds = vec![
        feed("json", "trades", None, None, Events, "Trade updates"),
        feed(
            "json",
            "book_ticker",
            Some(1),
            None,
            Snapshot,
            "Best price and quantity",
        ),
        feed(
            "json",
            "tickers",
            None,
            None,
            Snapshot,
            "Rolling statistics",
        ),
    ];
    let mut gaps = vec![];
    if spot {
        for depth in [5, 10, 20, 30, 50, 100] {
            for interval in [100, 500, 1000] {
                if depth != 30 && interval != 500 {
                    feeds.push(feed(
                        "json",
                        "order_book",
                        Some(depth),
                        Some(interval),
                        Snapshot,
                        "Payload pair, level, interval",
                    ));
                }
                feeds.push(feed(
                    "json",
                    "rpi_order_book",
                    Some(depth),
                    Some(interval),
                    Snapshot,
                    "RPI snapshot. Payload pair, level, interval",
                ));
            }
        }
        for name in ["contract_stats", "public_liquidates"] {
            gaps.push(gap(name, false, Access::Unsupported, "Futures only"));
        }
    } else {
        for depth in [1, 5, 10, 20, 50, 100] {
            feeds.push(feed(
                "json",
                "order_book",
                Some(depth),
                None,
                SnapshotDelta,
                "all then update, accuracy 0",
            ));
            if depth != 1 && market == Market::Linear {
                feeds.push(feed(
                    "json",
                    "rpi_order_book",
                    Some(depth),
                    None,
                    Snapshot,
                    "RPI snapshot, accuracy 0",
                ));
            }
        }
        feeds.push(feed(
            "json",
            "public_liquidates",
            None,
            None,
            Events,
            "Completeness unresolved",
        ));
        for minutes in [1, 5, 15, 30, 60, 240, 480, 1440, 4320, 10080] {
            feeds.push(feed(
                "json",
                "contract_stats",
                None,
                Some(minutes * 60000),
                Snapshot,
                "Statistics by contract and interval",
            ));
        }
    }
    for (depth, ms) in [(20, 20), (20, 100), (50, 100), (100, 100)] {
        if spot && depth != ms {
            continue;
        }
        feeds.push(feed(
            "json",
            "order_book_update",
            Some(depth),
            Some(u32::from(ms)),
            Delta,
            "Bridge REST ID+1 in U..u, replace on full, zero deletes",
        ));
    }
    for (depth, ms) in [(50, 20), (400, 100)] {
        feeds.push(feed(
            "json",
            "obu",
            Some(depth),
            Some(ms),
            SnapshotDelta,
            "ob.{symbol}.{level}. Full then deltas, zero deletes",
        ));
        if market != Market::Inverse {
            feeds.push(feed(
                "json",
                "rpi_obu",
                Some(depth),
                Some(ms),
                SnapshotDelta,
                "rpi_ob.{symbol}.{level}. Full then RPI deltas",
            ));
        }
    }
    if market == Market::Inverse {
        for name in ["rpi_obu", "rpi_order_book"] {
            gaps.push(gap(
                name,
                false,
                Access::Unresolved,
                "Inverse RPI eligibility unresolved",
            ));
        }
    }
    match market {
        Market::Spot => gaps.push(gap(
            "*",
            true,
            Access::Unresolved,
            "Spot guide ID 1 conflicts with XML ID 2 v2. No schema selected",
        )),
        Market::Inverse => gaps.push(gap(
            "*",
            true,
            Access::Unresolved,
            "No confirmed BTC settlement binary endpoint",
        )),
        Market::Linear => {
            endpoints.push(endpoint(
                "sbe",
                "wss://fx-ws.gateio.ws/v4/ws/usdt/sbe",
                protocol,
                Encoding::Sbe {
                    schema_id: 1,
                    version: 1,
                },
            ));
            let json_count = feeds.len();
            for index in 0..json_count {
                let f = feeds[index];
                let template = match f.name {
                    "book_ticker" => 1,
                    "trades" => 2,
                    "obu" | "rpi_obu" => 3,
                    "order_book" | "rpi_order_book" => 4,
                    "order_book_update" => 5,
                    "tickers" => 9,
                    _ => continue,
                };
                feeds.push(Feed {
                    endpoint_id: "sbe",
                    template_id: Some(template),
                    ..f
                });
            }
            for name in ["contract_stats", "public_liquidates"] {
                gaps.push(gap(
                    name,
                    true,
                    Access::Unsupported,
                    "No SBE template in futures schema 1 v1",
                ));
            }
        }
    }
    let symbol = if spot { "currency_pair" } else { "contract" };
    let limit = "General budget 200/10s per endpoint/IP, confirm route limits";
    Profile {
        exchange: Exchange::GateIo,
        market,
        native_market,
        source: if spot {
            "https://www.gate.com/docs/developers/apiv4/ws/en/"
        } else {
            "https://www.gate.com/docs/developers/futures/ws/en/"
        },
        endpoints,
        feeds,
        gaps,
        rest_base: "https://api.gateio.ws",
        rest_status: "Inspect label and message on error",
        rest: vec![
            get(
                "order_book",
                order_book,
                symbol,
                "limit (default 10),with_id=true,interval=0 for unaggregated depth",
                "none",
                limit,
            ),
            get(
                "trades",
                trades,
                symbol,
                if spot {
                    "limit=1..1000,from,to,page,last_id,reverse"
                } else {
                    "limit,from,to,offset"
                },
                if spot {
                    "page from 1, default limit 100. limit*(page-1)<=100000. Discouraged last_id ignores time range"
                } else {
                    "Unix seconds, offset from 0, default limit 100. Truncates at limit, last_id deprecated"
                },
                limit,
            ),
            get(
                if spot { "currency_pairs" } else { "contracts" },
                metadata,
                "",
                if spot { "" } else { "limit,offset" },
                if spot {
                    "none"
                } else {
                    "offset from 0, default limit 100"
                },
                limit,
            ),
        ],
    }
}
