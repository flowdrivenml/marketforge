use marketforge_engine::live::{
    config::exchange::{ExchangeId, MarketType},
    infrastructure::rest::RestFacadeFactory,
    stream::request::{CreateSourceStreamRequest, QuantityType, SourceChannel},
};

use super::support::{build_limiters, build_service, load_profile};

use crate::http_server::{MockExchange, MockResponse};

// ============================================================
// PROFILE FIXTURES
// ============================================================

struct ProfileCase {
    profile: &'static str,
    exchange: ExchangeId,
    market: MarketType,
    symbol: &'static str,
    settlement: Option<&'static str>,

    snapshot_path: &'static str,
    trades_path: &'static str,

    symbol_parameter: &'static str,
    category_parameter: Option<&'static str>,
}

fn profiles() -> Vec<ProfileCase> {
    vec![
        ProfileCase {
            profile: "binance_spot",
            exchange: ExchangeId::Binance,
            market: MarketType::Spot,
            symbol: "BTCUSDT",
            settlement: None,
            snapshot_path: "/api/v3/depth",
            trades_path: "/api/v3/trades",
            symbol_parameter: "symbol",
            category_parameter: None,
        },
        ProfileCase {
            profile: "binance_linear",
            exchange: ExchangeId::Binance,
            market: MarketType::Linear,
            symbol: "BTCUSDT",
            settlement: Some("USDT"),
            snapshot_path: "/fapi/v1/depth",
            trades_path: "/fapi/v1/trades",
            symbol_parameter: "symbol",
            category_parameter: None,
        },
        ProfileCase {
            profile: "binance_inverse",
            exchange: ExchangeId::Binance,
            market: MarketType::Inverse,
            symbol: "BTCUSD_PERP",
            settlement: Some("BTC"),
            snapshot_path: "/dapi/v1/depth",
            trades_path: "/dapi/v1/trades",
            symbol_parameter: "symbol",
            category_parameter: None,
        },
        ProfileCase {
            profile: "bybit_spot",
            exchange: ExchangeId::Bybit,
            market: MarketType::Spot,
            symbol: "BTCUSDT",
            settlement: None,
            snapshot_path: "/v5/market/orderbook",
            trades_path: "/v5/market/recent-trade",
            symbol_parameter: "symbol",
            category_parameter: Some("spot"),
        },
        ProfileCase {
            profile: "bybit_linear",
            exchange: ExchangeId::Bybit,
            market: MarketType::Linear,
            symbol: "BTCUSDT",
            settlement: Some("USDT"),
            snapshot_path: "/v5/market/orderbook",
            trades_path: "/v5/market/recent-trade",
            symbol_parameter: "symbol",
            category_parameter: Some("linear"),
        },
        ProfileCase {
            profile: "bybit_inverse",
            exchange: ExchangeId::Bybit,
            market: MarketType::Inverse,
            symbol: "BTCUSD",
            settlement: Some("BTC"),
            snapshot_path: "/v5/market/orderbook",
            trades_path: "/v5/market/recent-trade",
            symbol_parameter: "symbol",
            category_parameter: Some("inverse"),
        },
        ProfileCase {
            profile: "okx_spot",
            exchange: ExchangeId::Okx,
            market: MarketType::Spot,
            symbol: "BTC-USDT",
            settlement: None,
            snapshot_path: "/api/v5/market/books",
            trades_path: "/api/v5/market/trades",
            symbol_parameter: "instId",
            category_parameter: None,
        },
        ProfileCase {
            profile: "okx_linear",
            exchange: ExchangeId::Okx,
            market: MarketType::Linear,
            symbol: "BTC-USDT-SWAP",
            settlement: Some("USDT"),
            snapshot_path: "/api/v5/market/books",
            trades_path: "/api/v5/market/trades",
            symbol_parameter: "instId",
            category_parameter: None,
        },
        ProfileCase {
            profile: "okx_inverse",
            exchange: ExchangeId::Okx,
            market: MarketType::Inverse,
            symbol: "BTC-USD-SWAP",
            settlement: Some("BTC"),
            snapshot_path: "/api/v5/market/books",
            trades_path: "/api/v5/market/trades",
            symbol_parameter: "instId",
            category_parameter: None,
        },
        ProfileCase {
            profile: "bitget_spot",
            exchange: ExchangeId::Bitget,
            market: MarketType::Spot,
            symbol: "BTCUSDT",
            settlement: None,
            snapshot_path: "/api/v3/market/orderbook",
            trades_path: "/api/v3/market/fills",
            symbol_parameter: "symbol",
            category_parameter: Some("SPOT"),
        },
        ProfileCase {
            profile: "bitget_linear",
            exchange: ExchangeId::Bitget,
            market: MarketType::Linear,
            symbol: "BTCUSDT",
            settlement: Some("USDT"),
            snapshot_path: "/api/v3/market/orderbook",
            trades_path: "/api/v3/market/fills",
            symbol_parameter: "symbol",
            category_parameter: Some("USDT-FUTURES"),
        },
        ProfileCase {
            profile: "bitget_linear",
            exchange: ExchangeId::Bitget,
            market: MarketType::Linear,
            symbol: "BTCPERP",
            settlement: Some("USDC"),
            snapshot_path: "/api/v3/market/orderbook",
            trades_path: "/api/v3/market/fills",
            symbol_parameter: "symbol",
            category_parameter: Some("USDC-FUTURES"),
        },
        ProfileCase {
            profile: "bitget_inverse",
            exchange: ExchangeId::Bitget,
            market: MarketType::Inverse,
            symbol: "BTCUSD_CM",
            settlement: Some("BTC"),
            snapshot_path: "/api/v3/market/orderbook",
            trades_path: "/api/v3/market/fills",
            symbol_parameter: "symbol",
            category_parameter: Some("COIN-FUTURES"),
        },
        ProfileCase {
            profile: "gateio_spot",
            exchange: ExchangeId::Gateio,
            market: MarketType::Spot,
            symbol: "BTC_USDT",
            settlement: None,
            snapshot_path: "/spot/order_book",
            trades_path: "/spot/trades",
            symbol_parameter: "currency_pair",
            category_parameter: None,
        },
        ProfileCase {
            profile: "gateio_linear",
            exchange: ExchangeId::Gateio,
            market: MarketType::Linear,
            symbol: "BTC_USDT",
            settlement: Some("USDT"),
            snapshot_path: "/futures/usdt/order_book",
            trades_path: "/futures/usdt/trades",
            symbol_parameter: "contract",
            category_parameter: None,
        },
        ProfileCase {
            profile: "gateio_linear",
            exchange: ExchangeId::Gateio,
            market: MarketType::Linear,
            symbol: "BTC_USD1",
            settlement: Some("USD1"),
            snapshot_path: "/futures/usd1/order_book",
            trades_path: "/futures/usd1/trades",
            symbol_parameter: "contract",
            category_parameter: None,
        },
        ProfileCase {
            profile: "gateio_inverse",
            exchange: ExchangeId::Gateio,
            market: MarketType::Inverse,
            symbol: "BTC_USD",
            settlement: Some("BTC"),
            snapshot_path: "/futures/btc/order_book",
            trades_path: "/futures/btc/trades",
            symbol_parameter: "contract",
            category_parameter: None,
        },
    ]
}

