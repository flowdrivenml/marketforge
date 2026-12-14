//! Shared synthetic D01 traces for the correctness and measurement binaries.
//! A cycle restores the initial financial state with real, measured operations.
use marketforge_books::{BTreeBook, DenseBook, SortedVecBook};
use marketforge_conformance::books::{UNITS, preflight, rejection};
use marketforge_depth::{Batch, Context, Coverage, Flat, Header, Level, Sequence};
use marketforge_sdk::depth::{
    Absolute, Apply, Best, Exact, Liquidity, Ordered, PriceRange, Relative, Side, Snapshot, Top,
    View,
};
use serde::Serialize;
use std::{fmt::Debug, hint::black_box};

type Units = Context<&'static str, u8, u8>;
type Row<Q> = Level<i64, Q>;
type Message<O, Q> = Batch<O, Header<Units, i64>, Flat<Vec<(Side, Row<Q>)>>>;

pub trait Store<Q>:
    'static
    + Apply<Message<Snapshot, Q>>
    + Apply<Message<Absolute, Q>>
    + Apply<Message<Relative, Q>>
    + for<'a> View<Level<'a> = Row<Q>>
    + Best
    + Exact<i64>
    + Ordered
    + Top
    + PriceRange<i64>
{
}

impl<Q, B> Store<Q> for B where
    B: 'static
        + Apply<Message<Snapshot, Q>>
        + Apply<Message<Absolute, Q>>
        + Apply<Message<Relative, Q>>
        + for<'a> View<Level<'a> = Row<Q>>
        + Best
        + Exact<i64>
        + Ordered
        + Top
        + PriceRange<i64>
{
}

#[derive(Clone, Copy, Debug, Serialize)]
pub enum Kind {
    Snapshot,
    Absolute,
    Relative,
    Lookup,
    Traversal,
    Mixed,
}

#[derive(Debug, Serialize)]
pub struct Case {
    pub policy: &'static str,
    pub kind: Kind,
    pub depth_per_side: usize,
    pub stride: i64,
    pub span_ticks: i64,
    pub min_tick: i64,
    pub update_rows: usize,
    pub representation: &'static str,
    pub emit: bool,
    pub capacity_per_side: Option<usize>,
    pub operations: u64,
}

impl Case {
    pub fn id(&self) -> String {
        format!(
            "{}-{:?}-d{}-s{}-b{}-{}-{}",
            self.policy,
            self.kind,
            self.depth_per_side,
            self.stride,
            self.update_rows,
            self.representation,
            self.emit
        )
    }
}

fn batch<O, Q>(operation: O, rows: Vec<(Side, Row<Q>)>) -> Message<O, Q> {
    Batch::new(
        operation,
        Header {
            context: UNITS,
            coverage: Coverage::Full,
            source_ns: None,
            received_ns: None,
            sequence: Sequence::default(),
            extra: (),
        },
        Flat(rows),
    )
}

pub struct Phase<Q> {
    pub image: Message<Snapshot, Q>,
    pub absolute: Message<Absolute, Q>,
    relative: Message<Relative, Q>,
}

pub struct Trace<Q> {
    pub case: Case,
    pub phases: [Phase<Q>; 2],
}

pub fn commit<B: Apply<M>, M>(book: &mut B, message: &M) {
    match book.apply(black_box(message)) {
        Ok(changes) => {
            black_box(changes);
        }
        Err(_) => panic!("rejected operation in a valid book trace"),
    }
}

impl<Q: Copy + From<i16> + Eq + Debug> Trace<Q> {
    pub fn new(case: Case) -> Self {
        // Independent expected images by position. No store output is used as an oracle.
        let phase = |changed: bool| {
            let mut rows = Vec::new();
            let mut absolute = Vec::new();
            let mut relative = Vec::new();
            for side in [Side::Bid, Side::Ask] {
                for index in 0..case.depth_per_side {
                    let distance = case.stride * index as i64;
                    let price = case.min_tick - 1
                        + match side {
                            Side::Bid => case.span_ticks / 2 - distance,
                            Side::Ask => case.span_ticks / 2 + 1 + distance,
                        };
                    let selected = side == Side::Bid
                        && index
                            < if matches!(case.kind, Kind::Mixed) {
                                1
                            } else {
                                case.update_rows
                            };
                    let shifted = selected && matches!(case.kind, Kind::Mixed);
                    let level = |price, q: i16| Level {
                        price,
                        quantity: Q::from(q),
                        metadata: (),
                    };
                    let amount = 10 + index as i16 + i16::from(changed && selected);
                    // Mixed inserts a new best and removes the previous best in one batch.
                    let row = level(price - i64::from(shifted && changed), amount);
                    rows.push((side, row));
                    if selected {
                        absolute.push((side, row));
                        if shifted {
                            absolute.push((side, level(price - i64::from(!changed), 0)));
                        }
                        relative.push((side, level(price, if changed { 1 } else { -1 })));
                    }
                }
            }
            Phase {
                image: batch(Snapshot, rows),
                absolute: batch(Absolute, absolute),
                relative: batch(Relative, relative),
            }
        };
        let phases = [phase(false), phase(true)];
        Self { case, phases }
    }

