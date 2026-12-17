use super::*;
use std::collections::{HashMap, VecDeque, hash_map::RandomState};
use std::hash::BuildHasher;
use std::sync::Arc;

pub type Key = Identity<Arc<str>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Anonymous,
    Numeric,
    OrderedNumeric,
    Arbitrary,
}

/// Retention is applied only after every candidate passes. Lookup must be
/// pure and key equality must resolve collisions. Proof is the exact,
/// bounded comparison payload, or () for identity-only checks. Low-level
/// operations require keys validated against kind and max_bytes by Gate.
pub trait History {
    type Proof: Eq;
    const ENABLED: bool = true;
    fn supports(kind: Kind) -> bool;
    fn is_empty(&self) -> bool;
    fn refresh_duplicates(&self) -> bool {
        false
    }
    fn max_bytes(&self) -> usize;
    fn lookup(&self, key: &Key, proof: &Self::Proof) -> Membership;
    fn remember(&mut self, key: Key, proof: Self::Proof);
}

#[derive(Default)]
pub struct NoDeduplication;
impl History for NoDeduplication {
    type Proof = ();
    const ENABLED: bool = false;
    fn is_empty(&self) -> bool {
        true
    }
    fn supports(_: Kind) -> bool {
        true
    }
    fn max_bytes(&self) -> usize {
        usize::from(u16::MAX)
    }
    fn lookup(&self, _: &Key, _: &()) -> Membership {
        Membership::Unchecked
    }
    fn remember(&mut self, _: Key, _: ()) {}
}

#[derive(Default)]
pub struct HighWaterMark(Option<u64>);

impl History for HighWaterMark {
    type Proof = ();
    fn supports(kind: Kind) -> bool {
        kind == Kind::OrderedNumeric
    }
    fn is_empty(&self) -> bool {
        self.0.is_none()
    }
    fn max_bytes(&self) -> usize {
        8
    }
    fn lookup(&self, key: &Key, _: &()) -> Membership {
        match (self.0, key) {
            (Some(n), Identity::Number(id)) if n == *id => Membership::Duplicate,
            (Some(n), Identity::Number(id)) if n > *id => Membership::Unknown,
            _ => Membership::Unseen,
        }
    }
    fn remember(&mut self, key: Key, _: ()) {
        if let Identity::Number(id) = key {
            self.0 = Some(id.max(self.0.unwrap_or_default()));
        }
    }
}

/// Circular occupancy by native ID. Advancing by a full interval clears
/// every slot, even if the jump cannot be represented as a usize.
pub struct BitmapWindow {
    high: Option<u64>,
    width: u64,
    bits: Vec<u64>,
}
impl BitmapWindow {
    pub fn new(width: usize) -> Result<Self, Error> {
        if width == 0 {
            return Err(Error::Limit);
        }
        let mut bits = Vec::new();
        let words = width.div_ceil(64);
        bits.try_reserve_exact(words).map_err(|_| Error::Limit)?;
        bits.resize(words, 0);
        Ok(Self {
            high: None,
            width: width as u64,
            bits,
        })
    }
    fn slot(&self, n: u64) -> (usize, u64) {
        let i = (n % self.width) as usize;
        (i / 64, 1 << (i % 64))
    }
}
impl History for BitmapWindow {
    type Proof = ();
    fn supports(kind: Kind) -> bool {
        matches!(kind, Kind::Numeric | Kind::OrderedNumeric)
    }
    fn is_empty(&self) -> bool {
        self.high.is_none()
    }
    fn max_bytes(&self) -> usize {
        8
    }
    fn lookup(&self, key: &Key, _: &()) -> Membership {
        let (Some(high), Identity::Number(n)) = (self.high, key) else {
            return Membership::Unseen;
        };
        if *n > high {
            return Membership::Unseen;
        }
        if high - n >= self.width {
            return Membership::Unknown;
        }
        let (slot, mask) = self.slot(*n);
        if self.bits[slot] & mask != 0 {
            Membership::Duplicate
        } else {
            Membership::Unseen
        }
    }
    fn remember(&mut self, key: Key, _: ()) {
        let Identity::Number(n) = key else {
            return;
        };
        if let Some(high) = self.high {
            if n > high {
                if n - high >= self.width {
                    self.bits.fill(0);
                } else {
                    for expired in high + 1..=n {
                        let (slot, mask) = self.slot(expired);
                        self.bits[slot] &= !mask;
                    }
                }
            } else if high - n >= self.width {
                return;
            }
        }
        self.high = Some(n.max(self.high.unwrap_or_default()));
        let (slot, mask) = self.slot(n);
        self.bits[slot] |= mask;
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Eviction {
    Fifo,
    LeastRecentlyAccepted,
}

#[derive(Clone)]
pub struct ContentAwareWindow<C, S = RandomState> {
    entries: HashMap<Key, C, S>,
    queue: VecDeque<Key>,
    capacity: usize,
    max_bytes: usize,
    eviction: Eviction,
    truncated: bool,
}
pub type HashWindow = ContentAwareWindow<()>;

impl<C> ContentAwareWindow<C> {
    pub fn new(capacity: usize, max_bytes: usize, eviction: Eviction) -> Result<Self, Error> {
        Self::with_hasher(capacity, max_bytes, eviction, RandomState::new())
    }
}
impl<C, S: BuildHasher> ContentAwareWindow<C, S> {
    pub fn with_hasher(
        capacity: usize,
        max_bytes: usize,
        eviction: Eviction,
        hasher: S,
    ) -> Result<Self, Error> {
        if capacity == 0 || max_bytes == 0 {
            return Err(Error::Limit);
        }
        let mut entries = HashMap::with_hasher(hasher);
        entries.try_reserve(capacity).map_err(|_| Error::Limit)?;
        let mut queue = VecDeque::new();
        queue
            .try_reserve_exact(capacity)
            .map_err(|_| Error::Limit)?;
        Ok(Self {
            entries,
            queue,
            capacity,
            max_bytes,
            eviction,
            truncated: false,
        })
    }
}
impl<C: Eq, S: BuildHasher> History for ContentAwareWindow<C, S> {
    type Proof = C;
    fn supports(kind: Kind) -> bool {
        kind != Kind::Anonymous
    }
    fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    fn refresh_duplicates(&self) -> bool {
        self.eviction == Eviction::LeastRecentlyAccepted
    }
    fn max_bytes(&self) -> usize {
        self.max_bytes
    }
    fn lookup(&self, key: &Key, proof: &C) -> Membership {
        match self.entries.get(key) {
            Some(c) if c == proof => Membership::Duplicate,
            Some(_) => Membership::Conflict,
            None if self.truncated => Membership::Unknown,
            None => Membership::Unseen,
        }
    }
    fn remember(&mut self, key: Key, proof: C) {
        if let Some((retained, _)) = self.entries.get_key_value(&key) {
            if self.eviction == Eviction::LeastRecentlyAccepted {
                self.queue.retain(|entry| entry != &key);
                self.queue.push_back(retained.clone());
            }
            return;
        }
        if self.entries.len() == self.capacity
            && let Some(expired) = self.queue.pop_front()
        {
            self.entries.remove(&expired);
            self.truncated = true;
        }
        self.queue.push_back(key.clone());
        self.entries.insert(key, proof);
    }
}

#[cfg(test)]
mod profile;
