//! Offline financial projections for simulated accounts. No wire protocol,
//! reference lookup, submission, retry or implicit lifecycle inference.

use marketforge_conversion::Contract;
use marketforge_numerical::{Decimal, Domain, Error as Numeric, IntegerTickDecoder};
use marketforge_sdk::execution::Environment::{BybitDemo, BybitTestnet, OkxDemo};
use marketforge_sdk::execution::*;
use marketforge_sdk::numerical::{DecodeNumber, Denomination};

mod account;
mod intents;
pub mod lifecycle;
#[cfg(feature = "paper")]
pub mod paper;
#[cfg(feature = "paper")]
#[path = "../../parsing/workload.rs"]
pub mod workload;

pub use account::{balance, check_reply, is_indeterminate_code, is_timeout, margin};
pub use intents::{BybitIntent, OkxIntent, TradeMode};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Identity,
    Currency,
    Terms,
    Unit,
    Unsupported,
    Status,
    NonPositive,
    Numeric(Numeric),
}

impl From<Numeric> for Error {
    fn from(error: Numeric) -> Self {
        Self::Numeric(error)
    }
}

type Result<T> = std::result::Result<T, Error>;

/// The Bybit projection uses Unified one-way accounts. OKX uses net mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccountMode {
    BybitUnified,
    OkxSpot,
    OkxFutures,
    OkxMultiCurrency,
    OkxPortfolio,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Right {
    Call,
    Put,
}

/// For linear and inverse futures the multiplier is denominated in base
/// and quote respectively. Options carry the underlying size per contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Settlement<'a> {
    pub asset: &'a str,
    pub multiplier: Contract,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Product<'a> {
    Spot {
        quote_step: Decimal,
    },
    Perpetual(Settlement<'a>),
    Future {
        settlement: Settlement<'a>,
        expiry_ms: u64,
    },
    Option {
        settlement: Settlement<'a>,
        expiry_ms: u64,
        strike: Decimal,
        right: Right,
    },
}

/// Bind authoritative terms from one revision. For options, tick applies
/// to the selected native premium, independently of the strike currency.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Terms<'a> {
    pub instrument: Instrument<'a>,
    pub mode: AccountMode,
    pub base: &'a str,
    pub quote: &'a str,
    pub product: Product<'a>,
    pub tick: Decimal,
    pub lot: Decimal,
}

fn valid_currency(code: &str) -> bool {
    // Shared Currency::new semantics without allocating an owned code.
    !code.is_empty()
        && code
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

impl Terms<'_> {
    fn unit(&self) -> Result<Denomination> {
        use Denomination::*;
        let id = self.instrument;
        if id.account.id.trim().is_empty() || id.symbol.trim().is_empty() {
            return Err(Error::Identity);
        }
        if !valid_currency(self.base) || !valid_currency(self.quote) || self.base == self.quote {
            return Err(Error::Currency);
        }
        let environment = id.account.environment;
        let allowed = match environment {
            BybitDemo | BybitTestnet => self.mode == AccountMode::BybitUnified,
            OkxDemo => matches!(
                self.mode,
                AccountMode::OkxSpot
                    | AccountMode::OkxFutures
                    | AccountMode::OkxMultiCurrency
                    | AccountMode::OkxPortfolio
            ),
        };
        if !allowed {
            return Err(Error::Unsupported);
        }
        let settlement = match self.product {
            Product::Spot { .. } if id.category == Category::Spot => return Ok(Base),
            Product::Perpetual(terms) => terms,
            Product::Future {
                settlement,
                expiry_ms,
            } if expiry_ms > 0 => settlement,
            Product::Option {
                settlement,
                expiry_ms,
                strike,
                ..
            } if id.category == Category::Option && expiry_ms > 0 && strike > Decimal::ZERO => {
                let (allowed, unit) = match environment {
                    BybitDemo | BybitTestnet => (
                        settlement.asset == "USDT" && matches!(self.quote, "USDT" | "USD"),
                        Base,
                    ),
                    OkxDemo => (
                        settlement.asset == self.base && self.quote == "USD",
                        Contracts,
                    ),
                };
                if !allowed
                    || settlement.multiplier.unit != Base
                    || settlement.multiplier.amount <= Decimal::ZERO
                {
                    return Err(Error::Terms);
                }
                return Ok(unit);
            }
            _ => return Err(Error::Terms),
        };
        if self.mode == AccountMode::OkxSpot {
            return Err(Error::Unsupported);
        }
        let unit = settlement.multiplier.unit;
        let allowed = match unit {
            Base if id.category == Category::Linear => {
                let same_asset = matches!(
                    (self.quote, settlement.asset),
                    ("USDT", "USDT") | ("USDC", "USDC")
                );
                match environment {
                    BybitDemo | BybitTestnet => same_asset,
                    OkxDemo => {
                        same_asset
                            || (self.quote == "USD" && matches!(settlement.asset, "USDC" | "USDG"))
                    }
                }
            }
            Quote if id.category == Category::Inverse => {
                self.quote == "USD" && settlement.asset == self.base
            }
            _ => false,
        };
        if !allowed || settlement.multiplier.amount <= Decimal::ZERO {
            return Err(Error::Terms);
        }
        Ok(match environment {
            BybitDemo | BybitTestnet => unit,
            OkxDemo => Contracts,
        })
    }
}

