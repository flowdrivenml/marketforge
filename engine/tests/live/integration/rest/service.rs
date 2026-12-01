use marketforge_engine::live::infrastructure::{
    limiter::factory::{ExchangeLimiterFactory, LimiterProfileInput, WebSocketLimiterBindings},
    rest::ExchangeRestBootstrap,
};
use marketforge_engine::live::{
    config::ExchangeConfigStore,
    config::exchange::RestApplicationResponseConfig,
    infrastructure::rest::{
        ExchangeRestClientFactory, ExchangeRestService, RestFactoryFeedbackPolicy,
    },
};
use marketforge_engine::live::{
    config::exchange::ExchangeConfig,
    infrastructure::{
        backoff::BackoffConfig,
        limiter::{
            BudgetScope, RateLimitManager,
            factory::{RestBudgetBinding, RestLimiterBindings, RestLimiterCompiler},
        },
        rest::{
            ExchangeRestClient, RestClientConfig, RestClientFeedbackConfig, RestErrorKind,
            RestRequest, RestRequestResolver, RestRetryPolicy,
        },
    },
};
use std::{collections::BTreeMap, time::Duration};

// ============================================================
// MOCK HTTP RESPONSE
// ============================================================

use crate::http_server::{MockExchange, MockResponse};

// ============================================================
// TEST CONFIGURATION
// ============================================================

fn exchange_config(base_url: &str, capacity: u64) -> ExchangeConfig {
    let toml = format!(
        r#"
schema_version = 1

[exchange]
id = "binance"
market = "spot"
profile = "binance_spot"

[websocket]
url = "wss://example.invalid/ws"

[channels.trades]
enabled = true
format = "trades/binance_spot"

[rest]
base_url = "{base_url}"
authentication = "none"
request_timeout_seconds = 3

[rest.rate_limiting]
strategy = "ip_window"
ip_max_requests = {capacity}
ip_window_seconds = 60
http_throttled_status = 429
honor_retry_after = true

[rest.endpoints.depth_snapshot]
method = "GET"
path = "/api/v3/depth"
parameters = ["symbol", "limit"]
default_limit = 100
maximum_limit = 1000
authentication = "none"
"#
    );

    toml::from_str(&toml).unwrap()
}

// ============================================================
// TEST RUNTIME
// ============================================================

struct TestRuntime {
    config: ExchangeConfig,
    client: ExchangeRestClient,
    limiter: RateLimitManager,
}

impl TestRuntime {
    fn new(server: &MockExchange, capacity: u64, max_response_bytes: usize) -> Self {
        Self::with_config(
            exchange_config(server.base_url(), capacity),
            8,
            max_response_bytes,
        )
    }

    fn with_config(config: ExchangeConfig, concurrency: usize, max_response_bytes: usize) -> Self {
        Self::with_configs(config, None, concurrency, max_response_bytes)
    }

    fn with_configs(
        config: ExchangeConfig,
        other: Option<&ExchangeConfig>,
        concurrency: usize,
        max_response_bytes: usize,
    ) -> Self {
        let mut policies =
            marketforge_engine::live::infrastructure::limiter::RateLimitPolicySet::new();
        let mut profiles = BTreeMap::new();
        let mut feedback = BTreeMap::new();
        for exchange in std::iter::once(&config).chain(other) {
            let binding =
                RestBudgetBinding::new(exchange.profile(), BudgetScope::Egress("test".into()));
            let bindings = RestLimiterBindings {
                ip: Some(binding.clone()),
                global: Some(binding),
                ..Default::default()
            };
            let compiled = RestLimiterCompiler::compile(exchange, &bindings).unwrap();
            for (id, quota) in compiled.policies.iter() {
                policies.insert(id.clone(), *quota).unwrap();
            }
            profiles.insert(exchange.profile().to_owned(), compiled);
            feedback.insert(
                exchange.profile().to_owned(),
                RestClientFeedbackConfig {
                    rate_limiting: exchange.rest.rate_limiting.clone(),
                    usage_bindings: Vec::new(),
                    fallback_cooldown: Duration::from_millis(100),
                    application_rules: BTreeMap::new(),
                },
            );
        }
        let limiter = RateLimitManager::new(policies, 32).unwrap();

        let client = ExchangeRestClient::new(
            limiter.clone(),
            profiles,
            feedback,
            RestClientConfig {
                max_concurrent_requests: concurrency,
                max_response_bytes,
            },
        )
        .unwrap();

        Self {
            config,
            client,
            limiter,
        }
    }

    fn resolve(&self) -> marketforge_engine::live::infrastructure::rest::ResolvedRestRequest {
        let request =
            RestRequest::new("binance_spot", "depth_snapshot").with_parameter("symbol", "BTCUSDT");

        let endpoint = self.config.endpoint("depth_snapshot").unwrap();

        RestRequestResolver::resolve_endpoint(&self.config, endpoint, &request).unwrap()
    }
}

fn retry_policy(max_attempts: u32, overall_timeout: Duration) -> RestRetryPolicy {
    let backoff =
        BackoffConfig::new(Duration::from_millis(10), Duration::from_millis(100), false).unwrap();

    RestRetryPolicy::new(max_attempts, overall_timeout, backoff).unwrap()
}

// ============================================================
// SUCCESSFUL HTTP EXECUTION
// ============================================================

#[tokio::test]
async fn successful_get_returns_exchange_json() {
    let server = MockExchange::start(vec![MockResponse::ok(
        r#"{"lastUpdateId":123,"bids":[],"asks":[]}"#,
    )]);

    let runtime = TestRuntime::new(&server, 100, 1024 * 1024);

    let response = runtime
        .client
        .execute_once(&runtime.resolve())
        .await
        .unwrap();

    assert_eq!(response.status(), 200);
    assert_eq!(response.attempts(), 1);

    assert_eq!(response.body()["lastUpdateId"], 123,);

    let requests = server.requests();

    assert_eq!(requests.len(), 1);

    assert!(requests[0].request_line.starts_with("GET /api/v3/depth?"));

    assert!(requests[0].request_line.contains("symbol=BTCUSDT"));

    assert!(requests[0].request_line.contains("limit=100"));
}

// ============================================================
// PERMANENT HTTP ERRORS
// ============================================================

#[tokio::test]
async fn http_400_is_invalid_request() {
    let server = MockExchange::start(vec![MockResponse::error(
        400,
        r#"{"msg":"Invalid symbol"}"#,
    )]);

    let runtime = TestRuntime::new(&server, 100, 1024 * 1024);

    let error = runtime
        .client
        .execute_once(&runtime.resolve())
        .await
        .unwrap_err();

    assert_eq!(error.kind(), RestErrorKind::InvalidRequest,);

    assert_eq!(error.http_status(), Some(400));

    assert_eq!(server.request_count(), 1);
}

