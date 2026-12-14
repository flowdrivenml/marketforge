//! D07 mixed phases, BTreeBook, no changes emitted. Each mixed cycle
//! restores the initial financial state with real validated mutations.
use crate::books::{Case, Kind, Trace, commit};
use marketforge_book_analytics::{Binding, Instrument, Liquidity, Prefix, Product, Version};
use marketforge_books::BTreeBook;
use marketforge_conformance::books::{UNITS, preflight, rejection};
use marketforge_depth::{Batch, Context, Denomination, Flat, Header, Level};
use marketforge_sdk::depth::{Absolute, Side, Snapshot};
use std::{hint::black_box, ops::RangeInclusive};

#[derive(Clone, Copy, Eq, PartialEq)]
struct Spot(&'static str);

impl Instrument for Spot {
    fn terms(&self) -> (Product, Option<marketforge_conversion::Contract>) {
        (Product::Spot, None)
    }
}

type C = Context<Spot, u8, u8>;
const FIELDS: C = C {
    instrument: Spot(UNITS.instrument),
    price: UNITS.price,
    quantity: UNITS.quantity,
    denomination: UNITS.denomination,
};
type Book = BTreeBook<C>;
type Message<O> = Batch<O, Header<C, i64>, Flat<Vec<(Side, Level<i64, i64>)>>>;

struct Phase {
    image: Message<Snapshot>,
    edit: Message<Absolute>,
}

fn phases(depth: usize, stride: i64) -> [Phase; 2] {
    let span_ticks = 2 * depth as i64 * stride;
    let trace = Trace::<i64>::new(Case {
        policy: "tree",
        kind: Kind::Mixed,
        depth_per_side: depth,
        stride,
        span_ticks,
        min_tick: (101 - span_ticks / 2).max(1),
        update_rows: 2,
        representation: "i64",
        emit: false,
        capacity_per_side: None,
        operations: 2,
    });
    trace.phases.map(|phase| {
        let p = phase.image.header;
        let h = Header {
            context: FIELDS,
            coverage: p.coverage,
            source_ns: p.source_ns,
            received_ns: p.received_ns,
            sequence: p.sequence,
            extra: (),
        };
        Phase {
            image: Batch::new(Snapshot, h, phase.image.rows),
            edit: Batch::new(Absolute, h, phase.absolute.rows),
        }
    })
}

trait Policy {
    const NAME: &'static str;
    fn new(binding: Binding<C>) -> Self;
    fn publish<'a>(
        &'a mut self,
        v: Version,
        book: &'a Book,
    ) -> impl Fn(RangeInclusive<i64>) -> Liquidity + 'a;
}

impl Policy for Binding<C> {
    const NAME: &'static str = "direct";
    fn new(binding: Binding<C>) -> Self {
        binding
    }
    fn publish<'a>(
        &'a mut self,
        v: Version,
        book: &'a Book,
    ) -> impl Fn(RangeInclusive<i64>) -> Liquidity + 'a {
        let view = self.direct(v, book).unwrap();
        move |bounds| view.range(Side::Bid, bounds).unwrap()
    }
}
impl Policy for Prefix<C> {
    const NAME: &'static str = "prefix";
    fn new(binding: Binding<C>) -> Self {
        Prefix::new(binding)
    }
    fn publish<'a>(
        &'a mut self,
        v: Version,
        book: &'a Book,
    ) -> impl Fn(RangeInclusive<i64>) -> Liquidity + 'a {
        let view = Prefix::publish(self, v, book).unwrap();
        move |bounds| view.range(Side::Bid, bounds).unwrap()
    }
}

pub trait Runner {
    fn measure<T>(&mut self, label: &str, work: impl FnMut() -> T);
}

struct Query {
    bounds: RangeInclusive<i64>,
    expected: Liquidity,
}

impl Query {
    fn new(phase: &Phase, width: usize) -> Self {
        let rows = &phase.image.rows.0[..width];
        let bounds = rows[width - 1].1.price..=rows[0].1.price;
        let expected = Liquidity {
            version: INITIAL,
            denomination: Denomination::Base,
            occupied: width,
            complete: true,
            quote_scale: 0,
            quantity: rows.iter().map(|(_, r)| i128::from(r.quantity)).sum(),
            quote: rows
                .iter()
                .map(|(_, r)| i128::from(r.quantity) * i128::from(r.price))
                .sum(),
        };
        Self { bounds, expected }
    }

