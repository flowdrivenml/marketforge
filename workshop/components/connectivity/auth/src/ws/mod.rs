//! Single-owner private stream or Testnet Trade login. One outstanding
//! subscription at a time, independently retained channel readiness.
use serde::{Deserialize, Serialize, de};
use std::{fmt, time::Duration};
use tokio::time::Instant;

use super::{Environment, Error, Scope, Service, websocket_url};

// Cargo unifies downstream features. A release-only override can defeat
// max_level_info and let Tungstenite trace signed, unmasked frame bytes.
const _: () = assert!(
    matches!(
        log::STATIC_MAX_LEVEL,
        log::LevelFilter::Off
            | log::LevelFilter::Error
            | log::LevelFilter::Warn
            | log::LevelFilter::Info
    ),
    "private WebSocket sessions require log level Info or lower"
);

mod client;
pub use client::Client;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Channel {
    Orders,
    Executions,
    Positions,
    Balance,
}

impl Channel {
    fn name(self, okx: bool) -> &'static str {
        match (okx, self) {
            (false, Self::Orders) => "order",
            (false, Self::Executions) => "execution",
            (false, Self::Positions) => "position",
            (false, Self::Balance) => "wallet",
            (true, Self::Orders) => "orders",
            (true, Self::Executions) => "fills",
            (true, Self::Positions) => "positions",
            (true, Self::Balance) => "account",
        }
    }

    fn from_name(name: &str, okx: bool) -> Result<Self, Error> {
        [
            Self::Orders,
            Self::Executions,
            Self::Positions,
            Self::Balance,
        ]
        .into_iter()
        .find(|c| c.name(okx) == name)
        .ok_or(Error::Protocol)
    }

    fn args(self) -> Arg<'static> {
        Arg {
            channel: self.name(true),
            instrument: matches!(self, Self::Orders | Self::Positions).then_some("ANY"),
            extra: false,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Event<'a> {
    #[cfg(feature = "orders")]
    Order {
        request: u64,
        report: &'a crate::orders::Report,
    },
    Authenticated,
    Ready(Channel),
    Rejected(Channel),
    Private {
        channel: Channel,
        payload: &'a str,
    },
    Heartbeat,
    Count,
}

impl fmt::Debug for Event<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Private { channel, .. } => f
                .debug_struct("Private")
                .field("channel", channel)
                .finish_non_exhaustive(),
            #[cfg(feature = "orders")]
            Self::Order { .. } => f.write_str("Order"),
            Self::Authenticated => f.write_str("Authenticated"),
            Self::Ready(c) => f.debug_tuple("Ready").field(c).finish(),
            Self::Rejected(c) => f.debug_tuple("Rejected").field(c).finish(),
            Self::Heartbeat => f.write_str("Heartbeat"),
            Self::Count => f.write_str("Count"),
        }
    }
}

// An OKX subscription confirmation must echo exactly the argument we sent.
// Pushes can carry additional metadata. Remember its presence without copying
// or interpreting it, and keep the original private payload intact.
#[derive(Serialize, PartialEq)]
struct Arg<'a> {
    channel: &'a str,
    #[serde(rename = "instType", skip_serializing_if = "Option::is_none")]
    instrument: Option<&'a str>,
    #[serde(skip)]
    extra: bool,
}

impl<'de: 'a, 'a> Deserialize<'de> for Arg<'a> {
    fn deserialize<D: de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(field_identifier, rename_all = "camelCase")]
        enum Field {
            Channel,
            InstType,
            #[serde(other)]
            Other,
        }

        struct Fields;
        impl<'de> de::Visitor<'de> for Fields {
            type Value = Arg<'de>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an OKX channel argument")
            }

            fn visit_map<M: de::MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut channel = None;
                let mut instrument = None;
                let mut extra = false;
                while let Some(key) = map.next_key::<Field>()? {
                    match key {
                        Field::Channel if channel.is_none() => channel = Some(map.next_value()?),
                        Field::InstType if instrument.is_none() => {
                            // A null selector is still present in an acknowledgment.
                            let value = map.next_value::<Option<&str>>()?;
                            extra |= value.is_none();
                            instrument = Some(value);
                        }
                        Field::Channel => return Err(de::Error::duplicate_field("channel")),
                        Field::InstType => return Err(de::Error::duplicate_field("instType")),
                        Field::Other => {
                            map.next_value::<de::IgnoredAny>()?;
                            extra = true;
                        }
                    }
                }
                Ok(Arg {
                    channel: channel.ok_or_else(|| de::Error::missing_field("channel"))?,
                    instrument: instrument.flatten(),
                    extra,
                })
            }
        }
        deserializer.deserialize_map(Fields)
    }
}