// ============================================================
// STREAM REQUESTS
// ============================================================

fn stream_request(
    case: &ProfileCase,
    channel: SourceChannel,
    instrument_type: String,
) -> CreateSourceStreamRequest {
    let inverse = case.market == MarketType::Inverse;

    CreateSourceStreamRequest {
        instrument_id: 1001,
        exchange: case.exchange,
        symbol: case.symbol.to_owned(),
        market_category: case.market,
        instrument_type,

        base_asset: Some("BTC".into()),

        quote_asset: Some(
            if inverse {
                "USD"
            } else {
                case.settlement.unwrap_or("USDT")
            }
            .into(),
        ),

        quantity_type: if inverse {
            QuantityType::Contracts
        } else {
            QuantityType::Base
        },

        contract_value: inverse.then(|| "100".into()),
        contract_value_asset: inverse.then(|| "USD".into()),

        channel,
        settlement_asset: case.settlement.map(str::to_owned),
    }
}

// ============================================================
// NATIVE INSTRUMENT CLASSIFICATION
// ============================================================

fn instrument_type(case: &ProfileCase) -> String {
    match case.market {
        MarketType::Spot => "spot".into(),
        MarketType::Linear | MarketType::Inverse => "perpetual".into(),
    }
}

// ============================================================
// MOCK RESPONSE
// ============================================================

