use conlang_generator::dsl::ir::{SyntaxExecute, fn_};
use conlang_generator::dsl_std::common::{RandomSource, WideRandomSource};
use conlang_generator::dsl_std::domain::markov::{
    GenerationError, MarkovBuilder, MarkovModel, ModelError, Transition, generate,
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

#[test]
fn chained_definition_preserves_transitions_and_validation() {
    let model = MarkovBuilder::new([0, 1, 2], 0, [2])
        .edge(0, 1)
        .transition(1, 2, Some('a'), 3)
        .transition(1, 2, Some('i'), 1)
        .build()
        .unwrap();
    let generator = generate(model.accepting().to_vec(), model.transition::<Sequence>());

    assert_eq!(generator.ev((2, 0, 4)), (Ok(vec!['a']), 6));
    assert_eq!(generator.ev((2, 0, 6)), (Ok(vec!['i']), 8));
    assert!(matches!(
        MarkovBuilder::<_, char>::new([0, 1], 0, [1])
            .edge(0, 2)
            .build(),
        Err(ModelError::UnknownTransitionState)
    ));
    assert!(matches!(
        MarkovBuilder::<_, char>::new([0, 0], 0, [0]).build(),
        Err(ModelError::DuplicateState)
    ));
}

#[test]
fn supplied_transition_ir_handles_limits_and_preserves_state() {
    let transition = fn_(|(state, rng): (u8, u64)| {
        let next = match state {
            0 => Some((1, Some('a'))),
            1 => Some((2, Some('b'))),
            _ => None,
        };
        (next, rng + 1)
    });
    let generator = generate(vec![2], transition);

    assert_eq!(generator.ev((0, 2, 10)), (Ok(vec![]), 10));
    assert_eq!(
        generator.ev((0, 0, 10)),
        (Err(GenerationError::StepLimit), 10)
    );
    assert_eq!(
        generator.ev((1, 0, 10)),
        (Err(GenerationError::StepLimit), 11)
    );
    assert_eq!(generator.ev((2, 0, 10)), (Ok(vec!['a', 'b']), 12));
    assert_eq!(
        generator.ev((1, 3, 10)),
        (Err(GenerationError::NoTransition), 11)
    );
}

#[test]
fn data_model_selects_weighted_transitions_with_explicit_random_state() {
    let model = MarkovModel::new(
        vec![0, 1, 2],
        0,
        vec![1, 2],
        vec![
            Transition {
                from: 0,
                to: 1,
                emission: Some('p'),
                weight: 7,
            },
            Transition {
                from: 0,
                to: 2,
                emission: Some('a'),
                weight: 3,
            },
            Transition {
                from: 1,
                to: 2,
                emission: Some('x'),
                weight: 100,
            },
        ],
    )
    .unwrap();
    let generator = generate(model.accepting().to_vec(), model.transition::<Sequence>());

    assert_eq!(generator.ev((1, *model.initial(), 6)), (Ok(vec!['p']), 7));
    assert_eq!(generator.ev((1, *model.initial(), 7)), (Ok(vec!['a']), 8));
    assert_eq!(generator.ev((1, *model.initial(), 50)), (Ok(vec!['p']), 51));
    assert_eq!(generator.ev((1, *model.initial(), 7)), (Ok(vec!['a']), 8));
}

#[test]
fn invalid_models_and_zero_weight_transitions_are_explicit() {
    assert!(matches!(
        MarkovModel::<u8, char>::new(vec![], 0, vec![], vec![]),
        Err(ModelError::EmptyStates)
    ));
    assert!(matches!(
        MarkovModel::<u8, char>::new(vec![0], 1, vec![], vec![]),
        Err(ModelError::UnknownInitial)
    ));
    assert!(matches!(
        MarkovModel::<u8, char>::new(vec![0, 0], 0, vec![], vec![]),
        Err(ModelError::DuplicateState)
    ));
    assert!(matches!(
        MarkovModel::<u8, char>::new(vec![0], 0, vec![1], vec![]),
        Err(ModelError::UnknownAccepting)
    ));
    assert!(matches!(
        MarkovModel::<u8, char>::new(
            vec![0],
            0,
            vec![],
            vec![Transition {
                from: 0,
                to: 1,
                emission: None,
                weight: 1
            }]
        ),
        Err(ModelError::UnknownTransitionState)
    ));
    let model = MarkovModel::new(
        vec![0, 1],
        0,
        vec![1],
        vec![Transition {
            from: 0,
            to: 1,
            emission: Some('a'),
            weight: 0,
        }],
    )
    .unwrap();
    let generator = generate(model.accepting().to_vec(), model.transition::<Sequence>());
    assert_eq!(
        generator.ev((1, 0, 4)),
        (Err(GenerationError::NoTransition), 4)
    );
}

#[test]
fn equivalent_data_inputs_share_the_same_transition_model() {
    let edges =
        MarkovModel::<u8, char>::from_edges(vec![0, 1, 2], 0, vec![2], vec![(0, 1), (1, 2)])
            .unwrap();
    let tables = MarkovModel::from_tables(
        vec![0, 1, 2],
        0,
        vec![2],
        vec![(0, vec![(1, None, 1)]), (1, vec![(2, None, 1)])],
    )
    .unwrap();
    let matrix = MarkovModel::<u8, char>::from_matrix(
        vec![0, 1, 2],
        0,
        vec![2],
        vec![vec![0, 1, 0], vec![0, 0, 1], vec![0, 0, 0]],
    )
    .unwrap();

    assert_eq!(edges.transitions(), tables.transitions());
    assert_eq!(edges.transitions(), matrix.transitions());
    for model in [&edges, &tables, &matrix] {
        let run = generate(model.accepting().to_vec(), model.transition::<Sequence>());
        assert_eq!(run.ev((2, 0, 10)), (Ok(vec![]), 12));
    }
    let transition = fn_(|(state, rng): (u8, u128)| {
        let next = match state {
            0 => Some((1, None::<char>)),
            1 => Some((2, None)),
            _ => None,
        };
        (next, rng + 1)
    });
    assert_eq!(
        generate(vec![2], transition).ev((2, 0, 10)),
        (Ok(vec![]), 12)
    );

    assert!(matches!(
        MarkovModel::<u8, char>::from_matrix(vec![0, 1], 0, vec![1], vec![vec![1]]),
        Err(ModelError::InvalidMatrix)
    ));
    assert!(matches!(
        MarkovModel::<u8, char>::from_tables(vec![0], 0, vec![], vec![(1, vec![])]),
        Err(ModelError::UnknownTransitionState)
    ));
}
