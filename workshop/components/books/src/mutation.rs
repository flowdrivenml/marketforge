use super::{Book, Error, Storage, index};
use marketforge_depth::{Batch, Coverage, Header, Level, Rows};
use marketforge_sdk::depth::{Absolute, Apply, Relative, Side, Snapshot};

/// Quantities and deltas share a quantum. Implementations must reject
/// overflow, negative results and inexact arithmetic. Delta::default() must
/// represent zero, which leaves both amount and metadata unchanged.
pub trait Amount: Copy + Ord {
    type Delta: Copy + Eq + Default;
    const ZERO: Self;
    fn add_delta(self, delta: Self::Delta) -> Option<Self>;
}

macro_rules! amounts {
    ($($signed:ty => $unsigned:ty),*) => {$(
        impl Amount for $signed {
            type Delta = $signed;
            const ZERO: Self = 0;
            fn add_delta(self, delta: Self::Delta) -> Option<Self> {
                self.checked_add(delta).filter(|q| *q >= 0)
            }
        }
        impl Amount for $unsigned {
            type Delta = $signed;
            const ZERO: Self = 0;
            fn add_delta(self, delta: Self::Delta) -> Option<Self> {
                self.checked_add_signed(delta)
            }
        }
    )*}
}
amounts!(i16 => u16, i32 => u32, i64 => u64, i128 => u128);

/// A committed difference. For replacements, omitted previous levels follow
/// explicit rows in bid then ask traversal order.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Change<P, Q, M = ()> {
    pub side: Side,
    pub price: P,
    pub before: Option<Level<P, Q, M>>,
    pub after: Option<Level<P, Q, M>>,
}

pub(super) struct Edit<P, Q, M> {
    side: Side,
    price: P,
    after: Option<Level<P, Q, M>>,
    write: bool,
}

trait Operation<Q: Amount> {
    type Input: Copy;
    const REPLACE: bool;
    fn quantity(input: Self::Input, old: Q) -> Result<Q, Error>;
    fn unchanged(_input: Self::Input) -> bool {
        false
    }
}

impl<Q: Amount> Operation<Q> for Snapshot {
    type Input = Q;
    const REPLACE: bool = true;
    fn quantity(input: Q, _: Q) -> Result<Q, Error> {
        (input > Q::ZERO)
            .then_some(input)
            .ok_or(Error::InvalidQuantity)
    }
}

impl<Q: Amount> Operation<Q> for Absolute {
    type Input = Q;
    const REPLACE: bool = false;
    fn quantity(input: Q, _: Q) -> Result<Q, Error> {
        (input >= Q::ZERO)
            .then_some(input)
            .ok_or(Error::InvalidQuantity)
    }
}

impl<Q: Amount> Operation<Q> for Relative {
    type Input = Q::Delta;
    const REPLACE: bool = false;
    fn quantity(input: Q::Delta, old: Q) -> Result<Q, Error> {
        old.add_delta(input).ok_or(Error::Arithmetic)
    }
    fn unchanged(input: Q::Delta) -> bool {
        input == Q::Delta::default()
    }
}

