use crate::dsl::ir::{
    Atom, CoproductObject, Eval, MorphismFactor, SyntaxCompose, TensorObject, bounded_iterate,
    copair, factor, fn_, fn_object, id, linj, ptens, raw_vtens, rinj, tens,
};
use crate::dsl_std::common::collection::{IterationError, fold};
use crate::dsl_std::common::{EmptyValue, Selector, WeightedChoice, WideRandomSource, on_weighted};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition<State, Emission> {
    pub from: State,
    pub to: State,
    pub emission: Option<Emission>,
    pub weight: u64,
}

pub type StateTransitions<State, Emission> = (State, Vec<(State, Option<Emission>, u64)>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    EmptyStates,
    DuplicateState,
    UnknownInitial,
    UnknownAccepting,
    UnknownTransitionState,
    InvalidMatrix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationError {
    NoTransition,
    StepLimit,
}

/// 有限の状態と重み付き遷移。
pub struct MarkovModel<State, Emission> {
    states: Vec<State>,
    initial: State,
    accepting: Vec<State>,
    transitions: Vec<Transition<State, Emission>>,
}

/// 遷移を順に追加してモデルを定義する。検証は [`MarkovBuilder::build`] で行う。
pub struct MarkovBuilder<State, Emission> {
    states: Vec<State>,
    initial: State,
    accepting: Vec<State>,
    transitions: Vec<Transition<State, Emission>>,
}

impl<State, Emission> MarkovBuilder<State, Emission> {
    /// 状態、初期状態、受理状態を指定する。
    pub fn new(
        states: impl IntoIterator<Item = State>,
        initial: State,
        accepting: impl IntoIterator<Item = State>,
    ) -> Self {
        Self {
            states: states.into_iter().collect(),
            initial,
            accepting: accepting.into_iter().collect(),
            transitions: Vec::new(),
        }
    }

    /// 出力と重みを指定して遷移を追加する。重み 0 の遷移は選択されない。
    pub fn transition(
        mut self,
        from: State,
        to: State,
        emission: Option<Emission>,
        weight: u64,
    ) -> Self {
        self.transitions.push(Transition {
            from,
            to,
            emission,
            weight,
        });
        self
    }

    /// 出力なし、重み 1 の遷移を追加する。
    pub fn edge(self, from: State, to: State) -> Self {
        self.transition(from, to, None, 1)
    }

    /// 既存のモデルコンストラクタと同じ検証を行う。
    pub fn build(self) -> Result<MarkovModel<State, Emission>, ModelError>
    where
        State: Eq,
    {
        MarkovModel::new(self.states, self.initial, self.accepting, self.transitions)
    }
}

#[derive(Clone, Copy)]
struct EdgeIndex(usize);

impl EmptyValue for EdgeIndex {
    type Output = Option<usize>;

    fn empty() -> Self::Output {
        None
    }

    fn into_output(self) -> Self::Output {
        Some(self.0)
    }
}

impl<State: Eq, Emission> MarkovModel<State, Emission> {
    pub fn new(
        states: Vec<State>,
        initial: State,
        accepting: Vec<State>,
        transitions: Vec<Transition<State, Emission>>,
    ) -> Result<Self, ModelError> {
        if states.is_empty() {
            return Err(ModelError::EmptyStates);
        }
        if states
            .iter()
            .enumerate()
            .any(|(i, state)| states[..i].contains(state))
        {
            return Err(ModelError::DuplicateState);
        }
        if !states.contains(&initial) {
            return Err(ModelError::UnknownInitial);
        }
        if accepting.iter().any(|state| !states.contains(state)) {
            return Err(ModelError::UnknownAccepting);
        }
        if transitions
            .iter()
            .any(|edge| !states.contains(&edge.from) || !states.contains(&edge.to))
        {
            return Err(ModelError::UnknownTransitionState);
        }
        Ok(Self {
            states,
            initial,
            accepting,
            transitions,
        })
    }

    pub fn initial(&self) -> &State {
        &self.initial
    }

    pub fn accepting(&self) -> &[State] {
        &self.accepting
    }

    pub fn states(&self) -> &[State] {
        &self.states
    }

    pub fn transitions(&self) -> &[Transition<State, Emission>] {
        &self.transitions
    }

    /// 状態ごとの遷移表を同じ遷移列に変換する。
    pub fn from_tables(
        states: Vec<State>,
        initial: State,
        accepting: Vec<State>,
        tables: Vec<StateTransitions<State, Emission>>,
    ) -> Result<Self, ModelError>
    where
        State: Clone,
    {
        let mut transitions = Vec::new();
        for (from, edges) in tables {
            if !states.contains(&from) {
                return Err(ModelError::UnknownTransitionState);
            }
            transitions.extend(edges.into_iter().map(|(to, emission, weight)| Transition {
                from: from.clone(),
                to,
                emission,
                weight,
            }));
        }
        Self::new(states, initial, accepting, transitions)
    }

    /// 重みのない辺を重み1、出力なしの遷移に変換する。
    pub fn from_edges(
        states: Vec<State>,
        initial: State,
        accepting: Vec<State>,
        edges: Vec<(State, State)>,
    ) -> Result<Self, ModelError> {
        let transitions = edges
            .into_iter()
            .map(|(from, to)| Transition {
                from,
                to,
                emission: None,
                weight: 1,
            })
            .collect();
        Self::new(states, initial, accepting, transitions)
    }

    /// 状態順の行列を重み付き遷移に変換する。0は辺がないことを表す。
    pub fn from_matrix(
        states: Vec<State>,
        initial: State,
        accepting: Vec<State>,
        weights: Vec<Vec<u64>>,
    ) -> Result<Self, ModelError>
    where
        State: Clone,
    {
        if weights.len() != states.len() || weights.iter().any(|row| row.len() != states.len()) {
            return Err(ModelError::InvalidMatrix);
        }
        let mut transitions = Vec::new();
        for (from, row) in states.iter().zip(weights) {
            for (to, weight) in states.iter().zip(row) {
                if weight != 0 {
                    transitions.push(Transition {
                        from: from.clone(),
                        to: to.clone(),
                        emission: None,
                        weight,
                    });
                }
            }
        }
        Self::new(states, initial, accepting, transitions)
    }

    /// 一遷移のIR射。遷移不能または正の重みがない場合は `None`。
    #[allow(clippy::type_complexity)]
    pub fn transition<'a, R>(
        &'a self,
    ) -> impl MorphismFactor<
        InputObject = Atom<(State, R::State)>,
        OutputObject = Atom<(Option<(State, Option<Emission>)>, R::State)>,
        Input = (State, R::State),
        Output = (Option<(State, Option<Emission>)>, R::State),
    > + 'a
    where
        State: Clone,
        Emission: Clone,
        R: WideRandomSource,
        R::State: 'a,
    {
        let prepare = fn_(move |(state, rng): (State, R::State)| {
            (
                self.transitions.iter().enumerate(),
                (state, Vec::new(), rng),
            )
        });
        let collect = fn_(
            |((index, edge), (state, mut candidates, rng)): (
                (usize, &Transition<State, Emission>),
                (State, Vec<(EdgeIndex, u64)>, R::State),
            )| {
                if edge.from == state {
                    candidates.push((EdgeIndex(index), edge.weight));
                }
                (state, candidates, rng)
            },
        );
        let choose = fn_(
            move |result: Result<(State, Vec<(EdgeIndex, u64)>, R::State), IterationError>| {
                let (_, candidates, rng) =
                    result.expect("finite transition scanning respects its IR step bound");
                let weighted = on_weighted(candidates);
                let (selected, next) = <WeightedChoice as Selector<_, EdgeIndex, R>>::select(
                    &WeightedChoice,
                    &weighted,
                    &rng,
                );
                let transition = selected.map(|index| {
                    let edge = &self.transitions[index];
                    (edge.to.clone(), edge.emission.clone())
                });
                (transition, next)
            },
        );
        prepare.then(fold(collect)).then(choose)
    }
}

