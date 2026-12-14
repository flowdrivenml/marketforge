//! Read independent oracle records, then exercise preloaded application bytes.
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_observations::{BBO, Exchange, Field, Market, Number, Route, Value};
use serde::Deserialize;
use std::{collections::BTreeMap, hint::black_box, io::stdin, time::Instant};

#[derive(Deserialize)]
struct Source {
    exchange: String,
    market: String,
    name: String,
    symbol: String,
    request: serde_json::Value,
}
impl Source {
    fn route(&self) -> Route<'_> {
        Route {
            exchange: match self.exchange.as_str() {
                "Binance" => Exchange::Binance,
                "Bybit" => Exchange::Bybit,
                "Okx" => Exchange::Okx,
                "GateIo" => Exchange::GateIo,
                "Bitget" => Exchange::Bitget,
                _ => panic!(),
            },
            market: match self.market.as_str() {
                "Spot" => Market::Spot,
                "Linear" => Market::Linear,
                "Inverse" => Market::Inverse,
                _ => panic!(),
            },
            symbol: &self.symbol,
            name: &self.name,
            rest: self.request.get("get").is_some(),
            sbe: self.request["template"].is_number(),
        }
    }
}

#[derive(Deserialize)]
struct Expected {
    symbol: String,
    normalized: BTreeMap<String, String>,
    fields: BTreeMap<String, serde_json::Value>,
    time_ms: Option<u64>,
    sent_ms: Option<u64>,
    settlement_ms: Option<u64>,
    time_us: Option<u64>,
    sent_us: Option<u64>,
}
#[derive(Deserialize)]
struct Sample {
    path: String,
    route: Source,
    expected: Vec<Expected>,
}

fn main() {
    let mut samples = Vec::new();
    let mut fields = 0;
    let mut rows = 0;
    for line in stdin().lines() {
        let sample: Sample = serde_json::from_str(&line.unwrap()).unwrap();
        let bytes = std::fs::read(&sample.path).unwrap();
        let route = sample.route.route();
        let frame = route
            .decode(&bytes)
            .unwrap_or_else(|e| panic!("{} {route:?} {e:?}", sample.path));
        assert_eq!(frame.rows.len(), sample.expected.len(), "{}", sample.path);
        for (row, want) in frame.rows.iter().zip(&sample.expected) {
            assert_eq!(row.symbol, want.symbol, "{}", sample.path);
            if route.sbe {
                assert_eq!(row.timestamp_us, want.time_us);
                assert_eq!(row.observation_us, want.sent_us);
            } else {
                assert_eq!(
                    (
                        row.timestamp_ms,
                        row.observation_ms,
                        row.timing.settlement_ms
                    ),
                    (want.time_ms, want.sent_ms, want.settlement_ms),
                    "{}",
                    sample.path
                );
            }
            let actual: BTreeMap<_, _> = row
                .fields()
                .filter_map(|(key, value)| {
                    let value = match value {
                        Value::Number(Number::Text(text)) => serde_json::json!(text),
                        Value::Number(Number::Binary(m, e)) => serde_json::json!([m, e]),
                        _ => return None,
                    };
                    Some((format!("{key:?}"), value))
                })
                .collect();
            assert_eq!(actual, want.fields, "{} {route:?}", sample.path);
            let decoder = DecimalDecoder::new(Domain::Signed);
            for (field, _) in row.fields() {
                if let Value::Number(value) = row.normalize(field, &decoder).unwrap() {
                    assert_eq!(
                        value.normalize().to_string(),
                        want.normalized[&format!("{field:?}")],
                        "{} {field:?}",
                        sample.path
                    );
                }
            }
            fields += actual.len();
            rows += 1;
        }
        samples.push((sample.route, bytes));
    }
    assert_eq!((samples.len(), rows, fields), (418, 421, 2366));
    println!(
        "{} frames, {rows} rows, {fields} exact financial fields",
        samples.len()
    );
    for mode in ["native", "BBO", "last"] {
        let start = Instant::now();
        let mut consumed = 0;
        for _ in 0..50 {
            for (src, bytes) in &samples {
                let route = src.route();
                let bytes = black_box(bytes);
                consumed += match mode {
                    "native" => black_box(route.decode(bytes).unwrap()).rows.len(),
                    "BBO" => black_box(
                        route
                            .project::<BBO, _>(bytes, |row| {
                                Ok([
                                    row.get(Field::Bid),
                                    row.get(Field::BidSize),
                                    row.get(Field::Ask),
                                    row.get(Field::AskSize),
                                ])
                            })
                            .unwrap(),
                    )
                    .len(),
                    _ => black_box(
                        route
                            .project::<{ Field::Last.mask() }, _>(bytes, |row| {
                                row.normalize(Field::Last, &DecimalDecoder::new(Domain::Signed))
                            })
                            .unwrap(),
                    )
                    .len(),
                };
            }
        }
        assert_eq!(consumed, rows * 50);
        println!("preloaded {mode} {consumed} rows in {:?}", start.elapsed());
    }
}
