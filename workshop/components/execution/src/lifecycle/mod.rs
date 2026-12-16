//! Single-order owner for validated, simulated operations. Allocate a Scope
//! per physical owner lineage and route all its submissions through it.
//! One tracker per placement slot. Treat the slot and Attempt as capabilities,
//! never look up a tracker by client ID alone. The adapter supplies a single
//! ordered revision domain per fact, independent of all transport clocks.
//! Retain until process shutdown. Dropping the owner discards all proof.
//! A fresh owner requires a fresh physical namespace and explicit association.
use super::{Binding, Error, Terms, intents};
use marketforge_numerical::{Decimal, DecimalDecoder, Domain};
use marketforge_sdk::execution::*;
use std::collections::{HashMap, HashSet};
mod actions;
mod ledger;
pub use actions::*;
pub use ledger::*;

type Result<T> = std::result::Result<T, Fault>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Invalid(Error),
    Capacity,
    Stale,
    Conflict,
    Unbound,
    Disconnected,
    Incomplete,
    Overflow,
    Missing,
    Interrupted,
}
impl From<Error> for Fault {
    fn from(e: Error) -> Self {
        Self::Invalid(e)
    }
}

/// Maximum UTF-8 bytes per copied identifier, native code or reason.
pub const WIDTH: usize = 96;
#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Text {
    bytes: [u8; WIDTH],
    len: u8,
}
impl std::ops::Deref for Text {
    type Target = str;
    fn deref(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len as usize]).expect("copied UTF-8")
    }
}
impl std::fmt::Debug for Text {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}
fn text(s: &str) -> Result<Text> {
    let mut bytes = [0; WIDTH];
    bytes
        .get_mut(..s.len())
        .ok_or(Fault::Capacity)?
        .copy_from_slice(s.as_bytes());
    Ok(Text {
        bytes,
        len: s.len() as u8,
    })
}
fn id(s: &str) -> Result<Text> {
    let t = text(s)?;
    if t.trim().is_empty() {
        return Err(Fault::Unbound);
    }
    Ok(t)
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Owner {
    pub physical: u64,
    pub generation: u64,
    pub namespace: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Source<'a> {
    pub owner: Owner,
    pub order: Order<'a>,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    pub attempts: usize,
    pub fills: usize,
    pub staging: usize,
    pub overlap: usize,
}
impl Default for Usage {
    fn default() -> Self {
        Self {
            attempts: 32,
            fills: 128,
            staging: 128,
            overlap: 16,
        }
    }
}
pub type Limits = Usage;
#[derive(Default)]
pub struct Scope {
    next: u64,
}

// A field disagreement has one shared resolution. Direct denials remain
// attached to individual attempts, including equal-valued witnesses.
#[derive(Clone, Copy)]
struct Term<T> {
    value: Option<T>,
    revision: Option<u64>,
    denials: usize,
    // A positive claim rejected at a tie is not proof of its effective
    // date. A later successful lookup may only date the confirmation.
    possible_since: Option<u64>,
    // Greatest preceding effective revision and whether it has independent
    // confirmation. At the lower endpoint, two confirmed competitors
    // still provide no evidence of their relative effective order.
    predecessor: Option<(u64, bool)>,
    confirmed: bool,
    // Greatest challenged revision. Only a witness effective there can
    // settle equality. A later winner can supersede it but never erase it.
    conflict: Option<u64>,
    // Also true for a rejected total whose companion price agrees
    // with this exact winner. Changing witnesses revokes that exemption.
    settled: bool,
}
impl<T: Copy + Eq> Term<T> {
    const EMPTY: Self = Self {
        value: None,
        revision: None,
        denials: 0,
        possible_since: None,
        predecessor: None,
        confirmed: false,
        conflict: None,
        settled: false,
    };

    fn disputed(&self) -> bool {
        self.tied() || self.ambiguous() || self.denials != 0
    }

    fn ambiguous(&self) -> bool {
        self.possible_since.is_some_and(|start| {
            self.conflict.is_some_and(|at| at > start)
                || self
                    .predecessor
                    .is_some_and(|(at, confirmed)| at > start || (at == start && confirmed))
        })
    }

    fn note_interval(&mut self, revision: u64, value: Option<T>, start: u64) {
        if value.is_some() && self.revision == Some(revision) && self.value == value {
            self.possible_since = Some(self.possible_since.map_or(start, |at| at.min(start)));
        }
    }

    fn tied(&self) -> bool {
        self.conflict.is_some() && self.revision <= self.conflict && !self.settled
    }

    fn adjust(&mut self, revision: u64, supplied: bool, denied: bool) {
        if supplied && self.revision == Some(revision) {
            if denied {
                self.denials += 1;
            } else {
                self.denials -= 1;
            }
        }
    }

    // Return true only for a new incompatible value. An equal witness
    // neither resolves the tie nor inherits another action's denial.
    fn admit(
        &mut self,
        revision: u64,
        value: Option<T>,
        denied: bool,
        possible_since: Option<u64>,
        confirmed: bool,
    ) -> bool {
        if value.is_none() {
            return false;
        }
        if self.revision > Some(revision) {
            self.predecessor = self.predecessor.max(Some((revision, confirmed)));
            return false;
        }
        if self.revision != Some(revision) {
            *self = Self {
                value,
                revision: Some(revision),
                conflict: self.conflict,
                settled: false,
                denials: 0,
                possible_since,
                predecessor: self.revision.map(|at| (at, self.confirmed)),
                confirmed,
            };
        } else if self.value != value {
            self.contest(revision);
            return true;
        } else if let Some(at) = possible_since {
            self.possible_since = Some(self.possible_since.map_or(at, |prior| prior.min(at)));
        }
        self.confirmed |= confirmed;
        self.denials += usize::from(denied);
        false
    }

    fn contest(&mut self, revision: u64) {
        // An agreeing quantity veto may postdate the current price. An
        // intervening challenge revokes that agreement even when it does
        // not move the maximum contested revision.
        self.conflict = self.conflict.max(Some(revision));
        if Some(revision) >= self.revision {
            self.settled = false;
        }
    }

    fn inherit_conflict(&mut self, previous: &Self) {
        self.conflict = previous.conflict;
        self.settled =
            previous.settled && self.revision == previous.revision && self.value == previous.value;
    }

    fn confirm(&mut self, effective: u64, value: Option<T>, revision: u64) {
        if value.is_none() {
            return;
        }
        if self.revision > Some(effective) {
            self.predecessor = self.predecessor.max(Some((effective, true)));
            return;
        }
        if self.revision != Some(effective) || self.value != value {
            return;
        }
        self.confirmed = true;
        if self.conflict == Some(effective)
            && revision > effective
            && self.possible_since.is_none_or(|first| first >= effective)
        {
            self.settled = true;
        }
    }
}

#[derive(Default)]
struct ProofSlot {
    accepted: Option<Proof>,
    // Earliest valid positive held back by a tie or active dispute.
    // Neither a denial nor an invalid client ID creates this bound.
    possible_since: Option<u64>,
}

#[derive(Clone, Copy)]
struct Proof {
    first: Resolution,
    // Preserve rejection floors independently of later denials of an
    // established action. Those denials govern confirmation freshness.
    rejected_through: Option<u64>,
}

pub struct Tracker<'a> {
    binding: Binding<'a, DecimalDecoder, DecimalDecoder>,
    origin: Owner,
    serial: u64,
    owner: Owner,
    online: bool,
    ordinal: u64,
    limits: Limits,
    high: Usage,
    actions: Vec<ActionState>,
    requests: HashMap<(Owner, Text), usize>,
    order: Option<Text>,
    client: Option<Text>,
    association: Option<u64>,
    // Earliest applied evidence by attempt, even for superseded terms.
    // ActionState::resolution separately retains the latest confirmation.
    proofs: Vec<ProofSlot>,
    rejected: HashSet<Rejected>,
    unindexed_fill: Option<u64>,
    disputed_fees: HashSet<Text>,
    total: Term<Quantity<Decimal>>,
    price: Term<Decimal>,
    report: Option<OrderState>,
    ledger: Ledger,
    scan: Option<Scan>,
    order_gap: Option<Fault>,
    execution_gap: Option<Fault>,
    order_floor: u64,
    execution_floor: u64,
    execution_dispute: Option<u64>,
}
impl Scope {
    /// Reserve live backing stores up front and staging on scan admission. A zero limit disables admission.
    pub fn tracker<'a>(
        &mut self,
        terms: Terms<'a>,
        owner: Owner,
        limits: Limits,
    ) -> Result<Tracker<'a>> {
        let decoder = || DecimalDecoder::new(Domain::NonNegative);
        let binding = Binding::new(terms, decoder(), decoder())?;
        let mut actions = Vec::new();
        actions
            .try_reserve_exact(limits.attempts)
            .map_err(|_| Fault::Capacity)?;
        let mut proofs = Vec::new();
        proofs
            .try_reserve_exact(limits.attempts)
            .map_err(|_| Fault::Capacity)?;
        let mut requests = HashMap::new();
        requests
            .try_reserve(limits.attempts)
            .map_err(|_| Fault::Capacity)?;
        let ledger = Ledger::new(limits.fills)?;
        self.next = self.next.checked_add(1).ok_or(Fault::Overflow)?;
        Ok(Tracker {
            binding,
            origin: owner,
            serial: self.next,
            owner,
            online: true,
            ordinal: 0,
            limits,
            high: Usage {
                attempts: 0,
                fills: 0,
                staging: 0,
                overlap: 0,
            },
            actions,
            requests,
            order: None,
            client: None,
            association: None,
            proofs,
            rejected: HashSet::new(),
            unindexed_fill: None,
            disputed_fees: HashSet::new(),
            total: Term::EMPTY,
            price: Term::EMPTY,
            report: None,
            ledger,
            scan: None,
            order_gap: None,
            execution_gap: None,
            order_floor: 0,
            execution_floor: 0,
            execution_dispute: None,
        })
    }
}
impl Tracker<'_> {
    pub fn high_water(&self) -> Usage {
        self.high
    }
    fn tick(&mut self) -> Result<u64> {
        self.ordinal = self.ordinal.checked_add(1).ok_or(Fault::Overflow)?;
        Ok(self.ordinal)
    }
    fn check_owner(&self, owner: Owner) -> Result<()> {
        if !self.online || owner != self.owner {
            return Err(Fault::Stale);
        }
        Ok(())
    }
    pub fn disconnect(&mut self, owner: Owner) -> Result<()> {
        self.gap(owner, Fault::Disconnected)
    }
    /// An upstream continuity break fences callbacks even if the socket remains open.
    pub fn source_gap(&mut self, owner: Owner) -> Result<()> {
        self.gap(owner, Fault::Incomplete)
    }
    fn gap(&mut self, owner: Owner, reason: Fault) -> Result<()> {
        self.check_owner(owner)?;
        self.tick()?;
        self.online = false;
        self.execution_floor = self.execution_floor.max(self.ledger.latest);
        self.retire_scan();
        self.order_gap.get_or_insert(reason);
        self.execution_gap.get_or_insert(reason);
        Ok(())
    }
    /// Require strictly increasing generations on the same socket lineage.
    /// Replacement physical IDs are issued in increasing order.
    pub fn reconnect(&mut self, owner: Owner) -> Result<()> {
        if self.online
            || (owner.physical, owner.generation) <= (self.owner.physical, self.owner.generation)
        {
            return Err(Fault::Stale);
        }
        self.tick()?;
        self.owner = owner;
        self.online = true;
        Ok(())
    }
    pub fn instrument(&self) -> Instrument<'_> {
        self.binding.terms.instrument
    }
    pub fn order_id(&self) -> Option<&str> {
        self.order.as_deref()
    }
    pub fn client_id(&self) -> Option<&str> {
        self.client.as_deref()
    }
    fn validate(&self, s: Source<'_>) -> Result<Option<Text>> {
        self.check_owner(s.owner)?;
        self.binding.order(s.order)?;
        if self.order_id() != Some(s.order.order_id) {
            return Err(Fault::Unbound);
        }
        self.client_for(s.order)
    }
    fn client_for(&self, order: Order<'_>) -> Result<Option<Text>> {
        let candidate = order.client_id.map(id).transpose()?;
        if candidate.is_some() && self.client.is_some() && candidate != self.client {
            return Err(Fault::Conflict);
        }
        Ok(self.client.or(candidate))
    }
}

