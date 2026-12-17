use super::*;
use futures_util::{FutureExt, Stream, StreamExt};
use marketforge_http::{Client, Config, Request, Response};
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_sdk::{Transmission, http::HttpTransport};
use marketforge_trades::normalize::Settings;
use std::{net::SocketAddr, time::SystemTime};
use tokio::time::{Instant, sleep_until};

/// One loopback GET against an independently supplied REST cursor.
/// The venue weight and public access requirements remain unverified.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Cost<'d> {
    pub attempt: Attempt,
    pub route: Route<'d>,
    pub instrument: Instrument<'d>,
    pub path: &'static str,
    pub from_id: u64,
    pub limit: u16,
}

/// The caller owns shared quotas and cooldowns across attempts. Callbacks run
/// inline and must not block. No refunds or implicit retries on cancellation.
pub trait Budget {
    /// Refuse before transmission when a quota or cooldown applies.
    fn reserve(&mut self, cost: Cost<'_>) -> bool;
    /// Called on receipt of the head, even if the body subsequently fails.
    fn status(&mut self, cost: Cost<'_>, status: u16);
    /// Inspect complete responses, including headers on unsuccessful statuses.
    fn response(&mut self, _cost: Cost<'_>, _response: &Response<Vec<u8>>) {}
}

// Compatibility for the original fixture-only run API. Its local page
// allowance never participates in native reads.
struct ScriptBudget(usize);

impl Budget for ScriptBudget {
    fn reserve(&mut self, _: Cost<'_>) -> bool {
        let Some(left) = self.0.checked_sub(1) else {
            return false;
        };
        self.0 = left;
        true
    }

    fn status(&mut self, _: Cost<'_>, _: u16) {}
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pagination {
    /// No substantiated continuation or end-of-history rule.
    Unproven,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Coverage {
    /// No proof that the response spans the live interruption.
    Unknown,
}

/// Evidence from a complete native response in original row order.
/// Acquisition leaves the live gate suspended.
#[derive(Debug)]
pub struct NativePage<'d> {
    pub request: Cost<'d>,
    /// Loopback response completion time in Unix nanoseconds, even for an empty page.
    pub received_ns: i128,
    pub rows: Vec<Observation>,
    pub pagination: Pagination,
    pub coverage: Coverage,
    pub suspension: Suspension,
}

fn validate(response: &Response<Vec<u8>>) -> Result<()> {
    let code = response.status().as_u16();
    if code != 200 {
        return Err(Error::Status(code));
    }
    let h = response.headers();
    let mut encodings = h.get_all("transfer-encoding").iter();
    let framed = match (h.contains_key("content-length"), encodings.next()) {
        (true, None) => true,
        (false, Some(v)) => {
            v.as_bytes().eq_ignore_ascii_case(b"chunked") && encodings.next().is_none()
        }
        _ => false,
    };
    if h.contains_key("content-range") || h.contains_key("content-encoding") || !framed {
        return Err(Error::Page);
    }
    if response.body().iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{') {
        #[derive(serde::Deserialize)]
        struct VenueError {
            #[serde(rename = "code")]
            _code: i64,
            #[serde(rename = "msg")]
            _message: String,
        }
        serde_json::from_slice::<VenueError>(response.body())
            .map_err(marketforge_trades::Error::from)?;
        return Err(Error::Venue);
    }
    Ok(())
}

fn scripted_more(response: &Response<Vec<u8>>) -> Result<bool> {
    let mut markers = response.headers().get_all("x-marketforge-more").iter();
    match (markers.next().map(|h| h.as_bytes()), markers.next()) {
        (Some(b"0"), None) => Ok(false),
        (Some(b"1"), None) => Ok(true),
        _ => Err(Error::Page),
    }
}

pub(super) fn check_time(deadline: Instant) -> Result<()> {
    if Instant::now() >= deadline {
        return Err(Error::Deadline);
    }
    Ok(())
}

struct Exchange<'a, 'd, O> {
    owner: &'a mut Recovery<'d, O>,
    peer: SocketAddr,
    client: Client,
    deadline: Instant,
    attempt: Attempt,
    polled: bool,
}

impl<O> Drop for Exchange<'_, '_, O> {
    fn drop(&mut self) {
        // B02 retains the last transmission state after its future is dropped.
        self.owner.failed = if self.polled {
            self.client.failed_transmission()
        } else {
            Some(Transmission::NotSent)
        };
    }
}

impl<'d> Recovery<'d> {
    /// Read one BTCUSDT spot historical page from a literal loopback peer.
    /// Supply the original REST cursor independently of live identities.
    /// Neither page length nor a script marker can authorize continuation.
    /// No admission, reconciliation or delivery is attempted.
    pub async fn read_native(
        &mut self,
        peer: SocketAddr,
        from_id: u64,
        source: &mut (impl Stream<Item = Result<Live<'d>>> + Unpin),
        budget: &mut impl Budget,
    ) -> Result<NativePage<'d>> {
        if self.instrument.symbol != "BTCUSDT" {
            return Err(Error::Binding);
        }
        let mut exchange = self.start(peer)?;
        let request = exchange.cost(from_id, 0)?;
        let (response, receipt) = exchange.get(request, source, budget).await?;
        let mut rows = Vec::new();
        exchange.append(request, &mut rows, response.body(), receipt)?;
        exchange.drain(source)?;
        Ok(NativePage {
            request,
            received_ns: receipt,
            rows,
            pagination: Pagination::Unproven,
            coverage: Coverage::Unknown,
            suspension: exchange.owner.suspension().ok_or(Error::State)?,
        })
    }
}

impl<'d, O: OrderPolicy> Recovery<'d, O> {
    /// Inspect after a failed or cancelled attempt, before the next attempt.
    /// None initially or after receiving a complete HTTP response.
    pub fn failed_transmission(&self) -> Option<Transmission> {
        self.failed
    }

    fn start(&mut self, peer: SocketAddr) -> Result<Exchange<'_, 'd, O>> {
        let deadline = Instant::now()
            .checked_add(self.limits.elapsed)
            .ok_or(Error::Bounds)?;
        if !peer.ip().is_loopback() || peer.port() == 0 {
            return Err(Error::Binding);
        }
        let attempt = self.begin()?;
        let client = Client::new(Config {
            max_response_bytes: self.limits.response_bytes,
            reuse_for: None,
            ..Default::default()
        })
        .map_err(|_| Error::Bounds)?;
        Ok(Exchange {
            owner: self,
            peer,
            client,
            deadline,
            attempt,
            polled: false,
        })
    }

    /// Run the loopback script with only the local page allowance.
    /// See [Self::run_budgeted] for delivery and retry semantics.
    pub async fn run(
        &mut self,
        peer: SocketAddr,
        from_id: u64,
        source: &mut (impl Stream<Item = Result<Live<'d>>> + Unpin),
        deliver: impl FnOnce(&[Observation]) -> bool,
    ) -> Result<Attempt> {
        self.run_budgeted(
            peer,
            from_id,
            source,
            &mut ScriptBudget(self.limits.pages),
            deliver,
        )
        .await
    }

    /// One exclusive scripted attempt. Supply the REST cursor independently
    /// of WS identity. Retry explicitly from the original history boundary.
    /// The synchronous callback must publish all rows atomically on true
    /// and have no visible effects on false. It must not block.
    pub async fn run_budgeted(
        &mut self,
        peer: SocketAddr,
        from_id: u64,
        source: &mut (impl Stream<Item = Result<Live<'d>>> + Unpin),
        budget: &mut impl Budget,
        deliver: impl FnOnce(&[Observation]) -> bool,
    ) -> Result<Attempt> {
        let mut exchange = self.start(peer)?;
        if exchange.owner.domains.joinable() {
            let first = exchange
                .owner
                .baseline
                .ok_or(Error::State)?
                .id
                .checked_add(1)
                .ok_or(Error::Bounds)?;
            if from_id != first {
                return Err(Error::Cursor);
            }
        }
        let mut cursor = from_id;
        let mut history = Vec::new();
        for page_index in 0..exchange.owner.limits.pages {
            let offset = history.len();
            let cost = exchange.cost(cursor, offset)?;
            let (response, receipt) = exchange.get(cost, source, budget).await?;
            let more = scripted_more(&response)?;
            exchange.append(cost, &mut history, response.body(), receipt)?;
            let rows = &history[offset..];
            let last = rows.last().map(|row| row.id);
            if !rows.is_sorted_by_key(|row| row.id)
                || last.is_some_and(|id| id < cursor)
                || (page_index > 0 && last.is_none())
            {
                return Err(Error::Cursor);
            }
            if !more {
                exchange.drain(source)?;
                exchange
                    .owner
                    .finish(exchange.attempt, history, exchange.deadline, deliver)?;
                return Ok(exchange.attempt);
            }
            cursor = last
                .ok_or(Error::Cursor)?
                .checked_add(1)
                .ok_or(Error::Bounds)?;
        }
        Err(Error::Budget)
    }
}

impl<'d, O: OrderPolicy> Exchange<'_, 'd, O> {
    fn cost(&self, from_id: u64, used: usize) -> Result<Cost<'d>> {
        check_time(self.deadline)?;
        let limits = self.owner.limits;
        let remaining = limits.records.checked_sub(used).ok_or(Error::Budget)?;
        if remaining == 0 {
            return Err(Error::Budget);
        }
        Ok(Cost {
            attempt: self.attempt,
            route: Route {
                feed: Feed::BinanceHistorical,
                ..self.owner.route
            },
            instrument: self.owner.instrument,
            path: "/api/v3/historicalTrades",
            from_id,
            limit: usize::from(limits.page_size).min(remaining) as u16,
        })
    }

    async fn get(
        &mut self,
        cost: Cost<'d>,
        source: &mut (impl Stream<Item = Result<Live<'d>>> + Unpin),
        budget: &mut impl Budget,
    ) -> Result<(Response<Vec<u8>>, i128)> {
        self.polled = false;
        let request = Request::get(format!(
            "http://{}{}?symbol={}&fromId={}&limit={}",
            self.peer, cost.path, cost.route.symbol, cost.from_id, cost.limit
        ))
        .body(Vec::new())
        .map_err(|_| Error::Binding)?;
        check_time(self.deadline)?;
        if !budget.reserve(cost) {
            return Err(Error::Budget);
        }
        let response = {
            let clock = sleep_until(self.deadline);
            let request = async {
                self.polled = true;
                self.client
                    .execute_observed_status(request, || {}, |s| budget.status(cost, s), || {})
                    .await
            };
            tokio::pin!(clock, request);
            loop {
                check_time(self.deadline)?;
                tokio::select! {
                    biased;
                    _ = &mut clock => return Err(Error::Deadline),
                    result = &mut request => break result?,
                    input = source.next() => self.owner.retain(input.unwrap_or(Err(Error::Interrupted)))?,
                }
                if self.owner.buffered().is_multiple_of(8) {
                    tokio::task::yield_now().await;
                }
            }
        };
        let received = SystemTime::now();
        budget.response(cost, &response);
        check_time(self.deadline)?;
        validate(&response)?;
        let receipt = received
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_err(|_| Error::Clock)?
            .as_nanos() as i128;
        Ok((response, receipt))
    }

    fn append(
        &self,
        cost: Cost<'d>,
        history: &mut Vec<Observation>,
        bytes: &[u8],
        received_ns: i128,
    ) -> Result<()> {
        let field = DecimalDecoder::new(Domain::NonNegative);
        let page = Settings::new(cost.route, cost.instrument, field, Native(field))?
            .detailed()
            .json(bytes, Some(received_ns))?;
        let rows = &page.frame().trades;
        if rows.len() > usize::from(cost.limit) {
            return Err(Error::Budget);
        }
        history
            .try_reserve_exact(rows.len())
            .map_err(|_| Error::Budget)?;
        if history.capacity() > self.owner.limits.records {
            return Err(Error::Budget);
        }
        for row in rows {
            history.push(Observation::project(row, cost.route.feed, received_ns)?);
        }
        check_time(self.deadline)
    }

    // Drain through the first pending poll. EOF or an invalid ready tail
    // must win over HTTP success, without awaiting another live message.
    fn drain(&mut self, source: &mut (impl Stream<Item = Result<Live<'d>>> + Unpin)) -> Result<()> {
        while let Some(item) = source.next().now_or_never() {
            self.owner.retain(item.unwrap_or(Err(Error::Interrupted)))?;
            check_time(self.deadline)?;
        }
        check_time(self.deadline)
    }
}
