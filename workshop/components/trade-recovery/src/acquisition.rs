use super::*;
use futures_util::{FutureExt, Stream, StreamExt};
use marketforge_http::{Client, Config, Request, Response};
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_sdk::http::HttpTransport;
use marketforge_trades::normalize::Settings;
use std::{net::SocketAddr, time::SystemTime};
use tokio::time::{Instant, sleep_until};

/// The loopback script explicitly marks the last page. Page length and
/// a matching trade cannot establish completeness.
fn more(response: &Response<Vec<u8>>) -> Result<bool> {
    let code = response.status().as_u16();
    if code != 200 {
        return Err(Error::Status(code));
    }
    let h = response.headers();
    if h.contains_key("content-range")
        || h.contains_key("content-encoding")
        || !(h.contains_key("content-length")
            || h.get("transfer-encoding")
                .is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"chunked")))
    {
        return Err(Error::Page);
    }
    // A successful individual page is a bare array. Error objects are
    // separate from malformed records within a success payload.
    if response.body().iter().find(|b| !b.is_ascii_whitespace()) == Some(&b'{') {
        return Err(Error::Venue);
    }
    let mut markers = h.get_all("x-marketforge-more").iter();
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

impl<'d, O: OrderPolicy> Recovery<'d, O> {
    /// One exclusive attempt. Supply the REST cursor independently of WS
    /// identity. Retry explicitly from the original history boundary.
    /// The synchronous callback must publish all rows atomically on true
    /// and have no visible effects on false. It must not block.
    pub async fn run(
        &mut self,
        peer: SocketAddr,
        from_id: u64,
        source: &mut (impl Stream<Item = Result<Live<'d>>> + Unpin),
        deliver: impl FnOnce(&[Observation]) -> bool,
    ) -> Result<Attempt> {
        let deadline = Instant::now()
            .checked_add(self.limits.elapsed)
            .ok_or(Error::Bounds)?;
        if !peer.ip().is_loopback() || peer.port() == 0 {
            return Err(Error::Binding);
        }
        let attempt = self.begin()?;
        if self.domains.joinable() {
            let first = self
                .baseline
                .ok_or(Error::State)?
                .id
                .checked_add(1)
                .ok_or(Error::Bounds)?;
            if from_id != first {
                return Err(Error::Cursor);
            }
        }
        let mut client = Client::new(Config {
            max_response_bytes: self.limits.response_bytes,
            reuse_for: None,
            ..Default::default()
        })
        .map_err(|_| Error::Bounds)?;
        let mut cursor = from_id;
        let mut history = Vec::new();
        for page_index in 0..self.limits.pages {
            check_time(deadline)?;
            let remaining = self.limits.records - history.len();
            if remaining == 0 {
                return Err(Error::Budget);
            }
            let limit = usize::from(self.limits.page_size).min(remaining);
            let request = Request::get(format!(
                "http://{peer}/api/v3/historicalTrades?symbol={}&fromId={cursor}&limit={limit}",
                self.instrument.symbol,
            ))
            .body(Vec::new())
            .map_err(|_| Error::Binding)?;
            let response = self
                .receive(client.execute(request), source, deadline)
                .await?;
            let received_ns = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_err(|_| Error::Clock)?
                .as_nanos() as i128;
            let more = more(&response)?;
            let last = self.page(&mut history, response.body(), limit, received_ns)?;
            if last.is_some_and(|id| id < cursor) || (page_index > 0 && last.is_none()) {
                return Err(Error::Cursor);
            }
            if !more {
                // Commit through the first pending source poll. EOF or an
                // invalid ready tail must win over HTTP success.
                while let Some(item) = source.next().now_or_never() {
                    self.retain(item.unwrap_or(Err(Error::Interrupted)))?;
                    check_time(deadline)?;
                }
                self.finish(attempt, history, deadline, deliver)?;
                return Ok(attempt);
            }
            cursor = last
                .ok_or(Error::Cursor)?
                .checked_add(1)
                .ok_or(Error::Bounds)?;
        }
        Err(Error::Budget)
    }

    async fn receive(
        &mut self,
        request: impl Future<Output = std::result::Result<Response<Vec<u8>>, marketforge_http::Failure>>,
        source: &mut (impl Stream<Item = Result<Live<'d>>> + Unpin),
        deadline: Instant,
    ) -> Result<Response<Vec<u8>>> {
        let clock = sleep_until(deadline);
        tokio::pin!(clock, request);
        loop {
            check_time(deadline)?;
            tokio::select! {
                biased;
                _ = &mut clock => return Err(Error::Deadline),
                result = &mut request => return Ok(result?),
                input = source.next() => self.retain(input.unwrap_or(Err(Error::Interrupted)))?,
            }
            if self.buffered().is_multiple_of(8) {
                tokio::task::yield_now().await;
            }
        }
    }

    fn page(
        &self,
        history: &mut Vec<Observation>,
        bytes: &[u8],
        limit: usize,
        received_ns: i128,
    ) -> Result<Option<u64>> {
        let field = DecimalDecoder::new(Domain::NonNegative);
        let route = Route {
            feed: Feed::BinanceHistorical,
            ..self.route
        };
        let page = Settings::new(route, self.instrument, field, Native(field))?
            .detailed()
            .json(bytes, Some(received_ns))?;
        let rows = &page.frame().trades;
        if rows.len() > limit {
            return Err(Error::Budget);
        }
        let mut last = None;
        for row in rows {
            let item = Observation::project(row, route.feed, received_ns)?;
            if last.is_some_and(|id| id > item.id) {
                return Err(Error::Cursor);
            }
            last = Some(item.id);
            history.push(item);
        }
        Ok(last)
    }
}
