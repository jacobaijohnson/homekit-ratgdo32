//! Host-testable pure logic; bench binary does not wire these models to an actuator.
pub mod homekit_model;
pub mod recovery;
pub mod safety;
pub mod service_button;

#[cfg(test)]
mod outage_tests {
    use crate::{
        recovery::{Link, Recovery},
        safety::{BenchModel, Inputs, ModelEvent, Position, Target},
    };

    fn test_inputs() -> Inputs {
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
    fn late_wired_recovery_cannot_resume_a_pending_close() {
        let mut link = Recovery::default();
        let mut model = BenchModel::default();
        let address = Link::Address([192, 0, 2, 8]);
        let input = test_inputs();
        let now = 1;
        link.update(now, address);
        model.request(now, input, Target::Closed).unwrap();
        assert_eq!(model.tick(now + 1000, input), ModelEvent::SimulatedWarning);
        for (time, state) in [(now + 4999, Link::Down), (now + 6500, address)] {
            if link.update(time, state).invalidate_sessions {
                model.discard();
            }
            assert_eq!(model.tick(time, input), ModelEvent::Idle);
        }
    }
}
