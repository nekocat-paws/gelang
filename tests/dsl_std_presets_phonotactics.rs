use conlang_generator::dsl::ir::SyntaxExecute;
use conlang_generator::dsl_std::common::{ChaCha8, RandomSource, WideRandomSource};
use conlang_generator::dsl_std::domain::markov::{GenerationError, generate};
use conlang_generator::dsl_std::presets::phonotactics::{
    Coda, PresetError, StatePresetError, StateSpec, SyllableCount, SyllableTemplate, state_based,
};

struct Sequence;

impl RandomSource for Sequence {
    type State = u128;

    fn from_seed(seed: u64) -> Self::State {
        u128::from(seed)
    }

    fn next_u64(state: &Self::State) -> (u64, Self::State) {
        (*state as u64, state + 1)
    }
}

impl WideRandomSource for Sequence {
    fn next_u128(state: &Self::State) -> (u128, Self::State) {
        (*state, state + 1)
    }
}

fn fragments(value: &str) -> Vec<(String, u64)> {
    vec![(value.to_owned(), 1)]
}

#[test]
fn fixed_template_separates_syllables_from_the_step_limit() {
    let template = SyllableTemplate::new(fragments("p"), fragments("a"), None).unwrap();
    let generator = template
        .generator::<Sequence>(SyllableCount::Fixed(2))
        .unwrap();

    assert_eq!(generator.ev((6, 100)), (Ok("papa".into()), 104));
    assert_eq!(
        generator.ev((5, 100)),
        (Err(GenerationError::StepLimit), 104)
    );
    let empty = template
        .generator::<Sequence>(SyllableCount::Fixed(0))
        .unwrap();
    assert_eq!(empty.ev((0, 100)), (Ok(String::new()), 100));
}

#[test]
fn optional_codas_and_uniform_syllable_ranges_are_seeded() {
    let default_coda = Coda::new(fragments("n")).unwrap();
    let default_template =
        SyllableTemplate::new(fragments("p"), fragments("a"), Some(default_coda)).unwrap();
    let default_generator = default_template
        .generator::<Sequence>(SyllableCount::Fixed(1))
        .unwrap();
    assert_eq!(default_generator.ev((4, 100)), (Ok("pan".into()), 104));
    assert_eq!(default_generator.ev((4, 101)), (Ok("pa".into()), 104));

    let coda = Coda::with_weights(fragments("n"), 1, 0).unwrap();
    let template = SyllableTemplate::new(fragments("p"), fragments("a"), Some(coda)).unwrap();
    let generator = template
        .generator::<Sequence>(SyllableCount::Fixed(2))
        .unwrap();
    assert_eq!(generator.ev((8, 100)), (Ok("panpan".into()), 108));

    let no_coda = Coda::with_weights(fragments("n"), 0, 1).unwrap();
    let template = SyllableTemplate::new(fragments("p"), fragments("a"), Some(no_coda)).unwrap();
    let generator = template
        .generator::<Sequence>(SyllableCount::Range(1..=3))
        .unwrap();
    assert_eq!(generator.ev((4, 3)), (Ok("pa".into()), 7));
    assert_eq!(generator.ev((8, 4)), (Ok("papa".into()), 11));
    assert_eq!(generator.ev((8, 4)), (Ok("papa".into()), 11));

    let fixed = template
        .generator::<Sequence>(SyllableCount::Fixed(2))
        .unwrap();
    let singleton = template
        .generator::<Sequence>(SyllableCount::Range(2..=2))
        .unwrap();
    assert_eq!(fixed.ev((8, 4)), singleton.ev((8, 4)));
}

#[test]
fn state_based_presets_normalize_emissions_and_transitions() {
    let model = state_based(
        vec![0, 1, 2, 3],
        0,
        vec![3],
        vec![
            StateSpec {
                state: 0,
                emissions: vec![],
                next: vec![(1, 1)],
            },
            StateSpec {
                state: 1,
                emissions: vec![(Some('p'), 1)],
                next: vec![(2, 1)],
            },
            StateSpec {
                state: 2,
                emissions: vec![(Some('a'), 1)],
                next: vec![(3, 1)],
            },
        ],
    )
    .unwrap();
    let generator = generate(model.accepting().to_vec(), model.transition::<Sequence>());
    assert_eq!(
        generator.ev((3, *model.initial(), 10)),
        (Ok(vec!['p', 'a']), 13)
    );
    assert_eq!(
        generator.ev((2, *model.initial(), 10)),
        (Err(GenerationError::StepLimit), 12)
    );
}

#[test]
fn both_preset_forms_reproduce_seeded_output_and_next_state() {
    let template = SyllableTemplate::new(
        vec![("p".into(), 1), ("t".into(), 1)],
        fragments("a"),
        Some(Coda::new(fragments("n")).unwrap()),
    )
    .unwrap();
    let generator = template
        .generator::<ChaCha8>(SyllableCount::Range(1..=3))
        .unwrap();
    let (first, state) = generator.ev((12, ChaCha8::from_seed(42)));
    let (second, repeated) = generator.ev((12, ChaCha8::from_seed(42)));
    assert_eq!(first, second);
    assert_eq!(ChaCha8::next_u64(&state).0, ChaCha8::next_u64(&repeated).0);

    let model = state_based(
        vec![0, 1],
        0,
        vec![1],
        vec![StateSpec {
            state: 0,
            emissions: vec![(Some('a'), 1), (Some('i'), 1)],
            next: vec![(1, 1)],
        }],
    )
    .unwrap();
    let generator = generate(model.accepting().to_vec(), model.transition::<ChaCha8>());
    let (first, state) = generator.ev((1, 0, ChaCha8::from_seed(42)));
    let (second, repeated) = generator.ev((1, 0, ChaCha8::from_seed(42)));
    assert_eq!(first, second);
    assert_eq!(ChaCha8::next_u64(&state).0, ChaCha8::next_u64(&repeated).0);
}

#[test]
fn invalid_preset_options_are_reported() {
    assert!(matches!(
        SyllableTemplate::new(vec![], fragments("a"), None),
        Err(PresetError::EmptyOnset)
    ));
    assert!(matches!(
        Coda::with_weights(fragments("n"), 0, 0),
        Err(PresetError::EmptyCodaChoice)
    ));
    let template = SyllableTemplate::new(fragments("p"), fragments("a"), None).unwrap();
    assert!(matches!(
        template.generator::<Sequence>(SyllableCount::Range(std::ops::RangeInclusive::new(3, 1))),
        Err(PresetError::InvalidSyllableRange)
    ));
    assert!(matches!(
        state_based(
            vec![0, 1],
            0,
            vec![1],
            vec![StateSpec {
                state: 0,
                emissions: vec![(Some('p'), 2)],
                next: vec![(1, u64::MAX)],
            }]
        ),
        Err(StatePresetError::WeightOverflow)
    ));
}