    fn perform<const CHECK: bool>(
        &self,
        read: impl Fn(RangeInclusive<i64>) -> Liquidity,
        version: Version,
        count: usize,
    ) {
        for _ in 0..count {
            let result = black_box(read(black_box(self.bounds.clone())));
            if CHECK {
                assert_eq!(
                    result,
                    Liquidity {
                        version,
                        ..self.expected
                    }
                );
            }
        }
    }
}

const INITIAL: Version = Version {
    stream: 1,
    generation: 1,
    ordinal: 1,
};

struct State<P> {
    book: Book,
    policy: P,
    version: Version,
}

impl<P: Policy> State<P> {
    fn new(phase: &Phase) -> Self {
        let mut book = Book::new(FIELDS);
        commit(&mut book, &phase.image);
        let mut policy = P::new(Binding::new(FIELDS, 1, 0).unwrap());
        {
            let _view = black_box(policy.publish(INITIAL, &book));
        }
        Self {
            book,
            policy,
            version: INITIAL,
        }
    }

    fn cycle<const CHECK: bool>(
        &mut self,
        phases: &[Phase; 2],
        queries: &[Query; 2],
        count: usize,
    ) {
        for i in [1, 0] {
            self.version.ordinal += 1;
            commit(&mut self.book, &phases[i].edit);
            let read = self.policy.publish(self.version, &self.book);
            queries[i].perform::<CHECK>(read, self.version, count);
        }
    }
}

fn evaluate<P: Policy>(runner: &mut impl Runner, depth: usize, stride: i64) {
    let label = format!("{}-d{depth}-s{stride}", P::NAME);
    let phases = phases(depth, stride);
    runner.measure(&format!("{label}-build"), || State::<P>::new(&phases[0]));
    let mut state = State::<P>::new(&phases[0]);
    runner.measure(&format!("{label}-rebuild"), || {
        state.version.ordinal += 1;
        commit(&mut state.book, &phases[0].image);
        let _view = black_box(state.policy.publish(state.version, &state.book));
    });
    for width in [2, depth] {
        let queries = phases.each_ref().map(|p| Query::new(p, width));
        let id = format!("{label}-w{width}");
        {
            state.version.ordinal += 1;
            commit(&mut state.book, &phases[0].image);
            let read = state.policy.publish(state.version, &state.book);
            queries[0].perform::<true>(&read, state.version, 1);
            runner.measure(&format!("{id}-query"), || {
                queries[0].perform::<false>(&read, state.version, 1)
            });
        }
        for count in [1, 16] {
            state.cycle::<true>(&phases, &queries, count);
            runner.measure(&format!("{id}-mixed{count}"), || {
                state.cycle::<false>(&phases, &queries, count)
            });
            state.cycle::<true>(&phases, &queries, count);
        }
    }
}

pub fn suite(runner: &mut impl Runner) {
    let probe = direct_probe();
    assert_eq!(probe()[1].quantity, 21);
    let mut book = BTreeBook::<_>::new(UNITS);
    preflight(&mut book);
    rejection(&mut book, |b| b.header().copied());
    for (depth, stride) in [(8, 3), (64, 3), (64, 12)] {
        evaluate::<Binding<C>>(runner, depth, stride);
        evaluate::<Prefix<C>>(runner, depth, stride);
    }
}

/// Keep construction and updates of the storage itself outside this probe.
pub fn direct_probe() -> impl Fn() -> [Liquidity; 3] {
    let mut book = Book::new(FIELDS);
    let sample = phases(8, 3);
    commit(&mut book, &sample[0].image);
    move || {
        let binding = Binding::new(black_box(FIELDS), 1, 0).unwrap();
        let direct = binding.direct(INITIAL, black_box(&book)).unwrap();
        [
            direct.all(Side::Bid).unwrap(),
            direct.top(Side::Bid, 2).unwrap(),
            direct.range(Side::Bid, 98..=100).unwrap(),
        ]
    }
}
