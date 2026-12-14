use crate::Market;

/// Native control and envelope family, independent of the data codec.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Subscription {
    /// Binance raw or combined streams, URL or SUBSCRIBE.
    Stream,
    /// Bybit op and topic strings.
    Topic,
    /// Bitget op and product, topic and symbol arguments.
    Product,
    /// OKX op and channel arguments.
    Channel,
    /// Gate channel and event with positional payload.
    Event,
}

/// None means no bound established here. Callers must also apply local caps.
#[derive(Clone, Copy, Debug, Default)]
pub struct Limits {
    pub subscriptions: Option<usize>,
    pub batch: Option<usize>,
    pub request_bytes: Option<usize>,
    pub argument_chars: Option<usize>,
}

impl Subscription {
    pub fn limits(self, market: Market) -> Limits {
        let mut limits = Limits::default();
        match self {
            Self::Stream => limits.subscriptions = Some(1024),
            Self::Topic => {
                limits.argument_chars = Some(21000);
                if market == Market::Spot {
                    limits.batch = Some(10);
                }
            }
            Self::Product => limits.subscriptions = Some(1000),
            Self::Channel => limits.request_bytes = Some(64 * 1024),
            Self::Event => {}
        }
        limits
    }
}
