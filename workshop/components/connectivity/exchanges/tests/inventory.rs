use marketforge_exchanges::{Access::*, Catalog, Encoding::*, Error, Exchange::*, Market::*};

#[test]
fn every_target_family_has_a_definition_or_gap() {
    let c = Catalog::load().unwrap();
    assert_eq!(c.profiles().len(), 15);
    for (exchange, names, get_names) in [
        (
            Binance,
            "trade aggTrade bookTicker depth partialDepth ticker miniTicker markPrice forceOrder rpiDepth",
            "depth trades aggTrades exchangeInfo",
        ),
        (
            Bybit,
            "publicTrade orderbook orderbook.full orderbook.rpi tickers allLiquidation",
            "orderbook full_orderbook recent-trade instruments-info status",
        ),
        (
            Bitget,
            "publicTrade books1 books5 books50 books rpi-books1 rpi-books5 rpi-books50 rpi-books ticker liquidation",
            "orderbook rpi-orderbook fills instruments",
        ),
        (
            Okx,
            "trades-all trades bbo-tbt books5 books books-rpi bbo-rpi-tbt tickers open-interest funding-rate mark-price index-tickers liquidation-orders",
            "books books-rpi books-full trades history-trades instruments status",
        ),
        (
            GateIo,
            "trades book_ticker order_book order_book_update obu rpi_order_book rpi_obu tickers public_liquidates contract_stats",
            "order_book trades",
        ),
    ] {
        for market in [Spot, Linear, Inverse] {
            let p = c.profile(exchange, market).unwrap();
            assert!(p.source.starts_with("https://"));
            for name in names.split_whitespace() {
                assert!(
                    p.availability(name, Json).is_some(),
                    "{exchange:?} {market:?} {name}"
                );
            }
            for gap in &p.gaps {
                assert!(!gap.reason.is_empty());
                assert_ne!(gap.access, Documented);
            }
            for name in get_names.split_whitespace() {
                assert!(c.rest(exchange, market, name).is_ok());
            }
            if exchange == GateIo {
                c.rest(
                    exchange,
                    market,
                    if market == Spot {
                        "currency_pairs"
                    } else {
                        "contracts"
                    },
                )
                .unwrap();
            }
            for r in &p.rest {
                let route = c.rest(exchange, market, r.name).unwrap();
                assert_eq!((route.method, route.encoding), ("GET", Json));
                assert!(!r.pagination.is_empty() && !r.limit.is_empty());
            }
        }
    }
}

#[test]
fn rest_bounds_are_route_specific() {
    let c = Catalog::load().unwrap();
    let r = c.rest(Binance, Spot, "depth").unwrap().definition;
    assert_eq!(
        (r.path, r.required, r.optional),
        ("/api/v3/depth", "symbol", "limit<=5000")
    );
    assert!(r.limit.contains("250"));
    let r = c.rest(Okx, Linear, "history-trades").unwrap().definition;
    assert!(r.pagination.contains("after older"));
    assert_eq!(r.limit, "20/2s/IP");
    assert_eq!(
        c.rest(GateIo, Spot, "contracts").unwrap_err(),
        Error::NoExactMatch
    );
    assert_eq!(
        c.rest(Bybit, Linear, "instruments-info")
            .unwrap()
            .definition
            .pagination,
        "nextPageCursor"
    );
    assert_eq!(
        c.rest(Bitget, Inverse, "fills")
            .unwrap()
            .definition
            .optional,
        "limit<=100"
    );
}

