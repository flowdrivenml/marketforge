#![cfg(feature = "live")]

use marketforge_engine::live::infrastructure::rest::RestRequestResolver;
use marketforge_engine::live::infrastructure::rest::{
    ExchangeRestBootstrap, RestClientConfig, RestFactoryFeedbackPolicy, RestRequest,
};
use marketforge_engine::live::{
    application::compile_limiters,
    config::ExchangeConfigStore,
    infrastructure::limiter::{
        BudgetId, RateLimitManagerError, RequestPriority,
        factory::{ExchangeLimiters, WeightParameters},
    },
};
use std::{collections::BTreeMap, path::PathBuf, time::Duration};

// ============================================================
// CONFIGURATION LOADING
// ============================================================

fn config_directory() -> PathBuf {
    crate::support::data(".config/live/exchanges")
}

fn load_configs() -> ExchangeConfigStore {
    ExchangeConfigStore::load_dir(config_directory()).expect("exchange configurations must load")
}

fn build_profiles(store: &ExchangeConfigStore, names: &[&str]) -> ExchangeLimiters {
    let configs = store
        .selected(&names.iter().map(|name| (*name).to_owned()).collect())
        .unwrap();
    // Numeric weights here are inputs for deterministic contract tests only.
    let weights = names
        .iter()
        .filter(|name| name.starts_with("binance_"))
        .map(|name| ((*name).to_owned(), (5000, 60)))
        .collect();
    compile_limiters(&configs, "primary", &weights).unwrap()
}

fn rest_operation(
    limiters: &ExchangeLimiters,
    profile: &str,
    endpoint: &str,
) -> marketforge_engine::live::infrastructure::limiter::RateLimitedOperation {
    let parameters = if profile.starts_with("binance_") && endpoint == "depth_snapshot" {
        WeightParameters::from([("limit".to_owned(), 100)])
    } else {
        WeightParameters::new()
    };

    limiters
        .profile(profile)
        .unwrap()
        .rest
        .operation(endpoint, &parameters, RequestPriority::Normal)
        .unwrap()
}

fn budget_for_rule<'a>(
    operation: &'a marketforge_engine::live::infrastructure::limiter::RateLimitedOperation,
    rule: &str,
) -> &'a BudgetId {
    &operation
        .charges
        .iter()
        .find(|charge| charge.budget.rule == rule)
        .unwrap_or_else(|| panic!("missing budget rule: {rule}"))
        .budget
}

// ============================================================
// TEST 1 — ALL EXCHANGE PROFILES LOAD
// ============================================================

#[test]
fn loads_all_15_exchange_profiles() {
    let store = load_configs();

    assert_eq!(store.len(), 15);

    println!("\nMARKETFORGE EXCHANGE PROFILES");

    for (name, config) in store.iter() {
        println!("{name:<20} REST endpoints: {}", config.rest.endpoints.len());
    }
}

// ============================================================
// TEST 2 — COMPLETE FACTORY INITIALIZATION
// ============================================================

#[test]
fn builds_all_15_exchange_limiters() {
    let store = load_configs();

    let names = store.names().collect::<Vec<_>>();

    let limiters = build_profiles(&store, &names);

    assert_eq!(limiters.profile_count(), 15);

    println!();
    println!("MARKETFORGE LIMITER FACTORY");
    println!("===========================");
    println!("Profiles:       {}", limiters.profile_count());
    println!("Shared budgets: {}", limiters.shared_budget_count());

    for (name, profile) in limiters.profiles() {
        println!(
            "{name:<20} REST budgets: {:<3} WS budgets: {}",
            profile.rest.policies.len(),
            profile.websocket.shared.policies.len(),
        );
    }
}

// ============================================================
// TEST 3 — BITGET UTA V3 REST SHARING
// ============================================================

