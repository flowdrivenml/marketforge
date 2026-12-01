//! Quota ownership for the configured public exchange API families.
//!
//! See the Live quota ownership reference for the exchange contract evidence.

use std::time::Duration;

use crate::live::{
    config::{ExchangeConfig, ExchangeId},
    infrastructure::limiter::{BudgetId, BudgetScope, WindowQuota},
};

use super::{
    ResolvedRestBudget, RestBudgetBinding, RestLimiterBindings, RestQuotaGrouping,
    WebSocketBudgetBinding, WebSocketLimiterBindings,
};

pub fn rest_quota_bindings(
    exchange: &ExchangeConfig,
    scope: BudgetScope,
    verified_weight: Option<(u64, u64)>,
) -> Result<RestLimiterBindings, String> {
    let profile = exchange.profile();
    let service = match exchange.exchange.id {
        ExchangeId::Binance => match exchange.market().as_str() {
            "spot" => "binance_spot_rest",
            // Binance merged the FAPI and DAPI IP counters in June 2026.
            "linear" | "inverse" => "binance_futures_rest",
            _ => return Err(format!("{profile}: unsupported Binance REST quota family")),
        },
        ExchangeId::Bybit => "bybit_v5_rest",
        ExchangeId::Okx => "okx_v5_rest",
        ExchangeId::Bitget => "bitget_uta_v3_rest",
        ExchangeId::Gateio if exchange.market().as_str() == "spot" => "gateio_spot_rest",
        ExchangeId::Gateio => "gateio_futures_rest",
    };
    let binding = RestBudgetBinding::new(service, scope.clone());
    let rate = exchange.rest.rate_limiting.as_ref();
    let shared_weight = if rate.is_some_and(|rate| rate.strategy == "weighted_shared_pool") {
        let (capacity, seconds) = verified_weight.ok_or_else(|| {
            format!("{profile}: verified REST shared-weight capacity/window required")
        })?;
        Some(ResolvedRestBudget {
            id: BudgetId::new(exchange.exchange.id, service, "shared_weight", scope)
                .map_err(|e| e.to_string())?,
            quota: WindowQuota::new(capacity, Duration::from_secs(seconds))
                .map_err(|e| e.to_string())?,
        })
    } else {
        None
    };
    // An endpoint window is keyed on method and native path template.
    // Shared windows retain their named policy identity.
    let grouping = if rate.is_some_and(|rate| rate.strategy == "endpoint_window") {
        RestQuotaGrouping::PerEndpoint
    } else {
        RestQuotaGrouping::SharedPolicy
    };
    let endpoint_policies = exchange
        .rest
        .rate_limit_policies
        .keys()
        .map(|policy| (policy.clone(), binding.clone().with_grouping(grouping)))
        .collect();
    Ok(RestLimiterBindings {
        ip: rate
            .filter(|rate| rate.ip_max_requests.is_some())
            .map(|_| binding.clone()),
        global: rate
            .filter(|rate| rate.global_max_requests.is_some())
            .map(|_| binding),
        endpoint_policies,
        shared_weight,
    })
}

pub fn websocket_quota_bindings(
    exchange: &ExchangeConfig,
    scope: BudgetScope,
) -> WebSocketLimiterBindings {
    let service = match exchange.exchange.id {
        ExchangeId::Binance => format!("binance_{}_websocket", exchange.market().as_str()),
        ExchangeId::Bybit => "bybit_public_websocket".into(),
        ExchangeId::Okx => "okx_v5_websocket".into(),
        ExchangeId::Bitget => "bitget_uta_v3_websocket".into(),
        ExchangeId::Gateio => "gateio_public_websocket".into(),
    };
    // Bybit counts attempts across the domain, and active market-data
    // connections separately for each market on that domain.
    let connection_service = if exchange.exchange.id == ExchangeId::Bybit {
        format!("bybit_{}_websocket", exchange.market().as_str())
    } else {
        service.clone()
    };
    let binding = WebSocketBudgetBinding::new(service, scope);
    WebSocketLimiterBindings {
        connection_attempts: Some(binding.clone()),
        connection_attempts_per_second: Some(binding),
        connection_service: Some(connection_service),
    }
}
