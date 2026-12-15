use std::num::NonZeroU64;

use conlang_generator::dsl::ir::{
    Atom, SyntaxCompose, SyntaxExecute, TensorObject, fn_, fn_object, id, ptens, raw_vtens, tens,
};
use conlang_generator::dsl_std::common::{
    ChaCha8, EmptyValue, RandomSource, Selector, UniformChoice, WeightedChoice, WideRandomSource,
    bounded_below, bounded_once, on_random, on_weighted, random_u64, sample_candidates,
};
use conlang_generator::dsl_std::common::{collection::filter, constraint::regex_ban};

struct Counter;

impl RandomSource for Counter {
    type State = u64;

    fn from_seed(seed: u64) -> Self::State {
        seed
    }

    fn next_u64(state: &Self::State) -> (u64, Self::State) {
        (*state, state + 1)
    }
}

struct WideSequence;

impl RandomSource for WideSequence {
    type State = u128;

    fn from_seed(seed: u64) -> Self::State {
        u128::from(seed)
    }

    fn next_u64(state: &Self::State) -> (u64, Self::State) {
        (*state as u64, state + 1)
    }
}

impl WideRandomSource for WideSequence {
    fn next_u128(state: &Self::State) -> (u128, Self::State) {
        (*state, state + 1)
    }
}

#[test]
fn random_chain_matches_tensor_composition_and_threads_state() {
    let sugared = on_random::<Counter>().seed(10).draw().draw_next();
    let explicit = fn_(|()| Counter::from_seed(10))
        .then(random_u64::<Counter>())
        .then(fn_object::<
            Atom<(u64, u64)>,
            TensorObject<Atom<u64>, Atom<u64>>,
            _,
        >(|(value, state)| raw_vtens!(value, state)))
        .then(tens(id::<u64>(), random_u64::<Counter>()))
        .then(fn_object::<
            TensorObject<Atom<u64>, Atom<(u64, u64)>>,
            Atom<((u64, u64), u64)>,
            _,
        >(|values| {
            let ptens!(first, (second, state)) = values;
            ((first, second), state)
        }));

    assert_eq!(sugared.into_ir().ev(()), ((10, 11), 12));
    assert_eq!(explicit.ev(()), ((10, 11), 12));
    assert_eq!(on_random::<Counter>().state().draw().ev(25), (25, 26));
}

#[test]
fn bounded_draw_rejects_without_losing_the_next_state() {
    let upper = NonZeroU64::new(10).unwrap();
    assert_eq!(
        on_random::<Counter>().seed(3).below_once(upper).ev(()),
        (None, 4)
    );
    assert_eq!(
        on_random::<Counter>().seed(6).below_once(upper).ev(()),
        (Some(6), 7)
    );
    assert_eq!(bounded_once(upper).ev(u64::MAX), Some(5));
    let wide = NonZeroU64::new((1_u64 << 63) + 1).unwrap();
    assert_eq!(bounded_once(wide).ev((1_u64 << 63) - 2), None);
    assert_eq!(
        bounded_once(wide).ev((1_u64 << 63) - 1),
        Some((1_u64 << 63) - 1)
    );
    assert_eq!(bounded_once(NonZeroU64::new(1).unwrap()).ev(0), Some(0));
    assert_eq!(
        on_random::<Counter>()
            .seed(3)
            .below_once(upper)
            .draw_next()
            .ev(()),
        ((None, 4), 5)
    );
}

#[test]
fn bounded_retries_preserve_random_state_on_success_and_exhaustion() {
    let draw = bounded_below::<Counter>(NonZeroU64::new(10).unwrap());

    assert_eq!(draw.ev((0, 3)), Err(3));
    assert_eq!(draw.ev((2, 3)), Err(5));
    assert_eq!(draw.ev((4, 3)), Ok((6, 7)));
    assert_eq!(draw.ev((1, 6)), Ok((6, 7)));
}

#[test]
fn runtime_filtered_empty_candidates_preserve_empty_value_and_random_state() {
    let candidates = filter(regex_ban::<&str>("ŋ").unwrap())
        .ev(vec!["aŋ", "ŋa"])
        .unwrap();
    let sample = sample_candidates::<Counter, Vec<&str>, &str, _>(UniformChoice);

    assert_eq!(sample.ev((candidates, 17)), ("", 17));
    assert_eq!(sample.ev((vec!["p", "t", "k"], 10)), ("t", 11));
}