    pub fn initialize(&self, book: &mut impl Store<Q>) {
        commit(book, &self.phases[0].image);
    }

    fn reads<const CHECK: bool>(&self, book: &impl Store<Q>, phase: &Phase<Q>, kind: Kind) {
        for side in [Side::Bid, Side::Ask] {
            let offset = usize::from(side == Side::Ask) * self.case.depth_per_side;
            let rows = &phase.image.rows.0[offset..offset + self.case.depth_per_side];
            if matches!(kind, Kind::Lookup | Kind::Mixed) {
                let best = black_box(book.best(side));
                let exact = black_box(book.exact(side, black_box(&rows[2].1.price)));
                if CHECK {
                    assert_eq!(best, Liquidity::Present(rows[0].1));
                    assert_eq!(exact, Liquidity::Present(rows[2].1));
                }
            }
            if matches!(kind, Kind::Traversal | Kind::Mixed) {
                let a = rows[1].1.price;
                let b = rows[3].1.price;
                consume::<CHECK, _>(book.top(side, black_box(3)), &rows[..3]);
                consume::<CHECK, _>(
                    book.range(side, black_box(a.min(b)..=a.max(b))),
                    &rows[1..4],
                );
                consume::<CHECK, _>(book.ordered(side), rows);
            }
        }
    }

    pub fn cycle<const CHECK: bool>(&self, book: &mut impl Store<Q>) {
        if CHECK {
            self.reads::<true>(book, &self.phases[0], Kind::Mixed);
        }
        for phase in [&self.phases[1], &self.phases[0]] {
            let kind = self.case.kind;
            match kind {
                Kind::Snapshot => commit(book, &phase.image),
                Kind::Absolute | Kind::Mixed => commit(book, &phase.absolute),
                Kind::Relative => commit(book, &phase.relative),
                Kind::Lookup | Kind::Traversal => (),
            }
            if matches!(kind, Kind::Lookup | Kind::Traversal | Kind::Mixed) {
                self.reads::<CHECK>(book, phase, kind);
            }
            if CHECK {
                self.reads::<true>(book, phase, Kind::Mixed);
            }
        }
    }
}

pub fn consume<const CHECK: bool, Q: Copy + Debug + Eq>(
    window: marketforge_sdk::depth::Window<impl Iterator<Item = Row<Q>>>,
    rows: &[(Side, Row<Q>)],
) {
    let complete = black_box(window.complete);
    let mut count = 0;
    for item in window.levels {
        let row = black_box(item);
        if CHECK {
            assert_eq!(row, rows[count].1);
            count += 1;
        }
    }
    if CHECK {
        assert!(complete);
        assert_eq!(count, rows.len());
    }
}

pub trait Runner {
    fn run<Q, B>(&mut self, trace: Trace<Q>, make: impl Fn() -> B)
    where
        Q: Copy + From<i16> + Debug + Eq,
        B: Store<Q>;
}

