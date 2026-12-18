//! Bounded replay adapter. No market connections and no persistent side effects.
use marketforge_spectra::{Bar, Bars, Sampling, Tick};
#[path = "../../parsing/workload.rs"]
mod workload;
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Read, Write},
    num::NonZeroU64,
    process::ExitCode,
};
use workload::Object;

const MAX_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: u8,
    stream: String,
    price_scale: u8,
    quantity_scale: u8,
    #[serde(deserialize_with = "workload::label")]
    sampling: Sampling,
    threshold: NonZeroU64,
    trades: Vec<Object<Tick>>,
}

#[derive(Serialize)]
struct Report {
    version: u8,
    stream: String,
    price_scale: u8,
    quantity_scale: u8,
    sampling: Sampling,
    threshold: NonZeroU64,
    bars: Vec<Bar>,
    partial: Option<Bar>,
}

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    if let Some(flag) = args.next() {
        if flag == "--help" && args.next().is_none() {
            return writeln!(
                io::stdout(),
                "Usage: marketforge-spectra < trades.json > bars.json (schema v1)"
            )
            .map_err(|e| e.to_string());
        }
        return Err("unsupported arguments".into());
    }
    let mut input = Vec::new();
    io::stdin()
        .lock()
        .take(MAX_BYTES + 1)
        .read_to_end(&mut input)
        .map_err(|e| e.to_string())?;
    if input.len() > MAX_BYTES as usize {
        return Err("request exceeds 8 MiB".into());
    }
    let Object(Request {
        version,
        stream,
        price_scale,
        quantity_scale,
        sampling,
        threshold,
        trades,
    }) = serde_json::from_slice(&input).map_err(|e| {
        format!(
            "invalid request at line {}, column {}",
            e.line(),
            e.column()
        )
    })?;
    if version != 1
        || price_scale > 18
        || quantity_scale > 18
        || stream.is_empty()
        || stream.len() > 256
        || stream.trim() != stream
        || stream.contains(char::is_control)
    {
        return Err("invalid version, scale or stream".into());
    }
    let mut state = Bars::new(sampling, threshold);
    let mut bars = Vec::new();
    for (index, Object(tick)) in trades.into_iter().enumerate() {
        if let Some(bar) = state
            .push(tick)
            .map_err(|e| format!("trade {index}: {e}"))?
        {
            bars.push(bar);
        }
    }
    let report = Report {
        version,
        stream,
        price_scale,
        quantity_scale,
        sampling,
        threshold,
        bars,
        partial: state.partial(),
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    serde_json::to_writer(&mut out, &report).map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{}", serde_json::json!({"error":error}));
            ExitCode::FAILURE
        }
    }
}