#[test]
fn binary_families_require_the_documented_schema() {
    let c = Catalog::load().unwrap();
    for market in [Spot, Linear, Inverse] {
        let p = c.profile(Bitget, market).unwrap();
        for name in ["books1", "books50", "publicTrade"] {
            assert_eq!(
                p.availability(
                    name,
                    Sbe {
                        schema_id: 1,
                        version: 5
                    }
                ),
                Some(Documented)
            );
        }
        let p = c.profile(GateIo, market).unwrap();
        for name in [
            "trades",
            "book_ticker",
            "order_book",
            "order_book_update",
            "obu",
            "tickers",
            "rpi_obu",
            "rpi_order_book",
        ] {
            assert_eq!(
                p.availability(
                    name,
                    Sbe {
                        schema_id: 1,
                        version: 1
                    }
                ),
                Some(if market == Linear {
                    Documented
                } else {
                    Unresolved
                })
            );
        }
    }
    for (schema_id, version) in [(2, 5), (1, 4)] {
        assert_eq!(
            c.websocket(
                Bitget,
                Linear,
                "publicTrade",
                Sbe { schema_id, version },
                None,
                None
            )
            .unwrap_err(),
            Error::NoExactMatch
        );
    }
    assert_eq!(
        c.websocket(
            Bybit,
            Spot,
            "publicTrade",
            Sbe {
                schema_id: 1,
                version: 1
            },
            None,
            None
        )
        .unwrap_err(),
        Error::Unavailable(Restricted)
    );
}

#[test]
fn all_variants_round_trip_without_substitution() {
    let c = Catalog::load().unwrap();
    for p in c.profiles() {
        for f in &p.feeds {
            let e = p.endpoints.iter().find(|e| e.id == f.endpoint_id).unwrap();
            let candidate = c
                .websocket(p.exchange, p.market, f.name, e.data, f.depth, f.interval_ms)
                .unwrap();
            assert!(std::ptr::eq(candidate.feed, f));
            assert_eq!(candidate.endpoint.control, Json);
        }
    }
    for (depth, ms) in [(1, 10), (50, 20), (200, 100), (1000, 200)] {
        c.websocket(Bybit, Spot, "orderbook", Json, Some(depth), Some(ms))
            .unwrap();
    }
    for (depth, ms) in [(None, None), (Some(49), Some(20)), (Some(50), Some(100))] {
        assert_eq!(
            c.websocket(Bybit, Linear, "orderbook", Json, depth, ms)
                .unwrap_err(),
            Error::NoExactMatch
        );
    }
    assert_eq!(
        c.websocket(Binance, Spot, "forceOrder", Json, None, Some(1000))
            .unwrap_err(),
        Error::Unavailable(Unsupported)
    );
    assert_eq!(
        c.websocket(GateIo, Inverse, "rpi_obu", Json, Some(50), Some(20))
            .unwrap_err(),
        Error::Unavailable(Unresolved)
    );
}

#[test]
fn variant_counts_include_every_cadence_depth_and_encoding() {
    let c = Catalog::load().unwrap();
    for (exchange, counts) in [
        (Binance, [13, 20, 19]),
        (Bybit, [8, 9, 9]),
        (Bitget, [13, 14, 14]),
        (Okx, [9, 13, 13]),
        (GateIo, [37, 55, 26]),
    ] {
        for (market, count) in [Spot, Linear, Inverse].into_iter().zip(counts) {
            assert_eq!(
                c.profile(exchange, market).unwrap().feeds.len(),
                count,
                "{exchange:?} {market:?}"
            );
        }
    }
    assert_eq!(
        c.rest(Binance, Linear, "rpiDepth")
            .unwrap()
            .definition
            .optional,
        "limit=1000"
    );
    assert_eq!(
        c.rest(Binance, Inverse, "rpiDepth").unwrap_err(),
        Error::NoExactMatch
    );
}

#[test]
fn gate_trade_pagination_is_market_specific() {
    let c = Catalog::load().unwrap();
    let spot = c.rest(GateIo, Spot, "trades").unwrap().definition;
    assert_eq!(spot.required, "currency_pair");
    assert!(spot.optional.contains("limit=1..1000"));
    assert!(spot.pagination.contains("page from 1, default limit 100"));
    assert!(spot.pagination.contains("limit*(page-1)<=100000"));
    assert!(spot.pagination.contains("last_id ignores time range"));
    for market in [Linear, Inverse] {
        let futures = c.rest(GateIo, market, "trades").unwrap().definition;
        assert_eq!(futures.required, "contract");
        assert_eq!(futures.optional, "limit,from,to,offset");
        assert!(
            futures
                .pagination
                .contains("offset from 0, default limit 100")
        );
        assert!(futures.pagination.contains("last_id deprecated"));
    }
}
