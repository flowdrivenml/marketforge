use super::*;

/// Validate correlation and item shape. A successful check may still carry
/// an exchange rejection. Never infer all-item success from the outer code.
pub fn check_reply(expected: Request<'_>, reply: &Reply<'_>) -> Result<()> {
    if expected != reply.request
        || expected.id.trim().is_empty()
        || expected.account.id.trim().is_empty()
        || reply.code.trim().is_empty()
    {
        return Err(Error::Identity);
    }
    let okx = expected.account.environment == Environment::OkxDemo;
    match (okx, reply.timing) {
        (
            true,
            ReplyTime::Okx {
                in_us: Some(start),
                out_us: Some(end),
            },
        ) if end < start => return Err(Error::Status),
        (true, ReplyTime::Okx { .. }) | (false, ReplyTime::Bybit { .. }) => {}
        _ => return Err(Error::Identity),
    }
    let timeout = |code: &str| is_timeout(expected.account.environment, code);
    let envelope_timeout = timeout(reply.code);
    let mut acknowledgments = 0;
    let mut rejections = 0;
    for item in reply.items {
        if !okx && item.time_ms.is_some() {
            return Err(Error::Identity);
        }
        if envelope_timeout && !matches!(item.result, ItemResult::Unresolved { .. }) {
            return Err(Error::Status);
        }
        if item.symbol.trim().is_empty() {
            return Err(Error::Identity);
        }
        intents::check_client(expected.account.environment, item.client_id)?;
        match item.result {
            ItemResult::Acknowledged { order_id } => {
                if order_id.trim().is_empty() {
                    return Err(Error::Identity);
                }
                acknowledgments += 1;
            }
            ItemResult::Rejected { code, .. } => {
                if code.trim().is_empty() || code == "0" || timeout(code) {
                    return Err(Error::Status);
                }
                rejections += 1;
            }
            ItemResult::Unresolved { code, .. } => {
                if code.trim().is_empty() || code == "0" {
                    return Err(Error::Status);
                }
            }
        }
    }
    // Bybit can report item failures under retCode 0. OKX summarizes the
    // batch. Unresolved rows supply no definitive evidence either way.
    if okx && !reply.items.is_empty() {
        let count = reply.items.len();
        let contradiction = match reply.code {
            "0" => rejections != 0,
            "2" => acknowledgments == count || rejections == count,
            _ => acknowledgments != 0,
        };
        if contradiction {
            return Err(Error::Status);
        }
    }
    Ok(())
}

fn changed<T, V>(field: Change<T>, project: impl FnOnce(T) -> Result<V>) -> Result<Change<V>> {
    match field {
        Change::Absent => Ok(Change::Absent),
        Change::Unchanged => Ok(Change::Unchanged),
        Change::Value(value) => project(value).map(Change::Value),
    }
}

fn asset(account: Account<'_>, currency: &str, actual: Account<'_>, asset: &str) -> Result<()> {
    if account.id.trim().is_empty() || account != actual {
        return Err(Error::Identity);
    }
    if !valid_currency(asset) || asset != currency {
        return Err(Error::Currency);
    }
    Ok(())
}

pub fn balance<'a, M: DecodeNumber<Error = Numeric>>(
    account: Account<'_>,
    currency: &str,
    fields: Balance<'a, &str>,
    money: &M,
) -> Result<Balance<'a, M::Output>> {
    asset(account, currency, fields.account, fields.asset)?;
    let parse = |text: &str| Ok(money.decode_text(text.as_bytes())?);
    Ok(Balance {
        account: fields.account,
        time_ms: fields.time_ms,
        kind: fields.kind,
        asset: fields.asset,
        total: changed(fields.total, parse)?,
        available: changed(fields.available, parse)?,
    })
}

pub fn margin<'a, M: DecodeNumber<Error = Numeric>>(
    account: Account<'_>,
    currency: &str,
    fields: Margin<'a, &str>,
    money: &M,
) -> Result<Margin<'a, M::Output>> {
    asset(account, currency, fields.account, fields.asset)?;
    let parse = |text: &str| Ok(money.decode_text(text.as_bytes())?);
    Ok(Margin {
        account: fields.account,
        time_ms: fields.time_ms,
        kind: fields.kind,
        asset: fields.asset,
        initial: changed(fields.initial, parse)?,
        maintenance: changed(fields.maintenance, parse)?,
    })
}

impl<P, Q: DecodeNumber<Error = Numeric>> Binding<'_, P, Q> {
    pub fn position<'a>(&self, input: Position<'a, &str>) -> Result<Position<'a, Q::Output>> {
        self.check(input.instrument)?;
        if matches!(self.terms.product, Product::Spot { .. })
            || (self.terms.okx() && input.side != PositionSide::Net)
        {
            return Err(Error::Unsupported);
        }
        let size = changed(input.size, |quantity| {
            if quantity.unit != self.unit {
                return Err(Error::Unit);
            }
            // OKX net positions carry the direction in the signed size.
            // Bybit publishes a magnitude and separate side (Net for flat).
            let domain = if self.terms.okx() {
                Domain::Signed
            } else {
                Domain::NonNegative
            };
            let ticks = IntegerTickDecoder::new(Some(self.terms.lot), domain)?
                .decode_text(quantity.value.as_bytes())?
                .ticks();
            if !self.terms.okx() && (input.side == PositionSide::Net) != (ticks == 0) {
                return Err(Error::Status);
            }
            Ok(Quantity {
                value: self.size.decode_text(quantity.value.as_bytes())?,
                unit: quantity.unit,
            })
        })?;
        Ok(Position {
            instrument: input.instrument,
            time_ms: input.time_ms,
            kind: input.kind,
            side: input.side,
            size,
        })
    }
}

/// Native order timeouts that provide no definitive operation outcome.
pub fn is_timeout(environment: Environment, code: &str) -> bool {
    if environment == Environment::OkxDemo {
        matches!(code, "50004" | "51054" | "51149")
    } else {
        matches!(code, "10000" | "170007" | "170146" | "170147" | "170310")
    }
}