pub fn suite(runner: &mut impl Runner) {
    use Kind::*;
    // D06 covers i64 quantities. Do not infer this conformance for i32 probes.
    macro_rules! verify {
        (i32, $make:ident, $emit:tt) => {};
        (i64, $make:ident, false) => {{
            let mut book = $make();
            preflight(&mut book);
            rejection(&mut book, |b| b.header().copied());
        }};
        (i64, $make:ident, true) => {{
            use marketforge_books::Change;
            use marketforge_conformance::books::{entry, message};
            let mut book = $make();
            preflight(&mut book);
            rejection(&mut book, |b| b.header().copied());
            let one = [(Side::Bid, 100, 1)];
            let two = [(Side::Bid, 100, 2)];
            book.apply(&message(marketforge_sdk::depth::Snapshot, &one))
                .unwrap();
            let diff = |a, b| Change {
                side: Side::Bid,
                price: 100,
                before: Some(entry(100, a)),
                after: Some(entry(100, b)),
            };
            assert_eq!(
                book.apply(&message(marketforge_sdk::depth::Snapshot, &two))
                    .unwrap(),
                &[diff(1, 2)]
            );
            assert_eq!(
                book.apply(&message(marketforge_sdk::depth::Absolute, &one))
                    .unwrap(),
                &[diff(2, 1)]
            );
        }};
    }
    macro_rules! policies {
        ($q:ident, $emit:tt, $depth:expr, $stride:expr, $batch:expr, $kinds:expr) => {{
            let depth = $depth;
            let stride = $stride;
            let span = 2 * depth as i64 * stride;
            let min = (101 - span / 2).max(1);
            let max = min + span - 1;
            let tree = || BTreeBook::<_, i64, $q, (), $emit>::new(UNITS);
            let dense =
                || DenseBook::<_, i64, $q, (), false, $emit>::new(UNITS, min, max, 1).unwrap();
            let bitmap =
                || DenseBook::<_, i64, $q, (), true, $emit>::new(UNITS, min, max, 1).unwrap();
            let linear =
                || SortedVecBook::<_, i64, $q, (), false, $emit>::new(UNITS, depth).unwrap();
            let binary =
                || SortedVecBook::<_, i64, $q, (), true, $emit>::new(UNITS, depth).unwrap();
            verify!($q, tree, $emit);
            verify!($q, dense, $emit);
            verify!($q, bitmap, $emit);
            verify!($q, linear, $emit);
            verify!($q, binary, $emit);
            for kind in $kinds {
                let case = |policy, capacity_per_side| Case {
                    policy,
                    kind,
                    depth_per_side: depth,
                    stride,
                    span_ticks: span,
                    min_tick: min,
                    update_rows: match kind {
                        Lookup | Traversal => 0,
                        Snapshot => 2 * depth,
                        Mixed => 2,
                        _ => $batch,
                    },
                    representation: stringify!($q),
                    emit: $emit,
                    capacity_per_side,
                    operations: match kind {
                        Lookup => 8,
                        Traversal => 12,
                        Mixed => 22,
                        _ => 2,
                    },
                };
                runner.run(Trace::new(case("tree", tree().capacity_per_side())), tree);
                runner.run(
                    Trace::new(case("dense", dense().capacity_per_side())),
                    dense,
                );
                runner.run(
                    Trace::new(case("bitmap", bitmap().capacity_per_side())),
                    bitmap,
                );
                runner.run(
                    Trace::new(case("linear", linear().capacity_per_side())),
                    linear,
                );
                runner.run(
                    Trace::new(case("binary", binary().capacity_per_side())),
                    binary,
                );
            }
        }};
    }
    policies!(
        i64,
        false,
        8,
        1,
        1,
        [Snapshot, Absolute, Relative, Lookup, Traversal]
    );
    policies!(
        i64,
        false,
        64,
        3,
        4,
        [Snapshot, Absolute, Relative, Lookup, Traversal, Mixed]
    );
    if std::env::var_os("MARKETFORGE_D11").is_some() {
        // Constant density, with interior depth samples between the endpoints.
        for depth in [8, 16, 24, 32, 48, 96, 128] {
            policies!(
                i64,
                false,
                depth,
                3,
                1,
                [Absolute, Lookup, Traversal, Mixed]
            );
        }
        // Hold depth fixed and vary batch width, then tick spacing.
        for rows in [1, 2, 8, 16, 32, 64] {
            policies!(i64, false, 64, 3, rows, [Absolute]);
        }
        policies!(i64, false, 64, 1, 1, [Lookup, Traversal]);
        for stride in [2, 4, 6, 12] {
            policies!(i64, false, 64, stride, 1, [Traversal, Mixed]);
        }
        // Constant span of 384 ticks at depths 16, 32 and 64.
        policies!(i64, false, 16, 12, 1, [Traversal, Mixed]);
        policies!(i64, false, 32, 6, 1, [Traversal, Mixed]);
    } else {
        policies!(i32, false, 64, 3, 4, [Absolute, Mixed]);
    }
    policies!(i64, true, 64, 3, 4, [Snapshot, Absolute]);
}
