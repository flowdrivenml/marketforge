use crate::live::{
    config::exchange::ResolvedNativeMarket,
    infrastructure::rest::{
        ExchangeRestResponse, ExchangeRestService, RestError, RestRequest, RestRetryPolicy,
    },
    stream::request::CreateSourceStreamRequest,
};

use super::StreamRestCapabilities;

// ============================================================
// STREAM REST HANDLE
// ============================================================

/// Immutable REST access context bound to one source stream.
///
/// Multiple handles may borrow the same ExchangeRestService.
///
/// All HTTP requests will therefore use the existing shared
/// transport, rate limiter, and configuration.
pub struct StreamRestHandle<'service, 'config> {
    service: &'service ExchangeRestService<'config>,

    profile: String,

    request: CreateSourceStreamRequest,

    capabilities: StreamRestCapabilities,
    pub(super) native_market: ResolvedNativeMarket<'config>,
    retry_policy: Option<RestRetryPolicy>,
}

impl<'service, 'config> StreamRestHandle<'service, 'config> {
    // ========================================================
    // CONSTRUCTION
    // ========================================================

    pub(super) fn new(
        service: &'service ExchangeRestService<'config>,
        profile: String,
        request: CreateSourceStreamRequest,
        capabilities: StreamRestCapabilities,
        native_market: ResolvedNativeMarket<'config>,
        retry_policy: Option<RestRetryPolicy>,
    ) -> Self {
        Self {
            service,
            profile,
            request,
            capabilities,
            native_market,
            retry_policy,
        }
    }

    pub(super) async fn execute(
        &self,
        request: RestRequest,
    ) -> Result<ExchangeRestResponse, RestError> {
        match self.retry_policy {
            Some(policy) => self.service.execute_with_retry(request, policy).await,
            None => self.service.execute(request).await,
        }
    }

    // ========================================================
    // IDENTITY
    // ========================================================

    pub fn profile(&self) -> &str {
        &self.profile
    }

    pub fn symbol(&self) -> &str {
        &self.request.symbol
    }

    pub fn instrument_id(&self) -> i64 {
        self.request.instrument_id
    }

    pub fn stream_request(&self) -> &CreateSourceStreamRequest {
        &self.request
    }

    // ========================================================
    // CAPABILITIES
    // ========================================================

    pub fn capabilities(&self) -> &StreamRestCapabilities {
        &self.capabilities
    }

    // ========================================================
    // SHARED SERVICE
    // ========================================================

    pub fn service(&self) -> &ExchangeRestService<'config> {
        self.service
    }
}
