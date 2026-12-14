//! Offline replay of selected pinned B06 frames. No acquisition.
use marketforge_admission::*;
use marketforge_numerical::{DecimalDecoder, Domain};
use marketforge_observations as obs;
use marketforge_trades::{
    Catalog, Feed, Market, Route, bitget,
    normalize::{Denomination, Exchange, Instrument, Native, Settings},
};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).expect("B06 fixture root"));
    let read = |path: &str, pin: &str| {
        let bytes = std::fs::read(root.join(path)).unwrap();
        for (i, byte) in Sha256::digest(&bytes).iter().enumerate() {
            assert_eq!(
                u8::from_str_radix(&pin[2 * i..2 * i + 2], 16).unwrap(),
                *byte
            );
        }
        bytes
    };
    let d = DecimalDecoder::new(Domain::NonNegative);
    let text = read(
        "b04-19d8a39d/0007/2.bin",
        "f8e654b46962dd0f6a3e4d6120fb004496f8a5e50da73cea1466652be5ce8907",
    );
    let binary = read(
        "b04-19d8a39d/0001/2.bin",
        "31af0d7ec397011862e4c38b02ca6a45a112bcd01a505fbb1e7397449e520a90",
    );
    let plan = bitget(&Catalog::load().unwrap(), Market::Linear, "BTCUSDT", None).unwrap();
    for (market, count) in [(Market::Spot, 3), (Market::Linear, 2)] {
        let route = Route {
            feed: Feed::BitgetTrade,
            market,
            symbol: "BTCUSDT",
        };
        let instrument = Instrument {
            exchange: Exchange::Bitget,
            market,
            symbol: route.symbol,
            revision: 7,
            native: Denomination::Base,
            contract: None,
        };
        let cfg = Settings::new(route, instrument, d, Native(d))
            .unwrap()
            .detailed();
        let batch = if market == Market::Spot {
            cfg.json(&text, None).unwrap()
        } else {
            cfg.binary(&plan, &binary, None).unwrap()
        };
        let mut gate = TradeGate::new(
            route,
            instrument,
            0,
            4,
            ContentAwareWindow::<TradeContent>::new(8, 64, Eviction::Fifo).unwrap(),
            Unordered,
            RejectInvalid,
        )
        .unwrap();
        let first = gate.admit(0, &batch).unwrap();
        assert_eq!(first.len(), count);
        assert!(
            first
                .iter()
                .all(|r| r.action == Action::Accept && r.evidence.order == Order::Unverified)
        );
        gate.reconnect(1).unwrap();
        assert!(
            gate.admit(1, &batch)
                .unwrap()
                .iter()
                .all(|r| r.action == Action::Suppress)
        );
        let mut disabled = TradeGate::new(
            route,
            instrument,
            0,
            4,
            NoDeduplication,
            Unordered,
            ReportAndContinue,
        )
        .unwrap();
        assert!(
            disabled
                .admit(0, &batch)
                .unwrap()
                .iter()
                .all(|r| r.evidence.membership == Membership::Unchecked)
        );
    }
    let bytes = read(
        "b06-b0ccf1f6-stream/0250/4.bin",
        "b299ca2b990439ec26c65a543172050a41d08784757f40db4f07200ae9e2aa77",
    );
    let route = obs::Route {
        exchange: Exchange::Bitget,
        market: Market::Linear,
        symbol: "*",
        rest: false,
        sbe: false,
        name: "liquidation",
    };
    let gate = LiquidationGate::new(route, 0, 4).unwrap();
    let frame = route.decode(&bytes).unwrap();
    for _ in 0..2 {
        let rows = gate
            .admit(0, &frame, obs::Field::LiquidationPrice, &d, &d, |s| {
                (s == "ATUSDT").then_some(obs::Instrument {
                    exchange: Exchange::Bitget,
                    symbol: "ATUSDT",
                    market: Market::Linear,
                    revision: 8,
                    contract: None,
                })
            })
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].observation.reporting,
            obs::Reporting::LargestPerPositionPerSymbolPerSecond
        );
        assert_eq!(rows[0].observation.timestamp_ns, 1797278110275000000);
        assert_eq!(rows[0].decision.action, Action::Accept);
        assert_eq!(
            rows[0].decision.evidence.membership,
            Membership::Unidentified
        );
    }
    println!(
        "Bitget 3 JSON + 2 SBE trades, 5 scripted repeats after reconnect, 1 sampled wildcard liquidation replayed twice"
    );
}
