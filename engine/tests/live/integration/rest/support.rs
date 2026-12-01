use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use marketforge_engine::live::{
    application::compile_limiters,
    config::{ExchangeConfigStore, exchange::ExchangeConfig},
    infrastructure::{
        limiter::factory::ExchangeLimiters,
        rest::{
            ExchangeRestBootstrap, ExchangeRestService, RestClientConfig, RestFactoryFeedbackPolicy,
        },
    },
};

pub fn load_profile(profile: &str, mock_base_url: &str) -> ExchangeConfigStore {
    load_profile_with(profile, mock_base_url, |_| {})
}

pub fn load_profile_with(
    profile: &str,
    mock_base_url: &str,
    configure: impl FnOnce(&mut ExchangeConfig),
) -> ExchangeConfigStore {
    let source = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../data/.config/live/exchanges"
    ))
    .join(format!("{profile}.toml"));

    let mut config =
        ExchangeConfig::load(&source).unwrap_or_else(|error| panic!("{profile}: {error}"));

    config.rest.base_url = mock_base_url.to_owned();
    configure(&mut config);
    config.validate().expect("invalid redirected configuration");

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    static NEXT_DIRECTORY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let sequence = NEXT_DIRECTORY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "marketforge-rest-profile-{}-{unique}-{sequence}",
        std::process::id()
    ));

    fs::create_dir_all(&directory).unwrap();

    let destination = directory.join(format!("{profile}.toml"));

    fs::write(&destination, toml::to_string(&config).unwrap()).unwrap();

    let loaded = ExchangeConfigStore::load_dir(&directory);

    fs::remove_dir_all(&directory).unwrap();

    loaded.expect("failed to load redirected profile")
}

pub fn build_limiters(configs: &ExchangeConfigStore, profile: &str) -> ExchangeLimiters {
    let mut weights = BTreeMap::new();
    if profile.starts_with("binance_") {
        weights.insert(profile.to_owned(), (100_000, 60));
    }
    compile_limiters(
        configs,
        &format!("rest_facade_integration_{profile}"),
        &weights,
    )
    .unwrap_or_else(|error| panic!("{profile}: limiter compilation failed: {error}"))
}

pub fn build_service<'a>(
    configs: &'a ExchangeConfigStore,
    limiters: &ExchangeLimiters,
    profile: &str,
) -> ExchangeRestService<'a> {
    let feedback = BTreeMap::from([(
        profile.to_owned(),
        RestFactoryFeedbackPolicy::for_profile(
            configs.get(profile).unwrap(),
            &limiters.profile(profile).unwrap().rest,
        )
        .unwrap(),
    )]);

    ExchangeRestBootstrap::build(
        configs,
        limiters,
        feedback,
        RestClientConfig {
            max_concurrent_requests: 8,
            max_response_bytes: 1024 * 1024,
        },
    )
    .expect("failed to bootstrap real-profile REST service")
}