fn successful_response(exchange: ExchangeId) -> MockResponse {
    let body = match exchange {
        ExchangeId::Okx => {
            r#"{
                "code": "0",
                "msg": "",
                "data": [{
                    "bids": [],
                    "asks": [],
                    "ts": "123456789"
                }]
            }"#
        }

        ExchangeId::Bitget => {
            r#"{
                "code": "00000",
                "msg": "success",
                "data": {
                    "bids": [],
                    "asks": []
                }
            }"#
        }

        ExchangeId::Bybit => {
            r#"{
                "retCode": 0,
                "retMsg": "OK",
                "result": {
                    "b": [],
                    "a": [],
                    "bids": [],
                    "asks": []
                }
            }"#
        }

        ExchangeId::Binance | ExchangeId::Gateio => {
            r#"{
                "bids": [],
                "asks": [],
                "data": []
            }"#
        }
    };

    MockResponse::ok(body)
}
// ============================================================
// HTTP REQUEST ASSERTIONS
// ============================================================

fn assert_native_request(case: &ProfileCase, request_line: &str, expected_path: &str) {
    assert!(
        request_line.starts_with(&format!("GET {expected_path}")),
        "{}: incorrect native endpoint: {request_line}",
        case.profile
    );

    let expected_symbol = format!("{}={}", case.symbol_parameter, case.symbol,);

    assert!(
        request_line.contains(&expected_symbol),
        "{}: missing native symbol '{expected_symbol}': {request_line}",
        case.profile
    );

    if let Some(category) = case.category_parameter {
        let expected = format!("category={category}");

        assert!(
            request_line.contains(&expected),
            "{}: missing native category '{expected}': {request_line}",
            case.profile
        );
    }
}

// ============================================================
// ALL PROFILES: SNAPSHOTS AND RECENT TRADES
// ============================================================

#[tokio::test]
async fn all_fifteen_profiles_and_alternate_settlements_execute_native_rest_operations() {
    for case in profiles() {
        let server = MockExchange::start(vec![
            successful_response(case.exchange),
            successful_response(case.exchange),
        ]);
        let base_url = if case.exchange == ExchangeId::Gateio {
            format!("{}/api/v4", server.base_url())
        } else {
            server.base_url().to_owned()
        };
        let configs = load_profile(case.profile, &base_url);

        // Synthetic deployment capacity for the loopback weighted request cases.
        let weights = std::collections::BTreeMap::from([(case.profile.to_owned(), (100_000, 60))]);
        let limiters = marketforge_engine::live::application::compile_limiters(
            &configs,
            "rest-loopback",
            &weights,
        )
        .unwrap();

        let service = build_service(&configs, &limiters, case.profile);

        let factory = RestFacadeFactory::new(&service);

        let native_type = instrument_type(&case);

        // ----------------------------------------------------
        // DEPTH SNAPSHOT
        // ----------------------------------------------------

        let depth = factory
            .create(&stream_request(
                &case,
                SourceChannel::Depth,
                native_type.clone(),
            ))
            .unwrap();

        assert!(
            depth.capabilities().supports_depth_snapshot(),
            "{}: missing snapshot capability",
            case.profile
        );

        let snapshot = depth
            .snapshot()
            .await
            .unwrap_or_else(|error| panic!("{}: snapshot failed: {error}", case.profile));

        assert_eq!(snapshot.status(), 200, "{}: snapshot status", case.profile);

        // ----------------------------------------------------
        // RECENT TRADES
        // ----------------------------------------------------

        let trades = factory
            .create(&stream_request(&case, SourceChannel::Trades, native_type))
            .unwrap();

        assert!(
            trades.capabilities().supports_recent_trades(),
            "{}: missing recent trades capability",
            case.profile
        );

        let recent = trades
            .recent_trades()
            .await
            .unwrap_or_else(|error| panic!("{}: recent trades failed: {error}", case.profile));

        assert_eq!(
            recent.status(),
            200,
            "{}: recent trades status",
            case.profile
        );

        // ----------------------------------------------------
        // NATIVE HTTP REQUESTS
        // ----------------------------------------------------

        let requests = server.requests();

        assert_eq!(
            requests.len(),
            2,
            "{}: expected snapshot + trades requests",
            case.profile
        );

        let prefix = if case.exchange == ExchangeId::Gateio {
            "/api/v4"
        } else {
            ""
        };
        assert_native_request(
            &case,
            &requests[0].request_line,
            &format!("{prefix}{}", case.snapshot_path),
        );
        assert_native_request(
            &case,
            &requests[1].request_line,
            &format!("{prefix}{}", case.trades_path),
        );

        // ----------------------------------------------------
        // SHARED SERVICE
        // ----------------------------------------------------

        assert!(
            std::ptr::eq(depth.service(), trades.service(),),
            "{}: handles do not share REST service",
            case.profile
        );

        println!("PASS {}: snapshot + recent trades", case.profile);
    }
}

