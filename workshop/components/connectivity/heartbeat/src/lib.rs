//! Poll-driven application liveness. Times are monotonic offsets from a
//! connection-specific origin. Replace this state when replacing the socket.
use std::{borrow::Cow, marker::PhantomData, time::Duration};

use marketforge_exchanges::HeartbeatRule;
use marketforge_sdk::{Transmission, heartbeat::Heartbeat};
use serde_json::Value;

/// Pass an already inspected control, or activity from a validated native
/// message (including SBE). Never count transport Ping/Pong as activity.
#[derive(Clone, Copy, Debug)]
pub enum Input<'a> {
    Text(&'a str),
    Json(&'a Value),
    Activity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum Error {
    #[error("incompatible endpoint or invalid timing")]
    Configuration,
    #[error("monotonic timer overflow or regression")]
    Clock,
    #[error("heartbeat dispatch deadline elapsed before issuing a request")]
    Missed,
    #[error("heartbeat transmission failed: {0:?}")]
    Send(Transmission),
    #[error("heartbeat response deadline elapsed")]
    Timeout,
    #[error("no heartbeat write is pending")]
    UnexpectedCompletion,
}

/// Server WebSocket Ping is answered by the transport. This policy has no
/// storage, timer registration or parsing work.
#[derive(Debug)]
pub struct Disabled(());

impl Disabled {
    pub fn new(rule: HeartbeatRule) -> Result<Self, Error> {
        rule.allows_disabled()
            .then_some(Self(()))
            .ok_or(Error::Configuration)
    }
}

impl Heartbeat for Disabled {
    type Time = Duration;
    type Request = Cow<'static, str>;
    type Input<'a> = Input<'a>;
    type Error = Error;

    fn deadline(&self) -> Option<Duration> {
        None
    }

    fn poll(&mut self, _: Duration, _: u64) -> Result<Option<Self::Request>, Error> {
        Ok(None)
    }

    fn sent(&mut self, _: Duration, _: Result<(), Transmission>) -> Result<(), Error> {
        Err(Error::UnexpectedCompletion)
    }

    fn observe(&mut self, _: Duration, _: Input<'_>) -> Result<bool, Error> {
        Ok(false)
    }
}

/// Terminal checks for a peer Close. A scheduled probe becomes unnecessary
/// when Close arrives before its send window ends. In-flight obligations
/// remain in force until the automatic reply completes.
pub trait CloseDeadline {
    fn scheduled_expiry(&self) -> Option<Duration>;
    fn check_close(&mut self, now: Duration) -> Result<(), Error>;
}

impl CloseDeadline for Disabled {
    fn scheduled_expiry(&self) -> Option<Duration> {
        None
    }

    fn check_close(&mut self, _: Duration) -> Result<(), Error> {
        Ok(())
    }
}

impl<P: Policy> CloseDeadline for Active<P> {
    fn scheduled_expiry(&self) -> Option<Duration> {
        matches!(self.phase, Phase::Scheduled).then_some(self.expires)
    }

    fn check_close(&mut self, now: Duration) -> Result<(), Error> {
        self.advance(now)
    }
}

pub trait Policy {
    const RULE: HeartbeatRule;
    const IDLE: bool = false;

    fn valid(interval: Duration, timeout: Duration) -> bool;
    fn request(unix_seconds: u64) -> Cow<'static, str>;
    fn matches(input: Input<'_>) -> bool;
}

pub struct Bybit;
pub struct Bitget;
pub struct Okx;
pub struct Gate<const FUTURES: bool>;
pub type GateSpot = Gate<false>;
pub type GateFutures = Gate<true>;

impl Policy for Bybit {
    const RULE: HeartbeatRule = HeartbeatRule::Bybit;

    fn valid(interval: Duration, _: Duration) -> bool {
        interval == Duration::from_secs(20)
    }

    fn request(_: u64) -> Cow<'static, str> {
        Cow::Borrowed(r#"{"op":"ping"}"#)
    }

    fn matches(input: Input<'_>) -> bool {
        let Input::Json(v) = input else { return false };
        // Public spot and linear/inverse use op=ping, unlike options and private channels.
        v.get("op").and_then(Value::as_str) == Some("ping")
            && v.get("ret_msg").and_then(Value::as_str) == Some("pong")
            && v.get("success").and_then(Value::as_bool) == Some(true)
            && v.get("req_id").is_none_or(|id| id == "")
    }
}

impl Policy for Bitget {
    const RULE: HeartbeatRule = HeartbeatRule::Bitget;

    fn valid(interval: Duration, _: Duration) -> bool {
        interval == Duration::from_secs(30)
    }

    fn request(_: u64) -> Cow<'static, str> {
        Cow::Borrowed("ping")
    }

    fn matches(input: Input<'_>) -> bool {
        matches!(input, Input::Text("pong"))
    }
}

impl Policy for Okx {
    const RULE: HeartbeatRule = HeartbeatRule::Okx;
    const IDLE: bool = true;

    fn valid(interval: Duration, timeout: Duration) -> bool {
        interval < Duration::from_secs(30) && timeout == interval
    }

    fn request(_: u64) -> Cow<'static, str> {
        Bitget::request(0)
    }

    fn matches(input: Input<'_>) -> bool {
        Bitget::matches(input)
    }
}

impl<const FUTURES: bool> Policy for Gate<FUTURES> {
    const RULE: HeartbeatRule = if FUTURES {
        HeartbeatRule::GateFutures
    } else {
        HeartbeatRule::GateSpot
    };

    fn valid(_: Duration, _: Duration) -> bool {
        true
    }

    fn request(unix_seconds: u64) -> Cow<'static, str> {
        let channel = if FUTURES { "futures.ping" } else { "spot.ping" };
        Cow::Owned(format!(
            r#"{{"time":{unix_seconds},"channel":"{channel}"}}"#
        ))
    }

    fn matches(input: Input<'_>) -> bool {
        let Input::Json(v) = input else { return false };
        let expected = if FUTURES { "futures.pong" } else { "spot.pong" };
        v.get("channel").and_then(Value::as_str) == Some(expected)
            && v.get("time").and_then(Value::as_u64).is_some()
            && v.get("error").is_none_or(Value::is_null)
            && v.get("event").is_none_or(|event| event == "")
    }
}