#[test]
fn bitget_markets_share_rest_budgets() {
    let store = load_configs();

    let limiters = build_profiles(&store, &["bitget_spot", "bitget_linear", "bitget_inverse"]);

    // Three shared REST budgets:
    //
    // 1. Global REST/IP
    // 2. GET /api/v3/market/orderbook
    // 3. GET /api/v3/market/fills
    //
    // Plus the shared WS connection-attempt budget.
    assert_eq!(limiters.shared_budget_count(), 4);

    let spot = rest_operation(&limiters, "bitget_spot", "depth_snapshot");

    let linear = rest_operation(&limiters, "bitget_linear", "depth_snapshot");

    let inverse = rest_operation(&limiters, "bitget_inverse", "depth_snapshot");

    assert_eq!(spot.charges.len(), 2);

    // All three market categories consume exactly
    // the same global and order-book budgets.
    assert_eq!(spot.charges, linear.charges);
    assert_eq!(spot.charges, inverse.charges);

    let global = budget_for_rule(&spot, "rest_global_requests");

    let orderbook = budget_for_rule(&spot, "rest_endpoint:GET:/api/v3/market/orderbook");

    assert_ne!(global, orderbook);

    let fills = rest_operation(&limiters, "bitget_inverse", "recent_trades");

    // Fills share the same global budget.
    assert_eq!(global, budget_for_rule(&fills, "rest_global_requests",));

    // But use their own endpoint budget.
    assert_ne!(
        orderbook,
        budget_for_rule(&fills, "rest_endpoint:GET:/api/v3/market/fills",)
    );
}

// ============================================================
// TEST 4 — BITGET SHARED BUDGET ENFORCEMENT
// ============================================================

#[tokio::test]
async fn bitget_snapshot_quota_is_shared_across_markets() {
    let store = load_configs();

    let limiters = build_profiles(&store, &["bitget_spot", "bitget_linear", "bitget_inverse"]);

    let manager = limiters.manager();

    let profiles = ["bitget_spot", "bitget_linear", "bitget_inverse"];

    // The configured order-book quota is 20/s.
    //
    // Consume it using requests from all three
    // market profiles.
    for index in 0..20 {
        let profile = profiles[index % profiles.len()];

        let operation = rest_operation(&limiters, profile, "depth_snapshot");

        manager.acquire(&operation).await.unwrap();
    }

    // The 21st request must not be admitted
    // within this short timeout.
    let extra = rest_operation(&limiters, "bitget_inverse", "depth_snapshot");

    let result = manager
        .acquire_with_timeout(&extra, Duration::from_millis(10))
        .await;

    assert!(matches!(result, Err(RateLimitManagerError::Timeout)));

    assert_eq!(manager.pending_count(), 0);
    let global = budget_for_rule(&extra, "rest_global_requests");
    let global_usage = || {
        manager
            .snapshot()
            .budgets
            .into_iter()
            .find(|budget| &budget.id == global)
            .unwrap()
            .locally_used
    };
    assert_eq!(
        global_usage(),
        20,
        "rejected endpoint admission partially charged the global budget"
    );

    // The fills endpoint has independent capacity.
    //
    // The global budget still has room, so this
    // operation must be admitted immediately.
    let fills = rest_operation(&limiters, "bitget_spot", "recent_trades");

    manager.acquire(&fills).await.unwrap();
    assert_eq!(global_usage(), 21);
}

// ============================================================
// TEST 5 — BYBIT SHARED HTTP IP BUDGET
// ============================================================

#[test]
fn bybit_markets_share_http_ip_budget() {
    let store = load_configs();

    let limiters = build_profiles(&store, &["bybit_spot", "bybit_linear", "bybit_inverse"]);

    let spot = rest_operation(&limiters, "bybit_spot", "depth_snapshot");

    let linear = rest_operation(&limiters, "bybit_linear", "depth_snapshot");

    let inverse = rest_operation(&limiters, "bybit_inverse", "depth_snapshot");

    assert_eq!(spot.charges.len(), 1);

    assert_eq!(spot.charges, linear.charges);
    assert_eq!(spot.charges, inverse.charges);
}

