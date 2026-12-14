use super::{Availability, Basis, Cursor, Error, Message, Retained, reserve};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tie {
    Rank,
    Available,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gate {
    /// Select among buffered heads only.
    Immediate,
    /// Wait for all non-idle heads or a covering watermark.
    ActiveHeads,
    /// Require an exclusive caller-supplied time frontier, even during silence.
    Watermark,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Late {
    Report,
    Reject,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub basis: Basis,
    pub tie: Tie,
    pub validate_time: bool,
    pub gate: Gate,
    pub late: Late,
    pub idle_ns: Option<u64>,
    pub max_wait_ns: Option<u64>,
    pub per_source: usize,
    pub backing_limit: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Buffered,
    Pending,
    Inactive,
    Exhausted,
}

#[derive(Debug, Eq, PartialEq)]
pub enum Outcome<T> {
    Ready(Message<T>),
    Late(Message<T>),
    Rejected(Message<T>),
    Pending,
    Exhausted,
}

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
struct Key(i128, Option<Availability>, usize);

struct Entry<T> {
    message: Message<T>,
    key: Key,
    behind_watermark: bool,
    charge: usize,
    since: u64,
    ticket: u64,
}

struct Source<T> {
    last_activity: u64,
    cursor: Option<Cursor>,
    finished: bool,
    queue: VecDeque<Entry<T>>,
}

/// Bounded FIFO per source with caller-driven monotonic time. Release policies
/// can deliberately bypass silent sources. No global chronology is promised.
pub struct Window<T> {
    settings: Settings,
    now: u64,
    watermark: Option<i128>,
    high: Option<Key>,
    sources: Vec<Source<T>>,
    ticket: u64,
    remaining: usize,
}

fn check_deadline(now: u64, delay: Option<u64>) -> Result<(), Error> {
    if delay.is_some_and(|ns| now.checked_add(ns).is_none()) {
        return Err(Error::Clock);
    }
    Ok(())
}

impl<T: Retained> Window<T> {
    pub fn new(count: usize, settings: Settings, start: u64) -> Result<Self, Error> {
        if settings.per_source == 0 || settings.idle_ns == Some(0) {
            return Err(Error::Configuration);
        }
        check_deadline(start, settings.idle_ns)?;
        let mut sources = reserve(count)?;
        for _ in 0..count {
            let mut queue = VecDeque::new();
            queue
                .try_reserve_exact(settings.per_source)
                .map_err(|_| Error::Capacity)?;
            sources.push(Source {
                last_activity: start,
                cursor: None,
                finished: false,
                queue,
            });
        }
        Ok(Self {
            settings,
            now: start,
            watermark: None,
            high: None,
            sources,
            ticket: 0,
            remaining: settings.backing_limit,
        })
    }

    /// The caller attests that future observations below this projected
    /// timestamp are late. Existing queued observations remain eligible.
    pub fn advance(&mut self, exclusive: i128) -> Result<(), Error> {
        if self.watermark.is_some_and(|w| exclusive < w) {
            return Err(Error::Watermark);
        }
        self.watermark = Some(exclusive);
        Ok(())
    }

    fn tick(&mut self, now: u64) -> Result<(), Error> {
        if now < self.now {
            return Err(Error::Clock);
        }
        self.now = now;
        Ok(())
    }

    /// Time of the last successful push or poll controls inactivity.
    pub fn status(&self, source: usize) -> Result<Status, Error> {
        let s = self.sources.get(source).ok_or(Error::Source)?;
        Ok(if !s.queue.is_empty() {
            Status::Buffered
        } else if s.finished {
            Status::Exhausted
        } else if self
            .settings
            .idle_ns
            .is_some_and(|n| self.now - s.last_activity >= n)
        {
            Status::Inactive
        } else {
            Status::Pending
        })
    }

    /// Before resuming a source the owner must still fence retired producers.
    /// A failed push changes neither source progress nor the observed clock.
    pub fn push(&mut self, now: u64, message: Message<T>) -> Result<(), (Error, Message<T>)> {
        let source = message.source;
        let admit = || {
            if now < self.now || now < message.available.ns {
                return Err(Error::Clock);
            }
            let s = self.sources.get(source).ok_or(Error::Source)?;
            if s.finished {
                return Err(Error::Finished);
            }
            check_deadline(now, self.settings.idle_ns)?;
            check_deadline(now, self.settings.max_wait_ns)?;
            let charge = message.payload.retained_bytes();
            if s.queue.len() >= self.settings.per_source || charge > self.remaining {
                return Err(Error::Capacity);
            }
            let next = Cursor::check(
                &message,
                self.settings.basis,
                s.cursor,
                self.settings.validate_time,
            )?;
            let ticket = self.ticket.checked_add(1).ok_or(Error::CountOverflow)?;
            Ok((next, charge, ticket))
        };
        let (next, charge, ticket) = match admit() {
            Ok(x) => x,
            Err(error) => return Err((error, message)),
        };
        self.now = now;
        self.ticket = ticket;
        self.remaining -= charge;
        let s = &mut self.sources[source];
        s.last_activity = now;
        s.cursor = Some(next);
        s.queue.push_back(Entry {
            key: Key(
                next.time,
                (self.settings.tie == Tie::Available).then_some(message.available),
                source,
            ),
            behind_watermark: self.watermark.is_some_and(|w| next.time < w),
            message,
            charge,
            since: now,
            ticket,
        });
        Ok(())
    }

    /// Close admission immediately. Previously admitted entries still drain.
    pub fn finish(&mut self, source: usize) -> Result<(), Error> {
        let s = self.sources.get_mut(source).ok_or(Error::Source)?;
        if s.finished {
            return Err(Error::Finished);
        }
        s.finished = true;
        Ok(())
    }

    /// Repeatedly poll at the same instant to drain all eligible entries.
    /// At the deadline the oldest expired admission wins, including ties,
    /// preventing starvation by a continuing stream of lower timestamps.
    pub fn poll(&mut self, now: u64) -> Result<Outcome<T>, Error> {
        self.tick(now)?;
        let closed = self.sources.iter().all(|s| s.finished);
        let mut complete = true;
        let mut first: Option<Key> = None;
        let mut expired: Option<(u64, usize)> = None;
        for (index, s) in self.sources.iter().enumerate() {
            let Some(entry) = s.queue.front() else {
                if self.status(index)? == Status::Pending {
                    complete = false;
                }
                continue;
            };
            if first.is_none_or(|k| entry.key < k) {
                first = Some(entry.key);
            }
            if self
                .settings
                .max_wait_ns
                .is_some_and(|duration| now - entry.since >= duration)
                && expired.is_none_or(|(ticket, _)| entry.ticket < ticket)
            {
                expired = Some((entry.ticket, index));
            }
        }
        let Some(key) = first else {
            return Ok(if closed {
                Outcome::Exhausted
            } else {
                Outcome::Pending
            });
        };
        let source = if let Some((_, index)) = expired {
            index
        } else if closed
            || self.watermark.is_some_and(|w| key.0 < w)
            || self.settings.gate == Gate::Immediate
            || (self.settings.gate == Gate::ActiveHeads && complete)
        {
            key.2
        } else {
            return Ok(Outcome::Pending);
        };
        let entry = self.sources[source]
            .queue
            .pop_front()
            .expect("selected occupied FIFO");
        self.remaining += entry.charge;
        let late = entry.behind_watermark || self.high.is_some_and(|k| entry.key < k);
        if late && self.settings.late == Late::Reject {
            return Ok(Outcome::Rejected(entry.message));
        }
        self.high = Some(self.high.map_or(entry.key, |k| k.max(entry.key)));
        Ok(if late {
            Outcome::Late(entry.message)
        } else {
            Outcome::Ready(entry.message)
        })
    }
}
