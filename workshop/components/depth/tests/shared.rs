//! Test-only adapter over Shared's real BookStore. All prices and base
//! amounts here are whole units. No other representation inherits this test.
use marketforge_depth::{Batch, Context, Coverage, Denomination, Flat, Header, Level, Sequence};
use marketforge_engine::{
    book::{BookChange, BookLevel, BookStore},
    canonical::BookSide,
};
use marketforge_numerical::Decimal;
use marketforge_sdk::depth::{
    Absolute, Apply, Best, Clear, Exact, Initialized,
    Liquidity::{self, *},
    Ordered, PriceRange, Relative,
    Side::{self, *},
    Snapshot, Top, View, Window,
};
use std::ops::RangeInclusive;

type Fields = Context<&'static str, u8, u8>;
type Meta = Header<Fields, i64>;
type Message<O> = Batch<O, Meta, Flat<Vec<(Side, Level<i64, i64>)>>>;
const UNITS: Fields = Fields {
    instrument: "spot/test/v1",
    price: 0,
    quantity: 0,
    denomination: Denomination::Base,
};

fn message<O>(op: O, values: &[(Side, i64, i64)]) -> Message<O> {
    let rows = values
        .iter()
        .map(|&(side, price, quantity)| {
            (
                side,
                Level {
                    price,
                    quantity,
                    metadata: (),
                },
            )
        })
        .collect();
    Batch::new(
        op,
        Header {
            context: UNITS,
            coverage: Coverage::Full,
            sequence: Sequence::default(),
            source_ns: None,
            received_ns: None,
            extra: (),
        },
        Flat(rows),
    )
}

fn base(n: i64) -> BookLevel {
    BookLevel {
        quantity_base: Some(n.into()),
        quantity_quote: None,
        quantity_contracts: None,
        order_count: None,
    }
}

#[derive(Default)]
struct Probe {
    inner: BookStore,
    last: Option<Meta>,
}

impl Initialized for Probe {
    fn initialized(&self) -> bool {
        self.inner.is_initialized()
    }
}

impl Clear for Probe {
    fn clear(&mut self) {
        self.inner.clear();
        self.last = None;
    }
}

impl View for Probe {
    type Level<'a> = (i64, &'a BookLevel);
}

impl Exact<i64> for Probe {
    fn exact(&self, side: Side, price: &i64) -> Liquidity<Self::Level<'_>> {
        if !self
            .last
            .is_some_and(|h| h.coverage.covers_by(side, price, i64::cmp))
        {
            return Unknown;
        }
        let levels = match side {
            Bid => self.inner.bids(),
            Ask => self.inner.asks(),
        };
        levels
            .get(&Decimal::from(*price))
            .map_or(Absent, |v| Present((*price, v)))
    }
}

fn units(price: &Decimal) -> i64 {
    i64::try_from(*price).unwrap()
}

impl Ordered for Probe {
    fn ordered(&self, side: Side) -> Window<impl Iterator<Item = Self::Level<'_>>> {
        let bids = self
            .inner
            .bids()
            .iter()
            .rev()
            .take(if side == Bid { usize::MAX } else { 0 });
        let asks = self
            .inner
            .asks()
            .iter()
            .take(if side == Ask { usize::MAX } else { 0 });
        Window {
            complete: self.last.is_some_and(|m| m.coverage == Coverage::Full),
            levels: bids.chain(asks).map(|(p, l)| (units(p), l)),
        }
    }
}

impl Best for Probe {
    fn best(&self, side: Side) -> Liquidity<Self::Level<'_>> {
        let mut view = self.ordered(side);
        match view.levels.next() {
            Some(level) => Present(level),
            None if view.complete => Absent,
            None => Unknown,
        }
    }
}

impl Top for Probe {
    fn top(&self, side: Side, n: usize) -> Window<impl Iterator<Item = Self::Level<'_>>> {
        let view = self.ordered(side);
        let count = match side {
            Bid => self.inner.bids().len(),
            Ask => self.inner.asks().len(),
        };
        Window {
            complete: view.complete || count >= n,
            levels: view.levels.take(n),
        }
    }
}

