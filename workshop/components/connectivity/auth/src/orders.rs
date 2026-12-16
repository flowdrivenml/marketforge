//! Sealed order requests for simulated environments. No raw JSON input.
use crate::{Budget, Environment, Error, Scope};
use marketforge_execution::{Binding, BybitIntent, OkxIntent, TradeMode};
use marketforge_numerical::Error as Numeric;
use marketforge_sdk::{
    execution::*,
    numerical::{DecodeNumber, Denomination},
};
use serde_json::{Value, json};
use tokio::time::Instant;

mod reply;
pub use reply::{Outcome, Report, ResultItem};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Target<'a> {
    Venue(&'a str),
    Client(&'a str),
}
#[derive(Clone, Copy)]
pub enum Action<'a> {
    Bybit(BybitIntent<'a, &'a str, &'a str>),
    Okx(OkxIntent<'a, &'a str, &'a str>),
    Amend {
        instrument: Instrument<'a>,
        target: Target<'a>,
        price: Option<&'a str>,
        size: Option<Quantity<&'a str>>,
        amendment_id: Option<&'a str>,
        cancel_on_fail: bool,
    },
    Cancel {
        instrument: Instrument<'a>,
        target: Target<'a>,
    },
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Place,
    Amend,
    Cancel,
}
#[derive(Clone, Copy)]
pub enum Route<'a> {
    Rest,
    WebSocket(&'a [(Instrument<'a>, u64)]),
}
pub struct Prepared<'a> {
    instrument_code: Option<u64>,
    instrument: Instrument<'a>,
    family: String,
    kind: Kind,
    batch: bool,
    ws: bool,
    targets: Vec<Target<'a>>,
    amendments: Vec<Option<&'a str>>,
    path: String,
    op: String,
    body: Vec<u8>,
}
fn valid(id: &str, okx: bool) -> bool {
    !id.is_empty()
        && id.len() <= if okx { 32 } else { 36 }
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || !okx && matches!(b, b'-' | b'_'))
}
fn venue_id(id: &str, okx: bool) -> bool {
    if okx {
        !id.starts_with('0')
            && id.len() <= 32
            && !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_digit())
    } else {
        valid(id, false) && !id.contains('_')
    }
}
impl<'a> Prepared<'a> {
    pub fn new<P: DecodeNumber<Error = Numeric>, Q: DecodeNumber<Error = Numeric>>(
        binding: &Binding<'a, P, Q>,
        route: Route<'_>,
        batch: bool,
        actions: &[Action<'a>],
    ) -> Result<Self, Error> {
        let terms = binding.terms();
        let instrument = terms.instrument;
        let env = instrument.account.environment;
        let okx = match env {
            Environment::BybitDemo | Environment::BybitTestnet => false,
            Environment::OkxDemo => true,
        };
        let spot = instrument.category == Category::Spot;
        let ws = matches!(route, Route::WebSocket(_));
        let invalid = Error::InvalidRequest;
        if instrument.symbol.len() > 128
            || !instrument
                .symbol
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
        {
            return Err(invalid);
        }
        if actions.is_empty()
            || actions.len()
                > if !batch {
                    1
                } else if !okx && instrument.category == Category::Option {
                    5
                } else if !okx && spot {
                    10
                } else {
                    20
                }
        {
            return Err(invalid);
        }
        match env {
            Environment::BybitDemo => {
                if ws
                    || batch && !matches!(instrument.category, Category::Linear | Category::Option)
                {
                    return Err(Error::Unsupported);
                }
            }
            Environment::BybitTestnet | Environment::OkxDemo => {}
        }
        let category = match instrument.category {
            Category::Spot => "spot",
            Category::Linear => "linear",
            Category::Inverse => "inverse",
            Category::Option => "option",
        };
        let mut instrument_code = None;
        let mut base = if okx {
            json!({"instId":instrument.symbol})
        } else {
            json!({"symbol":instrument.symbol})
        };
        if let Route::WebSocket(map) = route {
            if okx {
                let mut entries = map.iter().filter(|(i, _)| i.symbol == instrument.symbol);
                let Some(&(i, code)) = entries.next() else {
                    return Err(invalid);
                };
                if i != instrument
                    || code == 0
                    || entries.next().is_some()
                    || map.iter().any(|(other, n)| *n == code && *other != i)
                {
                    return Err(invalid);
                }
                instrument_code = Some(code);
                base = json!({"instIdCode":code});
            } else if !map.is_empty() {
                return Err(invalid);
            }
        }
        let mut rows = Vec::new();
        let mut targets = Vec::new();
        let mut amendments = Vec::new();
        let mut operation = None;
        for &action in actions {
            let mut row = base.clone();
            let mut amendment = None;
            let (kind, target) = match action {
                Action::Bybit(v) => {
                    binding.validate(v).map_err(|_| invalid)?;
                    let id = v.order_link_id.ok_or(invalid)?;
                    row["side"] = json!(if v.side == Side::Buy { "Buy" } else { "Sell" });
                    row["qty"] = json!(v.quantity.value);
                    if !spot {
                        row["reduceOnly"] = json!(v.reduce_only)
                    }
                    match v.pricing {
                        Pricing::Market => {
                            row["orderType"] = json!("Market");
                            if spot {
                                row["marketUnit"] =
                                    json!(if v.quantity.unit == Denomination::Base {
                                        "baseCoin"
                                    } else {
                                        "quoteCoin"
                                    })
                            }
                        }
                        Pricing::Limit { price, policy } => {
                            row["orderType"] = json!("Limit");
                            row["price"] = json!(price);
                            row["timeInForce"] = json!(match policy {
                                LimitPolicy::GoodTillCancelled => "GTC",
                                LimitPolicy::ImmediateOrCancel => "IOC",
                                LimitPolicy::FillOrKill => "FOK",
                                LimitPolicy::PostOnly => "PostOnly",
                            })
                        }
                    }
                    (Kind::Place, Target::Client(id))
                }
                Action::Okx(v) => {
                    binding.validate(v).map_err(|_| invalid)?;
                    let id = v.client_order_id.ok_or(invalid)?;
                    row["tdMode"] = json!(if v.trade_mode == TradeMode::Cash {
                        "cash"
                    } else {
                        "cross"
                    });
                    row["side"] = json!(if v.side == Side::Buy { "buy" } else { "sell" });
                    row["sz"] = json!(v.quantity.value);
                    if v.reduce_only {
                        row["reduceOnly"] = json!(true)
                    }
                    match v.pricing {
                        Pricing::Market => {
                            row["ordType"] = json!("market");
                            if spot {
                                row["tgtCcy"] = json!(if v.quantity.unit == Denomination::Base {
                                    "base_ccy"
                                } else {
                                    "quote_ccy"
                                });
                                row["banAmend"] = json!(v.ban_amend)
                            }
                        }
                        Pricing::Limit { price, policy } => {
                            row["px"] = json!(price);
                            row["ordType"] = json!(match policy {
                                LimitPolicy::GoodTillCancelled => "limit",
                                LimitPolicy::ImmediateOrCancel => "ioc",
                                LimitPolicy::FillOrKill => "fok",
                                LimitPolicy::PostOnly => "post_only",
                            })
                        }
                    }
                    (Kind::Place, Target::Client(id))
                }
                Action::Amend {
                    instrument: i,
                    target,
                    price,
                    size,
                    amendment_id,
                    cancel_on_fail,
                } => {
                    binding
                        .validate_amendment(i, price, size)
                        .map_err(|_| invalid)?;
                    if !okx && (amendment_id.is_some() || cancel_on_fail) {
                        return Err(invalid);
                    }
                    if okx {
                        row["cxlOnFail"] = json!(cancel_on_fail)
                    }
                    if let Some(id) = amendment_id {
                        if !valid(id, true) || amendments.contains(&Some(id)) {
                            return Err(invalid);
                        }
                        row["reqId"] = json!(id);
                        amendment = Some(id)
                    }
                    if let Some(p) = price {
                        row[if okx { "newPx" } else { "price" }] = json!(p)
                    }
                    if let Some(q) = size {
                        row[if okx { "newSz" } else { "qty" }] = json!(q.value)
                    }
                    (Kind::Amend, target)
                }
                Action::Cancel {
                    instrument: i,
                    target,
                } if i == instrument => (Kind::Cancel, target),
                _ => return Err(invalid),
            };
            if operation.replace(kind).is_some_and(|k| k != kind)
                || targets.contains(&target)
                || targets
                    .first()
                    .is_some_and(|t| std::mem::discriminant(t) != std::mem::discriminant(&target))
            {
                return Err(invalid);
            }
            let (field, id) = match target {
                Target::Venue(id) => (if okx { "ordId" } else { "orderId" }, id),
                Target::Client(id) => (if okx { "clOrdId" } else { "orderLinkId" }, id),
            };
            if !valid(id, okx) || matches!(target, Target::Venue(_)) && !venue_id(id, okx) {
                return Err(invalid);
            }
            row[field] = json!(id);
            targets.push(target);
            amendments.push(amendment);
            rows.push(row);
        }
        let kind = operation.ok_or(invalid)?;
        let (name, op) = if okx {
            let name = match (kind, batch) {
                (Kind::Place, false) => "order",
                (Kind::Amend, false) => "amend-order",
                (Kind::Cancel, false) => "cancel-order",
                (Kind::Place, true) => "batch-orders",
                (Kind::Amend, true) => "amend-batch-orders",
                (Kind::Cancel, true) => "cancel-batch-orders",
            };
            (
                format!("/api/v5/trade/{name}"),
                match (batch, kind) {
                    (true, Kind::Amend) => "batch-amend-orders",
                    (true, Kind::Cancel) => "batch-cancel-orders",
                    _ => name,
                }
                .to_owned(),
            )
        } else {
            let name = match kind {
                Kind::Place => "create",
                Kind::Amend => "amend",
                Kind::Cancel => "cancel",
            };
            let suffix = if batch { "-batch" } else { "" };
            (
                format!("/v5/order/{name}{suffix}"),
                format!("order.{name}{suffix}"),
            )
        };
        let body = if okx && (batch || ws) {
            Value::Array(rows)
        } else if batch {
            json!({"category":category,"request":rows})
        } else {
            let mut single = rows.remove(0);
            if !okx {
                single["category"] = json!(category)
            }
            single
        };
        let family = if okx && instrument.category == Category::Option {
            format!("{}-{}", terms.base, terms.quote)
        } else if okx {
            instrument.symbol.to_owned()
        } else {
            category.to_owned()
        };
        Ok(Self {
            instrument_code,
            instrument,
            family,
            kind,
            batch,
            ws,
            targets,
            amendments,
            path: name,
            op,
            body: body.to_string().into_bytes(),
        })
    }
    pub fn bytes(&self) -> &[u8] {
        &self.body
    }
    pub fn endpoint(&self) -> &str {
        if self.ws { &self.op } else { &self.path }
    }
    pub fn scope(&self) -> Scope<'a> {
        self.instrument.account
    }
    pub fn is_socket(&self) -> bool {
        self.ws
    }
}