#[derive(Clone, Copy, Debug)]
enum Phase {
    Scheduled,
    Writing,
    Waiting,
    Failed(Error),
}

/// Exactly one outstanding probe. The response budget starts at the due
/// instant and includes dispatch and socket backpressure.
pub struct Active<P> {
    interval: Duration,
    timeout: Duration,
    last: Duration,
    due: Duration,
    expires: Duration,
    phase: Phase,
    policy: PhantomData<P>,
}

impl<P: Policy> Active<P> {
    pub fn new(
        rule: HeartbeatRule,
        start: Duration,
        interval: Duration,
        timeout: Duration,
    ) -> Result<Self, Error> {
        if P::RULE != rule
            || interval.is_zero()
            || timeout.is_zero()
            || timeout > interval
            || !P::valid(interval, timeout)
        {
            return Err(Error::Configuration);
        }
        let due = start.checked_add(interval).ok_or(Error::Clock)?;
        let expires = due.checked_add(timeout).ok_or(Error::Clock)?;
        Ok(Self {
            interval,
            timeout,
            last: start,
            due,
            expires,
            phase: Phase::Scheduled,
            policy: PhantomData,
        })
    }

    fn fail<T>(&mut self, error: Error) -> Result<T, Error> {
        self.phase = Phase::Failed(error);
        Err(error)
    }

    fn advance(&mut self, now: Duration) -> Result<(), Error> {
        if let Phase::Failed(error) = self.phase {
            return Err(error);
        }
        if now < self.last {
            return self.fail(Error::Clock);
        }
        self.last = now;
        if now >= self.expires {
            return self.fail(match self.phase {
                Phase::Scheduled => Error::Missed,
                Phase::Writing => Error::Send(Transmission::Uncertain),
                Phase::Waiting => Error::Timeout,
                Phase::Failed(error) => error,
            });
        }
        Ok(())
    }

    fn schedule(&mut self, anchor: Duration) -> Result<(), Error> {
        let Some(due) = anchor.checked_add(self.interval) else {
            return self.fail(Error::Clock);
        };
        let Some(expires) = due.checked_add(self.timeout) else {
            return self.fail(Error::Clock);
        };
        self.due = due;
        self.expires = expires;
        self.phase = Phase::Scheduled;
        Ok(())
    }
}

impl<P: Policy> Heartbeat for Active<P> {
    type Time = Duration;
    type Request = Cow<'static, str>;
    type Input<'a> = Input<'a>;
    type Error = Error;

    fn deadline(&self) -> Option<Duration> {
        match self.phase {
            Phase::Scheduled => Some(self.due),
            Phase::Writing | Phase::Waiting => Some(self.expires),
            Phase::Failed(_) => None,
        }
    }

    fn poll(&mut self, now: Duration, unix_seconds: u64) -> Result<Option<Self::Request>, Error> {
        self.advance(now)?;
        if matches!(self.phase, Phase::Scheduled) && now >= self.due {
            self.phase = Phase::Writing;
            return Ok(Some(P::request(unix_seconds)));
        }
        Ok(None)
    }

    fn sent(&mut self, now: Duration, outcome: Result<(), Transmission>) -> Result<(), Error> {
        self.advance(now)?;
        if !matches!(self.phase, Phase::Writing) {
            return Err(Error::UnexpectedCompletion);
        }
        if let Err(outcome) = outcome {
            return self.fail(Error::Send(outcome));
        }
        self.phase = Phase::Waiting;
        Ok(())
    }

    fn observe(&mut self, now: Duration, input: Input<'_>) -> Result<bool, Error> {
        self.advance(now)?;
        if matches!(self.phase, Phase::Waiting) && P::matches(input) {
            self.schedule(if P::IDLE { now } else { self.due })?;
            return Ok(true);
        }
        if P::IDLE
            && matches!(self.phase, Phase::Scheduled)
            && now < self.due
            && matches!(input, Input::Activity)
        {
            self.schedule(now)?;
        }
        Ok(false)
    }
}
