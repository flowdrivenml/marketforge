//! O04 correctness subject. The only possible peer is this process's loopback socket.
#[path = "../tests/support/bitget.rs"]
mod bitget;
#[path = "../live_trades.rs"]
pub mod live_trades;

use bitget::{arg, confirm, setting, trade};
use futures_util::{SinkExt, StreamExt};
use marketforge_exchanges::Encoding;
use marketforge_subscription::Bitget;
use marketforge_trades::{Group, Id, normalize::Side};
use marketforge_websocket::Message;
use serde_json::{Value, json};
use std::{
    io::{self, Write},
    time::Duration,
};
use tokio::{
    net::TcpListener,
    runtime::{Builder, RuntimeFlavor},
    time::timeout,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const A: &str = "BTCUSDT";
const B: &str = "ETHUSDT";

async fn source(listener: TcpListener) -> Result<()> {
    let (stream, _) = listener.accept().await?;
    let mut socket = tokio_tungstenite::accept_async(stream).await?;
    let request = socket.next().await.ok_or("no subscription")??;
    if serde_json::from_slice::<Value>(&request.into_data())?
        != json!({"op":"subscribe","args":[arg(A),arg(B)]})
    {
        return Err("unexpected subscription".into());
    }
    socket.send(Message::Ping(vec![9].into())).await?;
    if socket.next().await.ok_or("no pong")?? != Message::Pong(vec![9].into()) {
        return Err("unexpected pong".into());
    }
    // Distinguish an ineligible early row even if it is buffered until confirmation.
    let mut pending = serde_json::from_slice::<Value>(&trade(A, Encoding::Json).into_data())?;
    pending["data"][0]["i"] = json!("99");
    for message in [
        confirm(B),
        Message::text(pending.to_string()),
        trade(B, Encoding::Json),
        confirm(A),
        trade(A, Encoding::Json),
    ] {
        socket.send(message).await?;
    }
    if !socket.next().await.ok_or("no close")??.is_close() {
        return Err("expected close at frame limit".into());
    }
    socket.flush().await?;
    Ok(())
}

async fn replay(nodelay: bool) -> Result<Value> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let config = live_trades::Config {
        peer: Some(listener.local_addr()?),
        transport: marketforge_websocket::Config {
            nodelay,
            ..Default::default()
        },
        frame_limit: Some(2),
        ..Default::default()
    };
    let mut confirmations = Vec::with_capacity(2);
    let mut rows = Vec::with_capacity(4);
    let mut off = ();
    let session = live_trades::run_observed::<Bitget, _, _, 2>(
        config,
        [setting(A, 2), setting(B, 4)],
        &mut off,
        |index| confirmations.push(index),
        |generation, index, batch| {
            let instrument = batch.settings().instrument();
            if batch.received_ns.is_none() || batch.frame().trades.len() != 2 {
                return false;
            }
            for row in &batch.frame().trades {
                let (Group::Individual, Id::Text(id)) = (row.group, row.metadata.id) else {
                    return false;
                };
                let side = match row.side {
                    Side::Buy => "buy",
                    Side::Sell => "sell",
                };
                rows.push(json!([
                    generation,
                    index,
                    instrument.symbol,
                    instrument.revision,
                    batch.sent_ns,
                    id,
                    side,
                    row.event_ns,
                    row.price.units(),
                    row.quantity.units()
                ]));
            }
            true
        },
    );
    // Give the current-thread scheduler a task to poll between I/O checks.
    let (server, client) = tokio::join!(tokio::spawn(source(listener)), session);
    server??;
    client?;
    Ok(json!({"confirmed": confirmations, "trades": rows}))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [interval, budget, delay] = args.as_slice() else {
        return Err("expected EVENT_INTERVAL MAX_IO_EVENTS_PER_TICK NODELAY".into());
    };
    // Two explicit levels per factor keep safety limits and scheduler topology fixed.
    let event_interval = match interval.to_str() {
        Some("1") => 1,
        Some("61") => 61,
        _ => return Err("expected event interval 1 or 61".into()),
    };
    let max_io_events_per_tick = match budget.to_str() {
        Some("1") => 1,
        Some("1024") => 1024,
        _ => return Err("expected I/O event budget 1 or 1024".into()),
    };
    let nodelay = match delay.to_str() {
        Some("true") => true,
        Some("false") => false,
        _ => return Err("expected TCP_NODELAY true or false".into()),
    };
    let runtime = Builder::new_current_thread()
        .enable_all()
        .event_interval(event_interval)
        .max_io_events_per_tick(max_io_events_per_tick)
        .build()?;
    if runtime.handle().runtime_flavor() != RuntimeFlavor::CurrentThread {
        return Err("unexpected runtime".into());
    }
    let trace =
        runtime.block_on(async { timeout(Duration::from_secs(8), replay(nodelay)).await })??;
    let report = json!({
        "protocol": "c04-bitget-spot-json-v1",
        "runtime": "current_thread",
        "workers": runtime.metrics().num_workers(),
        "applied": { "event_interval": event_interval, "max_io_events_per_tick": max_io_events_per_tick, "nodelay": nodelay },
        "trace": trace,
    });
    let mut out = io::stdout().lock();
    writeln!(out, "{report}")?;
    out.flush()?;
    Ok(())
}