pub(crate) struct Charge {
    when: Instant,
    env: Environment,
    account: String,
    family: String,
    kind: Kind,
    batch: bool,
    cost: usize,
}
impl Budget {
    /// Reserve once across transports sharing the same account and egress.
    pub fn reserve_order(&mut self, p: &Prepared<'_>) -> Result<(), Error> {
        let now = Instant::now();
        let env = p.scope().environment;
        let okx = match env {
            Environment::BybitDemo | Environment::BybitTestnet => false,
            Environment::OkxDemo => true,
        };
        let count = p.targets.len();
        let batch = p.batch && (!okx || count > 1);
        let cost = if !okx && p.instrument.category == Category::Option {
            1
        } else {
            count
        };
        let limit = if okx {
            if batch { 300 } else { 60 }
        } else if p.instrument.category == Category::Spot && (batch || p.kind != Kind::Amend) {
            20
        } else {
            10
        };
        self.orders.retain(|c| {
            now.duration_since(c.when).as_secs()
                < match c.env {
                    Environment::BybitDemo | Environment::BybitTestnet => 1,
                    Environment::OkxDemo => 2,
                }
        });
        if !okx && p.ws && self.orders.iter().filter(|c| c.env == env).count() >= 3000 {
            return Err(Error::Quota);
        }
        let mut used = 0;
        let mut total = 0;
        for c in &self.orders {
            if c.env == env && c.account == p.scope().id {
                if c.kind == p.kind && c.family == p.family && c.batch == batch {
                    used += c.cost
                }
                if c.kind != Kind::Cancel {
                    total += c.cost
                }
            }
        }
        if used + cost > limit
            || okx && p.kind != Kind::Cancel && total + cost > 1000
            || self.orders.len() >= 4096
        {
            return Err(Error::Quota);
        }
        self.orders.push(Charge {
            when: now,
            env,
            account: p.scope().id.to_owned(),
            family: p.family.clone(),
            kind: p.kind,
            batch,
            cost,
        });
        Ok(())
    }
}