// ============================================================
// TEST 6 — BINANCE SEPARATE API SERVICE BUDGETS
// ============================================================

#[test]
fn binance_spot_and_unified_futures_have_independent_weights() {
    let store = load_configs();

    let limiters = build_profiles(
        &store,
        &["binance_spot", "binance_linear", "binance_inverse"],
    );

    let spot = rest_operation(&limiters, "binance_spot", "depth_snapshot");

    let linear = rest_operation(&limiters, "binance_linear", "depth_snapshot");

    let inverse = rest_operation(&limiters, "binance_inverse", "depth_snapshot");

    let spot_budget = budget_for_rule(&spot, "shared_weight");

    let linear_budget = budget_for_rule(&linear, "shared_weight");

    let inverse_budget = budget_for_rule(&inverse, "shared_weight");

    assert_ne!(spot_budget, linear_budget);
    assert_ne!(spot_budget, inverse_budget);
    assert_eq!(linear_budget, inverse_budget);
    assert_eq!(linear_budget.service, "binance_futures_rest");
}

// ============================================================
// TEST 7 — OKX SHARED NATIVE ENDPOINT BUDGETS
// ============================================================

#[test]
fn okx_matching_endpoints_share_budgets() {
    let store = load_configs();

    let limiters = build_profiles(&store, &["okx_spot", "okx_linear", "okx_inverse"]);

    let spot = rest_operation(&limiters, "okx_spot", "depth_snapshot");

    let linear = rest_operation(&limiters, "okx_linear", "depth_snapshot");

    let inverse = rest_operation(&limiters, "okx_inverse", "depth_snapshot");

    assert_eq!(spot.charges, linear.charges);
    assert_eq!(spot.charges, inverse.charges);
}

// ============================================================
// TEST 8 — WEBSOCKET CONNECTION ATTEMPT SHARING
// ============================================================

#[test]
fn bitget_websocket_attempts_share_ip_budget() {
    let store = load_configs();

    let limiters = build_profiles(&store, &["bitget_spot", "bitget_linear", "bitget_inverse"]);

    let attempts = ["bitget_spot", "bitget_linear", "bitget_inverse"]
        .iter()
        .map(|name| {
            limiters
                .profile(name)
                .unwrap()
                .websocket
                .shared
                .connection_attempt_operation()
                .unwrap()
                .unwrap()
        })
        .collect::<Vec<_>>();

    assert_eq!(attempts[0].charges, attempts[1].charges);
    assert_eq!(attempts[0].charges, attempts[2].charges);
}

// ============================================================
// TEST 9 — PHYSICAL WEBSOCKET CONNECTION ISOLATION
// ============================================================

#[test]
fn websocket_connections_have_independent_message_budgets() {
    let store = load_configs();

    let limiters = build_profiles(&store, &["bitget_spot"]);

    let template = &limiters
        .profile("bitget_spot")
        .unwrap()
        .websocket
        .connection;

    let first = template.instantiate(1).unwrap();
    let second = template.instantiate(2).unwrap();

    let first_operation = first
        .outbound_message_operation(RequestPriority::Normal)
        .unwrap()
        .unwrap();

    let second_operation = second
        .outbound_message_operation(RequestPriority::Normal)
        .unwrap()
        .unwrap();

    assert_ne!(
        first_operation.charges[0].budget,
        second_operation.charges[0].budget,
    );

    // Separate physical connections have separate
    // outbound-message budgets.
    //
    // These are templates only; runtime registration
    // is implemented in the connection-management stage.
    assert_eq!(first.policies.len(), 2);
    assert_eq!(second.policies.len(), 2);
}

// ============================================================
// PRODUCTION REST BOOTSTRAP — ALL 15 REAL PROFILES
// ============================================================