// Only omission denotes an absent status or correlation field. A JSON
// null must not turn a malformed control into an anonymous success.
fn supplied<'de, D: de::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[derive(Default)]
struct NonNullData;

impl<'de> Deserialize<'de> for NonNullData {
    fn deserialize<D: de::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Option::<de::IgnoredAny>::deserialize(d)?
            .map(|_| Self)
            .ok_or_else(|| de::Error::custom("null data"))
    }
}

#[derive(Deserialize)]
struct Envelope<'a, Data> {
    #[serde(default, deserialize_with = "supplied")]
    op: Option<&'a str>,
    #[serde(default, deserialize_with = "supplied")]
    event: Option<&'a str>,
    #[serde(default, deserialize_with = "supplied")]
    success: Option<bool>,
    #[serde(rename = "retCode")]
    #[serde(default, deserialize_with = "supplied")]
    ret_code: Option<i64>,
    #[serde(default, deserialize_with = "supplied")]
    code: Option<&'a str>,
    #[serde(default, deserialize_with = "supplied")]
    req_id: Option<&'a str>,
    #[serde(rename = "reqId")]
    #[serde(default, deserialize_with = "supplied")]
    trade_id: Option<&'a str>,
    #[serde(default, deserialize_with = "supplied")]
    id: Option<&'a str>,
    #[serde(default, deserialize_with = "supplied")]
    topic: Option<&'a str>,
    #[serde(default, deserialize_with = "supplied")]
    channel: Option<&'a str>,
    #[serde(borrow)]
    #[serde(default, deserialize_with = "supplied")]
    arg: Option<Arg<'a>>,
    #[serde(default, deserialize_with = "supplied")]
    #[serde(bound(deserialize = "Data: Deserialize<'de>"))]
    data: Option<Data>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Phase {
    Offline,
    Login,
    Authenticated,
}

/// A deterministic protocol state machine for transport adapters. Use the
/// owning client for credentialed connections. Scripted replies establish
/// only local protocol behavior.
pub struct Session<'a> {
    scope: Scope<'a>,
    service: Service,
    generation: u64,
    phase: Phase,
    ready: [bool; 4],
    request: u64,
    pending: Option<Channel>,
    deadline: Option<Instant>,
    ping_due: Instant,
    pong_due: Option<Instant>,
}

const ACK: Duration = Duration::from_secs(5);
const HEARTBEAT: Duration = Duration::from_secs(20);

impl<'a> Session<'a> {
    pub fn new(scope: Scope<'a>) -> Self {
        Self {
            scope,
            service: Service::Private,
            generation: 0,
            phase: Phase::Offline,
            ready: [false; 4],
            request: 0,
            pending: None,
            deadline: None,
            ping_due: Instant::now(),
            pong_due: None,
        }
    }

