//! Test-only typed consumer. One provisional ledger per submitted item.
//! No request number is predicted, including after interrupted writes.
use super::fixture;
use crate::{
    Environment,
    orders::{Action, Outcome, Prepared, Report, Target},
};
use marketforge_execution::{Terms, lifecycle::*};
use marketforge_sdk::execution::{Pricing, Request};

pub struct Ledger {
    pub tracker: Tracker<'static>,
    pub owner: Owner,
    pub terms: Terms<'static>,
    pub attempt: Attempt,
    slot: usize,
}

fn price(p: Pricing<&str>) -> Option<&str> {
    match p {
        Pricing::Market => None,
        Pricing::Limit { price, .. } => Some(price),
    }
}

fn placement(action: Action<'static>) -> Intent<'static> {
    match action {
        Action::Bybit(v) => Intent::Place {
            client_id: v.order_link_id,
            side: v.side,
            total: v.quantity,
            price: price(v.pricing),
        },
        Action::Okx(v) => Intent::Place {
            client_id: v.client_order_id,
            side: v.side,
            total: v.quantity,
            price: price(v.pricing),
        },
        _ => unreachable!(),
    }
}

pub fn place(
    scope: &mut Scope,
    env: Environment,
    generation: u64,
    ws: bool,
    batch: bool,
) -> (Prepared<'static>, Vec<Ledger>) {
    let (prepared, terms, actions) = fixture(
        env,
        ws,
        batch,
        0,
        if batch { ["B1", "B2"] } else { ["L1", "L2"] },
    );
    // Construct all item owners before giving the caller a sendable batch.
    let ledgers = actions
        .into_iter()
        .take(if batch { 2 } else { 1 })
        .enumerate()
        .map(|(slot, action)| {
            let owner = Owner {
                physical: if ws { 1 } else { 2 },
                generation,
                namespace: 1,
            };
            let mut tracker = scope.tracker(terms, owner, Limits::default()).unwrap();
            let attempt = tracker.reserve(slot, placement(action)).unwrap();
            Ledger {
                tracker,
                owner,
                terms,
                attempt,
                slot,
            }
        })
        .collect();
    (prepared, ledgers)
}

impl Ledger {
    pub fn follow(&mut self, ws: bool, index: usize) -> Prepared<'static> {
        assert_eq!(self.slot, 0);
        assert_eq!(self.tracker.client_id(), Some("L1"));
        let (p, terms, actions) = fixture(
            self.terms.instrument.account.environment,
            ws,
            false,
            index,
            ["L1", "L2"],
        );
        assert_eq!(self.terms.instrument, terms.instrument);
        let intent = match actions[0] {
            Action::Amend {
                target: Target::Client("L1"),
                price,
                size,
                amendment_id,
                cancel_on_fail,
                ..
            } => Intent::Amend {
                amend_id: amendment_id,
                price,
                total: size,
                cancel_on_fail,
            },
            Action::Cancel {
                target: Target::Client("L1"),
                ..
            } => Intent::Cancel,
            _ => unreachable!(),
        };
        self.attempt = self.tracker.reserve(self.slot, intent).unwrap();
        p
    }

    fn request<'id>(&self, id: &'id str) -> Request<'id> {
        Request {
            account: self.terms.instrument.account,
            generation: self.owner.generation,
            id,
        }
    }
    pub fn written(&mut self, id: &str) {
        self.tracker.bind(self.attempt, self.request(id)).unwrap();
        self.tracker
            .transmit(self.attempt, SendState::Written)
            .unwrap();
    }
    pub fn record(&mut self, id: &str, r: &Report, expected: Decision) {
        let row = &r.items[self.slot];
        let decision = match row.outcome {
            Outcome::Acknowledged => Decision::Acknowledged,
            Outcome::Refused => Decision::Rejected,
            Outcome::Unresolved => Decision::Unresolved,
        };
        assert_eq!(decision, expected);
        let item = Receipt {
            decision,
            order_id: row.order_id.as_deref(),
            code: r.code.as_deref(),
            item_code: row.code.as_deref(),
            time_ms: row.time_ms,
            timing: r.timing,
        };
        self.tracker
            .record(
                self.attempt,
                self.owner,
                Some(self.request(id)),
                self.slot,
                item,
            )
            .unwrap();
        let state = self.tracker.action(self.attempt).unwrap();
        assert_eq!(state.reply, Some(expected));
        assert_eq!(state.request.as_deref(), Some(id));
        assert_eq!(state.code.as_deref(), r.code.as_deref());
        assert_eq!(state.item_code.as_deref(), row.code.as_deref());
        assert_eq!(state.time_ms, row.time_ms);
        assert_eq!(state.timing, Some(r.timing));
        assert_eq!(state.order_id.as_deref(), row.order_id.as_deref());
        assert_eq!(self.tracker.view().status, None);
    }
}
