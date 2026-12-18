//! Bounded replay adapter. No market connections and no persistent side effects.
use marketforge_spectra::{Bar, Bars, Sampling, Tick};
use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Read, Write},
    num::NonZeroU64,
    process::ExitCode,
};

const MAX_BYTES: u64 = 8 * 1024 * 1024;

// Derived struct deserializers also accept positional arrays. Require
// named fields without losing duplicate-key detection in a Value map.
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct Named<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Named<T> {
            type Value = Object<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a JSON object")
            }
            fn visit_map<M: MapAccess<'de>>(
                self,
                map: M,
            ) -> std::result::Result<Self::Value, M::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }
        d.deserialize_map(Named(std::marker::PhantomData))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: u8,
    stream: String,
    price_scale: u8,
    quantity_scale: u8,
    #[serde(deserialize_with = "sampling")]
    sampling: Sampling,
    threshold: NonZeroU64,
    trades: Vec<Object<Tick>>,
}

fn sampling<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Sampling, D::Error> {
    use serde::de::IntoDeserializer;
    Sampling::deserialize(String::deserialize(input)?.into_deserializer())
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