#[test]
fn bootstraps_rest_for_all_real_exchange_profiles() {
    // ========================================================
    // LOAD ALL EXCHANGE CONFIGURATIONS
    // ========================================================

    let configs = load_configs();

    assert_eq!(configs.len(), 15, "expected 15 exchange configurations",);

    let profile_names = configs.names().collect::<Vec<_>>();

    // ========================================================
    // BUILD ONE SHARED LIMITER SUBSYSTEM
    // ========================================================

    // Reuse the existing test helper.
    //
    // It compiles REST and WebSocket limits for all
    // 15 profiles into one ExchangeLimiters instance.

    let limiters = build_profiles(&configs, &profile_names);

    assert_eq!(limiters.profile_count(), 15,);

    let budget_count = limiters.shared_budget_count();

    assert!(
        budget_count > 0,
        "no shared rate-limit budgets were registered",
    );

    // Keep a handle to the original manager.
    //
    // The REST bootstrap must reuse this manager,
    // not initialize another one.

    let original_manager = limiters.manager();

    assert_eq!(original_manager.budget_count(), budget_count,);

    // ========================================================
    // BUILD REST FEEDBACK POLICIES
    // ========================================================

    let feedback_policies = profile_names
        .iter()
        .map(|name| {
            let policy = RestFactoryFeedbackPolicy::for_profile(
                configs.get(name).unwrap(),
                &limiters.profile(name).unwrap().rest,
            )
            .unwrap();
            ((*name).to_owned(), policy)
        })
        .collect::<BTreeMap<_, _>>();

    assert_eq!(feedback_policies.len(), 15);
    for (name, policy) in &feedback_policies {
        assert_eq!(
            policy.usage_bindings.len(),
            usize::from(name.starts_with("binance_"))
        );
        for binding in &policy.usage_bindings {
            assert!(
                original_manager
                    .snapshot()
                    .budget(&binding.budget)
                    .is_some()
            );
            assert_eq!(binding.header, "x-mbx-used-weight-1m");
            assert_eq!(binding.window, Duration::from_secs(60));
        }
    }
    let weight = |name: &str| &feedback_policies[name].usage_bindings[0].budget;
    assert_eq!(weight("binance_linear"), weight("binance_inverse"));
    assert_ne!(weight("binance_spot"), weight("binance_inverse"));
    let incompatible = compile_limiters(
        &configs,
        "primary",
        &BTreeMap::from([
            ("binance_spot".into(), (5000, 30)),
            ("binance_linear".into(), (5000, 60)),
            ("binance_inverse".into(), (5000, 60)),
        ]),
    )
    .unwrap();
    let incompatible = RestFactoryFeedbackPolicy::for_profile(
        configs.get("binance_spot").unwrap(),
        &incompatible.profile("binance_spot").unwrap().rest,
    )
    .unwrap();
    assert!(incompatible.usage_bindings.is_empty());
    assert_eq!(incompatible.fallback_cooldown, Duration::from_secs(30));
    assert!(
        RestFactoryFeedbackPolicy::for_profile(
            configs.get("binance_spot").unwrap(),
            &limiters.profile("binance_inverse").unwrap().rest,
        )
        .is_err()
    );

    // ========================================================
    // BOOTSTRAP ONE REST SERVICE
    // ========================================================

    let service = ExchangeRestBootstrap::build(
        &configs,
        &limiters,
        feedback_policies,
        RestClientConfig {
            max_concurrent_requests: 32,
            max_response_bytes: 2 * 1024 * 1024,
        },
    )
    .unwrap_or_else(|error| panic!("15-profile REST bootstrap failed: {error}"));

    // ========================================================
    // VERIFY CONFIGURATION OWNERSHIP
    // ========================================================

    assert_eq!(service.configs().len(), 15,);

    for name in &profile_names {
        assert!(
            service.configs().contains(name),
            "REST service missing profile: {name}",
        );
    }

    // ========================================================
    // VERIFY ALL COMPILED REST ENDPOINTS
    // ========================================================

    let mut endpoint_count = 0usize;

    for name in &profile_names {
        let config = configs.get(name).unwrap();

        let compiled = limiters.profile(name).unwrap();

        for endpoint_name in config.rest.endpoints.keys() {
            assert!(
                compiled.rest.endpoint(endpoint_name).is_some(),
                "{name}: missing compiled REST endpoint \
                 '{endpoint_name}'",
            );

            endpoint_count += 1;
        }
    }

    assert_eq!(
        endpoint_count,
        super::rest::assert_endpoint_matrix(&configs),
        "unexpected REST endpoint count"
    );

    // ========================================================
    // VERIFY ALL APPLICATION RESPONSE DECLARATIONS
    // ========================================================

    let mut raw_count = 0usize;
    let mut envelope_count = 0usize;

    for name in &profile_names {
        let config = configs.get(name).unwrap();

        for (endpoint_name, endpoint) in &config.rest.endpoints {
            let application = endpoint.application_response.as_ref().unwrap_or_else(|| {
                panic!(
                    "{name}/{endpoint_name}: \
                         missing application response strategy"
                )
            });

            application.validate().unwrap_or_else(|error| {
                panic!(
                    "{name}/{endpoint_name}: \
                     invalid application response: {error}"
                )
            });

            use marketforge_engine::live::config::exchange::RestApplicationResponseStrategy;

            match application.strategy {
                RestApplicationResponseStrategy::Raw => {
                    raw_count += 1;
                }

                RestApplicationResponseStrategy::Envelope => {
                    envelope_count += 1;
                }
            }
        }
    }

    assert_eq!(
        raw_count + envelope_count,
        super::rest::assert_endpoint_matrix(&configs)
    );

    // ========================================================
    // VERIFY PUBLIC REQUEST RESOLUTION
    // ========================================================

    // This stage verifies the bootstrap itself.
    //
    // The separate live_rest_resolver_bulk test already
    // verifies native symbols, required parameters,
    // URL templates, and all 35 public requests.
    //
    // Here, verify that the service accepts the same
    // configuration store as the production resolver.

    let resolver = RestRequestResolver::new(service.configs());

    let request =
        RestRequest::new("bybit_spot", "recent_trades").with_parameter("symbol", "BTCUSDT");

    let resolved = resolver.resolve(&request).unwrap();

    assert!(resolved.url().starts_with("https://"),);

    assert_eq!(
        resolved.query().get("category").map(String::as_str),
        Some("spot"),
    );

    // ========================================================
    // VERIFY NO LIMITER STATE WAS REPLACED
    // ========================================================

    // Bootstrap should not register or consume any quota.
    //
    // The existing manager must retain the same budget
    // catalog and remain unused after initialization.

    assert_eq!(original_manager.budget_count(), budget_count,);

    assert_eq!(limiters.manager().budget_count(), budget_count,);

    let snapshot = original_manager.snapshot();

    assert_eq!(snapshot.budgets.len(), budget_count,);

    assert!(
        snapshot
            .budgets
            .iter()
            .all(|budget| budget.locally_used == 0),
        "bootstrap unexpectedly consumed quota",
    );

    // ========================================================
    // REPORT
    // ========================================================

    println!();
    println!("==============================================");
    println!("MARKETFORGE — 15-PROFILE REST BOOTSTRAP");
    println!("==============================================");
    println!("Exchange profiles:      {}", configs.len());
    println!("REST endpoints:         {endpoint_count}");
    println!("Raw responses:          {raw_count}");
    println!("Envelope responses:     {envelope_count}");
    println!("Shared budgets:         {budget_count}");
    println!("Production bootstrap:   PASS");
    println!("Request resolution:     PASS");
    println!("No network requests:    VERIFIED");
}

