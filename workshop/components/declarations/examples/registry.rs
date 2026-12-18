//! Explicit, development-only discovery from freshly validated B07 bindings.
#[path = "registry/depth.rs"]
mod depth;
#[path = "registry/financial.rs"]
mod financial;
#[path = "registry/trades.rs"]
pub mod trades;
use marketforge_declarations::{Declaration, decimal, feed, fixed, http, ticks, websocket};
use marketforge_exchanges::Catalog;
use marketforge_numerical::{Decimal, Domain};
use serde_json::{Value, json};

fn export(
    mut binding: Declaration,
    family: &str,
    constructor: &str,
    execution: &str,
    parameters: &Value,
    defaults: &Value,
) -> Value {
    // Split only at export. Keep the existing B07 serialized contract intact.
    let configuration = binding.configuration.take();
    let capabilities = binding.capabilities.take();
    let mut definition = json!(binding);
    if let Value::Object(object) = &mut definition {
        object.remove("configuration");
        object.remove("capabilities");
    }
    definition["family"] = json!(family);
    definition["constructor"] = json!(constructor);
    definition["execution"] = json!(execution);
    definition["parameters"] = parameters.clone();
    definition["defaults"] = defaults.clone();
    json!({
        "declaration": definition,
        "configuration": configuration,
        "capabilities": capabilities,
        "compiler": {"os": std::env::consts::OS, "arch": std::env::consts::ARCH},
    })
}

fn main() -> Result<(), String> {
    let mut rows = vec![];
    let domains = json!(["signed", "non_negative"]);
    for domain in [Domain::Signed, Domain::NonNegative] {
        for scale in 0..=28 {
            let (d, _) = fixed(scale, domain).map_err(|e| e.to_string())?;
            rows.push(export(
                d,
                "numerical",
                "fixed",
                "stateless",
                &json!({"scale":{"min":0,"max":28},"domain":domains}),
                &json!({}),
            ));
        }
        rows.push(export(
            decimal(domain).0,
            "numerical",
            "decimal",
            "stateless",
            &json!({"domain":domains}),
            &json!({}),
        ));
        let (d, _) = ticks(Some(Decimal::new(1, 2)), domain).map_err(|e| e.to_string())?;
        rows.push(export(
            d,
            "numerical",
            "ticks",
            "stateless",
            &json!({"domain":domains,"quantum":"positive_decimal"}),
            &json!({}),
        ));
    }
    let ws = websocket(&Default::default()).map_err(|e| e.to_string())?;
    let defaults = ws.configuration.clone();
    rows.push(export(
        ws,
        "websocket",
        "websocket",
        "tokio_io_time",
        &json!({"settings":"marketforge_websocket::Config"}),
        &defaults,
    ));
    let (client, _) = http(Default::default()).map_err(|e| format!("{e:?}"))?;
    let defaults = client.configuration.clone();
    rows.push(export(
        client,
        "http",
        "http",
        "tokio_io_time",
        &json!({"settings":"marketforge_http::Config"}),
        &defaults,
    ));
    let catalog = Catalog::load().map_err(|e| format!("{e:?}"))?;
    for profile in catalog.profiles() {
        for variant in &profile.feeds {
            let endpoint = profile
                .endpoints
                .iter()
                .find(|e| e.id == variant.endpoint_id)
                .ok_or("Missing feed endpoint")?;
            let (d, _) = feed(
                &catalog,
                profile.exchange,
                profile.market,
                variant.name,
                endpoint.data,
                variant.depth,
                variant.interval_ms,
            )
            .map_err(|e| format!("{e:?}"))?;
            rows.push(export(
                d,
                "exchanges",
                "feed",
                "catalog",
                &json!({"key":["exchange","market","name","data","depth","interval_ms"]}),
                &json!({}),
            ));
        }
    }
    if std::env::args().nth(1).as_deref() == Some("--trades") {
        rows.extend(trades::bindings().map_err(|e| e.to_string())?);
    }
    if std::env::args().nth(1).as_deref() == Some("--depth") {
        rows.push(depth::binding().map_err(|e| e.to_string())?);
    }
    if std::env::args().nth(1).as_deref() == Some("--financial") {
        rows.extend(financial::bindings()?);
    }
    println!("{}", Value::Array(rows));
    Ok(())
}