/// Keep each integer output paired with this configuration. Grids check
/// instrument increments separately from the consumer's storage precision.
#[derive(Debug)]
pub struct Binding<'a, P, Q> {
    terms: Terms<'a>,
    unit: Denomination,
    price: P,
    size: Q,
    tick: IntegerTickDecoder,
    lot: IntegerTickDecoder,
    quote_step: Option<IntegerTickDecoder>,
}

impl<'a, P, Q> Binding<'a, P, Q> {
    pub fn new(terms: Terms<'a>, price: P, size: Q) -> Result<Self> {
        let grid = |step| IntegerTickDecoder::new(Some(step), Domain::NonNegative);
        Ok(Self {
            unit: terms.unit()?,
            terms,
            price,
            size,
            tick: grid(terms.tick)?,
            lot: grid(terms.lot)?,
            quote_step: match terms.product {
                Product::Spot { quote_step } => Some(grid(quote_step)?),
                _ => None,
            },
        })
    }

    pub fn terms(&self) -> Terms<'a> {
        self.terms
    }
    pub fn price_decoder(&self) -> &P {
        &self.price
    }
    pub fn size_decoder(&self) -> &Q {
        &self.size
    }

    fn check(&self, id: Instrument<'_>) -> Result<()> {
        if id != self.terms.instrument {
            return Err(Error::Identity);
        }
        Ok(())
    }

    fn order(&self, order: Order<'_>) -> Result<()> {
        self.check(order.instrument)?;
        intents::check_client(order.instrument.account.environment, order.client_id)?;
        if order.order_id.trim().is_empty() {
            return Err(Error::Identity);
        }
        Ok(())
    }
}

fn positive(grid: IntegerTickDecoder, text: &str) -> Result<()> {
    if grid.decode_text(text.as_bytes())?.ticks() == 0 {
        return Err(Error::NonPositive);
    }
    Ok(())
}

impl<P: DecodeNumber<Error = Numeric>, Q: DecodeNumber<Error = Numeric>> Binding<'_, P, Q> {
    fn price(&self, text: &str) -> Result<P::Output> {
        positive(self.tick, text)?;
        Ok(self.price.decode_text(text.as_bytes())?)
    }

    fn quantity(
        &self,
        input: Quantity<&str>,
        positive_only: bool,
        allow_quote: bool,
    ) -> Result<Quantity<Q::Output>> {
        let grid = if input.unit == self.unit {
            self.lot
        } else if allow_quote && input.unit == Denomination::Quote {
            self.quote_step.ok_or(Error::Unit)?
        } else {
            return Err(Error::Unit);
        };
        if positive_only {
            positive(grid, input.value)?;
        } else {
            grid.decode_text(input.value.as_bytes())?;
        }
        Ok(Quantity {
            value: self.size.decode_text(input.value.as_bytes())?,
            unit: input.unit,
        })
    }

    /// The caller selects the expected fee currency independently. Absence of
    /// fee information must not become a zero fee.
    pub fn fill<'a, M: DecodeNumber<Error = Numeric>>(
        &self,
        input: Fill<'a, &str, &str, &str>,
        fee_asset: &str,
        money: &M,
    ) -> Result<Fill<'a, P::Output, Q::Output, M::Output>> {
        self.order(input.order)?;
        if input.execution_id.trim().is_empty() {
            return Err(Error::Identity);
        }
        let fee = match input.fee {
            Some(f) if f.asset == fee_asset && valid_currency(fee_asset) => Some(Fee {
                asset: f.asset,
                amount: money.decode_text(f.amount.as_bytes())?,
            }),
            Some(_) => return Err(Error::Currency),
            None => None,
        };
        Ok(Fill {
            order: input.order,
            execution_id: input.execution_id,
            time_ms: input.time_ms,
            side: input.side,
            price: self.price(input.price)?,
            incremental: self.quantity(input.incremental, true, false)?,
            fee,
        })
    }

    pub fn report<'a>(&self, input: Report<'a, &str>) -> Result<Report<'a, Q::Output>> {
        self.order(input.order)?;
        let filled = matches!(
            input.status,
            Status::PartiallyFilled | Status::Filled | Status::PartiallyFilledCancelled
        );
        let cumulative = self.quantity(input.cumulative, filled, false)?;
        if matches!(input.status, Status::Live | Status::Rejected)
            && self
                .lot
                .decode_text(input.cumulative.value.as_bytes())?
                .ticks()
                != 0
        {
            return Err(Error::Status);
        }
        Ok(Report {
            order: input.order,
            time_ms: input.time_ms,
            status: input.status,
            cumulative,
            reason: input.reason,
        })
    }
}
