//! HomeKit reporting/command adapter model, not a network endpoint.
//! The HAP stack must validate encryption, controller credentials, permissions,
//! and the current session/connection epoch before calling this boundary.

use crate::safety::{self, Inputs, Refusal, Target};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum CurrentDoorState {
    Open = 0,
    Closed = 1,
    Opening = 2,
    Closing = 3,
    Stopped = 4,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MeasuredMotion {
    Opening,
    Closing,
    Stationary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum HapError {
    InsufficientPrivileges = -70401,
    UnableToPerformOperation = -70402,
    Busy = -70403,
    InvalidValue = -70410,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Observation {
    pub fresh: bool,
    pub closed: bool,
    pub open: bool,
    pub measured_motion: Option<MeasuredMotion>,
    pub measured_obstruction: Option<bool>,
}

impl Observation {
    pub fn current(self) -> Result<CurrentDoorState, HapError> {
        use CurrentDoorState::*;
        use MeasuredMotion as Motion;
        if !self.fresh {
            return Err(HapError::UnableToPerformOperation);
        }
        match (self.closed, self.open, self.measured_motion) {
            (true, false, None | Some(Motion::Stationary)) => Ok(Closed),
            (false, true, None | Some(Motion::Stationary)) => Ok(Open),
            (false, false, Some(Motion::Stationary)) => Ok(Stopped),
            (false, false, Some(Motion::Opening)) => Ok(Opening),
            (false, false, Some(Motion::Closing)) => Ok(Closing),
            _ => Err(HapError::UnableToPerformOperation),
        }
    }

    pub fn obstruction(self) -> Result<bool, HapError> {
        if !self.fresh {
            return Err(HapError::UnableToPerformOperation);
        }
        self.measured_obstruction.ok_or(HapError::UnableToPerformOperation)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Disposition {
    NoMovementAlreadyAtTarget,
    CandidateForLocalInterlocks(Target),
}

/// Does not queue, persist or actuate a request. Session validity must come
/// from a currently authorized HAP connection, never client-provided JSON.
pub fn assess_hap_write(
    value: u8,
    input: Inputs,
    already_pending: bool,
) -> Result<Disposition, HapError> {
    if !input.auth_session_valid {
        return Err(HapError::InsufficientPrivileges);
    }
    let target = match value {
        0 => Target::Open,
        1 => Target::Closed,
        _ => return Err(HapError::InvalidValue),
    };
    if already_pending {
        return Err(HapError::Busy);
    }
    match safety::assess(input, target) {
        Ok(()) => Ok(Disposition::CandidateForLocalInterlocks(target)),
        Err(Refusal::AlreadyThere) => Ok(Disposition::NoMovementAlreadyAtTarget),
        Err(Refusal::Unauthenticated) => Err(HapError::InsufficientPrivileges),
        Err(Refusal::Duplicate) => Err(HapError::Busy),
        Err(_) => Err(HapError::UnableToPerformOperation),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safety::Position;

    #[test]
    fn reports_verified_endpoints_without_inventing_status() {
        let mut o = Observation { fresh: true, closed: true, ..Observation::default() };
        assert_eq!(o.current(), Ok(CurrentDoorState::Closed));
        o.open = true;
        assert_eq!(o.current(), Err(HapError::UnableToPerformOperation));
        o.closed = false;
        assert_eq!(o.current(), Ok(CurrentDoorState::Open));
        o.fresh = false;
        assert_eq!(o.current(), Err(HapError::UnableToPerformOperation));
    }

    #[test]
    fn two_inactive_contacts_do_not_imply_stopped_or_moving() {
        let mut o = Observation { fresh: true, ..Observation::default() };
        assert_eq!(o.current(), Err(HapError::UnableToPerformOperation));
        for (motion, state) in [
            (MeasuredMotion::Opening, CurrentDoorState::Opening),
            (MeasuredMotion::Closing, CurrentDoorState::Closing),
            (MeasuredMotion::Stationary, CurrentDoorState::Stopped),
        ] {
            o.measured_motion = Some(motion);
            assert_eq!(o.current(), Ok(state));
        }
    }

    #[test]
    fn no_signal_does_not_imply_clear_obstruction_sensor() {
        let mut o = Observation { fresh: true, ..Observation::default() };
        assert_eq!(o.obstruction(), Err(HapError::UnableToPerformOperation));
        o.measured_obstruction = Some(false);
        assert_eq!(o.obstruction(), Ok(false));
        o.measured_obstruction = Some(true);
        assert_eq!(o.obstruction(), Ok(true));
        o.fresh = false;
        assert_eq!(o.obstruction(), Err(HapError::UnableToPerformOperation));
    }

    #[test]
    fn malformed_stale_and_busy_requests_are_not_candidates() {
        let mut i = Inputs {
            position: Position::Open,
            auth_session_valid: true,
            actuator_independently_validated: true,
            network_up: true,
            local_cancel_path_healthy: true,
            warning_path_healthy: true,
            entrapment_path_healthy: true,
            local_control_activated: false,
        };
        assert_eq!(assess_hap_write(2, i, false), Err(HapError::InvalidValue));
        assert_eq!(assess_hap_write(1, i, true), Err(HapError::Busy));
        assert_eq!(assess_hap_write(0, i, false), Ok(Disposition::NoMovementAlreadyAtTarget));
        assert_eq!(assess_hap_write(1, i, false), Ok(Disposition::CandidateForLocalInterlocks(Target::Closed)));
        i.auth_session_valid = false;
        assert_eq!(assess_hap_write(1, i, false), Err(HapError::InsufficientPrivileges));
        i.auth_session_valid = true;
        i.actuator_independently_validated = false;
        assert_eq!(assess_hap_write(1, i, false), Err(HapError::UnableToPerformOperation));
    }
}
