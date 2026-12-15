use std::num::NonZeroU128;
use std::ops::RangeInclusive;

use crate::dsl::ir::{Atom, MorphismFactor, SyntaxCompose, fn_};
use crate::dsl_std::common::random::selection::below_u128;
use crate::dsl_std::common::{EmptyValue, Selector, WeightedChoice, WideRandomSource, on_weighted};
use crate::dsl_std::domain::markov::{
    GenerationError, MarkovModel, ModelError, Transition, generate,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresetError {
    EmptyOnset,
    EmptyNucleus,
    EmptyCoda,
    EmptyCodaChoice,
    InvalidSyllableRange,
}

/// コーダの断片と出現・省略の重み。
pub struct Coda {
    fragments: Vec<(String, u64)>,
    present: u64,
    absent: u64,
}

impl Coda {
    /// 出現と省略の重みは既定で1:1。
    pub fn new(fragments: Vec<(String, u64)>) -> Result<Self, PresetError> {
        Self::with_weights(fragments, 1, 1)
    }

    pub fn with_weights(
        fragments: Vec<(String, u64)>,
        present: u64,
        absent: u64,
    ) -> Result<Self, PresetError> {
        if present == 0 && absent == 0 {
            return Err(PresetError::EmptyCodaChoice);
        }
        if present > 0 && !fragments.iter().any(|(_, weight)| *weight > 0) {
            return Err(PresetError::EmptyCoda);
        }
        Ok(Self {
            fragments,
            present,
            absent,
        })
    }
}

pub enum SyllableCount {
    Fixed(usize),
    Range(RangeInclusive<usize>),
}

/// 固定のオンセット・核・任意コーダによる音節テンプレート。
pub struct SyllableTemplate {
    onset: Vec<(String, u64)>,
    nucleus: Vec<(String, u64)>,
    coda: Option<Coda>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Onset(usize),
    Nucleus(usize),
    CodaChoice(usize),
    Coda(usize),
    End,
}

#[derive(Clone, Copy)]
struct CodaChoice(bool);

impl EmptyValue for CodaChoice {
    type Output = Option<bool>;

    fn empty() -> Self::Output {
        None
    }

    fn into_output(self) -> Self::Output {
        Some(self.0)
    }
}

fn next_syllable(remaining: usize) -> Stage {
    if remaining == 1 {
        Stage::End
    } else {
        Stage::Onset(remaining - 1)
    }
}

impl SyllableTemplate {
    pub fn new(
        onset: Vec<(String, u64)>,
        nucleus: Vec<(String, u64)>,
        coda: Option<Coda>,
    ) -> Result<Self, PresetError> {
        if !onset.iter().any(|(_, weight)| *weight > 0) {
            return Err(PresetError::EmptyOnset);
        }
        if !nucleus.iter().any(|(_, weight)| *weight > 0) {
            return Err(PresetError::EmptyNucleus);
        }
        Ok(Self {
            onset,
            nucleus,
            coda,
        })
    }

    /// 音節数と安全上限を分け、指定された乱数状態を受け取る生成射を作る。
    #[allow(clippy::type_complexity)]
    pub fn generator<'a, R>(
        &'a self,
        count: SyllableCount,
    ) -> Result<
        impl MorphismFactor<
            InputObject = Atom<(usize, R::State)>,
            OutputObject = Atom<(Result<String, GenerationError>, R::State)>,
            Input = (usize, R::State),
            Output = (Result<String, GenerationError>, R::State),
        > + 'a,
        PresetError,
    >
    where
        R: WideRandomSource,
        R::State: 'a,
    {
        let (min, max) = match count {
            SyllableCount::Fixed(value) => (value, value),
            SyllableCount::Range(range) => (*range.start(), *range.end()),
        };
        if min > max {
            return Err(PresetError::InvalidSyllableRange);
        }
        let initialize = fn_(move |(limit, rng): (usize, R::State)| {
            let (count, next) = if min == max {
                (min, rng)
            } else {
                let width = (max as u128) - (min as u128) + 1;
                let width = NonZeroU128::new(width).expect("nonempty syllable range");
                let (draw, next) = below_u128::<R>(&rng, width);
                let offset = usize::try_from(draw).expect("draw is within the usize range");
                (min + offset, next)
            };
            let state = if count == 0 {
                Stage::End
            } else {
                Stage::Onset(count)
            };
            (limit, state, next)
        });
        let step = fn_(move |(stage, rng): (Stage, R::State)| match stage {
            Stage::Onset(remaining) => {
                let candidates = on_weighted(&self.onset);
                let (value, next) = <WeightedChoice as Selector<_, String, R>>::select(
                    &WeightedChoice,
                    &candidates,
                    &rng,
                );
                (Some((Stage::Nucleus(remaining), Some(value))), next)
            }
            Stage::Nucleus(remaining) => {
                let candidates = on_weighted(&self.nucleus);
                let (value, next) = <WeightedChoice as Selector<_, String, R>>::select(
                    &WeightedChoice,
                    &candidates,
                    &rng,
                );
                (Some((Stage::CodaChoice(remaining), Some(value))), next)
            }
            Stage::CodaChoice(remaining) => match &self.coda {
                Some(coda) => {
                    let choices = on_weighted([
                        (CodaChoice(true), coda.present),
                        (CodaChoice(false), coda.absent),
                    ]);
                    let (value, next) = <WeightedChoice as Selector<_, CodaChoice, R>>::select(
                        &WeightedChoice,
                        &choices,
                        &rng,
                    );
                    let transition = value.map(|present| {
                        let next = if present {
                            Stage::Coda(remaining)
                        } else {
                            next_syllable(remaining)
                        };
                        (next, None)
                    });
                    (transition, next)
                }
                None => (Some((next_syllable(remaining), None)), rng),
            },
            Stage::Coda(remaining) => match &self.coda {
                Some(coda) => {
                    let candidates = on_weighted(&coda.fragments);
                    let (value, next) = <WeightedChoice as Selector<_, String, R>>::select(
                        &WeightedChoice,
                        &candidates,
                        &rng,
                    );
                    (Some((next_syllable(remaining), Some(value))), next)
                }
                None => (None, rng),
            },
            Stage::End => (None, rng),
        });
        let join = fn_(
            |(result, rng): (Result<Vec<String>, GenerationError>, R::State)| {
                (result.map(|parts| parts.concat()), rng)
            },
        );
        Ok(initialize.then(generate(vec![Stage::End], step)).then(join))
    }
}

