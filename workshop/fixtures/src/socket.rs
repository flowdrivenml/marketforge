use super::*;
use marketforge_exchanges::{Catalog, Exchange, HeartbeatRule, Market};
use marketforge_heartbeat::{self as probe, Active, Disabled, Input};
use marketforge_sdk::{
    Transmission,
    heartbeat::Heartbeat,
    subscription::{Acknowledgments, Classify, Requests},
    websocket::WebSocket,
};
use marketforge_subscription::{self as sub, Config, Frame, Plan, Selection, Venue};
use marketforge_websocket::{Connection, Error as TransportError, Message};
use serde_json::json;
use std::borrow::Cow;
use tokio::time::timeout_at;
use tokio_tungstenite::tungstenite::Error as WireError;

/// One catalog-selected socket. A single prepared request may carry multiple
/// identities. Caller owns venue-wide pacing and any subsequent connections.
pub async fn websocket<const N: usize>(
    capture: Capture,
    catalog: &Catalog,
    exchange: Exchange,
    market: Market,
    selections: [Selection<'_>; N],
    config: Config,
) -> Result<Manifest, Error> {
    let s = selections.first().ok_or(Error::Configuration)?;
    let rule = catalog
        .websocket(exchange, market, s.name, s.encoding, s.depth, s.interval_ms)
        .map_err(|_| Error::Configuration)?
        .endpoint
        .protocol
        .heartbeat;
    macro_rules! run {
        ($venue:ty, $heart:expr) => {{
            let plan = Plan::<$venue, N>::new(catalog, market, selections, config)?;
            if plan.request_count() > 1 {
                return Err(Error::Configuration);
            }
            let journal = Journal::open(capture, plan.endpoint())?;
            connect(journal, plan, $heart.map_err(|_| Error::Configuration)?).await
        }};
    }
    let at = Duration::from_secs;
    match rule {
        HeartbeatRule::BinanceSpot | HeartbeatRule::BinanceFutures => {
            run!(sub::Binance, Disabled::new(rule))
        }
        HeartbeatRule::GateSpot | HeartbeatRule::GateFutures => {
            run!(sub::GateIo, Disabled::new(rule))
        }
        HeartbeatRule::Bybit => run!(
            sub::Bybit,
            Active::<probe::Bybit>::new(rule, at(0), at(20), at(5))
        ),
        HeartbeatRule::Bitget => run!(
            sub::Bitget,
            Active::<probe::Bitget>::new(rule, at(0), at(30), at(5))
        ),
        HeartbeatRule::Okx => run!(
            sub::Okx,
            Active::<probe::Okx>::new(rule, at(0), at(20), at(20))
        ),
    }
}

fn transport_config(j: &Journal) -> marketforge_websocket::Config {
    marketforge_websocket::Config {
        // A quiet stream must remain observable until the acquisition deadline.
        // Earlier acknowledgment and heartbeat deadlines still interrupt receive.
        read_timeout: j.end.duration_since(j.start),
        max_message_bytes: j.remaining.min(8 << 20),
        max_frame_bytes: j.remaining.min(8 << 20),
        ..Default::default()
    }
}

async fn connect<V: Venue, const N: usize, H>(
    mut j: Journal,
    mut plan: Plan<V, N>,
    mut heart: H,
) -> Result<Manifest, Error>
where
    H: for<'a> Heartbeat<
            Time = Duration,
            Request = Cow<'static, str>,
            Input<'a> = Input<'a>,
            Error = probe::Error,
        >,
{
    let config = transport_config(&j);
    let mut ws = match timeout_at(j.end, Connection::connect(&j.manifest.endpoint, config)).await {
        Err(_) => return j.finish("unavailable: handshake deadline"),
        Ok(Err(err)) => {
            if let TransportError::Protocol(e) = &err
                && let WireError::Http(response) = e.as_ref()
            {
                j.manifest.status = Some(response.status().as_u16());
            }
            return j.finish(format!("unavailable: {err}"));
        }
        Ok(Ok(ws)) => ws,
    };
    j.manifest.connected = true;
    j.manifest.status = Some(101);
    let outcome = drive(&mut j, &mut ws, &mut plan, &mut heart).await?;
    plan.expire(j.start.elapsed());
    j.manifest.states = (0..N)
        .filter_map(|i| plan.state(i))
        .map(|s| format!("{s:?}"))
        .collect();
    j.finish(outcome)
}

fn wake(j: &Journal, ack: Option<Duration>, heartbeat: Option<Duration>) -> Instant {
    ack.into_iter()
        .chain(heartbeat)
        .filter_map(|d| j.start.checked_add(d))
        .fold(j.end, Instant::min)
}

// Keep the *same* transmission future alive if only the unrelated
// acknowledgment timer fires. A cancelled write must never be resubmitted.
async fn write<V: Venue, const N: usize>(
    ws: &mut Connection,
    j: &mut Journal,
    plan: &mut Plan<V, N>,
    deadline: Option<Duration>,
    wire: String,
    heartbeat: bool,
) -> Result<Result<(), Transmission>, Error> {
    let i = j.record("out", "text", wire.as_bytes())?;
    let mut tx = std::pin::pin!(ws.send(Message::text(wire)));
    let stop = wake(j, None, deadline);
    let mut expired = Transmission::NotSent;
    let outcome = loop {
        if Instant::now() >= stop {
            break Err(expired);
        }
        match timeout_at(wake(j, plan.deadline(), deadline), tx.as_mut()).await {
            Ok(result) => break result.map_err(|err| err.outcome),
            Err(_) => {
                expired = Transmission::Uncertain;
                plan.expire(j.start.elapsed());
            }
        }
    };
    j.manifest.records[i].annotation = json!({
        "heartbeat":heartbeat,
        "transmission":match outcome {
            Ok(())=>"flushed",Err(Transmission::NotSent)=>"not_sent",Err(Transmission::Uncertain)=>"uncertain"
        }
    });
    Ok(outcome)
}

async fn drive<V: Venue, const N: usize, H>(
    j: &mut Journal,
    ws: &mut Connection,
    plan: &mut Plan<V, N>,
    heart: &mut H,
) -> Result<String, Error>
where
    H: for<'a> Heartbeat<
            Time = Duration,
            Request = Cow<'static, str>,
            Input<'a> = Input<'a>,
            Error = probe::Error,
        >,
{
    if plan.request_count() == 0 {
        plan.url_connected(0)?;
    } else {
        let wire = plan
            .begin(0, j.start.elapsed(), unix_time()?.as_secs())?
            .to_owned();
        if wire.len() > j.remaining {
            plan.failed(0, Transmission::NotSent)?;
            return Ok("byte_limit".into());
        }
        if let Err(outcome) = write(ws, j, plan, heart.deadline(), wire, false).await? {
            plan.expire(j.start.elapsed());
            if plan.deadline().is_some() {
                plan.failed(0, outcome)?;
            }
            return Ok(send_failure(outcome));
        }
    }
    loop {
        let now = j.start.elapsed();
        plan.expire(now);
        if let Some(reason) = j.exhausted() {
            return Ok(reason.into());
        }
        match heart.poll(now, unix_time()?.as_secs()) {
            Err(e) => return Ok(format!("heartbeat: {e}")),
            Ok(Some(probe)) => {
                if probe.len() > j.remaining {
                    return Ok("byte_limit".into());
                }
                let sent = write(ws, j, plan, heart.deadline(), probe.into_owned(), true).await?;
                let completion = heart.sent(j.start.elapsed(), sent);
                if let Err(outcome) = sent {
                    return Ok(send_failure(outcome));
                }
                if let Err(e) = completion {
                    return Ok(format!("heartbeat: {e}"));
                }
                continue;
            }
            Ok(None) => (),
        }
        let message = match timeout_at(wake(j, plan.deadline(), heart.deadline()), ws.receive())
            .await
        {
            Err(_) => continue,
            Ok(Err(e)) => {
                let why = if matches!(&e,TransportError::Protocol(w) if matches!(w.as_ref(), WireError::Capacity(_)))
                {
                    "truncated"
                } else {
                    "unavailable"
                };
                return Ok(format!("{why}: {e}"));
            }
            Ok(Ok(m)) => m,
        };
        let observed = j.start.elapsed();
        let kind = match &message {
            Message::Text(_) => "text",
            Message::Binary(_) => "binary",
            Message::Ping(_) => "ping",
            Message::Pong(_) => "pong",
            Message::Close(_) => "close",
            Message::Frame(_) => return Ok("unavailable: raw transport frame".into()),
        };
        let data = match message {
            // Message::into_data omits the close code.
            Message::Close(Some(frame)) => {
                let mut raw = u16::from(frame.code).to_be_bytes().to_vec();
                raw.extend(frame.reason.as_bytes());
                raw.into()
            }
            other => other.into_data(),
        };
        if data.len() > j.remaining {
            return Ok("truncated: byte_limit".into());
        }
        let n = j.record("in", kind, &data)?;
        let record = &mut j.manifest.records[n];
        if matches!(kind, "ping" | "pong" | "close") {
            record.annotation = json!({"transport_control":true,"reconstructed":kind=="close","transport_generated_reply":match kind{
                "ping"=>Some("pong"),"close"=>Some("close"),_=>None,
            }});
            if kind == "close" {
                return Ok("closed".into());
            }
            continue;
        }
        match inspect(plan, heart, observed, kind, &data) {
            Ok(inspection) => record.annotation = inspection,
            Err(e) => return Ok(format!("heartbeat: {e}")),
        }
    }
}

fn send_failure(t: Transmission) -> String {
    match t {
        Transmission::Uncertain => "uncertain: write".into(),
        Transmission::NotSent => "unavailable: not sent".into(),
    }
}

fn inspect<V: Venue, const N: usize, H>(
    plan: &mut Plan<V, N>,
    heart: &mut H,
    now: Duration,
    kind: &str,
    data: &[u8],
) -> Result<Value, probe::Error>
where
    H: for<'a> Heartbeat<Time = Duration, Input<'a> = Input<'a>, Error = probe::Error>,
{
    let doc;
    let frame = if kind == "binary" {
        Frame::Binary(data)
    } else {
        if let Ok(text) = std::str::from_utf8(data)
            && heart.observe(now, Input::Text(text))?
        {
            return Ok(json!({"heartbeat":true}));
        }
        let Ok(value) = serde_json::from_slice::<Value>(data) else {
            return Ok(json!({"error":"invalid_json"}));
        };
        doc = value;
        if heart.observe(now, Input::Json(&doc))? {
            return Ok(json!({"heartbeat":true}));
        }
        if plan.ack(0, now, &doc).is_ok() {
            heart.observe(now, Input::Activity)?;
            return Ok(json!({"ack":true}));
        }
        Frame::Json(&doc)
    };
    let mut hits = Vec::new();
    let mut count = 0usize;
    match plan.classify(frame, |hit| {
        // Keep annotations small even on very large or adversarial batches.
        count += 1;
        if hits.len() < 128 {
            hits.push(hit.index)
        }
    }) {
        Ok(()) => {
            heart.observe(now, Input::Activity)?;
            Ok(json!({"hits":hits,"count":count,"hits_truncated":count>hits.len()}))
        }
        Err(e) => Ok(json!({"error":e.to_string()})),
    }
}

#[cfg(test)]
mod tests;