// ============================================================
// PRODUCTION REST SERVICE — FIRST REAL EXCHANGE REQUEST
// ============================================================

// ============================================================
// LIVE REST ACCEPTANCE — NATIVE TEST INSTRUMENTS
// ============================================================

// ============================================================
// PRODUCTION REST SERVICE — BULK LIVE ACCEPTANCE
// ============================================================

#[test]
fn gate_endpoint_budget_is_shared_across_futures_settlements() {
    let store = load_configs();
    let limiters = build_profiles(&store, &["gateio_spot", "gateio_linear", "gateio_inverse"]);
    let linear_book = rest_operation(&limiters, "gateio_linear", "depth_snapshot");
    let inverse_book = rest_operation(&limiters, "gateio_inverse", "depth_snapshot");
    assert_eq!(linear_book.charges, inverse_book.charges);
    assert_eq!(
        linear_book.charges[0].budget.rule,
        "rest_endpoint:GET:/futures/{settlement}/order_book"
    );
    let futures_trades = rest_operation(&limiters, "gateio_linear", "historical_trades");
    assert_ne!(futures_trades.charges, inverse_book.charges);
    let spot = rest_operation(&limiters, "gateio_spot", "depth_snapshot");
    assert_eq!(spot.charges.len(), 2);
    assert_eq!(
        budget_for_rule(&spot, "rest_global_requests").service,
        "gateio_spot_rest"
    );
}

