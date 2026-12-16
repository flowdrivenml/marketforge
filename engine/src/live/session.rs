// Shared connection clocks, deadline-aware writes and static heartbeat selection.
use super::{Error, Result};
use marketforge_exchanges::HeartbeatRule;
use marketforge_heartbeat::{self as hb, Active, Disabled, Input};
use marketforge_sdk::{
    Transmission, heartbeat::Heartbeat, subscription::Acknowledgments, websocket::SendError,
};
use marketforge_subscription::{self as sub, Plan, State, Venue};
use marketforge_websocket::{self as ws, Connection, Message};
use std::{
    borrow::Cow,
    future::pending,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    sync::watch,
    time::{Instant, sleep_until},
};

pub(crate) type ActiveGeneration = Option<watch::Receiver<u64>>;

pub trait Profile: Venue {
    const TIMING: Option<(Duration, Duration)> = None;
    type Heart: hb::CloseDeadline
        + for<'a> Heartbeat<
            Time = Duration,
            Request = Cow<'static, str>,
            Input<'a> = Input<'a>,
            Error = hb::Error,
        >;
    fn heartbeat(rule: HeartbeatRule) -> Result<Self::Heart>;
}
macro_rules! active {
    ($venue:ident,$interval:literal,$budget:literal) => {
        impl Profile for sub::$venue {
            type Heart = Active<hb::$venue>;
            const TIMING: Option<(Duration, Duration)> =
                Some((Duration::from_secs($interval), Duration::from_secs($budget)));
            fn heartbeat(rule: HeartbeatRule) -> Result<Self::Heart> {
                let (interval, budget) = Self::TIMING.ok_or(Error::Configuration)?;
                Ok(Active::new(rule, Duration::ZERO, interval, budget)?)
            }
        }
    };
}
active!(Bybit, 20, 5);
active!(Bitget, 30, 5);
active!(Okx, 15, 15);

macro_rules! passive {
    ($venue:ident) => {
        impl Profile for sub::$venue {
            type Heart = Disabled;
            fn heartbeat(rule: HeartbeatRule) -> Result<Self::Heart> {
                Ok(Disabled::new(rule)?)
            }
        }
    };
}
passive!(Binance);
passive!(GateIo);

pub(crate) fn wall() -> Result<Duration> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Clock)
}

pub(crate) fn current(active: &ActiveGeneration, generation: u64) -> Result<()> {
    if active
        .as_ref()
        .is_some_and(|rx| !matches!(rx.has_changed(), Ok(false)) || *rx.borrow() != generation)
    {
        return Err(Error::Retired);
    }
    Ok(())
}

pub(crate) async fn retired(active: &mut ActiveGeneration) {
    match active {
        Some(rx) => {
            let _ = rx.changed().await;
        }
        None => pending().await,
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Deadlines {
    pub(crate) origin: Instant,
    pub(crate) ack: Option<Duration>,
    pub(crate) heartbeat: Option<Duration>,
}
impl Deadlines {
    pub(crate) async fn wake(self) {
        if let Some(d) = self.ack.into_iter().chain(self.heartbeat).min() {
            if let Some(at) = self.origin.checked_add(d) {
                sleep_until(at).await;
            }
        } else {
            pending().await
        }
    }

    // Dropping a polled B01 send releases the socket. Neither a due probe nor
    // an expired acknowledgment can restart the other's budget.
    pub(crate) async fn send(
        self,
        active: &mut ActiveGeneration,
        write: impl Future<Output = std::result::Result<(), SendError<ws::Error>>>,
    ) -> Result<()> {
        let mut outcome = Transmission::NotSent;
        let retired = tokio::select! {
            biased;
            _=retired(active)=>true,
            _=self.wake()=>false,
            sent=async { outcome=Transmission::Uncertain; write.await }=>return sent.map_err(Error::Send),
        };
        let now = self.origin.elapsed();
        Err(Error::Interrupted {
            outcome,
            ack: self.ack.is_some_and(|d| now >= d),
            heartbeat: self.heartbeat.is_some_and(|d| now >= d),
            retired,
        })
    }
}

pub(crate) fn delivery(result: &Result<()>) -> std::result::Result<(), Transmission> {
    match result {
        Ok(()) => Ok(()),
        Err(Error::Send(error)) => Err(error.outcome),
        Err(Error::Interrupted { outcome, .. }) => Err(*outcome),
        Err(_) => Err(Transmission::Uncertain),
    }
}

#[cfg(test)]
thread_local! {
    pub static ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) struct Protocol<V: Profile, const N: usize> {
    pub(crate) plan: Plan<V, N>,
    pub(crate) heart: V::Heart,
    pub(crate) origin: Instant,
}

impl<V: Profile, const N: usize> Protocol<V, N> {
    pub(crate) fn timers(&self) -> Deadlines {
        Deadlines {
            origin: self.origin,
            ack: self.plan.deadline(),
            heartbeat: self.heart.deadline(),
        }
    }

    // Consume a valid but pre-dispatch response without touching liveness.
    pub(crate) fn control(
        &mut self,
        now: Duration,
        input: Input<'_>,
        earlier: bool,
    ) -> Result<bool> {
        use hb::Policy;
        use marketforge_exchanges::Exchange;
        if earlier {
            return Ok(match V::EXCHANGE {
                Exchange::Okx => hb::Okx::matches(input),
                Exchange::Bitget => hb::Bitget::matches(input),
                Exchange::Bybit => hb::Bybit::matches(input),
                _ => false,
            });
        }
        Ok(self.heart.observe(now, input)?)
    }

    pub(crate) fn check_ack(&mut self, now: Duration) -> Result<()> {
        if self.plan.deadline().is_some_and(|d| now >= d) {
            self.plan.expire(now);
            if let Some(i) = (0..N).find(|i| self.plan.state(*i) == Some(State::TimedOut)) {
                return Err(Error::Expired(i));
            }
        }
        Ok(())
    }

    pub(crate) async fn due(
        &mut self,
        socket: &mut Connection,
        active: &mut ActiveGeneration,
        earlier: &mut bool,
        mut closed: impl FnMut(),
    ) -> Result<Duration> {
        loop {
            let now = self.origin.elapsed();
            self.check_ack(now)?;
            // Gate uses transport Ping/Pong here. No selected probe has a
            // wall clock field, so the protocol operates entirely on offsets.
            let Some(probe) = self.heart.poll(now, 0)? else {
                return Ok(now);
            };
            *earlier = true;
            socket.mark_input();
            #[cfg(test)]
            ATTEMPTS.set(ATTEMPTS.get() + 1);

            let sent = self
                .timers()
                .send(
                    active,
                    socket.send_observed(Message::text(probe.into_owned()), &mut closed),
                )
                .await;
            let completion = self.heart.sent(self.origin.elapsed(), delivery(&sent));
            sent?;
            completion?;
        }
    }
}
