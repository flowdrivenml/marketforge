//! Signed scoped operations. The caller owns response interpretation.
use std::{fmt, time::Duration};

use chrono::{DateTime, SecondsFormat};
use http::{HeaderValue, Request};
use marketforge_http::{Cause, Config};
use marketforge_sdk::{Transmission, http::HttpTransport};
use tokio::time::Instant;

use super::{Budget, Clock, Credentials, Environment, Error, Failure, Scope, reserve};

/// Queries are already encoded and have no leading '?'. JSON is validated
/// without re-serialization. Only sealed requests can select an order route.
pub enum Probe<'a> {
    #[cfg(feature = "orders")]
    Order(&'a crate::orders::Prepared<'a>),
    Balance(&'a str),
    /// OKX read-only position simulation.
    PositionGraph(&'a [u8]),
    #[cfg(test)]
    LocalPost(&'a [u8]),
}

pub struct Reply<'a> {
    pub scope: Scope<'a>,
    pub request_id: u64,
    pub status: u16,
    pub remaining: Option<u32>,
    pub body: Vec<u8>,
}

impl fmt::Debug for Reply<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reply")
            .field("status", &self.status)
            .finish_non_exhaustive()
    }
}

pub struct Client<'a> {
    scope: Scope<'a>,
    transport: marketforge_http::Client,
    sequence: u64,
    submitted: bool,
    #[cfg(test)]
    peer: Option<std::net::SocketAddr>,
    #[cfg(test)]
    observed: Option<tokio::sync::oneshot::Sender<Instant>>,
}

impl<'a> Client<'a> {
    pub fn new(scope: Scope<'a>) -> Result<Self, Error> {
        let config = Config {
            connect_timeout: Duration::from_secs(2),
            request_timeout: Duration::from_secs(4),
            reuse_for: None,
            ..Config::default()
        };
        Ok(Self {
            scope,
            transport: marketforge_http::Client::new(config).map_err(|_| Error::InvalidRequest)?,
            sequence: 0,
            submitted: false,
            #[cfg(test)]
            peer: None,
            #[cfg(test)]
            observed: None,
        })
    }

    fn origin(&self) -> String {
        #[cfg(test)]
        {
            let peer = self.peer.expect("loopback peer required");
            assert!(peer.ip().is_loopback());
            format!("http://{peer}")
        }
        #[cfg(not(test))]
        super::rest_origin(self.scope.environment).to_owned()
    }

    fn request(&self, path: &str, method: &str) -> http::request::Builder {
        let mut builder = Request::builder()
            .method(method)
            .uri(format!("{}{path}", self.origin()));
        match self.scope.environment {
            Environment::OkxDemo => {
                builder = builder.header("x-simulated-trading", "1");
            }
            Environment::BybitDemo | Environment::BybitTestnet => {}
        }
        builder
    }

    /// One public time probe, no automatic retries or retained fallback clock.
    pub async fn synchronize(&mut self, budget: &mut Budget) -> Result<Clock, Error> {
        let env = self.scope.environment;
        let path = match env {
            Environment::OkxDemo => "/api/v5/public/time",
            Environment::BybitDemo | Environment::BybitTestnet => "/v5/market/time",
        };
        let request = self
            .request(path, "GET")
            .body(Vec::new())
            .map_err(|_| Error::InvalidRequest)?;
        self.submitted = false;
        reserve(&mut budget.rest, Duration::from_secs(1))?;
        let sent = Instant::now();
        let reply = self.exchange(budget, request).await.map_err(|e| e.cause)?;
        let received = Instant::now();
        if reply.status != 200 {
            return Err(Error::Clock);
        }
        let raw: serde_json::Value =
            serde_json::from_slice(&reply.body).map_err(|_| Error::Clock)?;
        let ms = match env {
            Environment::OkxDemo => {
                if raw["code"] != "0"
                    || ["retCode", "retExtInfo", "time", "header", "result"]
                        .iter()
                        .any(|k| raw.get(k).is_some())
                {
                    return Err(Error::Clock);
                }
                raw["data"][0]["ts"].as_str().and_then(|s| s.parse().ok())
            }
            Environment::BybitDemo | Environment::BybitTestnet => {
                if raw["retCode"] != 0
                    || ["code", "data", "inTime", "outTime"]
                        .iter()
                        .any(|k| raw.get(k).is_some())
                {
                    return Err(Error::Clock);
                }
                raw["time"].as_u64()
            }
        }
        .ok_or(Error::Clock)?;
        Clock::from_sample(env, sent, received, ms)
    }

