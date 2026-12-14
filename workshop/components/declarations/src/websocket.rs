use crate::Declaration;
use marketforge_websocket::{Config, Error};
use serde_json::json;

/// Validate an instance before connecting. Private trust material stays local.
pub fn websocket(settings: &Config) -> Result<Declaration, Error> {
    settings.validate()?;
    let Config {
        nodelay,
        roots,
        connect_timeout,
        handshake_timeout,
        read_timeout,
        write_timeout,
        close_timeout,
        max_frame_bytes,
        max_message_bytes,
        max_write_bytes,
        max_read_ahead,
    } = settings;
    if roots.roots != Config::default().roots.roots {
        return Err(Error::Configuration(
            "metadata requires the default trust store",
        ));
    }
    Ok(Declaration {
        implementation: "marketforge-websocket",
        version: "1",
        contract: "websocket.transport",
        revision: "1",
        requirements: &["B01.1", "B01.2", "B01.3"],
        representation: "tungstenite_message",
        constraints: &[
            "Tokio I/O and timers",
            "one connection owner",
            "positive representable deadlines and capacities",
            "write capacity above framing and control reserve",
        ],
        configuration: json!({
            "nodelay":nodelay,
            "trust":"webpki",
            "connect_timeout":connect_timeout,
            "handshake_timeout":handshake_timeout,
            "read_timeout":read_timeout,
            "write_timeout":write_timeout,
            "close_timeout":close_timeout,
            "max_frame_bytes":max_frame_bytes,
            "max_message_bytes":max_message_bytes,
            "max_write_bytes":max_write_bytes,
            "max_read_ahead":max_read_ahead,
        }),
        capabilities: json!({"single_frame_payload_limit":max_frame_bytes.min(max_message_bytes)}),
    })
}
