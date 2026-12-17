//! Pure bench model. Nothing here can turn on a GPIO.
//! A live integration must source each interlock from independently
//! verified hardware, not a configuration bit or a HomeKit request.

#![allow(dead_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Position {
    Closed,
    Open,
    Unknown,
    Fault,
}

pub fn position(closed: bool, open: bool, inputs_fresh: bool) -> Position {
    if !inputs_fresh {
        return Position::Unknown;
    }
    match (closed, open) {
        (true, false) => Position::Closed,
        (false, true) => Position::Open,
        (false, false) => Position::Unknown,
        (true, true) => Position::Fault,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Target {
    Open,
    Closed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    Unauthenticated,
    Disabled,
    UnknownPosition,
    Interlock,
    AlreadyThere,
    Duplicate,
}

#[derive(Clone, Copy, Debug)]
pub struct Inputs {
    pub position: Position,
    pub auth_session_valid: bool,
    pub actuator_independently_validated: bool,
    pub network_up: bool,
    pub local_cancel_path_healthy: bool,
    pub warning_path_healthy: bool,
    pub entrapment_path_healthy: bool,
    pub local_control_activated: bool,
}

// The assessment is a bench result, not a relay permission token.
pub fn assess(input: Inputs, target: Target) -> Result<(), Refusal> {
    if !input.auth_session_valid {
        return Err(Refusal::Unauthenticated);
    }
    if !input.actuator_independently_validated {
        return Err(Refusal::Disabled);
    }
    if !input.network_up
        || !input.local_cancel_path_healthy
        || !input.warning_path_healthy
        || !input.entrapment_path_healthy
        || input.local_control_activated
    {
        return Err(Refusal::Interlock);
    }
    match (input.position, target) {
        (Position::Unknown | Position::Fault, _) => Err(Refusal::UnknownPosition),
        (Position::Open, Target::Open) | (Position::Closed, Target::Closed) => {
            Err(Refusal::AlreadyThere)
        }
        _ => Ok(()),
    }
}

const WARNING_MS: u64 = 5000;
const MAX_WARN_MS: u64 = 6500;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelEvent {
    Idle,
    SimulatedWarning,
    SimulatedPulse,
    Cancelled,
}

/// A cancelled/expired request is never retried. Call discard on link
/// loss, boot, local override, reset or pairing removal.
/// Caller must continuously sample interlocks, not only at the deadline.
#[derive(Default)]
pub struct BenchModel {
    pending: Option<(Target, Position, u64)>,
}

impl BenchModel {
    pub fn request(&mut self, now_ms: u64, input: Inputs, target: Target) -> Result<(), Refusal> {
        if self.pending.is_some() {
            return Err(Refusal::Duplicate);
        }
        assess(input, target)?;
        self.pending = Some((target, input.position, now_ms));
        Ok(())
    }

    pub fn discard(&mut self) {
        self.pending = None;
    }

    pub fn tick(&mut self, now_ms: u64, input: Inputs) -> ModelEvent {
        let Some((target, original_position, since)) = self.pending else {
            return ModelEvent::Idle;
        };
        let Some(elapsed) = now_ms.checked_sub(since) else {
            self.discard();
            return ModelEvent::Cancelled;
        };
        if elapsed > MAX_WARN_MS
            || input.position != original_position
            || assess(input, target).is_err()
        {
            self.discard();
            return ModelEvent::Cancelled;
        }
        if elapsed < WARNING_MS {
            return ModelEvent::SimulatedWarning;
        }
        self.discard();
        ModelEvent::SimulatedPulse
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn healthy() -> Inputs {
        Inputs {
            position: Position::Open,
            auth_session_valid: true,
            actuator_independently_validated: true,
            network_up: true,
            local_cancel_path_healthy: true,
            warning_path_healthy: true,
            entrapment_path_healthy: true,
            local_control_activated: false,
        }
    }

    #[test]
    fn sensor_truth_table_fails_closed() {
        assert_eq!(position(true, false, true), Position::Closed);
        assert_eq!(position(false, true, true), Position::Open);
        assert_eq!(position(false, false, true), Position::Unknown);
        assert_eq!(position(true, true, true), Position::Fault);
        assert_eq!(position(true, false, false), Position::Unknown);
    }

    #[test]
    fn no_or_stale_auth_and_no_validated_actuator_are_rejected() {
        let mut i = healthy();
        i.auth_session_valid = false;
        assert_eq!(assess(i, Target::Closed), Err(Refusal::Unauthenticated));
        i.auth_session_valid = true;
        i.actuator_independently_validated = false;
        assert_eq!(assess(i, Target::Closed), Err(Refusal::Disabled));
    }

    #[test]
    fn unknown_conflict_and_already_at_target_never_toggle() {
        let mut i = healthy();
        assert_eq!(assess(i, Target::Open), Err(Refusal::AlreadyThere));
        for p in [Position::Unknown, Position::Fault] {
            i.position = p;
            assert_eq!(assess(i, Target::Closed), Err(Refusal::UnknownPosition));
        }
    }

    #[test]
    fn wait_and_emit_once_never_retry() {
        let mut model = BenchModel::default();
        let i = healthy();
        model.request(50, i, Target::Closed).unwrap();
        assert_eq!(model.request(200, i, Target::Closed), Err(Refusal::Duplicate));
        assert_eq!(model.tick(5049, i), ModelEvent::SimulatedWarning);
        assert_eq!(model.tick(5050, i), ModelEvent::SimulatedPulse);
        assert_eq!(model.tick(5051, i), ModelEvent::Idle);
    }

    #[test]
    fn any_interlock_loss_cancels_without_resume() {
        for fail in [
            |i: &mut Inputs| i.network_up = false,
            |i: &mut Inputs| i.auth_session_valid = false,
            |i: &mut Inputs| i.warning_path_healthy = false,
            |i: &mut Inputs| i.local_cancel_path_healthy = false,
            |i: &mut Inputs| i.entrapment_path_healthy = false,
            |i: &mut Inputs| i.local_control_activated = true,
            |i: &mut Inputs| i.position = Position::Unknown,
        ] {
            let mut model = BenchModel::default();
            let mut i = healthy();
            model.request(0, i, Target::Closed).unwrap();
            fail(&mut i);
            assert_eq!(model.tick(4999, i), ModelEvent::Cancelled);
            assert_eq!(model.tick(5000, healthy()), ModelEvent::Idle);
        }
    }

    #[test]
    fn stalled_loop_or_reboot_does_not_pulse() {
        let mut model = BenchModel::default();
        model.request(50, healthy(), Target::Closed).unwrap();
        assert_eq!(model.tick(49, healthy()), ModelEvent::Cancelled);
        model.request(50, healthy(), Target::Closed).unwrap();
        assert_eq!(model.tick(6551, healthy()), ModelEvent::Cancelled);
        model.request(50, healthy(), Target::Closed).unwrap();
        model.discard();
        assert_eq!(model.tick(5050, healthy()), ModelEvent::Idle);
        assert_eq!(BenchModel::default().tick(5050, healthy()), ModelEvent::Idle);
    }
}
