//! Feed with the digest-verified D02 oracle JSONL. Single connection per variant.
#[path = "../../parsing/depth/examples/common/mod.rs"]
mod common;
use common::{Source, decoder};
use marketforge_books::{BTreeBook, Error as BookError};
use marketforge_depth::{Coverage, Denomination::Native as Units};
use marketforge_depth_decoding::*;
use marketforge_integrity::{
    Current, Decision, Error as Failure, Observer, Policy, Status, Stream,
};
use marketforge_sdk::depth::{Ordered, Side};
use serde::Deserialize;
use std::{collections::BTreeMap, io::BufRead};

#[derive(Deserialize)]
struct Expected {
    kind: String,
    first: Option<u64>,
    last: Option<u64>,
    previous: Option<i64>,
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
fn units(s: &str) -> i64 {
    let (a, b) = s.split_once('.').unwrap_or((s, ""));
    let mut digits = b.trim_end_matches('0').to_owned();
    assert!(digits.len() <= 8);
    while digits.len() < 8 {
        digits.push('0')
    }
    format!("{a}{digits}").parse().unwrap()
}

fn main() {
    let catalog = Catalog::load().unwrap();
    let mut cases: BTreeMap<String, Vec<Case>> = BTreeMap::new();
    for line in std::io::stdin().lock().lines() {
        let c: Case = serde_json::from_str(&line.unwrap()).unwrap();
        cases.entry(c.route.variant.clone()).or_default().push(c)
    }
    let mut totals = BTreeMap::new();
    let mut links = 0;
    let mut frames = 0;
    for (name, group) in &cases {
        let d = decoder(&catalog, &group[0].route);
        let mut ordinal = None;
        let mut previous = None;
        let mut observer = None;
        let mut stream = None;
        let mut retained = [BTreeMap::new(), BTreeMap::new()];
        let mut prior = None;
        let mut coverage = None;
        let mut invalid = false;
        let wires: Vec<_> = group
            .iter()
            .map(|case| std::fs::read(&case.path).unwrap())
            .collect();
        for (case, wire) in group.iter().zip(&wires) {
            let path = std::path::Path::new(&case.path);
            let n = path
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .parse::<usize>()
                .unwrap();
            assert_eq!(path.parent(), std::path::Path::new(&group[0].path).parent());
            assert!(ordinal.is_none_or(|old| n > old), "{name}");
            ordinal = Some(n);
            frames += 1;
            let x = &case.expected;
            let f = d.decode(wire).unwrap();
            let m = f.metadata;
            let r = m.route;
            assert_eq!(format!("{:?}", m.kind), x.kind);
            assert_eq!(m.sequence.first, x.first.map(i128::from));
            assert_eq!(m.sequence.last, x.last.map(i128::from));
            assert_eq!(m.sequence.previous, x.previous.map(i128::from));
            assert_eq!(m.cross_sequence, x.cross);
            let fixed = Fixed::new(8).unwrap();
            let settings = Settings::new(1, Units, fixed, fixed);
            if r.rest {
                assert!(
                    matches!(f.normalize(&settings), Ok(Depth::Snapshot(_))),
                    "{name}"
                );
                assert_eq!(Policy::select(r), Err(Failure::Binding));
                *totals.entry("REST only").or_insert(0) += 1;
                continue;
            }
            let p = Policy::select(r).unwrap();
            if let Some(old) = previous
                && m.kind == Kind::Absolute
            {
                assert_eq!(
                    marketforge_integrity::adjacency(old, &f),
                    Ok(Decision::Update),
                    "{name}"
                );
                links += 1;
            }
            previous = Some(m);
            let id = x.last.unwrap();
            if p == Policy::Observation {
                let o = observer.get_or_insert_with(|| Observer::new(r, 1, settings).unwrap());
                let decision = o.observe(1, &f).unwrap_or_else(|e| panic!("{name} {e:?}"));
                let expected = if prior == Some(id) {
                    Decision::Duplicate
                } else {
                    Decision::Image
                };
                assert_eq!(decision, expected, "{name}");
                let (last, rows) = o.latest().unwrap();
                assert_eq!(last.last, i128::from(id));
                assert_eq!(rows.len(), x.levels.len());
                for ((side, l), (s, p, q, _)) in rows.iter().zip(&x.levels) {
                    assert_eq!(
                        (*side == Side::Bid, l.price, l.quantity),
                        (s == "Bid", units(p), units(q))
                    );
                }
                prior = Some(id);
                *totals.entry("Observation").or_insert(0) += 1;
                continue;
            }
            let context = marketforge_depth::Context {
                instrument: Instrument {
                    route: r,
                    revision: 1,
                    native: Units,
                    contract: None,
                },
                price: fixed,
                quantity: fixed,
                denomination: Units,
            };
            let s = stream.get_or_insert_with(|| {
                Stream::<_, _, _, Current>::new(BTreeBook::<_>::new(context), context, 1).unwrap()
            });
            let before = s.baseline();
            if m.kind == Kind::Absolute && coverage.is_none() {
                if let Some(old) = prior {
                    match p {
                        Policy::SpotRange | Policy::GateRange => {
                            assert!(x.first.unwrap() <= old + 1 && id > old, "{name}")
                        }
                        Policy::FuturesRange => assert_eq!(x.previous.unwrap() as u64, old),
                        Policy::BybitFull => assert_eq!(id, old + 1),
                        _ => panic!("{name}"),
                    }
                }
                prior = Some(id);
                assert_eq!(
                    s.receive(1, Ok(f), case.received),
                    Err(if invalid {
                        Failure::Invalid
                    } else {
                        Failure::MissingImage
                    })
                );
                invalid = true;
                assert!(s.authoritative().is_none() && s.baseline().is_none());
                *totals.entry("No bridge").or_insert(0) += 1;
                continue;
            }
            if invalid {
                assert_eq!(s.receive(1, Ok(f), case.received), Err(Failure::Invalid));
                assert_eq!(s.baseline(), before);
                *totals.entry("After invalidation").or_insert(0) += 1;
                continue;
            }
            let snapshot = m.kind == Kind::Snapshot;
            if snapshot {
                retained = [BTreeMap::new(), BTreeMap::new()]
            }
            let mut outside = false;
            for (side, price, qty, _) in &x.levels {
                let index = usize::from(side == "Ask");
                let (price, q) = (units(price), units(qty));
                if !snapshot
                    && let Some(Coverage::Bounded {
                        bid_floor,
                        ask_ceiling,
                    }) = coverage
                {
                    outside |= if index == 0 {
                        bid_floor.is_none_or(|p| price < p)
                    } else {
                        ask_ceiling.is_none_or(|p| price > p)
                    };
                }
                if q == 0 {
                    retained[index].remove(&price);
                } else {
                    retained[index].insert(price, q);
                }
            }
            let result = s.receive(1, Ok(f), case.received);
            if outside {
                assert_eq!(
                    result,
                    Err(Failure::Mutation(BookError::Coverage)),
                    "{name}"
                );
                assert_eq!(s.baseline(), before);
                assert!(s.authoritative().is_none() && s.unverified().is_none());
                *totals.entry("Coverage rejection").or_insert(0) += 1;
                invalid = true;
                continue;
            }
            if snapshot {
                coverage = Some(Coverage::Bounded {
                    bid_floor: retained[0].keys().next().copied(),
                    ask_ceiling: retained[1].keys().next_back().copied(),
                });
            }
            assert_eq!(
                result,
                Ok(if snapshot {
                    Decision::Image
                } else {
                    Decision::Update
                }),
                "{}",
                case.path
            );
            let baseline = s.baseline().unwrap();
            assert_eq!(baseline.last, i128::from(id));
            assert_eq!(baseline.cross, x.cross);
            let b = if !snapshot && matches!(p, Policy::BybitCross | Policy::GateImage) {
                assert_eq!(s.status(), Status::Unverified);
                assert!(s.authoritative().is_none());
                *totals.entry("Unverified").or_insert(0) += 1;
                s.unverified().unwrap()
            } else {
                *totals.entry("Valid").or_insert(0) += 1;
                s.authoritative().unwrap()
            };
            assert_eq!(Some(b.header().unwrap().coverage), coverage);
            for (i, side) in [Side::Bid, Side::Ask].into_iter().enumerate() {
                let actual: BTreeMap<_, _> = b
                    .ordered(side)
                    .levels
                    .map(|l| (l.price, l.quantity))
                    .collect();
                assert_eq!(actual, retained[i], "{name}");
            }
        }
    }
    assert_eq!((frames, links, cases.len()), (1434, 597, 182));
    assert_eq!(
        totals,
        BTreeMap::from([
            ("Valid", 287),
            ("Unverified", 25),
            ("REST only", 28),
            ("No bridge", 240),
            ("Coverage rejection", 37),
            ("After invalidation", 245),
            ("Observation", 572)
        ])
    );
    println!(
        "{frames} frames, {links} links across {} variants {totals:?}",
        cases.len()
    );
}
