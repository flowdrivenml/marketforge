//! Thread-agnostic adapters for whole financial messages.
use marketforge_merge_core::{HeadQueue, MergeKey, MergePoll};
use marketforge_sdk::causal::{Availability, Precision};
pub use marketforge_sdk::ordering::{Delivery, Message};

mod window;
pub use window::{Gate, Late, Outcome, Settings, Status, Tie, Window};

/// Direct delivery preserves caller order and borrows. No source validation or queue.
#[inline]
pub fn direct<T>(message: Message<T>) -> Message<T> {
    message
}

/// Charge all pinned backing capacities, including nested and shared allocations.
/// Inline storage is bounded separately by the slot count. The backing must
/// remain fixed while admitted. Borrowed subviews must account for their owner.
pub trait Retained {
    fn retained_bytes(&self) -> usize;
}

impl Retained for Vec<u8> {
    fn retained_bytes(&self) -> usize {
        self.capacity()
    }
}

impl Retained for u64 {
    fn retained_bytes(&self) -> usize {
        0
    }
}

impl Retained for u8 {
    fn retained_bytes(&self) -> usize {
        0
    }
}

impl<T: Retained, const N: usize> Retained for [T; N] {
    fn retained_bytes(&self) -> usize {
        self.iter()
            .map(Retained::retained_bytes)
            .fold(0, usize::saturating_add)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Basis {
    Event,
    Available,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Configuration,
    Source,
    Finished,
    Capacity,
    Precision,
    Range,
    IdentityRegression,
    TimeRegression,
    Clock,
    Watermark,
    CountOverflow,
    Selection,
}

#[derive(Clone, Copy)]
struct Cursor {
    position: (u64, u64),
    available: Availability,
    time: i128,
}

impl Cursor {
    fn check<T>(
        m: &Message<T>,
        basis: Basis,
        previous: Option<Self>,
        validate: bool,
    ) -> Result<Self, Error> {
        let quantum = match m.event.precision {
            Precision::Seconds => 1_000_000_000,
            Precision::Millis => 1_000_000,
            Precision::Micros => 1_000,
            Precision::Nanos => 1,
        };
        if m.event.ns % quantum != 0 {
            return Err(Error::Precision);
        }
        let position = (m.generation, m.ordinal);
        let time = match basis {
            Basis::Event => m.event.ns,
            Basis::Available => m.available.ns.into(),
        };
        if let Some(last) = previous {
            if position <= last.position || m.available <= last.available {
                return Err(Error::IdentityRegression);
            }
            if validate && time < last.time {
                return Err(Error::TimeRegression);
            }
        }
        Ok(Self {
            position,
            available: m.available,
            time,
        })
    }
}

fn reserve<T>(count: usize) -> Result<Vec<T>, Error> {
    if count == 0 || count > u32::MAX as usize {
        return Err(Error::Configuration);
    }
    let mut slots = Vec::new();
    slots
        .try_reserve_exact(count)
        .map_err(|_| Error::Capacity)?;
    Ok(slots)
}

struct Slot<T> {
    cursor: Option<Cursor>,
    head: Option<(Message<T>, usize)>,
    finished: bool,
}

/// One validated head per source, with Shared rank ties and explicit EOF.
/// A silent live source continues to block strict selection.
pub struct Strict<T> {
    basis: Basis,
    remaining: usize,
    slots: Vec<Slot<T>>,
    queue: HeadQueue<()>,
}

impl<T: Retained> Strict<T> {
    pub fn new(sources: usize, basis: Basis, backing_limit: usize) -> Result<Self, Error> {
        let mut slots = reserve(sources)?;
        slots.resize_with(sources, || Slot {
            cursor: None,
            head: None,
            finished: false,
        });
        Ok(Self {
            basis,
            remaining: backing_limit,
            slots,
            queue: HeadQueue::new(sources, true).map_err(|_| Error::Configuration)?,
        })
    }

    /// The caller retains the complete rejected message for retry or diagnosis.
    pub fn push(&mut self, message: Message<T>) -> Result<(), (Error, Message<T>)> {
        let source = message.source;
        let admit = || {
            let slot = self.slots.get(source).ok_or(Error::Source)?;
            if slot.finished {
                return Err(Error::Finished);
            }
            if slot.head.is_some() {
                return Err(Error::Capacity);
            }
            let next = Cursor::check(&message, self.basis, slot.cursor, true)?;
            let timestamp = i64::try_from(next.time).map_err(|_| Error::Range)?;
            let charge = message.payload.retained_bytes();
            if charge > self.remaining {
                return Err(Error::Capacity);
            }
            let key = MergeKey::new(
                timestamp,
                source as u32,
                message.generation,
                message.ordinal,
            );
            Ok((next, charge, key))
        };
        let (cursor, charge, key) = match admit() {
            Ok(x) => x,
            Err(error) => return Err((error, message)),
        };
        // Keep ownership outside the Shared queue until selection succeeds.
        if self.queue.push(source, key, ()).is_err() {
            return Err((Error::Selection, message));
        }
        self.remaining -= charge;
        let slot = &mut self.slots[source];
        slot.cursor = Some(cursor);
        slot.head = Some((message, charge));
        Ok(())
    }

    /// Declare permanent exhaustion after the source's last head is consumed.
    pub fn finish(&mut self, source: usize) -> Result<(), Error> {
        let slot = self.slots.get_mut(source).ok_or(Error::Source)?;
        if slot.finished {
            return Err(Error::Finished);
        }
        if slot.head.is_some() {
            return Err(Error::Capacity);
        }
        self.queue
            .finish_source(source)
            .map_err(|_| Error::Selection)?;
        slot.finished = true;
        Ok(())
    }

    pub fn poll(&mut self) -> Result<Delivery<T>, Error> {
        match self.queue.next_head().map_err(|e| match e {
            marketforge_merge_core::MergeError::EventCountOverflow => Error::CountOverflow,
            _ => Error::Selection,
        })? {
            MergePoll::Pending => Ok(Delivery::Pending),
            MergePoll::Exhausted => Ok(Delivery::Exhausted),
            MergePoll::Ready(head) => {
                let (message, charge) = self.slots[head.source_index]
                    .head
                    .take()
                    .expect("selected occupied slot");
                self.remaining += charge;
                Ok(Delivery::Ready(message))
            }
        }
    }
}