#[tokio::test]
async fn http_400_is_not_retried() {
    let server = MockExchange::start(vec![
        MockResponse::error(400, r#"{"msg":"Invalid request"}"#),
        MockResponse::ok(r#"{"unexpected":true}"#),
    ]);

    let runtime = TestRuntime::new(&server, 100, 1024 * 1024);

    let error = runtime
        .client
        .execute_with_retry(&runtime.resolve(), retry_policy(3, Duration::from_secs(2)))
        .await
        .unwrap_err();

    assert_eq!(error.kind(), RestErrorKind::InvalidRequest,);

    assert_eq!(error.attempts(), 1);
    assert_eq!(server.request_count(), 1);
}

// ============================================================
// AUTOMATIC RETRIES
// ============================================================

#[tokio::test]
async fn retries_two_server_errors_then_succeeds() {
    let server = MockExchange::start(vec![
        MockResponse::error(503, r#"{"msg":"Unavailable"}"#),
        MockResponse::error(503, r#"{"msg":"Unavailable"}"#),
        MockResponse::ok(r#"{"lastUpdateId":999}"#),
    ]);

    let runtime = TestRuntime::new(&server, 100, 1024 * 1024);

    let response = runtime
        .client
        .execute_with_retry(&runtime.resolve(), retry_policy(3, Duration::from_secs(2)))
        .await
        .unwrap();

    assert_eq!(response.attempts(), 3);
    assert_eq!(response.body()["lastUpdateId"], 999);
    assert_eq!(server.request_count(), 3);

    // Each HTTP attempt must consume rate-limit capacity.
    let snapshot = runtime.limiter.snapshot();

    assert_eq!(snapshot.budgets.len(), 1);
    assert_eq!(snapshot.budgets[0].locally_used, 3);
}

// ============================================================
// EXCHANGE COOLDOWN
// ============================================================

#[tokio::test]
async fn http_429_cooldown_blocks_retry() {
    let server = MockExchange::start(vec![
        MockResponse::throttled("1"),
        MockResponse::ok(r#"{"lastUpdateId":456}"#),
    ]);

    let runtime = TestRuntime::new(&server, 100, 1024 * 1024);

    let response = runtime
        .client
        .execute_with_retry(&runtime.resolve(), retry_policy(2, Duration::from_secs(3)))
        .await
        .unwrap();

    assert_eq!(response.attempts(), 2);
    assert_eq!(server.request_count(), 2);

    let requests = server.requests();

    let elapsed = requests[1]
        .received_at
        .duration_since(requests[0].received_at);

    // The retry's 10ms backoff is much shorter than
    // the exchange's 1-second cooldown.
    //
    // Therefore, this verifies that the shared limiter
    // actually blocked the second HTTP request.
    assert!(
        elapsed >= Duration::from_millis(900),
        "retry bypassed exchange cooldown: {elapsed:?}",
    );
}

// ============================================================
// INVALID JSON
// ============================================================

#[tokio::test]
async fn invalid_json_returns_invalid_response() {
    let server = MockExchange::start(vec![MockResponse::ok("not valid JSON")]);

    let runtime = TestRuntime::new(&server, 100, 1024 * 1024);

    let error = runtime
        .client
        .execute_once(&runtime.resolve())
        .await
        .unwrap_err();

    assert_eq!(error.kind(), RestErrorKind::InvalidResponse,);

    assert_eq!(server.request_count(), 1);
}

// ============================================================
// RESPONSE SIZE
// ============================================================

#[tokio::test]
async fn oversized_response_is_rejected() {
    let server = MockExchange::start(vec![MockResponse::ok(
        r#"{"data":"this response exceeds the configured limit"}"#,
    )]);

    let runtime = TestRuntime::new(&server, 100, 16);

    let error = runtime
        .client
        .execute_once(&runtime.resolve())
        .await
        .unwrap_err();

    assert_eq!(error.kind(), RestErrorKind::ResponseTooLarge,);

    assert_eq!(server.request_count(), 1);
}

// ============================================================
// SHARED RATE LIMITING
// ============================================================

#[tokio::test]
async fn exhausted_quota_prevents_second_http_request() {
    let server = MockExchange::start(vec![
        MockResponse::ok(r#"{"value":1}"#),
        MockResponse::ok(r#"{"value":2}"#),
    ]);

    // Only one request per 60 seconds.
    let runtime = TestRuntime::new(&server, 1, 1024 * 1024);

    let request = runtime.resolve();

    runtime.client.execute_once(&request).await.unwrap();

    let second = tokio::time::timeout(
        Duration::from_millis(100),
        runtime.client.execute_once(&request),
    )
    .await;

    assert!(second.is_err(), "second request bypassed shared quota",);

    assert_eq!(server.request_count(), 1);

    // Cancelling the waiting future should also remove
    // its pending admission request.
    assert_eq!(runtime.limiter.pending_count(), 0);
}

// ============================================================
// OVERALL RETRY DEADLINE
// ============================================================

#[tokio::test]
async fn overall_deadline_cancels_quota_wait() {
    let server = MockExchange::start(vec![
        MockResponse::ok(r#"{"value":1}"#),
        MockResponse::ok(r#"{"value":2}"#),
    ]);

    let runtime = TestRuntime::new(&server, 1, 1024 * 1024);

    let request = runtime.resolve();

    runtime.client.execute_once(&request).await.unwrap();

    let result = runtime
        .client
        .execute_with_retry(&request, retry_policy(3, Duration::from_millis(100)))
        .await;

    let error = result.unwrap_err();

    assert_eq!(error.kind(), RestErrorKind::Timeout,);

    // No additional HTTP request reached the server.
    assert_eq!(server.request_count(), 1);

    // Overall deadline cancellation must clean up
    // the rate limiter's pending request.
    assert_eq!(runtime.limiter.pending_count(), 0);
}

// ============================================================
// FACTORY + SERVICE END-TO-END INTEGRATION
// ============================================================

#[tokio::test]
async fn factory_service_executes_and_validates_application_responses() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    // ========================================================
    // LOCAL MOCK EXCHANGE
    // ========================================================

    let server = MockExchange::start(vec![
        MockResponse::ok(
            r#"{
                "retCode": 0,
                "retMsg": "OK",
                "result": {
                    "lastUpdateId": 123,
                    "bids": [],
                    "asks": []
                }
            }"#,
        ),
        MockResponse::ok(
            r#"{
                "retCode": 10001,
                "retMsg": "Invalid parameter",
                "result": {}
            }"#,
        ),
    ]);

    // ========================================================
    // EXCHANGE CONFIGURATION
    // ========================================================

    let mut config = exchange_config(server.base_url(), 100);

    // Configure an application envelope.
    //
    // We deliberately use Bybit-style response semantics
    // with our existing synthetic Binance profile.
    //
    // This verifies that behavior is driven by configuration,
    // not hardcoded exchange-specific logic.

    let application: RestApplicationResponseConfig = toml::from_str(
        r#"
strategy = "envelope"
code_field = "retCode"
success_codes = ["0"]
message_field = "retMsg"
data_field = "result"
"#,
    )
    .unwrap();

    config
        .rest
        .endpoints
        .get_mut("depth_snapshot")
        .unwrap()
        .application_response = Some(application);

    config.validate().unwrap();

    // ========================================================
    // BUILD CONFIGURATION STORE
    // ========================================================

    // ExchangeConfigStore::load_dir accepts a directory.
    //
    // Create a temporary directory containing exactly
    // one synthetic profile.

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    let directory = std::env::temp_dir().join(format!(
        "marketforge-rest-factory-{}-{unique}",
        std::process::id(),
    ));

    fs::create_dir_all(&directory).unwrap();

    let config_path = directory.join("binance_spot.toml");

    fs::write(&config_path, toml::to_string(&config).unwrap()).unwrap();

    let configs = ExchangeConfigStore::load_dir(&directory).unwrap();

    // The store has loaded the TOML into memory.
    // The temporary configuration directory is no
    // longer needed.
    fs::remove_dir_all(&directory).unwrap();

    // ========================================================
    // COMPILE REST RATE LIMITS
    // ========================================================

    let bindings = RestLimiterBindings {
        ip: Some(RestBudgetBinding::new(
            "spot_rest",
            BudgetScope::Egress("test".into()),
        )),
        ..Default::default()
    };

    let compiled = RestLimiterCompiler::compile(&config, &bindings).unwrap();

    // ========================================================
    // CREATE ONE SHARED LIMITER
    // ========================================================

    let limiter = RateLimitManager::new(compiled.policies.clone(), 32).unwrap();

    // Keep a clone so we can independently inspect
    // the same underlying limiter state.

    let observer = limiter.clone();

    // ========================================================
    // FACTORY INPUTS
    // ========================================================

    let compiled_profiles = BTreeMap::from([("binance_spot".to_string(), compiled)]);

    let rest_profiles = BTreeMap::from([("binance_spot".to_string(), config.rest.clone())]);

    let feedback_policy =
        RestFactoryFeedbackPolicy::new(Vec::new(), Duration::from_millis(100)).unwrap();

    let feedback_policies = BTreeMap::from([("binance_spot".to_string(), feedback_policy)]);

    // ========================================================
    // FACTORY CONSTRUCTION
    // ========================================================

    let client = ExchangeRestClientFactory::build(
        limiter,
        compiled_profiles,
        &rest_profiles,
        feedback_policies,
        RestClientConfig {
            max_concurrent_requests: 8,
            max_response_bytes: 1024 * 1024,
        },
    )
    .unwrap();

    // ========================================================
    // SERVICE CONSTRUCTION
    // ========================================================

    let service = ExchangeRestService::new(&configs, client);

    // ========================================================
    // REQUEST 1: APPLICATION SUCCESS
    // ========================================================

    let request =
        RestRequest::new("binance_spot", "depth_snapshot").with_parameter("symbol", "BTCUSDT");

    let response = service.execute(request).await.unwrap();

    assert_eq!(response.status(), 200);

    assert_eq!(response.body()["retCode"], 0,);

    assert_eq!(response.body()["result"]["lastUpdateId"], 123,);

    assert_eq!(server.request_count(), 1);

    // ========================================================
    // REQUEST 2: APPLICATION FAILURE WITH HTTP 200
    // ========================================================

    let request =
        RestRequest::new("binance_spot", "depth_snapshot").with_parameter("symbol", "BTCUSDT");

    let error = service.execute(request).await.unwrap_err();

    assert_eq!(error.kind(), RestErrorKind::HttpError,);

    assert_eq!(error.http_status(), Some(200),);

    assert_eq!(error.exchange_code(), Some("10001"),);

    assert_eq!(server.request_count(), 2);

    // ========================================================
    // VERIFY SHARED LIMITER
    // ========================================================

    let snapshot = observer.snapshot();

    assert_eq!(snapshot.budgets.len(), 1,);

    assert_eq!(snapshot.budgets[0].locally_used, 2,);

    // ========================================================
    // VERIFY ACTUAL HTTP REQUESTS
    // ========================================================

    for observed in server.requests() {
        assert!(observed.request_line.starts_with("GET /api/v3/depth?"),);

        assert!(observed.request_line.contains("symbol=BTCUSDT"),);

        assert!(observed.request_line.contains("limit=100"),);
    }

    println!();
    println!("==========================================");
    println!("MARKETFORGE REST FACTORY INTEGRATION");
    println!("==========================================");
    println!("Configuration store:      PASS");
    println!("REST limiter compilation: PASS");
    println!("REST client factory:      PASS");
    println!("REST service:             PASS");
    println!("Request resolution:       PASS");
    println!("HTTP execution:           PASS");
    println!("Application success:      PASS");
    println!("Application rejection:    PASS");
    println!("Shared limiter state:     PASS");
    println!("Requests executed:        {}", server.request_count());
}

// ============================================================
// FACTORY REJECTS MISSING APPLICATION CONFIGURATION
// ============================================================

#[test]
fn factory_rejects_missing_application_response() {
    let config = exchange_config("http://127.0.0.1:12345", 100);

    // The synthetic configuration intentionally lacks
    // application_response on depth_snapshot.

    let bindings = RestLimiterBindings {
        ip: Some(RestBudgetBinding::new(
            "spot_rest",
            BudgetScope::Egress("test".into()),
        )),
        ..Default::default()
    };

    let compiled = RestLimiterCompiler::compile(&config, &bindings).unwrap();

    let limiter = RateLimitManager::new(compiled.policies.clone(), 32).unwrap();

    let compiled_profiles = BTreeMap::from([("binance_spot".to_string(), compiled)]);

    let rest_profiles = BTreeMap::from([("binance_spot".to_string(), config.rest.clone())]);

    let feedback_policies = BTreeMap::from([(
        "binance_spot".to_string(),
        RestFactoryFeedbackPolicy::new(Vec::new(), Duration::from_millis(100)).unwrap(),
    )]);

    let result = ExchangeRestClientFactory::build(
        limiter,
        compiled_profiles,
        &rest_profiles,
        feedback_policies,
        RestClientConfig {
            max_concurrent_requests: 8,
            max_response_bytes: 1024 * 1024,
        },
    );

    let error = match result {
        Ok(_) => panic!("factory accepted an endpoint without application_response"),
        Err(error) => error,
    };

    assert!(error.contains("missing application_response"), "{error}");
}

// ============================================================
// FACTORY REJECTS MISSING FEEDBACK POLICY
// ============================================================

#[test]
fn factory_rejects_missing_feedback_policy() {
    let mut config = exchange_config("http://127.0.0.1:12345", 100);

    let application: RestApplicationResponseConfig = toml::from_str(
        r#"
strategy = "raw"
"#,
    )
    .unwrap();

    config
        .rest
        .endpoints
        .get_mut("depth_snapshot")
        .unwrap()
        .application_response = Some(application);

    let bindings = RestLimiterBindings {
        ip: Some(RestBudgetBinding::new(
            "spot_rest",
            BudgetScope::Egress("test".into()),
        )),
        ..Default::default()
    };

    let compiled = RestLimiterCompiler::compile(&config, &bindings).unwrap();

    let limiter = RateLimitManager::new(compiled.policies.clone(), 32).unwrap();

    let compiled_profiles = BTreeMap::from([("binance_spot".to_string(), compiled)]);

    let rest_profiles = BTreeMap::from([("binance_spot".to_string(), config.rest.clone())]);

    // Deliberately omit the feedback policy.
    let feedback_policies = BTreeMap::new();

    let result = ExchangeRestClientFactory::build(
        limiter,
        compiled_profiles,
        &rest_profiles,
        feedback_policies,
        RestClientConfig {
            max_concurrent_requests: 8,
            max_response_bytes: 1024 * 1024,
        },
    );

    let error = match result {
        Ok(_) => panic!("factory accepted a profile without feedback configuration"),
        Err(error) => error,
    };

    assert!(error.contains("missing REST feedback policy"), "{error}");
}

// ============================================================
// FACTORY-CONSTRUCTED TEST CLIENT
// ============================================================

fn factory_test_client(
    server: &MockExchange,
    capacity: u64,
) -> (ExchangeConfig, ExchangeRestClient, RateLimitManager) {
    let mut config = exchange_config(server.base_url(), capacity);

    // Explicitly declare a raw application response.
    //
    // These tests exercise HTTP retry and throttling,
    // rather than application-envelope parsing.
    let application: RestApplicationResponseConfig = toml::from_str(
        r#"
strategy = "raw"
"#,
    )
    .unwrap();

    config
        .rest
        .endpoints
        .get_mut("depth_snapshot")
        .unwrap()
        .application_response = Some(application);

    config.validate().unwrap();

    // ========================================================
    // COMPILE EXISTING REST LIMITER
    // ========================================================

    let bindings = RestLimiterBindings {
        ip: Some(RestBudgetBinding::new(
            "spot_rest",
            BudgetScope::Egress("test".into()),
        )),
        ..Default::default()
    };

    let compiled = RestLimiterCompiler::compile(&config, &bindings).unwrap();

    let limiter = RateLimitManager::new(compiled.policies.clone(), 32).unwrap();

    let observer = limiter.clone();

    // ========================================================
    // CONSTRUCT FACTORY INPUTS
    // ========================================================

    let compiled_profiles = BTreeMap::from([("binance_spot".to_string(), compiled)]);

    let rest_profiles = BTreeMap::from([("binance_spot".to_string(), config.rest.clone())]);

    let feedback_policies = BTreeMap::from([(
        "binance_spot".to_string(),
        RestFactoryFeedbackPolicy::new(Vec::new(), Duration::from_millis(100)).unwrap(),
    )]);

    // ========================================================
    // CONSTRUCT THROUGH ACTUAL FACTORY
    // ========================================================

    let client = ExchangeRestClientFactory::build(
        limiter,
        compiled_profiles,
        &rest_profiles,
        feedback_policies,
        RestClientConfig {
            max_concurrent_requests: 8,
            max_response_bytes: 1024 * 1024,
        },
    )
    .unwrap();

    (config, client, observer)
}

// ============================================================
// FACTORY CLIENT — AUTOMATIC RETRIES
// ============================================================

#[tokio::test]
async fn factory_client_retries_transient_http_errors() {
    let server = MockExchange::start(vec![
        MockResponse::error(503, r#"{"msg":"Temporarily unavailable"}"#),
        MockResponse::error(503, r#"{"msg":"Temporarily unavailable"}"#),
        MockResponse::ok(r#"{"lastUpdateId":999,"bids":[],"asks":[]}"#),
    ]);

    let (config, client, limiter) = factory_test_client(&server, 100);

    // ========================================================
    // RESOLVE REQUEST
    // ========================================================

    let request =
        RestRequest::new("binance_spot", "depth_snapshot").with_parameter("symbol", "BTCUSDT");

    let endpoint = config.endpoint("depth_snapshot").unwrap();

    let resolved = RestRequestResolver::resolve_endpoint(&config, endpoint, &request).unwrap();

    // ========================================================
    // EXECUTE WITH RETRIES
    // ========================================================

    let response = client
        .execute_with_retry(&resolved, retry_policy(3, Duration::from_secs(3)))
        .await
        .unwrap();

    // ========================================================
    // VERIFY RESPONSE
    // ========================================================

    assert_eq!(response.status(), 200);

    assert_eq!(response.attempts(), 3);

    assert_eq!(response.body()["lastUpdateId"], 999,);

    // Exactly three HTTP requests were sent.
    assert_eq!(server.request_count(), 3);

    // ========================================================
    // VERIFY SHARED LIMITER ACCOUNTING
    // ========================================================

    let snapshot = limiter.snapshot();

    assert_eq!(snapshot.budgets.len(), 1);

    assert_eq!(snapshot.budgets[0].locally_used, 3,);

    println!(
        "PASS: factory client retried 503 twice, \
         succeeded on attempt 3, and charged quota \
         for all 3 attempts"
    );
}

// ============================================================
// FACTORY CLIENT — EXCHANGE COOLDOWN
// ============================================================

#[tokio::test]
async fn factory_client_enforces_http_429_cooldown() {
    let server = MockExchange::start(vec![
        MockResponse::throttled("1"),
        MockResponse::ok(r#"{"lastUpdateId":456,"bids":[],"asks":[]}"#),
    ]);

    let (config, client, limiter) = factory_test_client(&server, 100);

    // ========================================================
    // RESOLVE REQUEST
    // ========================================================

    let request =
        RestRequest::new("binance_spot", "depth_snapshot").with_parameter("symbol", "BTCUSDT");

    let endpoint = config.endpoint("depth_snapshot").unwrap();

    let resolved = RestRequestResolver::resolve_endpoint(&config, endpoint, &request).unwrap();

    // ========================================================
    // EXECUTE THROUGH FACTORY CLIENT
    // ========================================================

    let response = client
        .execute_with_retry(&resolved, retry_policy(2, Duration::from_secs(4)))
        .await
        .unwrap();

    assert_eq!(response.status(), 200);

    assert_eq!(response.attempts(), 2);

    assert_eq!(response.body()["lastUpdateId"], 456,);

    assert_eq!(server.request_count(), 2);

    // ========================================================
    // VERIFY OBSERVED REQUEST TIMING
    // ========================================================

    let requests = server.requests();

    let elapsed = requests[1]
        .received_at
        .duration_since(requests[0].received_at);

    // The configured retry backoff is only 10 ms.
    //
    // The server requested a 1-second cooldown.
    //
    // Therefore, the limiter must delay the second
    // request substantially beyond the retry backoff.

    assert!(
        elapsed >= Duration::from_millis(900),
        "factory client bypassed exchange cooldown: \
         {elapsed:?}",
    );

    // ========================================================
    // VERIFY SHARED QUOTA ACCOUNTING
    // ========================================================

    let snapshot = limiter.snapshot();

    assert_eq!(snapshot.budgets.len(), 1);

    assert_eq!(snapshot.budgets[0].locally_used, 2,);

    println!(
        "PASS: factory client respected HTTP 429 \
         cooldown ({elapsed:?})"
    );
}
// ============================================================
// PRODUCTION BOOTSTRAP — SHARED LIMITER INTEGRATION
// ============================================================

#[tokio::test]
async fn production_bootstrap_reuses_shared_limiter() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    // ========================================================
    // MOCK EXCHANGE
    // ========================================================

    let server = MockExchange::start(vec![MockResponse::ok(
        r#"{
                "lastUpdateId": 123456,
                "bids": [],
                "asks": []
            }"#,
    )]);

    // ========================================================
    // VALIDATED CONFIGURATION
    // ========================================================

    let mut config = exchange_config(server.base_url(), 100);

    // Explicitly configure a raw JSON response.
    let application: RestApplicationResponseConfig = toml::from_str(
        r#"
strategy = "raw"
"#,
    )
    .unwrap();

    config
        .rest
        .endpoints
        .get_mut("depth_snapshot")
        .unwrap()
        .application_response = Some(application);

    config.validate().unwrap();

    // ========================================================
    // LOAD THROUGH EXCHANGE CONFIG STORE
    // ========================================================

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    let directory = std::env::temp_dir().join(format!(
        "marketforge-rest-bootstrap-{}-{unique}",
        std::process::id(),
    ));

    fs::create_dir_all(&directory).unwrap();

    let path = directory.join("binance_spot.toml");

    fs::write(&path, toml::to_string(&config).unwrap()).unwrap();

    let configs = ExchangeConfigStore::load_dir(&directory).unwrap();

    fs::remove_dir_all(&directory).unwrap();

    // Use the configuration owned by the store.
    //
    // Do not compile quotas from the original mutable
    // configuration variable.
    let exchange = configs.get("binance_spot").unwrap();

    // ========================================================
    // REST LIMITER BINDINGS
    // ========================================================

    let rest_bindings = RestLimiterBindings {
        ip: Some(RestBudgetBinding::new(
            "spot_rest",
            BudgetScope::Egress("bootstrap_test".into()),
        )),
        ..Default::default()
    };

    // This synthetic profile has no WebSocket quota
    // declarations requiring external bindings.
    let websocket_bindings = WebSocketLimiterBindings::default();

    // ========================================================
    // COMPILE THROUGH PRODUCTION LIMITER FACTORY
    // ========================================================

    let inputs = [LimiterProfileInput::new(
        exchange,
        &rest_bindings,
        &websocket_bindings,
    )];

    let limiters = ExchangeLimiterFactory::build(&inputs, 32).unwrap();

    assert_eq!(limiters.profile_count(), 1);

    assert_eq!(limiters.shared_budget_count(), 1);

    // This handle shares the same underlying limiter
    // state used by every transport.
    let observer = limiters.manager();

    // ========================================================
    // REST FEEDBACK POLICY
    // ========================================================

    let feedback_policies = BTreeMap::from([(
        "binance_spot".to_string(),
        RestFactoryFeedbackPolicy::new(Vec::new(), Duration::from_millis(100)).unwrap(),
    )]);

    // ========================================================
    // PRODUCTION REST BOOTSTRAP
    // ========================================================

    let service = ExchangeRestBootstrap::build(
        &configs,
        &limiters,
        feedback_policies,
        RestClientConfig {
            max_concurrent_requests: 8,
            max_response_bytes: 1024 * 1024,
        },
    )
    .unwrap();

    // ========================================================
    // EXECUTE THROUGH PUBLIC REST SERVICE
    // ========================================================

    let response = service
        .execute(
            RestRequest::new("binance_spot", "depth_snapshot").with_parameter("symbol", "BTCUSDT"),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), 200);

    assert_eq!(response.body()["lastUpdateId"], 123456,);

    assert_eq!(response.attempts(), 1);

    // ========================================================
    // VERIFY REQUEST REACHED MOCK SERVER
    // ========================================================

    assert_eq!(server.request_count(), 1);

    let requests = server.requests();

    assert!(requests[0].request_line.starts_with("GET /api/v3/depth?"),);

    assert!(requests[0].request_line.contains("symbol=BTCUSDT"),);

    assert!(requests[0].request_line.contains("limit=100"),);

    // ========================================================
    // VERIFY SHARED RATE-LIMIT STATE
    // ========================================================

    let snapshot = observer.snapshot();

    assert_eq!(snapshot.budgets.len(), 1);

    assert_eq!(snapshot.budgets[0].locally_used, 1,);

    // The manager retrieved again from ExchangeLimiters
    // must observe the exact same consumed capacity.
    let second_snapshot = limiters.manager().snapshot();

    assert_eq!(second_snapshot.budgets[0].locally_used, 1,);

    // ========================================================
    // REPORT
    // ========================================================

    println!();
    println!("==========================================");
    println!("MARKETFORGE PRODUCTION REST BOOTSTRAP");
    println!("==========================================");
    println!("Configuration store:       PASS");
    println!("ExchangeLimiterFactory:    PASS");
    println!("Shared RateLimitManager:   PASS");
    println!("ExchangeRestBootstrap:     PASS");
    println!("ExchangeRestService:       PASS");
    println!("HTTP execution:            PASS");
    println!("Shared quota accounting:   PASS");
    println!("Requests executed:         {}", server.request_count());
}

async fn wait_until(predicate: impl Fn() -> bool) {
    tokio::time::timeout(Duration::from_secs(2), async {
        while !predicate() {
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    })
    .await
    .expect("condition did not become observable");
}

#[tokio::test]
async fn saturated_http_dispatch_waits_without_charging_until_the_permit_is_released() {
    let (held, first_gate) = MockResponse::gated("{}");
    let (next, second_gate) = MockResponse::gated("{}");
    let server = MockExchange::start(vec![held, next]);
    let mut config = exchange_config(server.base_url(), 3);
    config
        .rest
        .rate_limiting
        .as_mut()
        .unwrap()
        .ip_window_seconds = Some(1);
    config.rest.request_timeout_seconds = Some(5);
    let runtime = TestRuntime::with_config(config, 1, 1024);
    let request = runtime.resolve();
    let usage = || runtime.limiter.snapshot().budgets[0].locally_used;

    let first = tokio::spawn({
        let client = runtime.client.clone();
        let request = request.clone();
        async move { client.execute_once(&request).await }
    });
    wait_until(|| server.request_count() == 1).await;
    assert_eq!(usage(), 1);

    let mut second = Box::pin(runtime.client.execute_once(&request));
    assert!(futures_util::poll!(second.as_mut()).is_pending());
    assert_eq!(runtime.limiter.pending_count(), 1);
    assert_eq!(usage(), 1);

    let mut cancelled = Box::pin(runtime.client.execute_once(&request));
    assert!(futures_util::poll!(cancelled.as_mut()).is_pending());
    assert_eq!(runtime.limiter.pending_count(), 2);
    drop(cancelled);
    assert_eq!(runtime.limiter.pending_count(), 1);
    assert_eq!(usage(), 1, "cancelled pending request spent quota");

    wait_until(|| usage() == 0).await;
    assert_eq!(runtime.limiter.pending_count(), 1);
    assert_eq!(server.request_count(), 1);
    first_gate.release();
    first.await.unwrap().unwrap();

    tokio::select! {
        result = &mut second => panic!("second response finished before release: {result:?}"),
        _ = wait_until(|| server.request_count() == 2) => {}
    }
    assert_eq!(runtime.limiter.pending_count(), 0);
    assert_eq!(
        usage(),
        1,
        "fresh charge must be active at loopback arrival"
    );
    second_gate.release();
    second.await.unwrap();
    assert_eq!(runtime.limiter.pending_count(), 0);
    assert_eq!(server.request_count(), 2);
}

#[tokio::test]
async fn retry_exhaustion_charges_each_attempt_and_releases_http_permits() {
    let server = MockExchange::start(vec![
        MockResponse::error(503, "{}"),
        MockResponse::error(503, "{}"),
        MockResponse::ok("{}"),
    ]);
    let runtime = TestRuntime::with_config(exchange_config(server.base_url(), 3), 1, 1024);
    let request = runtime.resolve();
    let error = runtime
        .client
        .execute_with_retry(&request, retry_policy(2, Duration::from_secs(2)))
        .await
        .unwrap_err();
    assert_eq!(error.attempts(), 2);
    assert_eq!(error.http_status(), Some(503));
    assert_eq!(runtime.limiter.snapshot().budgets[0].locally_used, 2);
    assert_eq!(server.request_count(), 2);
    runtime.client.execute_once(&request).await.unwrap();
    assert_eq!(runtime.limiter.snapshot().budgets[0].locally_used, 3);
}

#[tokio::test]
async fn dropping_a_retry_in_backoff_prevents_another_attempt() {
    let server = MockExchange::start(vec![MockResponse::error(503, "{}"), MockResponse::ok("{}")]);
    let runtime = TestRuntime::with_config(exchange_config(server.base_url(), 2), 1, 1024);
    let request = runtime.resolve();
    let policy = RestRetryPolicy::new(
        2,
        Duration::from_secs(2),
        BackoffConfig::new(Duration::from_secs(1), Duration::from_secs(1), false).unwrap(),
    )
    .unwrap();
    let mut retry = Box::pin(runtime.client.execute_with_retry(&request, policy));

    // Let the server finish the first attempt, then execute a second caller on
    // the only permit to prove the first retry has yielded local HTTP ownership.
    tokio::select! {
        result = &mut retry => panic!("retry terminated early: {result:?}"),
        _ = async {
            wait_until(|| server.request_count() == 1).await;
            runtime.client.execute_once(&request).await.unwrap();
        } => {}
    }
    drop(retry);
    assert_eq!(runtime.limiter.pending_count(), 0);
    assert_eq!(runtime.limiter.snapshot().budgets[0].locally_used, 2);
    assert_eq!(server.request_count(), 2);
}

#[tokio::test]
async fn configured_restriction_response_is_never_retried() {
    let server = MockExchange::start(vec![MockResponse::error(403, "{}")]);
    let mut config = exchange_config(server.base_url(), 30);
    config
        .rest
        .rate_limiting
        .as_mut()
        .unwrap()
        .http_banned_status = Some(403);
    let runtime = TestRuntime::with_config(config, 1, 1024);
    let error = runtime
        .client
        .execute_with_retry(&runtime.resolve(), retry_policy(3, Duration::from_secs(2)))
        .await
        .unwrap_err();
    assert_eq!(error.kind(), RestErrorKind::RateLimited);
    assert_eq!(error.http_status(), Some(403));
    assert_eq!(error.attempts(), 1);
    assert_eq!(server.request_count(), 1);
}

#[tokio::test]
async fn early_throttle_survives_interrupted_body_and_overall_deadline() {
    use marketforge_engine::live::infrastructure::limiter::ThrottleKind;
    use tokio::io::AsyncWriteExt;

    for hold_body in [false, true] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (release, hold) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            read_test_request(&mut stream).await;
            stream.write_all(b"HTTP/1.1 429 Too Many Requests\r\nContent-Length: 10\r\nRetry-After: 60\r\nConnection: close\r\n\r\n{").await.unwrap();
            if hold_body {
                let _ = hold.await;
            }
        });

        let runtime = TestRuntime::with_config(exchange_config(&url, 30), 1, 1024);
        let request = runtime.resolve();
        let error = if hold_body {
            runtime
                .client
                .execute_with_retry(&request, retry_policy(2, Duration::from_millis(250)))
                .await
        } else {
            runtime.client.execute_once(&request).await
        }
        .unwrap_err();
        assert_eq!(error.throttle_kind(), Some(ThrottleKind::RateLimited));
        assert_eq!(error.http_status(), Some(429));
        assert_eq!(error.retry_after(), Some(Duration::from_secs(60)));
        assert_eq!(runtime.limiter.snapshot().active_cooldowns, 1);
        assert_eq!(runtime.limiter.pending_count(), 0);
        let _ = release.send(());
        server.await.unwrap();
    }
}

async fn read_test_request(stream: &mut tokio::net::TcpStream) {
    use tokio::io::AsyncReadExt;
    let mut request = Vec::new();
    while !request.ends_with(b"\r\n\r\n") {
        request.push(stream.read_u8().await.unwrap());
        assert!(request.len() < 8192);
    }
    assert!(request.starts_with(b"GET /api/v3/depth?"));
}

#[tokio::test]
async fn incrementally_oversized_body_releases_the_only_http_permit() {
    use tokio::io::AsyncWriteExt;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        for body in [
            &b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n8\r\naaaaaaaa\r\n9\r\nbbbbbbbbb\r\n0\r\n\r\n"[..],
            &b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{}"[..],
        ] {
            let (mut stream, _) = listener.accept().await.unwrap();
            read_test_request(&mut stream).await;
            stream.write_all(body).await.unwrap();
        }
    });
    let runtime = TestRuntime::with_config(exchange_config(&url, 2), 1, 16);
    let request = runtime.resolve();
    let error = runtime.client.execute_once(&request).await.unwrap_err();
    assert_eq!(error.kind(), RestErrorKind::ResponseTooLarge);
    assert_eq!(error.http_status(), Some(200));
    assert_eq!(
        runtime
            .client
            .execute_once(&request)
            .await
            .unwrap()
            .status(),
        200
    );
    server.await.unwrap();
}

#[tokio::test]
async fn cancelling_or_timing_out_a_partial_body_releases_http_ownership() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    for cancel in [true, false] {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (partial, observed) = tokio::sync::oneshot::channel();
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            read_test_request(&mut stream).await;
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{")
                .await
                .unwrap();
            partial.send(()).unwrap();
            let _ = tokio::time::timeout(Duration::from_secs(2), stream.read_u8())
                .await
                .expect("cancelled or timed-out socket still open");
            let (mut stream, _) = listener.accept().await.unwrap();
            read_test_request(&mut stream).await;
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
                .await
                .unwrap();
        });

        let mut config = exchange_config(&url, 2);
        config.rest.request_timeout_seconds = Some(1);
        let runtime = TestRuntime::with_config(config, 1, 16);
        let request = runtime.resolve();
        let mut attempt = Box::pin(runtime.client.execute_once(&request));
        tokio::select! {
            seen = observed => seen.unwrap(),
            result = &mut attempt => panic!("request ended before the partial response: {result:?}"),
        }
        if !cancel {
            let error = attempt.as_mut().await.unwrap_err();
            assert_eq!(error.kind(), RestErrorKind::Timeout);
            assert_eq!(error.http_status(), Some(200));
        }
        drop(attempt);
        assert_eq!(runtime.limiter.pending_count(), 0);
        assert_eq!(
            runtime
                .client
                .execute_once(&request)
                .await
                .unwrap()
                .status(),
            200
        );
        assert_eq!(runtime.limiter.snapshot().budgets[0].locally_used, 2);
        server.await.unwrap();
    }
}

#[tokio::test]
async fn eligible_exchange_proceeds_while_another_retry_waits_for_quota() {
    use marketforge_engine::live::config::exchange::ExchangeId;

    let first = MockExchange::start(vec![MockResponse::error(503, "{}")]);
    let second = MockExchange::start(vec![MockResponse::ok("{}")]);
    let mut independent = exchange_config(second.base_url(), 1);
    independent.exchange.id = ExchangeId::Bybit;
    independent.exchange.profile = "bybit_spot".into();
    let runtime = TestRuntime::with_configs(
        exchange_config(first.base_url(), 1),
        Some(&independent),
        1,
        1024,
    );
    let request = runtime.resolve();
    let mut retry = Box::pin(
        runtime
            .client
            .execute_with_retry(&request, retry_policy(2, Duration::from_secs(2))),
    );
    let other = RestRequestResolver::resolve_endpoint(
        &independent,
        independent.endpoint("depth_snapshot").unwrap(),
        &RestRequest::new("bybit_spot", "depth_snapshot").with_parameter("symbol", "BTCUSDT"),
    )
    .unwrap();

    tokio::select! {
        result = &mut retry => panic!("rate-limited retry resolved early: {result:?}"),
        response = async {
            wait_until(|| runtime.limiter.pending_count() == 1).await;
            runtime.client.execute_once(&other).await.unwrap()
        } => assert_eq!(response.status(), 200),
    }
    assert_eq!(runtime.limiter.pending_count(), 1);
    drop(retry);
    assert_eq!(runtime.limiter.pending_count(), 0);
    assert_eq!(first.request_count(), 1);
    assert_eq!(second.request_count(), 1);
}

fn resolve_test_request(
    exchange: &ExchangeConfig,
    priority: marketforge_engine::live::infrastructure::limiter::RequestPriority,
) -> marketforge_engine::live::infrastructure::rest::ResolvedRestRequest {
    RestRequestResolver::resolve_endpoint(
        exchange,
        exchange.endpoint("depth_snapshot").unwrap(),
        &RestRequest::new(exchange.profile(), "depth_snapshot")
            .with_parameter("symbol", "BTCUSDT")
            .with_priority(priority),
    )
    .unwrap()
}

#[tokio::test]
async fn multiple_exhausted_binance_waiters_leave_the_http_permit_free_for_okx() {
    use marketforge_engine::live::{
        config::exchange::ExchangeId, infrastructure::limiter::RequestPriority,
    };
    let binance = MockExchange::start(vec![MockResponse::ok("{}")]);
    let okx = MockExchange::start(vec![MockResponse::ok("{}")]);
    let mut independent = exchange_config(okx.base_url(), 1);
    independent.exchange.id = ExchangeId::Okx;
    independent.exchange.profile = "okx_spot".into();
    let runtime = TestRuntime::with_configs(
        exchange_config(binance.base_url(), 1),
        Some(&independent),
        1,
        1024,
    );
    let request = resolve_test_request(&runtime.config, RequestPriority::High);
    runtime.client.execute_once(&request).await.unwrap();
    let mut waiters = Vec::new();
    for _ in 0..3 {
        let mut waiting = Box::pin(runtime.client.execute_once(&request));
        assert!(futures_util::poll!(waiting.as_mut()).is_pending());
        waiters.push(waiting);
    }
    assert_eq!(runtime.limiter.pending_count(), 3);
    let eligible = resolve_test_request(&independent, RequestPriority::Normal);
    let response = tokio::time::timeout(
        Duration::from_secs(2),
        runtime.client.execute_once(&eligible),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(binance.request_count(), 1);
    assert_eq!(okx.request_count(), 1);
    assert_eq!(runtime.limiter.pending_count(), 3);
    drop(waiters);
    assert_eq!(runtime.limiter.pending_count(), 0);
}

#[tokio::test]
async fn attempt_deadline_removes_waiters_for_either_resource() {
    use marketforge_engine::live::{
        config::exchange::ExchangeId, infrastructure::limiter::RequestPriority,
    };
    let (held, release) = MockResponse::gated("{}");
    let first = MockExchange::start(vec![held]);
    let second = MockExchange::start(vec![MockResponse::ok("{}")]);
    let mut quick = exchange_config(second.base_url(), 1);
    quick.exchange.id = ExchangeId::Okx;
    quick.exchange.profile = "okx_spot".into();
    quick.rest.request_timeout_seconds = Some(1);
    let runtime =
        TestRuntime::with_configs(exchange_config(first.base_url(), 1), Some(&quick), 1, 1024);
    let request = runtime.resolve();
    let first_call = tokio::spawn({
        let client = runtime.client.clone();
        async move { client.execute_once(&request).await }
    });
    wait_until(|| first.request_count() == 1).await;

    let eligible = resolve_test_request(&quick, RequestPriority::Normal);
    let overall = runtime
        .client
        .execute_with_retry(&eligible, retry_policy(2, Duration::from_millis(100)))
        .await
        .unwrap_err();
    assert_eq!(overall.kind(), RestErrorKind::Timeout);
    assert!(
        overall
            .to_string()
            .contains("overall REST retry deadline exceeded")
    );
    assert_eq!(runtime.limiter.pending_count(), 0);

    let error = runtime
        .client
        .execute_once_inner(&eligible)
        .await
        .unwrap_err();
    assert_eq!(error.kind(), RestErrorKind::Timeout);
    assert_eq!(runtime.limiter.pending_count(), 0);
    assert_eq!(second.request_count(), 0);
    let snapshot = runtime.limiter.snapshot();
    assert_eq!(
        snapshot
            .budgets
            .iter()
            .find(|budget| budget.id.exchange == ExchangeId::Okx)
            .unwrap()
            .locally_used,
        0
    );

    release.release();
    first_call.await.unwrap().unwrap();
    runtime.client.execute_once(&eligible).await.unwrap();

    let error = runtime.client.execute_once(&eligible).await.unwrap_err();
    assert_eq!(error.kind(), RestErrorKind::Timeout);
    assert_eq!(runtime.limiter.pending_count(), 0);
    assert_eq!(second.request_count(), 1);
}

#[tokio::test]
async fn transport_and_invalid_responses_release_execution_capacity() {
    use tokio::io::AsyncWriteExt;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        for message in [
            &b""[..],
            &b"HTTP/1.1 400 Bad Request\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}"[..],
            &b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nx!"[..],
            &b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}"[..],
        ] {
            let (mut stream, _) = listener.accept().await.unwrap();
            read_test_request(&mut stream).await;
            stream.write_all(message).await.unwrap();
        }
    });
    let runtime = TestRuntime::with_config(exchange_config(&url, 4), 1, 1024);
    let request = runtime.resolve();
    let network = runtime.client.execute_once(&request).await.unwrap_err();
    assert_eq!(network.kind(), RestErrorKind::Network);
    let rejection = runtime.client.execute_once(&request).await.unwrap_err();
    assert_eq!(rejection.http_status(), Some(400));
    let malformed = runtime.client.execute_once(&request).await.unwrap_err();
    assert_eq!(malformed.kind(), RestErrorKind::InvalidResponse);
    assert_eq!(
        runtime
            .client
            .execute_once(&request)
            .await
            .unwrap()
            .status(),
        200
    );
    assert_eq!(runtime.limiter.snapshot().budgets[0].locally_used, 4);
    assert_eq!(runtime.limiter.pending_count(), 0);
    tokio::time::timeout(Duration::from_secs(2), server)
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn saturated_dispatch_stress_preserves_two_slots_and_atomic_charges() {
    use marketforge_engine::live::{
        config::exchange::ExchangeId, infrastructure::limiter::RequestPriority,
    };
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use tokio::{
        io::AsyncWriteExt,
        sync::{mpsc, oneshot},
        task::JoinSet,
    };

    tokio::time::timeout(Duration::from_secs(9), async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (arrivals, mut observed) = mpsc::channel(8);
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));
        let server = tokio::spawn({
            let (active, peak) = (active.clone(), peak.clone());
            async move {
                let mut connections = JoinSet::new();
                for _ in 0..8 {
                    let (mut stream, _) = listener.accept().await.unwrap();
                    let (active, peak, arrivals) = (active.clone(), peak.clone(), arrivals.clone());
                    connections.spawn(async move {
                        read_test_request(&mut stream).await;
                        let current = active.fetch_add(1, Ordering::SeqCst) + 1;
                        peak.fetch_max(current, Ordering::SeqCst);
                        let (release, hold) = oneshot::channel();
                        arrivals.send(release).await.unwrap();
                        hold.await.unwrap();
                        // The server has completed its work when it releases the response.
                        active.fetch_sub(1, Ordering::SeqCst);
                        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}").await.unwrap();
                    });
                }
                while let Some(done) = connections.join_next().await { done.unwrap(); }
            }
        });

        let mut binance = exchange_config(&url, 3);
        binance.rest.request_timeout_seconds = Some(8);
        let quota = binance.rest.rate_limiting.as_mut().unwrap();
        quota.ip_window_seconds = Some(1);
        quota.global_max_requests = Some(3);
        quota.global_window_seconds = Some(1);
        let mut okx = exchange_config(&url, 3);
        okx.exchange.id = ExchangeId::Okx;
        okx.exchange.profile = "okx_spot".into();
        okx.rest.request_timeout_seconds = Some(8);
        okx.rest.rate_limiting.as_mut().unwrap().ip_window_seconds = Some(2);
        let runtime = TestRuntime::with_configs(binance, Some(&okx), 2, 1024);
        let spawn = |config, priority| {
            let client = runtime.client.clone();
            let request = resolve_test_request(config, priority);
            tokio::spawn(async move { client.execute_once(&request).await })
        };
        let holders = [spawn(&runtime.config, RequestPriority::Normal), spawn(&okx, RequestPriority::Normal)];
        let held = [observed.recv().await.unwrap(), observed.recv().await.unwrap()];
        assert_eq!(active.load(Ordering::SeqCst), 2);

        let mut waiters = Vec::new();
        for priority in [RequestPriority::Low, RequestPriority::High, RequestPriority::Normal, RequestPriority::High] {
            waiters.push(spawn(&runtime.config, priority));
            waiters.push(spawn(&okx, priority));
        }
        wait_until(|| runtime.limiter.pending_count() == 8).await;
        assert_eq!(runtime.limiter.snapshot().budgets.iter().map(|b| b.locally_used).sum::<u64>(), 3);
        for cancelled in waiters.drain(..2) {
            cancelled.abort();
            assert!(cancelled.await.unwrap_err().is_cancelled());
        }
        assert_eq!(runtime.limiter.pending_count(), 6);

        while runtime.limiter.snapshot().budgets.iter().any(|budget| budget.locally_used != 0) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(runtime.limiter.pending_count(), 6);
        assert!(observed.try_recv().is_err());
        for release in held { release.send(()).unwrap(); }
        for holder in holders { holder.await.unwrap().unwrap(); }

        for remaining in [4, 2, 0] {
            let releases = [observed.recv().await.unwrap(), observed.recv().await.unwrap()];
            assert_eq!(runtime.limiter.pending_count(), remaining);
            assert_eq!(active.load(Ordering::SeqCst), 2);
            let snapshot = runtime.limiter.snapshot();
            let binance_usage: Vec<_> = snapshot.budgets.iter()
                .filter(|budget| budget.id.exchange == ExchangeId::Binance)
                .map(|budget| budget.locally_used)
                .collect();
            assert_eq!(binance_usage.len(), 2);
            assert_eq!(binance_usage[0], binance_usage[1], "partial charge");
            assert!(snapshot.budgets.iter().any(|budget| budget.locally_used > 0));
            for release in releases { release.send(()).unwrap(); }
        }

        for waiter in waiters { assert_eq!(waiter.await.unwrap().unwrap().status(), 200); }
        server.await.unwrap();
        assert_eq!(peak.load(Ordering::SeqCst), 2);
        assert_eq!(active.load(Ordering::SeqCst), 0);
        assert_eq!(runtime.limiter.pending_count(), 0);
    }).await.expect("dispatch stress exceeded its bound");
}
