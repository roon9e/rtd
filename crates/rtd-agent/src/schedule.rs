//! Minimal scheduling helpers for host scripts.
//!
//! `rtd-agent` is a capability layer: it does not run jobs itself. A host drives
//! one-shot or interval jobs from the update subscription
//! ([`crate::runtime::Handle::subscribe`]). [`Due`] decides when a job is due
//! from a Unix-seconds clock, so the host loop stays trivial and testable:
//!
//! ```ignore
//! let mut due = Due::every(3600, now + 3600);
//! while let Ok(update) = receiver.recv().await {
//!     if due.is_due(now_unix()) {
//!         // fire the job once for this period
//!     }
//! }
//! ```

/// A one-shot or interval due-time calculator over a Unix-seconds clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Due {
    /// The next fire time (Unix seconds).
    next: i64,
    /// The period in seconds; `0` for a one-shot.
    period: i64,
}

impl Due {
    /// A job that fires once at `at`.
    #[must_use]
    pub fn once(at: i64) -> Self {
        Self {
            next: at,
            period: 0,
        }
    }

    /// A job that first fires at `first`, then every `period_secs` (at least 1).
    #[must_use]
    pub fn every(period_secs: i64, first: i64) -> Self {
        Self {
            next: first,
            period: period_secs.max(1),
        }
    }

    /// Reports whether `now` has reached the next fire time, advancing the
    /// schedule. An interval job's next time is `now + period`; a one-shot never
    /// fires again.
    pub fn is_due(&mut self, now: i64) -> bool {
        if now < self.next {
            return false;
        }
        self.next = if self.period > 0 {
            now + self.period
        } else {
            i64::MAX
        };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Due;

    #[test]
    fn a_one_shot_fires_exactly_once() {
        let mut due = Due::once(100);
        assert!(!due.is_due(99));
        assert!(due.is_due(100));
        assert!(!due.is_due(101));
        assert!(!due.is_due(i64::MAX - 1));
    }

    #[test]
    fn an_interval_fires_once_per_period() {
        let mut due = Due::every(10, 0);
        assert!(due.is_due(0));
        assert!(!due.is_due(5));
        assert!(due.is_due(12));
        assert!(!due.is_due(15));
        assert!(due.is_due(22));
    }

    #[test]
    fn a_zero_period_is_clamped_to_one() {
        let mut due = Due::every(0, 0);
        assert!(due.is_due(1));
        assert!(!due.is_due(1));
        assert!(due.is_due(2));
    }
}