#[tokio::test]
async fn invalid_native_metadata_never_reaches_http() {
    use super::support::load_profile_with;

    let server = MockExchange::start(vec![]);
    let case = profiles()
        .into_iter()
        .find(|c| c.profile == "bitget_linear")
        .unwrap();
    let source = stream_request(&case, SourceChannel::Depth, "perpetual".into());
    let configs = load_profile(case.profile, server.base_url());
    let limiters = build_limiters(&configs, case.profile);
    let service = build_service(&configs, &limiters, case.profile);
    let factory = RestFacadeFactory::new(&service);
    for (settlement, quote, message) in [
        (None, "USDT", "settlement_asset is required"),
        (Some("XYZ"), "XYZ", "unsupported settlement_asset"),
        (Some("USDT"), "USDC", "conflicts"),
    ] {
        let mut invalid = source.clone();
        invalid.settlement_asset = settlement.map(str::to_owned);
        invalid.quote_asset = Some(quote.into());
        let Err(error) = factory.create(&invalid) else {
            panic!("accepted invalid native metadata")
        };
        let reason = error.to_string();
        assert!(
            reason.contains(case.profile)
                && reason.contains(case.symbol)
                && reason.contains(message),
            "{reason}"
        );
    }

    for ambiguous in [false, true] {
        let configs = load_profile_with(case.profile, server.base_url(), |config| {
            let types = &mut config.market_mapping.as_mut().unwrap().native_types;
            if ambiguous {
                types.insert("duplicate".into(), types["USDT-FUTURES"].clone());
            } else {
                types.get_mut("USDT-FUTURES").unwrap().rest_category = None;
            }
        });
        let limiters = build_limiters(&configs, case.profile);
        let service = build_service(&configs, &limiters, case.profile);
        let handle = RestFacadeFactory::new(&service).create(&source);
        let reason = if ambiguous {
            let Err(error) = handle else {
                panic!("accepted ambiguous native metadata")
            };
            error.to_string()
        } else {
            handle.unwrap().snapshot().await.unwrap_err().to_string()
        };
        assert!(
            reason.contains(case.profile) && reason.contains(case.symbol),
            "{reason}"
        );
        assert!(
            reason.contains(if ambiguous {
                "ambiguous"
            } else {
                "native_rest_category"
            }),
            "{reason}"
        );
        assert!(
            limiters
                .manager()
                .snapshot()
                .budgets
                .iter()
                .all(|budget| budget.locally_used == 0)
        );
    }
    assert_eq!(server.request_count(), 0);
}
