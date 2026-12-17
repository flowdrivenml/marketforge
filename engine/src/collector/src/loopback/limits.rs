//! Per-attempt processing limits, independent of verification storage and C07.
use super::{Retirement, live_trades::InputPolicy, variable};
use std::{io, time::Duration};
use tokio::{sync::oneshot, time::Instant};

/// Limits on one v2 acquisition. All fields must be positive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AcquisitionLimits {
    /// Monotonic time from setup through acquisition. Writer drain can take longer.
    pub duration: Duration,
    /// Complete inbound messages, including controls and excluding Close.
    pub messages: usize,
    /// Cumulative payload bytes for those messages, excluding framing.
    pub bytes: usize,
}

/// Which operational limit stopped acquisition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Limit {
    Deadline,
    Messages,
    Bytes,
    MessagesAndBytes,
}

/// Whole inputs charged before interpretation. These can include rejected
/// trades, replies, controls, early observations and suppressed duplicates.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Usage {
    pub messages: usize,
    pub bytes: usize,
    /// Size of the first payload too large to fit. Neither total includes it.
    pub refused_bytes: Option<usize>,
}

pub(super) struct Budget {
    pub limits: AcquisitionLimits,
    pub deadline: Instant,
    pub usage: Usage,
    pub hit: Option<Limit>,
}

// The same static choice controls C04 and the collector's startup checks.
pub(super) trait Control: InputPolicy {
    fn budget(&self) -> Option<&Budget>;
}

impl Control for () {
    fn budget(&self) -> Option<&Budget> {
        None
    }
}

impl Control for Budget {
    fn budget(&self) -> Option<&Budget> {
        Some(self)
    }
}

impl Budget {
    pub fn new(limits: AcquisitionLimits) -> io::Result<Self> {
        let deadline = Instant::now()
            .checked_add(limits.duration)
            .filter(|_| !limits.duration.is_zero() && limits.messages != 0 && limits.bytes != 0)
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "invalid acquisition limits")
            })?;
        Ok(Self {
            limits,
            deadline,
            usage: Usage::default(),
            hit: None,
        })
    }

    fn retire(&mut self, hit: Limit) -> bool {
        self.hit = Some(hit);
        false
    }
}

impl InputPolicy for Budget {
    fn active(&mut self) -> bool {
        if Instant::now() >= self.deadline {
            return self.retire(Limit::Deadline);
        }
        true
    }

    fn before_receive(&mut self) -> bool {
        // Reaching a bound is terminal only after the last input succeeded.
        match (
            self.usage.messages == self.limits.messages,
            self.usage.bytes == self.limits.bytes,
        ) {
            (true, true) => self.retire(Limit::MessagesAndBytes),
            (true, false) => self.retire(Limit::Messages),
            (false, true) => self.retire(Limit::Bytes),
            (false, false) => self.active(),
        }
    }

    fn charge(&mut self, bytes: usize) -> bool {
        if !self.before_receive() {
            return false;
        }
        // Check both additions before changing either counter, even at usize::MAX.
        if bytes > self.limits.bytes - self.usage.bytes {
            self.usage.refused_bytes = Some(bytes);
            return self.retire(Limit::Bytes);
        }
        self.usage.messages += 1;
        self.usage.bytes += bytes;
        true
    }
}

/// Interrupt pending startup and I/O. Ready input also checks the very
/// same deadline synchronously, including multiple messages in one poll.
pub(super) async fn until(stop: oneshot::Receiver<()>, deadline: Instant) -> Retirement {
    tokio::select! {
        biased;
        reason = variable::retirement(stop) => reason,
        _ = tokio::time::sleep_until(deadline) => Retirement::Limit(Limit::Deadline),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn whole_message_charges_and_deadline_equality() {
        let limits = AcquisitionLimits {
            duration: Duration::from_secs(1),
            messages: usize::MAX,
            bytes: usize::MAX,
        };
        let mut budget = Budget::new(limits).unwrap();
        assert!(budget.charge(0));
        assert!(budget.charge(1));
        assert!(!budget.charge(usize::MAX));
        assert_eq!(budget.hit, Some(Limit::Bytes));
        assert_eq!(
            budget.usage,
            Usage {
                messages: 2,
                bytes: 1,
                refused_bytes: Some(usize::MAX),
            }
        );

        let mut budget = Budget::new(limits).unwrap();
        assert!(budget.charge(usize::MAX));
        assert!(budget.active());
        assert!(!budget.before_receive());
        assert_eq!(budget.hit, Some(Limit::Bytes));
        assert_eq!(budget.usage.refused_bytes, None);

        let mut budget = Budget::new(limits).unwrap();
        tokio::time::advance(limits.duration).await;
        assert!(!budget.charge(1));
        assert_eq!(budget.hit, Some(Limit::Deadline));
        assert_eq!(budget.usage, Usage::default());
    }
}