impl PriceRange<i64> for Probe {
    fn range(
        &self,
        side: Side,
        bounds: RangeInclusive<i64>,
    ) -> Window<impl Iterator<Item = Self::Level<'_>>> {
        let complete = bounds.is_empty()
            || self.last.is_some_and(|m| {
                let outer = if side == Bid {
                    bounds.start()
                } else {
                    bounds.end()
                };
                m.coverage.covers_by(side, outer, i64::cmp)
            });
        Window {
            complete,
            levels: self
                .ordered(side)
                .levels
                .filter(move |(p, _)| bounds.contains(p)),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Reject {
    Context,
    Capacity,
    Coverage,
    Invalid,
    Arithmetic,
}

fn check<O>(msg: &Message<O>) -> Result<(), Reject> {
    if msg.header.context != UNITS {
        return Err(Reject::Context);
    }
    // A concrete input cap for this probe, independent of stored depth.
    if msg.rows.0.len() > 4 {
        return Err(Reject::Capacity);
    }
    if msg
        .rows
        .0
        .iter()
        .any(|(s, l)| !msg.header.coverage.covers_by(*s, &l.price, i64::cmp))
    {
        return Err(Reject::Coverage);
    }
    Ok(())
}

impl Apply<Message<Snapshot>> for Probe {
    type Error = Reject;
    type Changes<'a> = ();
    fn apply(&mut self, msg: &Message<Snapshot>) -> Result<(), Reject> {
        check(msg)?;
        let levels = |side| {
            msg.rows
                .0
                .iter()
                .filter(|(s, _)| *s == side)
                .map(|(_, l)| (l.price.into(), base(l.quantity)))
                .collect()
        };
        self.inner
            .replace_snapshot(levels(Bid), levels(Ask))
            .map_err(|_| Reject::Invalid)?;
        self.last = Some(msg.header);
        Ok(())
    }
}

trait Update {
    fn resulting(book: &Probe, side: Side, price: i64, value: i64) -> Result<i64, Reject>;
}
impl Update for Absolute {
    fn resulting(_: &Probe, _: Side, _: i64, value: i64) -> Result<i64, Reject> {
        Ok(value)
    }
}
impl Update for Relative {
    fn resulting(book: &Probe, side: Side, price: i64, value: i64) -> Result<i64, Reject> {
        let current = match book.exact(side, &price) {
            Present((_, l)) => units(&l.quantity_base.unwrap()),
            Absent => 0,
            Unknown => return Err(Reject::Coverage),
        };
        current
            .checked_add(value)
            .filter(|n| *n >= 0)
            .ok_or(Reject::Arithmetic)
    }
}

impl<O: Update> Apply<Message<O>> for Probe {
    type Changes<'a> = Vec<BookChange>;
    type Error = Reject;
    fn apply(&mut self, msg: &Message<O>) -> Result<Vec<BookChange>, Reject> {
        check(msg)?;
        if self.last.map(|h| h.coverage) != Some(msg.header.coverage) {
            return Err(Reject::Coverage);
        }
        let mut changes = Vec::new();
        for (side, row) in &msg.rows.0 {
            let q = O::resulting(self, *side, row.price, row.quantity)?;
            let side = match side {
                Bid => BookSide::Bid,
                Ask => BookSide::Ask,
            };
            changes.push((side, row.price.into(), base(q)));
        }
        let committed = self
            .inner
            .apply_batch(changes)
            .map_err(|_| Reject::Invalid)?;
        self.last = Some(msg.header);
        Ok(committed)
    }
}

fn prices<'a>(view: Window<impl Iterator<Item = (i64, &'a BookLevel)>>) -> Vec<i64> {
    view.levels.map(|(price, _)| price).collect()
}

#[test]
fn absolute_and_replacement_use_shared_state() {
    let mut book = Probe::default();
    assert_eq!(book.best(Bid), Unknown);
    assert!(book.apply(&message(Absolute, &[(Bid, 95, 1)])).is_err());
    book.apply(&message(
        Snapshot,
        &[(Bid, 99, 1), (Ask, 103, 7), (Bid, 100, 2), (Ask, 102, 3)],
    ))
    .unwrap();
    assert_eq!(prices(book.ordered(Bid)), [100, 99]);
    assert_eq!(prices(book.ordered(Ask)), [102, 103]);
    assert_eq!(prices(book.top(Bid, 1)), [100]);
    assert!(prices(book.top(Ask, 0)).is_empty());
    assert_eq!(prices(book.range(Ask, 102..=103)), [102, 103]);
    assert_eq!(prices(book.range(Bid, 99..=99)), [99]);
    assert!(prices(book.range(Bid, RangeInclusive::new(100, 99))).is_empty());
    let changes = book
        .apply(&message(
            Absolute,
            &[(Ask, 102, 0), (Bid, 100, 2), (Bid, 99, 4), (Ask, 104, 8)],
        ))
        .unwrap();
    assert_eq!(
        changes,
        [
            (BookSide::Ask, 102.into(), base(0)),
            (BookSide::Bid, 99.into(), base(4)),
            (BookSide::Ask, 104.into(), base(8)),
        ]
    );
    assert_eq!(book.best(Ask), Present((103, &base(7))));
    assert_eq!(book.exact(Bid, &99), Present((99, &base(4))));
    book.apply(&message(Snapshot, &[])).unwrap();
    assert!(book.initialized());
    assert_eq!(book.best(Ask), Absent);
    assert_eq!(book.exact(Bid, &99), Absent);
    book.clear();
    assert!(!book.initialized());
    assert_eq!(book.exact(Bid, &99), Unknown);
}

