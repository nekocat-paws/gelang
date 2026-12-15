use conlang_generator::dsl::ir::SyntaxExecute;
use conlang_generator::dsl_std::common::{ChaCha8, RandomSource};
use conlang_generator::dsl_std::domain::markov::generate;
use conlang_generator::dsl_std::presets::phonotactics::{
    Coda, StateSpec, SyllableCount, SyllableTemplate, state_based,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Start,
    Onset,
    Nucleus,
    Coda,
    End,
}

fn fragments(items: &[(&str, u64)]) -> Vec<(String, u64)> {
    items
        .iter()
        .map(|(value, weight)| ((*value).to_owned(), *weight))
        .collect()
}

pub fn run() {
    let coda = Coda::new(fragments(&[("n", 4), ("k", 2)])).expect("valid coda");
    let template = SyllableTemplate::new(
        fragments(&[("p", 5), ("t", 4), ("k", 3)]),
        fragments(&[("a", 5), ("i", 3), ("u", 2)]),
        Some(coda),
    )
    .expect("valid template");
    let word = template
        .generator::<ChaCha8>(SyllableCount::Range(1..=3))
        .expect("valid syllable range")
        .ev((12, ChaCha8::from_seed(42)))
        .0
        .expect("template accepts");
    println!("template: {word}");

    let model = state_based(
        vec![
            Stage::Start,
            Stage::Onset,
            Stage::Nucleus,
            Stage::Coda,
            Stage::End,
        ],
        Stage::Start,
        vec![Stage::End],
        vec![
            StateSpec {
                state: Stage::Start,
                emissions: vec![],
                next: vec![(Stage::Onset, 7), (Stage::Nucleus, 3)],
            },
            StateSpec {
                state: Stage::Onset,
                emissions: vec![(Some("p"), 5), (Some("t"), 4)],
                next: vec![(Stage::Nucleus, 10)],
            },
            StateSpec {
                state: Stage::Nucleus,
                emissions: vec![(Some("a"), 5), (Some("i"), 3)],
                next: vec![(Stage::Coda, 4), (Stage::End, 6)],
            },
            StateSpec {
                state: Stage::Coda,
                emissions: vec![(Some("n"), 4), (Some("k"), 2)],
                next: vec![(Stage::End, 10)],
            },
        ],
    )
    .expect("valid state-based preset");
    let word = generate(model.accepting().to_vec(), model.transition::<ChaCha8>())
        .ev((4, *model.initial(), ChaCha8::from_seed(42)))
        .0
        .expect("state-based preset accepts")
        .concat();
    println!("state-based: {word}");
}
