use crate::Declaration;
use marketforge_http::{Cause, Client, Config};
use serde_json::json;

/// Bind the standard trust store and resolve the selected HTTP/1.1 client settings.
pub fn http(settings: Config) -> Result<(Declaration, Client), Cause> {
    let client = Client::new(settings.clone())?;
    // Exhaustive patterns force every new parameter to be reviewed for export.
    let Config {
        connect_timeout,
        request_timeout,
        reuse_for,
        max_response_bytes,
        max_request_bytes,
    } = settings;
    let declaration = Declaration {
        implementation: "marketforge-http",
        version: "1",
        contract: "http.transport",
        revision: "1",
        requirements: &["B02.1", "B02.2"],
        representation: "http1.1_bytes",
        constraints: &[
            "Tokio I/O and timers",
            "one active request",
            "positive byte limits and representable nonzero durations",
        ],
        configuration: json!({
            "trust":"webpki",
            "connect_timeout":connect_timeout,
            "request_timeout":request_timeout,
            "reuse_for":reuse_for,
            "max_response_bytes":max_response_bytes,
            "max_request_bytes":max_request_bytes,
        }),
        capabilities: json!({"same_origin_reuse":reuse_for.is_some()}),
    };
    Ok((declaration, client))
}