#[test]
fn absent_and_unknown_are_different() {
    let mut book = Probe::default();
    let mut image = message(Snapshot, &[(Bid, 100, 5)]);
    image.header.coverage = Coverage::Bounded {
        bid_floor: Some(99),
        ask_ceiling: None,
    };
    book.apply(&image).unwrap();
    assert_eq!(book.exact(Bid, &99), Absent);
    assert_eq!(book.exact(Bid, &98), Unknown);
    assert_eq!(book.best(Ask), Unknown);
    assert!(!book.ordered(Bid).complete);
    assert!(book.top(Bid, 1).complete);
    assert!(!book.top(Bid, 2).complete);
    assert!(book.range(Bid, 99..=100).complete);
    assert!(!book.range(Bid, 98..=100).complete);
    let mut update = message(Relative, &[(Bid, 100, -1), (Bid, 98, 4)]);
    update.header.coverage = image.header.coverage;
    assert_eq!(book.apply(&update), Err(Reject::Coverage));
    assert_eq!(book.best(Bid), Present((100, &base(5))));
}

#[test]
fn signed_deltas_checked_before_commit() {
    let mut book = Probe::default();
    book.apply(&message(Snapshot, &[(Bid, 100, 5), (Ask, 101, i64::MAX)]))
        .unwrap();
    for row in [(Bid, 100, -6), (Ask, 102, -1), (Ask, 101, 1)] {
        let mut update = message(Relative, &[(Bid, 99, 2), row]);
        update.header.sequence.last = Some(17);
        let before = book.last;
        assert_eq!(book.apply(&update), Err(Reject::Arithmetic));
        assert_eq!(book.last, before);
        assert_eq!(book.exact(Bid, &99), Absent);
    }
    let changes = book
        .apply(&message(
            Relative,
            &[(Ask, 101, 0), (Bid, 99, 2), (Bid, 100, -5)],
        ))
        .unwrap();
    assert_eq!(
        changes,
        [
            (BookSide::Bid, 99.into(), base(2)),
            (BookSide::Bid, 100.into(), base(0))
        ]
    );
    assert_eq!(book.best(Bid), Present((99, &base(2))));
    assert_eq!(book.best(Ask), Present((101, &base(i64::MAX))));
}

#[test]
fn late_errors_and_incompatible_settings_leave_state_unchanged() {
    let mut book = Probe::default();
    book.apply(&message(Snapshot, &[(Bid, 100, 4)])).unwrap();
    let before = book.last;
    let mut update = message(Absolute, &[(Bid, 100, 8), (Ask, 106, -1)]);
    update.header.sequence.last = Some(3);
    assert_eq!(book.apply(&update), Err(Reject::Invalid));
    assert_eq!(
        book.apply(&message(Absolute, &[(Bid, 100, 2), (Bid, 100, 3)])),
        Err(Reject::Invalid)
    );
    assert_eq!(
        book.apply(&message(Snapshot, &[(Ask, 102, 1), (Bid, 90, 0)])),
        Err(Reject::Invalid)
    );
    assert_eq!(
        book.apply(&message(Absolute, &[(Ask, 101, 1); 5])),
        Err(Reject::Capacity)
    );
    for fields in [
        Context {
            instrument: "spot/other/v1",
            ..UNITS
        },
        Context { price: 2, ..UNITS },
        Context {
            quantity: 4,
            ..UNITS
        },
        Context {
            denomination: Denomination::Contracts,
            ..UNITS
        },
    ] {
        let mut update = message(Absolute, &[(Bid, 100, 8)]);
        update.header.context = fields;
        assert_eq!(book.apply(&update), Err(Reject::Context));
    }
    assert_eq!(book.last, before);
    assert_eq!(book.best(Bid), Present((100, &base(4))));
    assert_eq!(book.best(Ask), Absent);
}