/// 一つの状態で出力を選び、次の状態を選ぶ設定。
pub struct StateSpec<S, E> {
    pub state: S,
    pub emissions: Vec<(Option<E>, u64)>,
    pub next: Vec<(S, u64)>,
}

/// 状態ごとの出力と遷移を共通のMarkovモデルに変換する。
pub fn state_based<S: Clone + Eq, E: Clone>(
    states: Vec<S>,
    initial: S,
    accepting: Vec<S>,
    specs: Vec<StateSpec<S, E>>,
) -> Result<MarkovModel<S, E>, StatePresetError> {
    let mut transitions = Vec::new();
    let mut seen = Vec::new();
    for spec in specs {
        if !states.contains(&spec.state) {
            return Err(StatePresetError::Model(ModelError::UnknownTransitionState));
        }
        if seen.contains(&spec.state) {
            return Err(StatePresetError::DuplicateState);
        }
        seen.push(spec.state.clone());
        for (next, transition_weight) in spec.next {
            if spec.emissions.is_empty() {
                transitions.push(Transition {
                    from: spec.state.clone(),
                    to: next,
                    emission: None,
                    weight: transition_weight,
                });
            } else {
                for (emission, emission_weight) in &spec.emissions {
                    let weight = transition_weight
                        .checked_mul(*emission_weight)
                        .ok_or(StatePresetError::WeightOverflow)?;
                    transitions.push(Transition {
                        from: spec.state.clone(),
                        to: next.clone(),
                        emission: emission.clone(),
                        weight,
                    });
                }
            }
        }
    }
    MarkovModel::new(states, initial, accepting, transitions).map_err(StatePresetError::Model)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatePresetError {
    DuplicateState,
    WeightOverflow,
    Model(ModelError),
}
