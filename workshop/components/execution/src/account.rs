use super::*;

// A crossed family is never evidence for this account. Keep malformed
// native clocks distinct so the lifecycle can retain unresolved outcomes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TimingError {
    WrongVenue,
    UnexpectedItemTime,
    Reversed,
}

pub(super) fn check_timing(
    environment: Environment,
    timing: ReplyTime,
    item_ms: Option<u64>,
) -> std::result::Result<(), TimingError> {
    match (environment, timing) {
        (BybitDemo | BybitTestnet, ReplyTime::Bybit { .. }) if item_ms.is_some() => {
            Err(TimingError::UnexpectedItemTime)
        }
        (
            OkxDemo,
            ReplyTime::Okx {
                in_us: Some(start),
                out_us: Some(end),
            },
        ) if end < start => Err(TimingError::Reversed),
        (BybitDemo | BybitTestnet, ReplyTime::Bybit { .. }) | (OkxDemo, ReplyTime::Okx { .. }) => {
            Ok(())
        }
        (BybitDemo | BybitTestnet, ReplyTime::Okx { .. }) | (OkxDemo, ReplyTime::Bybit { .. }) => {
            Err(TimingError::WrongVenue)
        }
    }
}

// A single projected item can check explicit codes, but only the caller
// holding every item can verify the mixed OKX envelope as a whole.
pub(super) fn check_decision(
    environment: Environment,
    envelope: Option<&str>,
    item: Option<&str>,
    acknowledged: bool,
) -> Result<()> {
    for code in [envelope, item].into_iter().flatten() {
        // Match the classifier's canonical signed integer spelling without
        // allocating or converting a diagnostic into a decision.
        if code.starts_with(['+', '0']) && code != "0"
            || code.starts_with("-0")
            || code.parse::<i64>().is_err()
            || is_indeterminate_code(environment, code)
        {
            return Err(Error::Status);
        }
    }
    if item.is_some_and(|code| (code == "0") != acknowledged) {
        return Err(Error::Status);
    }
    let consistent = match environment {
        BybitDemo | BybitTestnet => envelope.is_none_or(|code| {
            code == "0" || (!acknowledged && item.is_none_or(|native| native == code))
        }),
        // G03 classifies 51412 only with an explicit cancellation
        // refusal under a failed or mixed batch envelope.
        OkxDemo if item == Some("51412") => matches!(envelope, Some("1" | "2")),
        OkxDemo => envelope
            .is_none_or(|code| code != "51412" && (code == "2" || (code == "0") == acknowledged)),
    };
    if consistent {
        Ok(())
    } else {
        Err(Error::Status)
    }
}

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
    let environment = expected.account.environment;
    let timing = |item_ms| {
        check_timing(environment, reply.timing, item_ms).map_err(|error| match error {
            TimingError::WrongVenue | TimingError::UnexpectedItemTime => Error::Identity,
            TimingError::Reversed => Error::Status,
        })
    };
    timing(None)?;
    let mut acknowledgments = 0;
    let mut rejections = 0;
    for item in reply.items {
        if item.time_ms.is_some() {
            timing(item.time_ms)?;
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
                check_decision(environment, Some(reply.code), None, true)?;
                acknowledgments += 1;
            }
            ItemResult::Rejected { code, .. } => {
                check_decision(environment, Some(reply.code), Some(code), false)?;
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
    match environment {
        BybitDemo | BybitTestnet => Ok(()),
        OkxDemo => {
            let count = reply.items.len();
            if reply.code == "2" && count != 0 && (acknowledgments == count || rejections == count)
            {
                Err(Error::Status)
            } else {
                Ok(())
            }
        }
    }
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
        if matches!(self.terms.product, Product::Spot { .. }) {
            return Err(Error::Unsupported);
        }
        // OKX net positions carry the direction in the signed size.
        // Bybit publishes a magnitude and separate side (Net for flat).
        let environment = self.terms.instrument.account.environment;
        let domain = match environment {
            BybitDemo | BybitTestnet => Domain::NonNegative,
            OkxDemo if input.side != PositionSide::Net => return Err(Error::Unsupported),
            OkxDemo => Domain::Signed,
        };
        let size = changed(input.size, |quantity| {
            if quantity.unit != self.unit {
                return Err(Error::Unit);
            }
            let ticks = IntegerTickDecoder::new(Some(self.terms.lot), domain)?
                .decode_text(quantity.value.as_bytes())?
                .ticks();
            match environment {
                BybitDemo | BybitTestnet if (input.side == PositionSide::Net) != (ticks == 0) => {
                    return Err(Error::Status);
                }
                BybitDemo | BybitTestnet | OkxDemo => {}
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
    match environment {
        BybitDemo | BybitTestnet => {
            matches!(code, "10000" | "170007" | "170146" | "170147" | "170310")
        }
        OkxDemo => matches!(code, "50004" | "51054" | "51149"),
    }
}

/// Codes that preclude a definitive order decision at either level.
/// Context-dependent refusals such as OKX 51412 stay with the classifier.
pub fn is_indeterminate_code(environment: Environment, code: &str) -> bool {
    is_timeout(environment, code)
        || match environment {
            BybitDemo | BybitTestnet => matches!(code, "10016" | "10019"),
            OkxDemo => false,
        }
}
