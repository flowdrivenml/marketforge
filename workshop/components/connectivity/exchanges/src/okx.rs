use super::{Delivery::*, *};

pub(super) fn profile(market: Market) -> Profile {
    let native_market = match market {
        Market::Spot => "SPOT",
        Market::Linear => "SWAP or FUTURES with ctType=linear",
        Market::Inverse => "SWAP or FUTURES with ctType=inverse",
    };
    let protocol = Protocol {
        subscription: "op=subscribe, args=[{channel,instId}], optional id. Confirm each event=subscribe and arg",
        classification: "arg, action and data. Distinguish event=error and code",
        heartbeat: "Text ping after N idle seconds (N < 30), expect pong within N",
        limits: "64 KB request, 3 connects/s/IP, 480 login/subscribe/unsubscribe per connection per hour",
    };
    let mut feeds = vec![
        feed(
            "business",
            "trades-all",
            None,
            None,
            Events,
            "Individual trades",
        ),
        feed(
            "public",
            "trades",
            None,
            None,
            Events,
            "Grouped by taker, price and source. Count and last trade ID",
        ),
        feed(
            "public",
            "tickers",
            None,
            Some(100),
            Snapshot,
            "On trade or BBO change",
        ),
        feed(
            "public",
            "index-tickers",
            None,
            Some(100),
            Snapshot,
            "Index ID required. Updates on change, 60s idle",
        ),
        feed(
            "public",
            "bbo-tbt",
            Some(1),
            Some(10),
            Snapshot,
            "Changed best quotes",
        ),
        feed(
            "public",
            "books5",
            Some(5),
            Some(100),
            Snapshot,
            "Changed top five",
        ),
        feed(
            "public",
            "books",
            Some(400),
            Some(100),
            SnapshotDelta,
            "Link prevSeqId and seqId. Allow empty repeats and maintenance resets",
        ),
        feed(
            "public",
            "books-rpi",
            Some(400),
            Some(100),
            SnapshotDelta,
            "Organic and total sizes, visible RPI only. Link prevSeqId and seqId",
        ),
        feed(
            "public",
            "bbo-rpi-tbt",
            Some(1),
            Some(10),
            Snapshot,
            "RPI only including hidden orders",
        ),
    ];
    let mut gaps = vec![
        gap("*", true, Access::Restricted, "SBE requires authentication"),
        gap(
            "books-l2-tbt",
            false,
            Access::Restricted,
            "400 levels at 10ms requires VIP4+",
        ),
        gap(
            "books50-l2-tbt",
            false,
            Access::Restricted,
            "50 levels at 10ms requires VIP4+",
        ),
    ];
    for (name, ms, notes) in [
        ("open-interest", Some(3000), "On change"),
        ("mark-price", Some(200), "On change, 10s idle"),
        ("funding-rate", None, "SWAP only in this inventory, 30–90s"),
        (
            "liquidation-orders",
            None,
            "Subscribe by instType. Incomplete liquidation stream",
        ),
    ] {
        if market == Market::Spot {
            gaps.push(gap(
                name,
                false,
                Access::Unsupported,
                "No cash SPOT equivalent",
            ));
        } else {
            feeds.push(feed(
                "public",
                name,
                None,
                ms,
                if name == "liquidation-orders" {
                    Events
                } else {
                    Snapshot
                },
                notes,
            ));
        }
    }
    Profile {
        exchange: Exchange::Okx,
        market,
        native_market,
        source: "https://www.okx.com/docs-v5/en/",
        endpoints: vec![
            endpoint(
                "public",
                "wss://ws.okx.com/ws/v5/public",
                protocol,
                Encoding::Json,
            ),
            endpoint(
                "business",
                "wss://ws.okx.com/ws/v5/business",
                protocol,
                Encoding::Json,
            ),
        ],
        feeds,
        gaps,
        rest_base: "https://openapi.okx.com",
        rest_status: "code=0, otherwise inspect msg",
        rest: vec![
            get(
                "books",
                "/api/v5/market/books",
                "instId",
                "sz<=400",
                "none",
                "40/2s/IP",
            ),
            get(
                "books-rpi",
                "/api/v5/market/books-rpi",
                "instId",
                "sz<=400",
                "none",
                "20/2s/IP",
            ),
            get(
                "books-full",
                "/api/v5/market/books-full",
                "instId",
                "sz<=5000",
                "none",
                "10/2s/IP",
            ),
            get(
                "trades",
                "/api/v5/market/trades",
                "instId",
                "limit<=500",
                "recent only",
                "100/2s/IP",
            ),
            get(
                "history-trades",
                "/api/v5/market/history-trades",
                "instId",
                "limit<=100,type,after,before",
                "3 months. after older by ID or timestamp, before newer by ID",
                "20/2s/IP",
            ),
            get(
                "instruments",
                "/api/v5/public/instruments",
                "instType",
                "instId,instFamily",
                "none",
                "20/2s/IP/type",
            ),
            get(
                "status",
                "/api/v5/system/status",
                "",
                "state",
                "none",
                "1/5s/IP",
            ),
        ],
    }
}
