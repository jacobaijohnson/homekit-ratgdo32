//! Pure model for Ethernet recovery and stale-session invalidation.
//! The caller owns the W5500, DHCP, mDNS, HAP transport and persistent data.
//! This model does not reboot hardware or save/delete any state.
#![allow(dead_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Link {
    Down,
    AwaitingAddress,
    Address([u8; 4]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryAction {
    Unchanged,
    KeepOffline,
    BindFresh([u8; 4]),
    RestartDhcp,
}

/// A transition always invalidates authorization derived from an older
/// interface epoch. Accessory identity and pairings are unaffected.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Update {
    pub action: RecoveryAction,
    pub invalidate_sessions: bool,
}

pub struct Recovery {
    last: Link,
    retry_at: Option<u64>,
    delay_ms: u64,
    previous_clock: u64,
}

impl Default for Recovery {
    fn default() -> Self {
        Self {
            last: Link::Down,
            retry_at: None,
            delay_ms: 10_000,
            previous_clock: 0,
        }
    }
}

impl Recovery {
    pub fn update(&mut self, now_ms: u64, observed: Link) -> Update {
        let observed = match observed {
            Link::Address([0, 0, 0, 0]) => Link::AwaitingAddress,
            other => other,
        };
        let changed = self.last != observed;
        let time_regressed = now_ms < self.previous_clock;
        let invalidate = changed || time_regressed;
        self.last = observed;
        self.previous_clock = now_ms;
        let action = match observed {
            Link::Down => {
                self.retry_at = None;
                self.delay_ms = 10_000;
                if invalidate { RecoveryAction::KeepOffline } else { RecoveryAction::Unchanged }
            }
            Link::AwaitingAddress => {
                if invalidate || self.retry_at.is_none() {
                    self.delay_ms = 10_000;
                    self.retry_at = Some(now_ms.saturating_add(self.delay_ms));
                    RecoveryAction::KeepOffline
                } else if self.retry_at.is_some_and(|retry| now_ms >= retry) {
                    self.delay_ms = (self.delay_ms * 2).min(120_000);
                    self.retry_at = Some(now_ms.saturating_add(self.delay_ms));
                    RecoveryAction::RestartDhcp
                } else {
                    RecoveryAction::Unchanged
                }
            }
            Link::Address(ip) => {
                self.retry_at = None;
                self.delay_ms = 10_000;
                if invalidate { RecoveryAction::BindFresh(ip) } else { RecoveryAction::Unchanged }
            }
        };
        Update { action, invalidate_sessions: invalidate }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const IP: [u8; 4] = [192, 0, 2, 4];
    const IP2: [u8; 4] = [192, 0, 2, 5];

    #[test]
    fn same_ip_after_link_flap_is_a_new_session() {
        let mut r = Recovery::default();
        assert_eq!(r.update(1, Link::Address(IP)).action, RecoveryAction::BindFresh(IP));
        assert!(r.update(2, Link::Down).invalidate_sessions);
        assert_eq!(r.update(3, Link::AwaitingAddress).action, RecoveryAction::KeepOffline);
        assert_eq!(r.update(4, Link::Address(IP)), Update {
            action: RecoveryAction::BindFresh(IP), invalidate_sessions: true
        });
        assert!(!r.update(5, Link::Address(IP)).invalidate_sessions);
    }

    #[test]
    fn address_change_invalidates_live_session() {
        let mut r = Recovery::default();
        r.update(1, Link::Address(IP));
        assert_eq!(r.update(2, Link::Address(IP2)), Update {
            action: RecoveryAction::BindFresh(IP2), invalidate_sessions: true
        });
    }

    #[test]
    fn dhcp_retries_back_off_without_ever_rebooting_or_erasing() {
        let mut r = Recovery::default();
        assert_eq!(r.update(1, Link::Address([0; 4])).action, RecoveryAction::KeepOffline);
        assert_eq!(r.update(10_000, Link::AwaitingAddress).action, RecoveryAction::Unchanged);
        assert_eq!(r.update(10_001, Link::AwaitingAddress).action, RecoveryAction::RestartDhcp);
        assert_eq!(r.update(30_000, Link::AwaitingAddress).action, RecoveryAction::Unchanged);
        assert_eq!(r.update(30_001, Link::AwaitingAddress).action, RecoveryAction::RestartDhcp);
        assert_eq!(r.update(30_002, Link::Address(IP)).action, RecoveryAction::BindFresh(IP));
    }

    #[test]
    fn regressed_clock_never_keeps_an_old_session_alive() {
        let mut r = Recovery::default();
        r.update(1000, Link::Address(IP));
        assert!(r.update(1, Link::Address(IP)).invalidate_sessions);
    }
}
