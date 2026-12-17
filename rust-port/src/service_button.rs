//! Local-only commissioning/reset gesture model; no GPIO or flash writes.
//! Call from a debounced physical service input only. A held or failed input
//! at startup cannot authorize a reset. A timer never executes an action on
//! its own. The user must release the first hold, then confirm with a new tap.
#![allow(dead_code)]

const UNPAIR_MIN_MS: u64 = 5_000;
const ERASE_MIN_MS: u64 = 12_000;
const HOLD_MAX_MS: u64 = 20_000;
const CONFIRM_WINDOW_MS: u64 = 8_000;
const TAP_MIN_MS: u64 = 80;
const TAP_MAX_MS: u64 = 1_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Operation {
    UnpairKeepLabel,
    EraseAndReprovision,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Notice {
    None,
    Confirm(Operation),
    Commit(Operation),
    Cancelled,
}

#[derive(Clone, Copy, Debug, Default)]
enum Phase {
    #[default]
    NeedRelease,
    Ready,
    Holding(u64),
    AwaitTap { operation: Operation, until: u64 },
    Tapping { operation: Operation, since: u64, until: u64 },
}

#[derive(Default)]
pub struct ServiceButton {
    phase: Phase,
    last_update: u64,
}

impl ServiceButton {
    pub fn sample(&mut self, now: u64, pressed: bool) -> Notice {
        if now < self.last_update {
            self.phase = Phase::NeedRelease;
            self.last_update = now;
            return Notice::Cancelled;
        }
        self.last_update = now;
        use Phase::*;
        let (next, notice) = match self.phase {
            NeedRelease if !pressed => (Ready, Notice::None),
            NeedRelease => (NeedRelease, Notice::None),
            Ready if pressed => (Holding(now), Notice::None),
            Ready => (Ready, Notice::None),
            Holding(since) if now - since > HOLD_MAX_MS => (NeedRelease, Notice::Cancelled),
            Holding(since) if pressed => (Holding(since), Notice::None),
            Holding(since) => {
                let elapsed = now - since;
                let operation = if elapsed >= ERASE_MIN_MS {
                    Some(Operation::EraseAndReprovision)
                } else if elapsed >= UNPAIR_MIN_MS {
                    Some(Operation::UnpairKeepLabel)
                } else {
                    None
                };
                match operation {
                    Some(operation) => (
                        AwaitTap { operation, until: now.saturating_add(CONFIRM_WINDOW_MS) },
                        Notice::Confirm(operation),
                    ),
                    None => (Ready, Notice::None),
                }
            }
            AwaitTap { until, .. } | Tapping { until, .. } if now >= until => {
                (NeedRelease, Notice::Cancelled)
            }
            AwaitTap { operation, until } if pressed => {
                (Tapping { operation, since: now, until }, Notice::None)
            }
            AwaitTap { operation, until } => (AwaitTap { operation, until }, Notice::None),
            Tapping { since, .. } if now - since > TAP_MAX_MS => {
                (NeedRelease, Notice::Cancelled)
            }
            Tapping { operation, since, .. } if !pressed => {
                if now - since >= TAP_MIN_MS {
                    (NeedRelease, Notice::Commit(operation))
                } else {
                    (Ready, Notice::Cancelled)
                }
            }
            Tapping { operation, since, until } => (
                Tapping { operation, since, until }, Notice::None,
            ),
        };
        self.phase = next;
        notice
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn confirm_for(held: u64, operation: Operation) {
        let mut button = ServiceButton::default();
        button.sample(0, false);
        button.sample(10, true);
        assert_eq!(button.sample(10 + held, true), Notice::None);
        assert_eq!(button.sample(11 + held, false), Notice::Confirm(operation));
        assert_eq!(button.sample(500 + held, true), Notice::None);
        assert_eq!(button.sample(700 + held, false), Notice::Commit(operation));
        assert_eq!(button.sample(900 + held, false), Notice::None);
    }

    #[test]
    fn locally_confirmed_operations_are_distinct() {
        confirm_for(6000, Operation::UnpairKeepLabel);
        confirm_for(13_000, Operation::EraseAndReprovision);
    }

    #[test]
    fn boot_held_or_stuck_never_authorizes_anything() {
        let mut button = ServiceButton::default();
        assert_eq!(button.sample(0, true), Notice::None);
        assert_eq!(button.sample(30_000, true), Notice::None);
        assert_eq!(button.sample(31_000, false), Notice::None);
        button.sample(32_000, true);
        assert_eq!(button.sample(53_000, true), Notice::Cancelled);
        assert_eq!(button.sample(54_000, false), Notice::None);
    }

    #[test]
    fn no_reset_without_second_physical_confirmation() {
        let mut button = ServiceButton::default();
        button.sample(0, false);
        button.sample(100, true);
        assert_eq!(button.sample(13_100, false), Notice::Confirm(Operation::EraseAndReprovision));
        assert_eq!(button.sample(21_100, false), Notice::Cancelled);
        assert_eq!(button.sample(21_200, true), Notice::None);
        assert_eq!(button.sample(21_300, false), Notice::None);
    }
}