#[test]
fn unified_binance_futures_reject_conflicting_operator_weights() {
    let store = load_configs()
        .selected(&["binance_linear".into(), "binance_inverse".into()].into())
        .unwrap();
    for inverse in [(4000, 60), (5000, 30)] {
        let error = compile_limiters(
            &store,
            "primary",
            &BTreeMap::from([
                ("binance_linear".into(), (5000, 60)),
                ("binance_inverse".into(), inverse),
            ]),
        )
        .unwrap_err();
        assert!(error.contains("REST budget conflict"), "{error}");
        assert!(error.contains("binance_futures_rest"), "{error}");
    }
}

#[test]
fn binance_default_and_explicit_rest_limits_charge_the_same_weight() {
    let store = load_configs();
    let names = ["binance_spot", "binance_linear", "binance_inverse"];
    let limiters = build_profiles(&store, &names);
    let resolver = RestRequestResolver::new(&store);
    for (profile, symbol) in names.into_iter().zip(["BTCUSDT", "BTCUSDT", "BTCUSD_PERP"]) {
        let request = RestRequest::new(profile, "depth_snapshot").with_parameter("symbol", symbol);
        let default = resolver.resolve(&request).unwrap();
        let limit = default.query()["limit"].clone();
        let explicit = resolver
            .resolve(&request.with_parameter("limit", limit))
            .unwrap();
        let operation =
            |resolved: &marketforge_engine::live::infrastructure::rest::ResolvedRestRequest| {
                let weights = resolved
                    .query()
                    .iter()
                    .filter_map(|(name, value)| Some((name.clone(), value.parse::<u64>().ok()?)))
                    .collect::<WeightParameters>();
                limiters
                    .profile(profile)
                    .unwrap()
                    .rest
                    .operation("depth_snapshot", &weights, RequestPriority::Normal)
                    .unwrap()
            };
        assert_eq!(
            operation(&default).charges,
            operation(&explicit).charges,
            "{profile}"
        );
    }
}

#[test]
fn rejects_conflicting_shared_active_capacity_at_preflight() {
    let temp = tempfile::tempdir().unwrap();
    let store = load_configs();
    for name in ["bitget_spot", "bitget_linear"] {
        let mut profile = store.get(name).unwrap().clone();
        if name == "bitget_linear" {
            profile
                .websocket
                .limits
                .as_mut()
                .unwrap()
                .max_connections_per_ip = Some(99);
        }
        std::fs::write(
            temp.path().join(format!("{name}.toml")),
            toml::to_string(&profile).unwrap(),
        )
        .unwrap();
    }
    let mismatched = ExchangeConfigStore::load_dir(temp.path()).unwrap();
    let error = compile_limiters(&mismatched, "primary", &BTreeMap::new()).unwrap_err();
    assert!(
        error.contains("conflicting active WebSocket capacity"),
        "{error}"
    );
}
