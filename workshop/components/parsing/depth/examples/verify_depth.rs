//! Offline replay of independent oracle cases. Run after oracle.py.
use marketforge_depth::Denomination;
use marketforge_depth_decoding::*;
use marketforge_numerical::Decimal;
use serde::Deserialize;
use std::{collections::BTreeMap, hint::black_box, io::BufRead, time::Instant};

#[derive(Deserialize)]
struct Request {
    get: Option<String>,
    template: Option<u16>,
    depth: Option<u16>,
    interval_ms: Option<u32>,
    product: Option<String>,
}
#[derive(Deserialize)]
struct Source {
    variant: String,
    exchange: String,
    market: String,
    name: String,
    symbol: String,
    request: Request,
}

#[derive(Deserialize)]
struct Expected {
    kind: String,
    first: Option<u64>,
    last: Option<u64>,
    previous: Option<i64>,
    checksum: Option<i32>,
    engine: Option<u64>,
    service: Option<u64>,
    cross: Option<u64>,
    levels: Vec<(String, String, String, Option<u64>)>,
}
#[derive(Deserialize)]
struct Case {
    path: String,
    route: Source,
    received: i128,
    expected: Expected,
}
fn decoder<'a>(c: &Catalog, src: &'a Source) -> Decoder<'a> {
    let market = match src.market.as_str() {
        "Spot" => Market::Spot,
        "Linear" => Market::Linear,
        "Inverse" => Market::Inverse,
        _ => panic!("unknown market"),
    };
    let venue = match src.exchange.as_str() {
        "Binance" => Exchange::Binance,
        "Bybit" => Exchange::Bybit,
        "GateIo" => Exchange::GateIo,
        "Bitget" => Exchange::Bitget,
        "Okx" => Exchange::Okx,
        _ => panic!("unknown venue"),
    };
    let req = &src.request;
    if req.get.is_some() {
        return Decoder::rest(c, venue, market, &src.name, &src.symbol).unwrap();
    }
    let encoding = match req.template {
        Some(1001 | 1002) => Encoding::Sbe {
            schema_id: 1,
            version: 5,
        },
        Some(3..=5) => Encoding::Sbe {
            schema_id: 1,
            version: 1,
        },
        None => Encoding::Json,
        _ => panic!("unexpected template"),
    };
    Decoder::websocket(
        c,
        venue,
        market,
        Selection {
            depth: req.depth,
            interval_ms: req.interval_ms,
            product: req.product.as_deref(),
            encoding,
            ..Selection::new(&src.name, &src.symbol)
        },
    )
    .unwrap()
}

fn main() {
    let catalog = Catalog::load().unwrap();
    let mut variants = BTreeMap::new();
    let mut samples = BTreeMap::new();
    let mut n = 0;
    let mut levels = 0;
    for line in std::io::stdin().lock().lines() {
        let case: Case = serde_json::from_str(&line.unwrap()).unwrap();
        let data = std::fs::read(&case.path).unwrap();
        let input = &case.route;
        let d = decoder(&catalog, input);
        let settings = Settings::new(1, Denomination::Native, ExactDecimal, ExactDecimal)
            .with_counts()
            .received(case.received);
        let native = d
            .decode(&data)
            .unwrap_or_else(|e| panic!("{} {e}", case.path));
        let m = native.metadata;
        let x = case.expected;
        assert!(std::ptr::eq(m.bytes, data.as_slice()));
        assert_eq!(format!("{:?}", m.kind), x.kind, "{}", case.path);
        assert_eq!(m.sequence.first, x.first.map(i128::from));
        assert_eq!(m.sequence.last, x.last.map(i128::from));
        assert_eq!(m.sequence.previous, x.previous.map(i128::from));
        assert_eq!(m.cross_sequence, x.cross);
        assert_eq!(m.checksum, x.checksum);
        assert_eq!(m.engine.map(Timestamp::nanos), x.engine.map(i128::from));
        assert_eq!(m.service.map(Timestamp::nanos), x.service.map(i128::from));
        assert_eq!(native.rows.len(), x.levels.len());
        let separated = native
            .normalize(&settings)
            .unwrap_or_else(|e| panic!("{} {e}", case.path));
        let fused = d.normalize(&data, &settings).unwrap();
        for output in [separated, fused] {
            let (h, rows) = match output {
                Depth::Snapshot(b) => (b.header, b.rows),
                Depth::Observation(b) => (b.header, b.rows),
                Depth::Absolute(b) => (b.header, b.rows),
            };
            assert_eq!(h.extra, m);
            assert_eq!(h.received_ns, Some(case.received));
            assert_eq!(h.source_ns, x.engine.or(x.service).map(i128::from));
            assert_eq!(rows.0.len(), x.levels.len());
            for ((side, l), (s, p, q, c)) in rows.0.iter().zip(&x.levels) {
                assert_eq!(&format!("{side:?}"), s);
                assert_eq!(l.price, Decimal::from_str_exact(p).unwrap());
                assert_eq!(l.quantity, Decimal::from_str_exact(q).unwrap());
                assert_eq!(l.metadata, *c);
            }
        }
        let kind = if input.request.get.is_some() {
            "REST"
        } else if input.request.template.is_some() {
            "SBE"
        } else {
            "JSON"
        };
        variants.insert(input.variant.clone(), kind);
        samples.entry(kind).or_insert((case.route, data));
        levels += x.levels.len();
        n += 1;
    }
    assert_eq!((n, variants.len()), (1434, 182));
    println!("{n} frames, {levels} levels, {} variants", variants.len());
    for (kind, (src, data)) in &samples {
        let d = decoder(&catalog, src);
        let s = Settings::new(1, Denomination::Native, ExactDecimal, ExactDecimal);
        let native = d.decode(data).unwrap();
        let loops = 100;
        let start = Instant::now();
        for _ in 0..loops {
            black_box(d.decode(black_box(data)).unwrap());
        }
        let decoded = start.elapsed();
        let start = Instant::now();
        for _ in 0..loops {
            black_box(black_box(&native).normalize(&s).unwrap());
        }
        let normalized = start.elapsed();
        let start = Instant::now();
        for _ in 0..loops {
            black_box(d.normalize(black_box(data), &s).unwrap());
        }
        println!(
            "{kind} {} x{loops}, decode {decoded:?}, normalize {normalized:?}, fused {:?}",
            src.variant,
            start.elapsed()
        );
    }
}
