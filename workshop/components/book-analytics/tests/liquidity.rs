use marketforge_book_analytics::{Binding, Error, Instrument, Liquidity, Prefix, Product, Version};
use marketforge_books::{BTreeBook, DenseBook, SortedVecBook};
use marketforge_conversion::Contract;
use marketforge_depth::{Batch, Context, Coverage, Denomination::*, Flat, Header, Level, Sequence};
use marketforge_numerical::Decimal;
use marketforge_sdk::depth::{
    Absolute, Apply, Clear, Relative,
    Side::{self, *},
    Snapshot,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Spec(u32, Product, Option<Contract>);
impl Instrument for Spec {
    fn terms(&self) -> (Product, Option<Contract>) {
        (self.1, self.2)
    }
}
type C = Context<Spec, u8, u8>;
const SPOT: C = C {
    instrument: Spec(1, Product::Spot, None),
    price: 1,
    quantity: 2,
    denomination: Base,
};
const FULL: Coverage<i64> = Coverage::Full;
const PART: Coverage<i64> = Coverage::Bounded {
    bid_floor: Some(90),
    ask_ceiling: Some(120),
};
fn version(ordinal: u64) -> Version {
    Version {
        stream: 42,
        generation: 7,
        ordinal,
    }
}
type Rows = Flat<Vec<(Side, Level<i64, i64>)>>;
fn batch<O>(
    op: O,
    context: C,
    coverage: Coverage<i64>,
    rows: &[(Side, i64, i64)],
) -> Batch<O, Header<C, i64>, Rows> {
    Batch::new(
        op,
        Header {
            context,
            coverage,
            sequence: Sequence::default(),
            source_ns: None,
            received_ns: None,
            extra: (),
        },
        Flat(
            rows.iter()
                .map(|&(s, price, quantity)| {
                    (
                        s,
                        Level {
                            price,
                            quantity,
                            metadata: (),
                        },
                    )
                })
                .collect(),
        ),
    )
}
fn expected(n: u64, occupied: usize, quantity: i128, quote: i128, complete: bool) -> Liquidity {
    Liquidity {
        version: version(n),
        occupied,
        quantity,
        denomination: Base,
        quote,
        quote_scale: 3,
        complete,
    }
}

#[test]
fn same_occupied_ranks_bounds_and_atomic_changes_on_all_five_policies() {
    macro_rules! verify {
        ($book:expr) => {{
            let mut book = $book;
            let binding = Binding::new(SPOT, 42, 3).unwrap();
            let mut prefix = Prefix::new(binding);
            assert!(matches!(
                prefix.publish(version(0), &book),
                Err(Error::Inactive)
            ));
            book.apply(&batch(
                Snapshot,
                SPOT,
                PART,
                &[(Ask, 120, 7), (Bid, 90, 4), (Bid, 100, 2), (Ask, 102, 3)],
            ))
            .unwrap();
            let direct = binding.direct(version(1), &book).unwrap();
            let indexed = prefix.publish(version(1), &book).unwrap();
            macro_rules! check {
                ($view:expr) => {{
                    assert_eq!($view.all(Bid), Ok(expected(1, 2, 6, 560, false)));
                    assert_eq!($view.top(Bid, 1), Ok(expected(1, 1, 2, 200, true)));
                    assert_eq!($view.top(Bid, 0), Ok(expected(1, 0, 0, 0, true)));
                    assert_eq!($view.top(Ask, 3), Ok(expected(1, 2, 10, 1146, false)));
                    assert_eq!($view.range(Bid, 90..=99), Ok(expected(1, 1, 4, 360, true)));
                    assert_eq!(
                        $view.range(Ask, 102..=120),
                        Ok(expected(1, 2, 10, 1146, true))
                    );
                    assert_eq!($view.range(Ask, 103..=119), Ok(expected(1, 0, 0, 0, true)));
                    assert_eq!(
                        $view.range(Ask, 103..=121),
                        Ok(expected(1, 1, 7, 840, false))
                    );
                    assert_eq!(
                        $view.range(Bid, i64::MIN..=89),
                        Ok(expected(1, 0, 0, 0, false))
                    );
                    assert_eq!(
                        $view.range(Bid, std::ops::RangeInclusive::new(95, 94)),
                        Ok(expected(1, 0, 0, 0, true))
                    );
                }};
            }
            check!(direct);
            check!(indexed);

            // Simultaneous insertion and deletion at final capacity.
            book.apply(&batch(
                Absolute,
                SPOT,
                PART,
                &[(Bid, 95, 3), (Bid, 100, 0), (Ask, 120, 0)],
            ))
            .unwrap();
            let v = version(2);
            let direct = binding.direct(v, &book).unwrap();
            let indexed = prefix.publish(v, &book).unwrap();
            assert_eq!(direct.top(Bid, 2), Ok(expected(2, 2, 7, 645, true)));
            assert_eq!(indexed.top(Bid, 2), Ok(expected(2, 2, 7, 645, true)));
            assert_eq!(indexed.all(Ask), Ok(expected(2, 1, 3, 306, false)));
            assert!(
                book.apply(&batch(
                    Relative,
                    SPOT,
                    PART,
                    &[(Bid, 95, 1), (Ask, 102, -4)]
                ))
                .is_err()
            );
            assert_eq!(
                binding.direct(v, &book).unwrap().top(Bid, 2),
                Ok(expected(2, 2, 7, 645, true))
            );
            assert_eq!(prefix.last_publication(), Some(v));

            // Skip a callback. Rebuild from the whole current book, including the missed change.
            book.apply(&batch(Relative, SPOT, PART, &[(Bid, 95, -3)]))
                .unwrap();
            book.apply(&batch(Relative, SPOT, PART, &[(Bid, 90, 1)]))
                .unwrap();
            assert_eq!(
                prefix.publish(version(4), &book).unwrap().all(Bid),
                Ok(expected(4, 1, 5, 450, false))
            );
            book.apply(&batch(Snapshot, SPOT, FULL, &[])).unwrap();
            assert_eq!(
                prefix.publish(version(5), &book).unwrap().all(Ask),
                Ok(expected(5, 0, 0, 0, true))
            );
            assert_eq!(
                binding.direct(version(5), &book).unwrap().top(Bid, 1),
                Ok(expected(5, 0, 0, 0, true))
            );
            book.clear();
            assert!(matches!(
                prefix.publish(version(6), &book),
                Err(Error::Inactive)
            ));
            assert!(prefix.last_publication().is_none());
        }};
    }
    verify!(BTreeBook::<C>::bounded(SPOT, 2));
    verify!(DenseBook::<C>::new(SPOT, 90, 120, 1).unwrap());
    verify!(DenseBook::<C, i64, i64, (), true, true>::new(SPOT, 90, 120, 1).unwrap());
    verify!(SortedVecBook::<C>::new(SPOT, 2).unwrap());
    verify!(SortedVecBook::<C, i64, i64, (), true, true>::new(SPOT, 2).unwrap());
}

fn image(c: C) -> BTreeBook<C> {
    let mut book = BTreeBook::<C>::new(c);
    book.apply(&batch(
        Snapshot,
        c,
        FULL,
        &[(Bid, 100, 250), (Bid, 80, 150)],
    ))
    .unwrap();
    book
}

#[test]
fn quote_base_and_both_contract_multipliers_preserve_the_storage_denomination() {
    // At 10.0 and 8.0, quantities 2.50 and 1.50. Contract size 0.25.
    for (product, denomination, unit, quote) in [
        (Product::Spot, Base, None, 3700),
        (Product::Spot, Quote, None, 400),
        (Product::Inverse, Contracts, Some(Quote), 100),
        (Product::Linear, Contracts, Some(Base), 925),
        (Product::Inverse, Base, Some(Quote), 3700),
        (Product::Linear, Quote, Some(Base), 400),
    ] {
        let c = C {
            instrument: Spec(
                1,
                product,
                unit.map(|unit| Contract {
                    unit,
                    amount: Decimal::new(25, 2),
                }),
            ),
            denomination,
            ..SPOT
        };
        let book = image(c);
        let b = Binding::new(c, 42, 2).unwrap();
        let result = Liquidity {
            version: version(1),
            occupied: 2,
            quantity: 400,
            denomination,
            quote,
            quote_scale: 2,
            complete: true,
        };
        assert_eq!(b.direct(version(1), &book).unwrap().all(Bid), Ok(result));
        assert_eq!(
            Prefix::new(b).publish(version(1), &book).unwrap().all(Bid),
            Ok(result)
        );
    }
}

#[test]
fn tick_quanta_exact_query_conversion_and_rejection_without_rounding() {
    let c = Context {
        instrument: SPOT.instrument,
        price: Decimal::new(25, 2),
        quantity: Decimal::new(5, 1),
        denomination: Base,
    };
    let mut book = BTreeBook::<_>::new(c);
    let sample = batch(Snapshot, SPOT, FULL, &[(Ask, 1, 1), (Ask, 7, 1)]);
    book.apply(&Batch::new(
        Snapshot,
        Header {
            context: c,
            coverage: FULL,
            sequence: Sequence::default(),
            source_ns: None,
            received_ns: None,
            extra: (),
        },
        sample.rows,
    ))
    .unwrap();
    let b = Binding::new(c, 42, 0).unwrap();
    let mut prefix = Prefix::new(b);
    let indexed = prefix.publish(version(1), &book).unwrap();
    let direct = b.direct(version(1), &book).unwrap();
    assert_eq!(indexed.top(Ask, 1), Err(Error::Inexact));
    assert_eq!(direct.top(Ask, 1), Err(Error::Inexact));
    assert_eq!(indexed.all(Ask).unwrap().quote, 1);
    assert_eq!(direct.all(Ask).unwrap().quote, 1);
    assert!(matches!(
        Binding::new(
            Context {
                quantity: Decimal::ZERO,
                ..c
            },
            42,
            0
        ),
        Err(Error::Units)
    ));
}

#[test]
fn incompatible_units_or_untrusted_terms_rejected_before_publication() {
    let contract = Some(Contract {
        unit: Base,
        amount: Decimal::ONE,
    });
    for context in [
        C {
            denomination: Native,
            ..SPOT
        },
        C {
            denomination: Contracts,
            ..SPOT
        },
        C {
            instrument: Spec(1, Product::Spot, contract),
            ..SPOT
        },
        C {
            instrument: Spec(1, Product::Inverse, contract),
            denomination: Contracts,
            ..SPOT
        },
        C {
            instrument: Spec(
                1,
                Product::Linear,
                Some(Contract {
                    unit: Base,
                    amount: Decimal::ZERO,
                }),
            ),
            denomination: Contracts,
            ..SPOT
        },
        C {
            quantity: 29,
            ..SPOT
        },
    ] {
        assert!(matches!(Binding::new(context, 42, 3), Err(Error::Units)));
    }
}

#[test]
fn stale_and_mismatched_updates_revoke_without_rolling_back_fence() {
    let b = Binding::new(SPOT, 42, 3).unwrap();
    let mut prefix = Prefix::new(b);
    let book = image(SPOT);
    for other in [
        C {
            instrument: Spec(2, Product::Spot, None),
            ..SPOT
        },
        C { price: 0, ..SPOT },
        C {
            quantity: 1,
            ..SPOT
        },
        C {
            denomination: Quote,
            ..SPOT
        },
    ] {
        assert!(matches!(
            prefix.publish(version(1), &image(other)),
            Err(Error::Context)
        ));
    }
    prefix.publish(version(1), &book).unwrap();
    assert!(matches!(
        prefix.publish(
            Version {
                stream: 4,
                ..version(2)
            },
            &book
        ),
        Err(Error::Stream)
    ));
    assert_eq!(prefix.last_publication(), None);
    assert!(matches!(
        prefix.publish(version(1), &book),
        Err(Error::Stale)
    ));
    prefix.publish(version(2), &book).unwrap();
    prefix.invalidate();
    assert!(matches!(
        prefix.publish(version(2), &book),
        Err(Error::Stale)
    ));
    prefix
        .publish(
            Version {
                generation: 8,
                ..version(0)
            },
            &book,
        )
        .unwrap();
    assert!(matches!(
        prefix.publish(version(u64::MAX), &book),
        Err(Error::Stale)
    ));
    assert_eq!(prefix.last_publication(), None);
}

#[test]
fn failed_second_side_maintenance_cannot_publish_first_side() {
    let b = Binding::new(SPOT, 42, 3).unwrap();
    let mut prefix = Prefix::new(b);
    let mut book = image(SPOT);
    prefix.publish(version(1), &book).unwrap();
    let m = i64::MAX;
    book.apply(&batch(
        Absolute,
        SPOT,
        FULL,
        &[(Ask, m, m), (Ask, m - 1, m), (Ask, m - 2, m)],
    ))
    .unwrap();
    assert_eq!(
        b.direct(version(2), &book).unwrap().all(Ask),
        Err(Error::Overflow)
    );
    assert!(matches!(
        prefix.publish(version(2), &book),
        Err(Error::Overflow)
    ));
    assert_eq!(prefix.last_publication(), None);
    book.apply(&batch(
        Absolute,
        SPOT,
        FULL,
        &[(Ask, m, 0), (Ask, m - 1, 0), (Ask, m - 2, 0)],
    ))
    .unwrap();
    assert_eq!(
        prefix.publish(version(3), &book).unwrap().all(Bid),
        Ok(expected(3, 2, 400, 37000, true))
    );
}

#[test]
fn same_symbol_and_scale_cannot_relabel_an_inverse_contract() {
    let context = |amount: i64| C {
        instrument: Spec(
            4,
            Product::Inverse,
            Some(Contract {
                unit: Quote,
                amount: amount.into(),
            }),
        ),
        denomination: Contracts,
        ..SPOT
    };
    let binding = Binding::new(context(100), 42, 2).unwrap();
    let mut prefix = Prefix::new(binding);
    let valid = image(context(100));
    assert_eq!(
        prefix
            .publish(version(1), &valid)
            .unwrap()
            .all(Bid)
            .unwrap()
            .quote,
        40_000
    );
    let other = image(context(10));
    assert!(matches!(
        binding.direct(version(2), &other),
        Err(Error::Context)
    ));
    assert!(matches!(
        prefix.publish(version(2), &other),
        Err(Error::Context)
    ));
    assert_eq!(prefix.last_publication(), None);
}