    pub fn scope(&self) -> Scope<'a> {
        self.scope
    }
    pub fn generation(&self) -> u64 {
        self.generation
    }
    fn okx(&self) -> bool {
        match self.scope.environment {
            Environment::BybitDemo | Environment::BybitTestnet => false,
            Environment::OkxDemo => true,
        }
    }

    pub fn disconnect(&mut self) {
        self.phase = Phase::Offline;
        self.ready.fill(false);
        self.pending = None;
        self.deadline = None;
        self.pong_due = None;
    }

    pub fn begin_login(&mut self) -> Result<u64, Error> {
        websocket_url(self.scope.environment, self.service)?;
        if self.phase != Phase::Offline {
            return Err(Error::Pending);
        }
        self.generation = self.generation.checked_add(1).ok_or(Error::Generation)?;
        self.phase = Phase::Login;
        self.request = 0;
        self.deadline = Some(Instant::now() + ACK);
        self.ping_due = Instant::now() + HEARTBEAT;
        Ok(self.generation)
    }

    fn expired(&self) -> bool {
        let now = Instant::now();
        self.deadline.is_some_and(|d| now >= d)
            || now >= self.pong_due.unwrap_or(self.ping_due + ACK)
    }

    fn check(&mut self, generation: u64) -> Result<(), Error> {
        if self.generation != generation {
            return Err(Error::Generation);
        }
        if self.phase == Phase::Offline {
            return Err(Error::Disconnected);
        }
        if self.expired() {
            self.disconnect();
            return Err(Error::Timeout);
        }
        Ok(())
    }

    /// Next wake-up for a ping, outstanding pong or protocol acknowledgment.
    pub fn deadline(&self) -> Option<Instant> {
        let ping = self.pong_due.unwrap_or(self.ping_due);
        (self.phase != Phase::Offline).then(|| self.deadline.map_or(ping, |ack| ack.min(ping)))
    }

    /// Claim one due ping. Send it immediately and disconnect on interrupted
    /// or failed transmission. Late polling never shifts the scheduled window.
    pub fn heartbeat(&mut self, generation: u64) -> Result<Option<&'static str>, Error> {
        self.check(generation)?;
        if self.pong_due.is_some() || Instant::now() < self.ping_due {
            return Ok(None);
        }
        self.pong_due = Some(self.ping_due + ACK);
        self.ping_due += HEARTBEAT;
        Ok(Some(if self.okx() {
            "ping"
        } else {
            r#"{"op":"ping"}"#
        }))
    }

    pub fn ready(&self, channel: Channel) -> bool {
        self.phase == Phase::Authenticated && !self.expired() && self.ready[channel as usize]
    }

    pub fn begin_subscription(&mut self, generation: u64, channel: Channel) -> Result<u64, Error> {
        self.check(generation)?;
        if self.service == Service::Trade {
            return Err(Error::Unsupported);
        }
        if self.phase != Phase::Authenticated || self.pending.is_some() || self.ready(channel) {
            return Err(Error::Pending);
        }
        // Count login and every request, including rejected requests. A
        // lifetime cap conservatively enforces the OKX hourly ceiling.
        if self.request >= 479 {
            return Err(Error::Quota);
        }
        self.request += 1;
        self.pending = Some(channel);
        self.deadline = Some(Instant::now() + ACK);
        Ok(self.request)
    }

    pub fn accept<'b>(&mut self, generation: u64, payload: &'b str) -> Result<Event<'b>, Error> {
        self.accept_received(generation, payload, false, false)
    }

    fn accept_received<'b>(
        &mut self,
        generation: u64,
        payload: &'b str,
        before_ack: bool,
        before_ping: bool,
    ) -> Result<Event<'b>, Error> {
        self.check(generation)?;
        let result = self.classify(payload, before_ack, before_ping);
        if result.is_err() {
            self.disconnect();
        }
        result
    }

    fn classify<'b>(
        &mut self,
        payload: &'b str,
        before_ack: bool,
        before_ping: bool,
    ) -> Result<Event<'b>, Error> {
        let okx = self.okx();
        if okx && payload == "pong" {
            return self.pong(before_ping);
        }
        // Derived struct deserialization also accepts positional arrays.
        if !payload.trim_start().starts_with('{') {
            return Err(Error::Protocol);
        }
        if self.service == Service::Trade {
            // Trade pong may include exactly one string timestamp. Private
            // push bodies remain borrowed and opaque to this classifier.
            let frame: Envelope<'_, [&str; 1]> =
                serde_json::from_str(payload).map_err(|_| Error::Protocol)?;
            if let Some([timestamp]) = frame.data
                && (frame.op != Some("pong")
                    || timestamp.is_empty()
                    || !timestamp.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err(Error::Protocol);
            }
            self.classify_frame(payload, frame, before_ack, before_ping)
        } else {
            let frame: Envelope<'_, NonNullData> =
                serde_json::from_str(payload).map_err(|_| Error::Protocol)?;
            self.classify_frame(payload, frame, before_ack, before_ping)
        }
    }

    fn classify_frame<'b, Data>(
        &mut self,
        payload: &'b str,
        frame: Envelope<'_, Data>,
        before_ack: bool,
        before_ping: bool,
    ) -> Result<Event<'b>, Error> {
        let okx = self.okx();
        let action = if okx { frame.event } else { frame.op };
        if (okx && frame.op.is_some())
            || (action.is_some()
                && (frame.topic.is_some()
                    || (self.service == Service::Private && frame.data.is_some())))
            || (frame.arg.is_some()
                && (!okx || !matches!(action, None | Some("subscribe" | "error"))))
            || (frame.channel.is_some()
                && !(okx
                    && matches!(
                        action,
                        Some("channel-conn-count" | "channel-conn-count-error")
                    )))
            || (!okx && frame.event.is_some())
            || frame.trade_id.is_some()
            || (okx
                && (frame.req_id.is_some() || frame.success.is_some() || frame.ret_code.is_some()))
            || (!okx && action.is_some() && (frame.id.is_some() || frame.code.is_some()))
            || (!okx && self.service == Service::Private && frame.ret_code.is_some())
            || (!okx
                && self.service == Service::Trade
                && (frame.success.is_some() || frame.req_id.is_some()))
        {
            return Err(Error::Protocol);
        }
        if self.phase == Phase::Login {
            if before_ack {
                return Err(Error::Correlation);
            }
            let accepted = match (okx, self.service, action) {
                (true, _, Some("login")) => frame.code == Some("0") && frame.id.is_none(),
                (false, Service::Private, Some("auth")) => {
                    frame.success == Some(true) && frame.req_id.unwrap_or("").is_empty()
                }
                (false, Service::Trade, Some("auth")) => frame.ret_code == Some(0),
                _ => false,
            };
            if !accepted {
                return Err(Error::Rejected);
            }
            self.deadline = None;
            self.phase = Phase::Authenticated;
            return Ok(Event::Authenticated);
        }
        match action {
            Some("pong")
                if !okx
                    && match self.service {
                        Service::Private => {
                            frame.success != Some(false) && frame.req_id.unwrap_or("").is_empty()
                        }
                        Service::Trade => frame.ret_code == Some(0),
                    } =>
            {
                self.pong(before_ping)
            }
            Some("channel-conn-count" | "channel-conn-count-error")
                if okx && (frame.id.is_some() || frame.code.is_some()) =>
            {
                Err(Error::Protocol)
            }
            Some("channel-conn-count") if okx => Ok(Event::Count),
            Some("channel-conn-count-error") if okx => {
                let c = Channel::from_name(frame.channel.ok_or(Error::Protocol)?, true)?;
                self.ready[c as usize] = false;
                Ok(Event::Rejected(c))
            }
            Some("subscribe" | "error") => {
                let c = self.pending.ok_or(Error::Correlation)?;
                let id = if okx { frame.id } else { frame.req_id };
                if before_ack || id != Some(self.request.to_string().as_str()) {
                    return Err(Error::Correlation);
                }
                if action == Some("error")
                    && (frame.code == Some("0") || frame.success == Some(true))
                {
                    return Err(Error::Protocol);
                }
                let accepted = action == Some("subscribe")
                    && if okx {
                        frame.code.is_none_or(|code| code == "0")
                    } else {
                        frame.success == Some(true)
                    };
                if okx && accepted && frame.arg != Some(c.args()) {
                    return Err(Error::Correlation);
                }
                self.pending = None;
                self.deadline = None;
                self.ready[c as usize] = accepted;
                Ok(if accepted {
                    Event::Ready(c)
                } else {
                    Event::Rejected(c)
                })
            }
            None if frame.data.is_some() => {
                // Push metadata is venue-specific. Bybit may supply its own
                // update id, but neither push can carry reply correlation.
                if frame.channel.is_some()
                    || frame.code.is_some()
                    || frame.req_id.is_some()
                    || frame.success.is_some()
                    || frame.ret_code.is_some()
                    || (okx && (frame.id.is_some() || frame.topic.is_some()))
                    || (!okx && frame.arg.is_some())
                {
                    return Err(Error::Protocol);
                }
                let name = if okx {
                    frame.arg.map(|arg| arg.channel)
                } else {
                    frame.topic
                }
                .ok_or(Error::Protocol)?;
                let channel = Channel::from_name(name, okx)?;
                if !self.ready(channel) {
                    return Err(Error::Correlation);
                }
                Ok(Event::Private { channel, payload })
            }
            _ => Err(Error::Protocol),
        }
    }

    fn pong(&mut self, before_ping: bool) -> Result<Event<'static>, Error> {
        if before_ping {
            return Err(Error::Correlation);
        }
        self.pong_due.take().ok_or(Error::Correlation)?;
        Ok(Event::Heartbeat)
    }
}