impl<C: Eq, P: Copy + Ord + From<u8>, Q: Amount, M: Copy + Eq, S, const EMIT: bool>
    Book<C, P, Q, M, S, EMIT>
{
    fn apply_checked<O, E, R>(&mut self, batch: &Batch<O, Header<C, P, E>, R>) -> Result<(), Error>
    where
        S: Storage<P, Q, M>,
        O: Operation<Q>,
        R: Rows<Level = Level<P, O::Input, M>>,
    {
        let header = &batch.header;
        if header.context != self.header.context {
            return Err(Error::Context);
        }
        if !O::REPLACE {
            if !self.initialized {
                return Err(Error::Uninitialized);
            }
            if self.header.coverage != header.coverage {
                return Err(Error::Coverage);
            }
        }
        if let Coverage::Bounded {
            bid_floor,
            ask_ceiling,
        } = header.coverage
        {
            for edge in [bid_floor, ask_ceiling].into_iter().flatten() {
                if edge <= P::from(0) || !self.storage.aligned(edge) {
                    return Err(Error::Coverage);
                }
            }
        }

        // Only stage validated rows. No user-provided visitor is called again
        // during commit, so even stateful row providers cannot change the input.
        self.changes.clear();
        let mut lengths = if O::REPLACE {
            [0, 0]
        } else {
            [self.storage.len(Side::Bid), self.storage.len(Side::Ask)]
        };
        let mut status = Ok(());
        batch.rows.for_each(|side, row| {
            if status.is_ok() {
                status = self.stage::<O>(side, row, &header.coverage, &mut lengths[index(side)]);
            }
        });
        if status.is_ok()
            && self
                .capacity
                .is_some_and(|cap| lengths.iter().any(|&n| n > cap))
        {
            status = Err(Error::Capacity);
        }
        if status.is_ok() && EMIT && O::REPLACE {
            status = self.diff_removed();
        }
        for edit in &self.edits {
            self.storage.release(edit.side, edit.price);
        }
        if let Err(error) = status {
            self.edits.clear();
            self.changes.clear();
            return Err(error);
        }

        if O::REPLACE {
            self.storage.clear();
        } else {
            // Free slots first to honor final capacity regardless of row order.
            // Emitted differences were already staged in source order.
            for edit in &self.edits {
                if edit.write && edit.after.is_none() {
                    self.storage.write(edit.side, edit.price, None);
                }
            }
        }
        for edit in self.edits.drain(..) {
            if edit.write && edit.after.is_some() {
                self.storage.write(edit.side, edit.price, edit.after);
            }
        }
        self.header.sequence = header.sequence;
        self.header.coverage = header.coverage;
        self.header.source_ns = header.source_ns;
        self.header.received_ns = header.received_ns;
        self.initialized = true;
        Ok(())
    }

    fn stage<O: Operation<Q>>(
        &mut self,
        side: Side,
        row: &Level<P, O::Input, M>,
        coverage: &Coverage<P>,
        count: &mut usize,
    ) -> Result<(), Error>
    where
        S: Storage<P, Q, M>,
    {
        let price = row.price;
        if price <= P::from(0) {
            return Err(Error::InvalidPrice);
        }
        if !coverage.covers_by(side, &price, P::cmp) {
            return Err(Error::Coverage);
        }
        let before = if !O::REPLACE || EMIT {
            self.storage.get(side, price)
        } else {
            None
        };
        let quantity = O::quantity(row.quantity, before.map_or(Q::ZERO, |l| l.quantity))?;
        let after = if O::unchanged(row.quantity) {
            before
        } else {
            (quantity != Q::ZERO).then_some(Level {
                price,
                quantity,
                metadata: row.metadata,
            })
        };
        let changed = before != after;
        // Never grow the dense journal on a duplicate beyond a full image.
        self.storage.claim(side, price)?;
        if self.edits.try_reserve(1).is_err() {
            self.storage.release(side, price);
            return Err(Error::Capacity);
        }
        self.edits.push(Edit {
            side,
            price,
            after,
            write: O::REPLACE || changed,
        });
        if !O::REPLACE && before.is_some() {
            *count -= 1;
        }
        if after.is_some() {
            *count += 1;
        }
        if EMIT && changed {
            self.changes.try_reserve(1).map_err(|_| Error::Capacity)?;
            self.changes.push(Change {
                side,
                price,
                before,
                after,
            });
        }
        Ok(())
    }

    fn diff_removed(&mut self) -> Result<(), Error>
    where
        S: Storage<P, Q, M>,
    {
        for side in [Side::Bid, Side::Ask] {
            for level in self.storage.iter(side, None) {
                if !self.storage.claimed(side, level.price) {
                    self.changes.try_reserve(1).map_err(|_| Error::Capacity)?;
                    self.changes.push(Change {
                        side,
                        price: level.price,
                        before: Some(level),
                        after: None,
                    });
                }
            }
        }
        Ok(())
    }
}

macro_rules! apply {
    ($enabled:literal, $out:ty, $book:ident, $result:expr) => {
        impl<
            C: Eq,
            P: Copy + Ord + From<u8>,
            Q: Amount,
            M: Copy + Eq,
            S: Storage<P, Q, M>,
            O: Operation<Q>,
            E,
            R,
        > Apply<Batch<O, Header<C, P, E>, R>> for Book<C, P, Q, M, S, $enabled>
        where
            R: Rows<Level = Level<P, O::Input, M>>,
        {
            type Error = Error;
            type Changes<'a>
                = $out
            where
                Self: 'a;
            fn apply(
                &mut self,
                batch: &Batch<O, Header<C, P, E>, R>,
            ) -> Result<Self::Changes<'_>, Error> {
                self.apply_checked(batch)?;
                let $book = self;
                Ok($result)
            }
        }
    };
}

apply!(false, (), _book, ());
apply!(true, &'a [Change<P, Q, M>], book, &book.changes);