type Running<S, E, R> = (S, Vec<E>, R);
type Outcome<E, R> = (Result<Vec<E>, GenerationError>, R);
type TransitionOutput<S, E, R> = (Option<(S, Option<E>)>, R);

/// 遷移射を有界反復し、受理または明示的な失敗で終了する。
#[allow(clippy::type_complexity)]
pub fn generate<S, E, R, Step>(
    accepting: Vec<S>,
    step: Step,
) -> impl MorphismFactor<
    InputObject = Atom<(usize, S, R)>,
    OutputObject = Atom<Outcome<E, R>>,
    Input = (usize, S, R),
    Output = Outcome<E, R>,
>
where
    S: Eq + Clone,
    Step: MorphismFactor<InputObject = Atom<(S, R)>, OutputObject = Atom<TransitionOutput<S, E, R>>>
        + Eval<Input = (S, R), Output = TransitionOutput<S, E, R>>,
{
    let initial_accepting = accepting.clone();
    let initialize = fn_object::<
        Atom<(usize, S, R)>,
        CoproductObject<TensorObject<Atom<usize>, Atom<Running<S, E, R>>>, Atom<Outcome<E, R>>>,
        _,
    >(move |(limit, state, rng)| {
        if initial_accepting.contains(&state) {
            rinj((Ok(Vec::new()), rng))
        } else {
            linj(raw_vtens!(limit, (state, Vec::new(), rng)))
        }
    });
    let split = fn_object::<Atom<Running<S, E, R>>, TensorObject<Atom<(S, R)>, Atom<Vec<E>>>, _>(
        |(state, output, rng)| raw_vtens!((state, rng), output),
    );
    let classify = fn_object::<
        TensorObject<Atom<TransitionOutput<S, E, R>>, Atom<Vec<E>>>,
        CoproductObject<Atom<Running<S, E, R>>, Atom<Outcome<E, R>>>,
        _,
    >(
        move |ptens!((transition, rng), mut output)| match transition {
            Some((next, emission)) => {
                if let Some(emission) = emission {
                    output.push(emission);
                }
                if accepting.contains(&next) {
                    rinj((Ok(output), rng))
                } else {
                    linj((next, output, rng))
                }
            }
            None => rinj((Err(GenerationError::NoTransition), rng)),
        },
    );
    let body = split.then(tens(factor(step), id())).then(classify);
    let finish = copair(
        fn_(|(_, _, rng): Running<S, E, R>| (Err(GenerationError::StepLimit), rng)),
        id::<Outcome<E, R>>(),
    );
    initialize.then(copair(bounded_iterate(body).then(finish), id()))
}