#[test]
fn random_chain_repeats_a_fixed_seed() {
    let operation = on_random::<ChaCha8>().seed(42).draw().draw_next();
    let ((first, second), next) = operation.ev(());
    let ((repeated_first, repeated_second), repeated_next) = operation.ev(());
    assert_eq!((first, second), (repeated_first, repeated_second));
    assert_eq!(
        on_random::<ChaCha8>().state().draw().ev(next).0,
        on_random::<ChaCha8>().state().draw().ev(repeated_next).0
    );
}

#[test]
fn choices_form_an_ir_chain_that_threads_the_random_state() {
    let word = on_random::<Counter>()
        .seed(10)
        .choose(["p", "t", "k"])
        .choose_next(["a", "e", "i"])
        .into_ir()
        .then(fn_(|((consonant, vowel), state): ((&str, &str), u64)| {
            (format!("{consonant}{vowel}"), state)
        }));

    assert_eq!(word.ev(()), ("ti".to_string(), 12));
}

#[test]
fn random_flow_joins_fragments_and_preserves_state() {
    let word = on_random::<Counter>()
        .seed(10)
        .choose(["p", "t", "k"])
        .choose_next(["a", "e", "i"])
        .join_next()
        .choose_next(["n", "m"])
        .join_next();

    assert_eq!(word.ev(()), ("tin".to_string(), 13));
}

#[test]
fn generic_sample_supports_a_separate_weighted_selector() {
    let word = on_random::<WideSequence>()
        .seed(0)
        .sample(on_weighted([("p", 1), ("t", 3), ("k", 0)]), WeightedChoice)
        .choose_next(["a", "i"])
        .into_ir()
        .then(fn_(|((consonant, vowel), state): ((&str, &str), u128)| {
            (format!("{consonant}{vowel}"), state)
        }));

    assert_eq!(word.ev(()), ("pi".to_string(), 2));
}

#[test]
fn weighted_choice_handles_total_weight_above_u64() {
    let left = 1_u64 << 63;
    let right = left + 1;
    let (selected, state) = on_random::<WideSequence>()
        .state()
        .sample(
            on_weighted([("left", left), ("right", right)]),
            WeightedChoice,
        )
        .ev(left as u128);

    assert_eq!(selected, "right");
    assert_eq!(state, u128::from(left) + 1);
}

#[test]
fn empty_candidates_produce_a_normal_empty_value_without_advancing_state() {
    let candidates: [String; 0] = [];
    let (word, state) = on_random::<Counter>().seed(17).choose(candidates).ev(());

    assert_eq!(word, String::empty());
    assert_eq!(state, 17);
}

#[test]
fn character_candidates_generate_string_fragments_and_allow_empty_output() {
    let (character, next_state) = on_random::<Counter>()
        .seed(10)
        .choose(['p', 'a', 'i'])
        .ev(());
    assert_eq!(character, "a");
    assert_eq!(next_state, 11);

    let candidates: [char; 0] = [];
    let (empty_word, next_state) = on_random::<Counter>().seed(17).choose(candidates).ev(());
    assert_eq!(empty_word, "");
    assert_eq!(next_state, 17);
}

#[test]
fn zero_weight_candidates_produce_a_normal_empty_value() {
    let (word, state) = on_random::<WideSequence>()
        .seed(17)
        .sample(on_weighted([("p", 0), ("t", 0)]), WeightedChoice)
        .ev(());

    assert!(word.is_empty());
    assert_eq!(state, 17);
}

#[test]
fn chacha_weighted_choice_handles_total_weight_above_u64() {
    let left = 1_u64 << 63;
    let right = left + 1;
    let candidates = [("left", left), ("right", right)];
    let selected: Vec<_> = (0..32)
        .map(|seed| {
            on_random::<ChaCha8>()
                .seed(seed)
                .sample(on_weighted(candidates), WeightedChoice)
                .ev(())
                .0
        })
        .collect();

    assert!(selected.contains(&"left"));
    assert!(selected.contains(&"right"));
}

#[test]
fn uniform_choice_matches_an_explicit_ir_arrow() {
    let candidates = ["p", "t", "k"];
    let sugared = on_random::<Counter>().seed(10).choose(candidates);
    let explicit = fn_(|()| Counter::from_seed(10)).then(fn_(move |state| {
        <UniformChoice as Selector<_, &str, Counter>>::select(&UniformChoice, &candidates, &state)
    }));

    assert_eq!(sugared.into_ir().ev(()), explicit.ev(()));
}
