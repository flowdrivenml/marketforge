use super::*;

/// A projected Bybit UTA order. Market orders have native IOC semantics.
/// Quantity unit captures explicit marketUnit selection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BybitIntent<'a, P, Q> {
    pub instrument: Instrument<'a>,
    pub order_link_id: Option<&'a str>,
    pub side: Side,
    pub pricing: Pricing<P>,
    pub quantity: Quantity<Q>,
    pub reduce_only: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TradeMode {
    Cash,
    Cross,
}

/// OKX native px only. tgtCcy is represented by the spot market quantity unit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OkxIntent<'a, P, Q> {
    pub instrument: Instrument<'a>,
    pub client_order_id: Option<&'a str>,
    pub trade_mode: TradeMode,
    pub side: Side,
    pub pricing: Pricing<P>,
    pub quantity: Quantity<Q>,
    pub reduce_only: bool,
    pub ban_amend: bool,
}

pub(super) fn check_client(environment: Environment, client: Option<&str>) -> Result<()> {
    if let Some(id) = client {
        let valid = match environment {
            BybitDemo | BybitTestnet => {
                id.len() <= 36
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            }
            OkxDemo => id.len() <= 32 && id.bytes().all(|b| b.is_ascii_alphanumeric()),
        };
        if id.is_empty() || !valid {
            return Err(Error::Identity);
        }
    }
    Ok(())
}

impl<P: DecodeNumber<Error = Numeric>, Q: DecodeNumber<Error = Numeric>> Binding<'_, P, Q> {
    fn pricing(&self, pricing: Pricing<&str>) -> Result<Pricing<P::Output>> {
        match pricing {
            Pricing::Market => Ok(Pricing::Market),
            Pricing::Limit { price, policy } => Ok(Pricing::Limit {
                price: self.price(price)?,
                policy,
            }),
        }
    }
}

impl<'a, P: DecodeNumber<Error = Numeric>, Q: DecodeNumber<Error = Numeric>>
    ValidateIntent<BybitIntent<'a, &str, &str>> for Binding<'_, P, Q>
{
    type Output = BybitIntent<'a, P::Output, Q::Output>;
    type Error = Error;

    fn validate(&self, input: BybitIntent<'a, &str, &str>) -> Result<Self::Output> {
        self.check(input.instrument)?;
        let spot = matches!(self.terms.product, Product::Spot { .. });
        let option = matches!(self.terms.product, Product::Option { .. });
        match input.instrument.account.environment {
            BybitDemo | BybitTestnet => {}
            OkxDemo => return Err(Error::Unsupported),
        }
        if (input.reduce_only && spot)
            || (option && (input.order_link_id.is_none() || input.pricing == Pricing::Market))
        {
            return Err(Error::Unsupported);
        }
        check_client(input.instrument.account.environment, input.order_link_id)?;
        Ok(BybitIntent {
            instrument: input.instrument,
            order_link_id: input.order_link_id,
            side: input.side,
            pricing: self.pricing(input.pricing)?,
            quantity: self.quantity(
                input.quantity,
                true,
                spot && input.pricing == Pricing::Market,
            )?,
            reduce_only: input.reduce_only,
        })
    }
}

impl<'a, P: DecodeNumber<Error = Numeric>, Q: DecodeNumber<Error = Numeric>>
    ValidateIntent<OkxIntent<'a, &str, &str>> for Binding<'_, P, Q>
{
    type Output = OkxIntent<'a, P::Output, Q::Output>;
    type Error = Error;

    fn validate(&self, input: OkxIntent<'a, &str, &str>) -> Result<Self::Output> {
        self.check(input.instrument)?;
        let spot = matches!(self.terms.product, Product::Spot { .. });
        let option = matches!(self.terms.product, Product::Option { .. });
        match input.instrument.account.environment {
            OkxDemo => {}
            BybitDemo | BybitTestnet => return Err(Error::Unsupported),
        }
        let market = input.pricing == Pricing::Market;
        let mode = self.terms.mode;
        let trade_mode = match mode {
            AccountMode::BybitUnified => return Err(Error::Unsupported),
            AccountMode::OkxSpot if option && input.side == Side::Sell => {
                return Err(Error::Unsupported);
            }
            AccountMode::OkxSpot => TradeMode::Cash,
            AccountMode::OkxFutures if spot => TradeMode::Cash,
            AccountMode::OkxFutures | AccountMode::OkxMultiCurrency | AccountMode::OkxPortfolio => {
                TradeMode::Cross
            }
        };
        let reduce_allowed = !spot
            && !option
            && matches!(
                mode,
                AccountMode::OkxFutures | AccountMode::OkxMultiCurrency
            );
        if input.trade_mode != trade_mode
            || (option && market)
            || (input.reduce_only && !reduce_allowed)
            || (input.ban_amend && !(spot && market))
        {
            return Err(Error::Unsupported);
        }
        check_client(input.instrument.account.environment, input.client_order_id)?;
        Ok(OkxIntent {
            instrument: input.instrument,
            client_order_id: input.client_order_id,
            trade_mode,
            side: input.side,
            pricing: self.pricing(input.pricing)?,
            quantity: self.quantity(input.quantity, true, spot && market)?,
            reduce_only: input.reduce_only,
            ban_amend: input.ban_amend,
        })
    }
}

impl<P: DecodeNumber<Error = Numeric>, Q: DecodeNumber<Error = Numeric>> Binding<'_, P, Q> {
    /// Amend a resting limit. Size means new total, never an incremental fill.
    pub fn validate_amendment(
        &self,
        instrument: Instrument<'_>,
        price: Option<&str>,
        size: Option<Quantity<&str>>,
    ) -> Result<()> {
        self.check(instrument)?;
        if price.is_none() && size.is_none() {
            return Err(Error::Unsupported);
        }
        if let Some(value) = price {
            self.price(value)?;
        }
        if let Some(value) = size {
            self.quantity(value, true, false)?;
        }
        Ok(())
    }
}
