use super::monoid::{
    CanonicalObject, MorphismFactor, Normalized, ObjectAppend, SameObject, Single, ValueAppend,
    ValueRepresentation,
};
use super::{Atom, Coproduct, CoproductObject, Eval, TensorObject, TypedValue, split_tensor};

use derive_where::derive_where;
use std::marker::PhantomData;

#[derive_where(Debug, Clone, Copy, Default)]
pub struct Identity<A>(PhantomData<A>);

impl<A> Identity<A> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<A> Eval for Identity<A> {
    type Input = A;
    type Output = A;

    #[inline]
    fn eval(&self, input: A) -> A {
        input
    }
}

#[derive_where(Debug, Clone, Copy, Default)]
pub struct ObjectIdentity<O>(PhantomData<fn() -> O>);

impl<O> ObjectIdentity<O> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<O: ValueRepresentation> Eval for ObjectIdentity<O> {
    type Input = O::Value;
    type Output = O::Value;

    fn eval(&self, input: Self::Input) -> Self::Output {
        input
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Compose<F, G> {
    pub first: F,
    pub second: G,
}

impl<F, G> Compose<F, G> {
    pub const fn new(first: F, second: G) -> Self {
        Self { first, second }
    }
}

impl<F, G> Eval for Compose<F, G>
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Input = F::Output>,
    F::OutputObject:
        SameObject<G::InputObject> + Normalized<Output = <G::InputObject as Normalized>::Output>,
{
    type Input = F::Input;
    type Output = G::Output;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        self.second.eval(self.first.eval(input))
    }
}

/// 同じ射を実行時に指定された回数まで評価する。
pub struct BoundedIterate<F, State, Output> {
    step: F,
    marker: PhantomData<fn() -> (State, Output)>,
}

impl<F, State, Output> BoundedIterate<F, State, Output> {
    pub const fn new(step: F) -> Self {
        Self {
            step,
            marker: PhantomData,
        }
    }

    pub fn step(&self) -> &F {
        &self.step
    }
}

impl<F, State, Output> Eval for BoundedIterate<F, State, Output>
where
    State: ValueRepresentation,
    Output: ValueRepresentation,
    F: MorphismFactor<InputObject = State, OutputObject = CoproductObject<State, Output>>
        + Eval<Input = State::Value, Output = Coproduct<State::Value, Output::Value>>,
    Single<Atom<usize>>: ObjectAppend<State::Output>,
    <Single<Atom<usize>> as ObjectAppend<State::Output>>::Output: CanonicalObject,
    Single<usize>: ValueAppend<State::ValueColumn>,
    TensorObject<Atom<usize>, State>: ValueRepresentation<
        ValueColumn = <Single<usize> as ValueAppend<State::ValueColumn>>::Output,
    >,
{
    type Input = <TensorObject<Atom<usize>, State> as super::ObjectValue>::Value;
    type Output = Coproduct<State::Value, Output::Value>;

    fn eval(&self, input: Self::Input) -> Self::Output {
        let (limit, initial) = split_tensor::<Atom<usize>, State>(TypedValue::new(input));
        let mut state = initial.into_inner();
        for _ in 0..limit.into_inner() {
            match self.step.eval(state) {
                Coproduct::Inl(next) => state = next,
                Coproduct::Inr(value) => return Coproduct::Inr(value),
            }
        }
        Coproduct::Inl(state)
    }
}
