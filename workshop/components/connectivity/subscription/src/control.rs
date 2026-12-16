use super::*;
use marketforge_sdk::{
    Transmission,
    subscription::{Acknowledgments, Requests},
};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum State {
    Idle,
    Pending(Duration),
    Accepted,
    UrlBound,
    Rejected,
    TimedOut,
    Failed(Transmission),
}

impl<V: Venue, const N: usize> Plan<V, N> {
    pub fn state(&self, index: usize) -> Option<State> {
        self.states.get(index).copied()
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    /// Invalidate confirmations before using the plan on a replacement socket.
    pub fn replace(&mut self) -> Result<u64, Error> {
        self.generation = self.generation.checked_add(1).ok_or(Error::State)?;
        self.states.fill(State::Idle);
        self.last_time = Duration::ZERO;
        Ok(self.generation)
    }
    /// URL subscriptions have no subscribe reply. Record the successful
    /// handshake to that exact URL, without claiming native verification.
    pub fn url_connected(&mut self, generation: u64) -> Result<(), Error> {
        if !self.config.url || generation != self.generation || self.states[0] != State::Idle {
            return Err(Error::State);
        }
        self.states.fill(State::UrlBound);
        Ok(())
    }
}

impl<V: Venue, const N: usize> Requests for Plan<V, N> {
    type Request = str;
    type Error = Error;
    fn begin(&mut self, request: usize, now: Duration, unix_seconds: u64) -> Result<&str, Error> {
        if now < self.last_time {
            return Err(Error::Clock);
        }
        self.expire(now);
        let r = self.requests.get_mut(request).ok_or(Error::State)?;
        let states = &mut self.states[r.indices.clone()];
        if states.iter().any(|s| *s != State::Idle) {
            return Err(Error::State);
        }
        let deadline = now
            .checked_add(self.config.ack_timeout)
            .ok_or(Error::Limit)?;
        if V::EXCHANGE == Exchange::GateIo {
            let first = &self.bindings[r.indices.start];
            r.wire = first.gate_request(request + 1, unix_seconds).to_string();
        }
        states.fill(State::Pending(deadline));
        Ok(&r.wire)
    }
    fn failed(&mut self, request: usize, outcome: Transmission) -> Result<(), Error> {
        let r = self.requests.get(request).ok_or(Error::State)?;
        let states = &mut self.states[r.indices.clone()];
        if states.iter().any(|s| !matches!(s, State::Pending(_))) {
            return Err(Error::State);
        }
        states.fill(State::Failed(outcome));
        Ok(())
    }
}
impl<V: Venue, const N: usize> Acknowledgments for Plan<V, N> {
    type Reply = Value;
    type Error = Error;
    fn deadline(&self) -> Option<Duration> {
        self.states
            .iter()
            .filter_map(|s| {
                if let State::Pending(d) = s {
                    Some(*d)
                } else {
                    None
                }
            })
            .min()
    }
    fn expire(&mut self, now: Duration) {
        self.last_time = self.last_time.max(now);
        for state in &mut self.states {
            if matches!(state,State::Pending(d) if *d<=now) {
                *state = State::TimedOut
            }
        }
    }
    fn ack(&mut self, generation: u64, now: Duration, v: &Value) -> Result<(), Error> {
        self.ack_if(generation, now, v, |_| true)
    }
}

impl<V: Venue, const N: usize> Plan<V, N> {
    /// Apply a reply only if the owner confirms receipt after dispatch of
    /// the matched zero-based request. Expiry still precedes correlation.
    pub fn ack_if(
        &mut self,
        generation: u64,
        now: Duration,
        v: &Value,
        eligible: impl FnOnce(usize) -> bool,
    ) -> Result<(), Error> {
        if generation != self.generation {
            return Err(Error::Correlation);
        }
        if now < self.last_time {
            return Err(Error::Clock);
        }
        self.expire(now);
        let mut single = None;
        let (request, ok) = match V::EXCHANGE {
            Exchange::Binance => {
                let ok = match (v.get("result"), v.get("code")) {
                    (Some(Value::Null), None) => true,
                    (None, Some(code)) if code.is_number() => false,
                    _ => return Err(Error::Malformed),
                };
                (numeric_id(v)?, ok)
            }
            Exchange::Bybit => {
                if v["op"] != "subscribe" || !v["ret_msg"].is_string() {
                    return Err(Error::Malformed);
                }
                (
                    string_id(&v["req_id"])?,
                    v["success"].as_bool().ok_or(Error::Malformed)?,
                )
            }
            Exchange::GateIo => {
                let i = numeric_id(v)?;
                let r = self.requests.get(i).ok_or(Error::Correlation)?;
                if v["event"] != "subscribe" || v["channel"] != self.bindings[r.indices.start].key {
                    return Err(Error::Correlation);
                }
                let ok = match (&v["error"], &v["result"]["status"]) {
                    (Value::Null, status) if status == "success" => true,
                    (Value::Object(_), _) => false,
                    _ => return Err(Error::Malformed),
                };
                (i, ok)
            }
            Exchange::Okx | Exchange::Bitget => {
                let ok = match v["event"].as_str() {
                    Some("subscribe")
                        if v.get("code")
                            .is_none_or(|c| c == "0" || c == "00000" || c == 0) =>
                    {
                        true
                    }
                    Some("error") => false,
                    _ => return Err(Error::Malformed),
                };
                let id = if V::EXCHANGE == Exchange::Okx {
                    Some(string_id(&v["id"])?)
                } else {
                    None
                };
                if let Some(arg) = v.get("arg") {
                    let index = self
                        .bindings
                        .iter()
                        .position(matches_arg::<V>(arg))
                        .ok_or(Error::Correlation)?;
                    let i = self
                        .requests
                        .iter()
                        .position(|r| r.indices.contains(&index))
                        .ok_or(Error::Correlation)?;
                    if id.is_some_and(|id| id != i) {
                        return Err(Error::Correlation);
                    }
                    single = Some(index);
                    (i, ok)
                } else if !ok {
                    (id.ok_or(Error::Correlation)?, false)
                } else {
                    return Err(Error::Malformed);
                }
            }
        };
        let r = self.requests.get(request).ok_or(Error::Correlation)?;
        if !eligible(request) {
            return Err(Error::Correlation);
        }
        let range = single.map_or_else(|| r.indices.clone(), |i| i..i + 1);
        let mut changed = false;
        for state in &mut self.states[range] {
            if matches!(state, State::Pending(_)) {
                *state = if ok { State::Accepted } else { State::Rejected };
                changed = true;
            }
        }
        if changed {
            Ok(())
        } else {
            Err(Error::Correlation)
        }
    }
}
fn numeric_id(v: &Value) -> Result<usize, Error> {
    v["id"]
        .as_u64()
        .and_then(|id| usize::try_from(id).ok())
        .and_then(|i| i.checked_sub(1))
        .ok_or(Error::Correlation)
}
fn string_id(id: &Value) -> Result<usize, Error> {
    let s = id.as_str().ok_or(Error::Correlation)?;
    let n = s.parse::<usize>().map_err(|_| Error::Correlation)?;
    if n.to_string() != s {
        return Err(Error::Correlation);
    }
    n.checked_sub(1).ok_or(Error::Correlation)
}

/// Extract the reply or data identity once, before scanning subscriptions.
pub(super) fn matches_arg<V: Venue>(arg: &Value) -> impl Fn(&Binding) -> bool + '_ {
    let bitget = V::EXCHANGE == Exchange::Bitget;
    let name = &arg[if bitget { "topic" } else { "channel" }];
    let product = &arg["instType"];
    let symbol = if bitget {
        arg.get("symbol")
    } else if name == "liquidation-orders" {
        Some(product)
    } else {
        arg.get("instId")
    };
    move |binding| {
        name == binding.name
            && (!bitget || product == &binding.argument["instType"])
            && match symbol {
                Some(id) => binding.symbol != "*" && id == binding.symbol.as_str(),
                // A Bitget liquidation confirmation may identify only the product.
                None => bitget && binding.name == "liquidation",
            }
    }
}
