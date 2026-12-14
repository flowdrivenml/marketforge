//! Development-only projections of validated component settings.
//! Rebuild declarations from typed inputs before trusting exported metadata.
use serde::Serialize;
use serde_json::Value;

/// One contract of an implementation at one resolved configuration.
/// These declared properties do not encode conformance or measurement results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Declaration {
    /// Stable implementation identity independent of instance settings.
    pub implementation: &'static str,
    /// Implementation declaration version, independent of immutable source provenance.
    pub version: &'static str,
    pub contract: &'static str,
    /// Revision of the contract, independent of the SDK package version.
    pub revision: &'static str,
    pub requirements: &'static [&'static str],
    /// Structural choices fixed by the concrete implementation.
    pub representation: &'static str,
    pub constraints: &'static [&'static str],
    /// Resolved initialization and operational values, including defaults.
    pub configuration: Value,
    /// Properties conditional on this exact configuration.
    pub capabilities: Value,
}

impl Declaration {
    /// Compare external metadata against a freshly constructed declaration.
    /// Additional claims (including promotion or measurement fields) are rejected.
    pub fn matches_export(&self, candidate: &Value) -> bool {
        serde_json::to_value(self).is_ok_and(|value| &value == candidate)
    }
}
