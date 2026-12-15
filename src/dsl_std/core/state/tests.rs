use crate::dsl::ir::{SyntaxExecute, fn_};

use super::SyntaxState;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum MachineState {
    Start,
    Onset,
    Nucleus,
    Done,
}

#[test]
fn state_machine_steps_compose_and_thread_state() {
    let onset = fn_(|state: MachineState| match state {
        MachineState::Start => ("onset", MachineState::Onset),
        other => ("", other),
    });
    let nucleus = fn_(|state: MachineState| match state {
        MachineState::Onset => ("nucleus", MachineState::Nucleus),
        other => ("", other),
    });
    let done = fn_(|state: MachineState| match state {
        MachineState::Nucleus => ("done", MachineState::Done),
        other => ("", other),
    });

    let machine = onset.then_state(nucleus).then_state(done);

    assert_eq!(
        machine.ev(MachineState::Start),
        ((("onset", "nucleus"), "done"), MachineState::Done,)
    );
}

#[test]
fn state_composition_is_lazy_ordered_and_does_not_clone_values() {
    let events = std::cell::RefCell::new(Vec::new());
    let first = fn_(|state: String| {
        events.borrow_mut().push("first");
        (Box::new(1), state)
    });
    let second = fn_(|state: String| {
        events.borrow_mut().push("second");
        (Box::new(2), state + "!")
    });
    let composed = first.then_state(second);

    assert!(events.borrow().is_empty());
    let ((a, b), state) = composed.ev(String::from("state"));
    assert_eq!((*a, *b, state.as_str()), (1, 2, "state!"));
    assert_eq!(*events.borrow(), ["first", "second"]);
}