// Financial revisions survive transport replacement. Receipt identities are
// scoped by the reserved action, which already fixes its physical owner.
#[derive(Clone, Eq, PartialEq, Hash)]
enum Rejected {
    Report(u64, u8, Decimal, u64, Option<Text>, Option<Text>),
    Effect(usize, u64, bool, Option<Text>),
    Refusal(u64),
    Scan(u64, Text),
    Association(Text, Option<Text>),
    Fill(
        u64,
        Text,
        Decimal,
        Decimal,
        Option<(Text, Decimal)>,
        u64,
        Option<Text>,
    ),
    Reply(
        usize,
        u8,
        Option<Text>,
        Option<Text>,
        Option<Text>,
        Option<u64>,
        bool,
        Option<u64>,
        Option<u64>,
    ),
}

impl Tracker<'_> {
    // Only rejected facts enter the journal. If full, never suppress an
    // unrecorded conflict. Keep all existing identities until tracker drop.
    #[cold]
    fn replay(&mut self, fact: Rejected) -> bool {
        if self.rejected.contains(&fact) {
            return true;
        }
        self.remember(std::iter::once(fact));
        false
    }

    // Distinct claims from one failed comparison enter together or not
    // at all. Never let the first row consume the last available slot.
    #[cold]
    fn remember(&mut self, facts: impl Iterator<Item = Rejected> + Clone) {
        Self::remember_in(
            &mut self.rejected,
            &mut self.unindexed_fill,
            self.limits,
            facts,
        )
    }

    fn remember_in(
        rejected: &mut HashSet<Rejected>,
        unindexed_fill: &mut Option<u64>,
        limits: Limits,
        facts: impl Iterator<Item = Rejected> + Clone,
    ) {
        let limit = limits
            .attempts
            .saturating_add(limits.fills)
            .saturating_add(1);
        let needed = facts
            .clone()
            .filter(|fact| !rejected.contains(fact))
            .count();
        if needed <= limit.saturating_sub(rejected.len()) && rejected.try_reserve(needed).is_ok() {
            for fact in facts {
                rejected.insert(fact);
            }
        } else {
            // A discarded fee might become compatible later. If an exact
            // identity cannot fit, keep a conservative financial floor.
            for fact in facts {
                if let Rejected::Fill(revision, ..) = fact {
                    *unindexed_fill = (*unindexed_fill).max(Some(revision));
                }
            }
        }
    }
}
