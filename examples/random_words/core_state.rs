use conlang_generator::dsl::ir::{SyntaxExecute, fn_};
use conlang_generator::dsl_std::core::SyntaxState;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Stage {
    Start,
    Onset,
    Nucleus,
    End,
}

pub fn run() {
    let onset = fn_(|stage: Stage| match stage {
        Stage::Start => ("p", Stage::Onset),
        other => ("", other),
    });
    let nucleus = fn_(|stage: Stage| match stage {
        Stage::Onset => ("a", Stage::Nucleus),
        other => ("", other),
    });
    let coda = fn_(|stage: Stage| match stage {
        Stage::Nucleus => ("n", Stage::End),
        other => ("", other),
    });

    let word = onset.then_state(nucleus).then_state(coda);
    let (((onset, nucleus), coda), final_stage) = word.ev(Stage::Start);

    println!("core state flow: {onset}{nucleus}{coda} -> {final_stage:?}");
}