    /// A successful call only establishes receipt of an HTTP response.
    /// Keep the exact transport facts and the per-action interpretation together.
    #[cfg(feature = "orders")]
    pub async fn order(
        &mut self,
        budget: &mut Budget,
        credentials: &Credentials<'_>,
        clock: &Clock,
        p: &crate::orders::Prepared<'_>,
    ) -> Result<(Reply<'a>, crate::orders::Report), Failure> {
        let reply = self
            .execute(budget, credentials, clock, Probe::Order(p))
            .await?;
        let mut report = p.classify(&reply.body, None);
        if !(200..300).contains(&reply.status) {
            for item in &mut report.items {
                item.outcome = crate::orders::Outcome::Unresolved;
            }
        }
        Ok((reply, report))
    }

    pub async fn execute(
        &mut self,
        budget: &mut Budget,
        credentials: &Credentials<'_>,
        clock: &Clock,
        probe: Probe<'_>,
    ) -> Result<Reply<'a>, Failure> {
        self.submitted = false;
        credentials.check(self.scope)?;
        let env = self.scope.environment;
        let (method, path, query, body) = match probe {
            #[cfg(feature = "orders")]
            Probe::Order(p) => {
                if p.scope() != self.scope || p.is_socket() {
                    return Err(Error::InvalidRequest.into());
                }
                ("POST", p.endpoint(), "", p.bytes())
            }
            Probe::Balance(query) => {
                let path = match env {
                    Environment::OkxDemo => "/api/v5/account/balance",
                    Environment::BybitDemo | Environment::BybitTestnet => {
                        "/v5/account/wallet-balance"
                    }
                };
                if query.len() > 4096 || query.starts_with('?') || query.contains('#') {
                    return Err(Error::InvalidRequest.into());
                }
                ("GET", path, query, &[][..])
            }
            Probe::PositionGraph(body) => match env {
                Environment::OkxDemo => {
                    ("POST", "/api/v5/account/position-builder-graph", "", body)
                }
                Environment::BybitDemo | Environment::BybitTestnet => {
                    return Err(Error::Unsupported.into());
                }
            },
            #[cfg(test)]
            Probe::LocalPost(body) if self.peer.is_some() => ("POST", "/local/probe", "", body),
            #[cfg(test)]
            Probe::LocalPost(_) => return Err(Error::Unsupported.into()),
        };
        if method == "POST" {
            if body.len() > 1 << 20 {
                return Err(Error::InvalidRequest.into());
            }
            // IgnoredAny can skip string bytes without decoding them.
            let text = std::str::from_utf8(body).map_err(|_| Error::InvalidRequest)?;
            serde_json::from_str::<serde::de::IgnoredAny>(text)
                .map_err(|_| Error::InvalidRequest)?;
        }
        let target = if query.is_empty() {
            path.to_string()
        } else {
            format!("{path}?{query}")
        };
        let mut request = self
            .request(&target, method)
            .header("content-type", "application/json")
            .body(body.to_vec())
            .map_err(|_| Error::InvalidRequest)?;
        if request.uri().path_and_query().map(|pq| pq.as_str()) != Some(target.as_str()) {
            return Err(Error::InvalidRequest.into());
        }
        let ms = clock.timestamp(env)?;
        let mut next = budget.rest;
        reserve(
            &mut next,
            Duration::from_secs(if method == "GET" { 1 } else { 5 }),
        )?;
        #[cfg(feature = "orders")]
        if let Probe::Order(p) = probe {
            budget.reserve_order(p)?;
        }
        budget.rest = next;
        let headers = request.headers_mut();
        match env {
            Environment::OkxDemo => {
                let time = DateTime::from_timestamp_millis(ms as i64)
                    .ok_or(Error::Clock)?
                    .to_rfc3339_opts(SecondsFormat::Millis, true);
                let mut input = format!("{time}{method}{target}").into_bytes();
                input.extend_from_slice(body);
                headers.insert("ok-access-key", sensitive(credentials.key_id)?);
                headers.insert(
                    "ok-access-passphrase",
                    sensitive(credentials.passphrase.ok_or(Error::Credential)?)?,
                );
                headers.insert("ok-access-timestamp", sensitive(&time)?);
                headers.insert("ok-access-sign", sensitive(&credentials.sign(&input)?)?);
            }
            Environment::BybitDemo | Environment::BybitTestnet => {
                // Fixed default window. The 4s request deadline leaves > 251ms
                // for clock uncertainty before the lower bound is crossed.
                let mut input = format!("{ms}{}5000{query}", credentials.key_id).into_bytes();
                input.extend_from_slice(body);
                headers.insert("x-bapi-api-key", sensitive(credentials.key_id)?);
                headers.insert("x-bapi-timestamp", sensitive(&ms.to_string())?);
                headers.insert("x-bapi-sign-type", HeaderValue::from_static("2"));
                headers.insert("x-bapi-recv-window", HeaderValue::from_static("5000"));
                headers.insert("x-bapi-sign", sensitive(&credentials.sign(&input)?)?);
            }
        }
        clock.validate_rest(env, ms, 4000)?;
        self.exchange(budget, request).await
    }

    async fn exchange(
        &mut self,
        budget: &mut Budget,
        request: Request<Vec<u8>>,
    ) -> Result<Reply<'a>, Failure> {
        self.sequence = self.sequence.checked_add(1).ok_or(Error::InvalidRequest)?;
        self.submitted = true;
        // A refused request consumes its cooldown even if reading the body
        // is cancelled or the transport rejects it for exceeding capacity.
        let observe = |status| {
            let seconds = match status {
                403 => 600,
                429 => 60,
                _ => return,
            };
            let now = Instant::now();
            budget.rest = Some(now + Duration::from_secs(seconds));
            #[cfg(test)]
            if let Some(observer) = self.observed.take() {
                observer.send(now).unwrap();
            }
        };
        let response = self
            .transport
            .execute_observed_status(request, || {}, observe, || {})
            .await
            .map_err(|e| Failure {
                cause: match e.cause {
                    Cause::Timeout | Cause::ConnectTimeout => Error::Timeout,
                    Cause::Capacity => Error::Backpressure,
                    _ => Error::Transport,
                },
                transmission: e.transmission,
            })?;
        let status = response.status().as_u16();
        let remaining = response
            .headers()
            .get("x-bapi-limit-status")
            .and_then(|v| v.to_str().ok()?.parse().ok());
        if response.status().is_redirection() {
            return Err(Failure {
                cause: Error::Unsupported,
                transmission: Transmission::Uncertain,
            });
        }
        Ok(Reply {
            scope: self.scope,
            request_id: self.sequence,
            status,
            remaining,
            body: response.into_body(),
        })
    }

    /// Inspect immediately after cancellation, before polling another attempt.
    pub fn failed_transmission(&self) -> Option<Transmission> {
        if self.submitted {
            self.transport.failed_transmission()
        } else {
            Some(Transmission::NotSent)
        }
    }

    pub fn request_id(&self) -> u64 {
        self.sequence
    }
}

fn sensitive(value: &str) -> Result<HeaderValue, Error> {
    let mut value = HeaderValue::from_str(value).map_err(|_| Error::Credential)?;
    value.set_sensitive(true);
    Ok(value)
}

#[cfg(test)]
#[path = "rest_tests.rs"]
mod tests;
