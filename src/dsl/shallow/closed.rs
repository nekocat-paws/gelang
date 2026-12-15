mod curry;
mod function;

use super::monoid::*;
use super::{Eval, MorphismFactor};
use derive_where::derive_where;
use std::marker::PhantomData;

pub use curry::{CurryInput, CurryObject, CurryPrefix};
pub use function::{Callable, Curried, Function};

#[derive_where(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hom<A, B>(PhantomData<fn(A) -> B>);

/// 対象の組と実装表現を持つ内部 Hom 対象。
#[derive_where(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HomObject<A, B, Impl>(PhantomData<fn(A, Impl) -> B>);

#[derive_where(Debug; F)]
#[derive_where(Clone, Copy; &'a F)]
pub struct Curry<'a, F, A> {
    function: &'a F,
    marker: PhantomData<fn(A)>,
}

impl<'a, F, A> Curry<'a, F, A> {
    pub fn new(function: &'a F) -> Self {
        Self {
            function,
            marker: PhantomData,
        }
    }
}

impl<'a, F, A> Eval for Curry<'a, F, A>
where
    F: MorphismFactor,
    A: ValueRepresentation,
    F::InputObject: CurryObject<A>,
{
    type Input = <<F::InputObject as CurryObject<A>>::Captured as ObjectValue>::Value;
    type Output = Function<Hom<A::Value, F::Output>, Curried<'a, F, Self::Input, A>>;

    #[inline]
    fn eval(&self, captured: Self::Input) -> Self::Output {
        Function::new(Curried {
            function: self.function,
            captured,
            marker: PhantomData,
        })
    }
}

#[derive_where(Debug, Clone, Copy, Default)]
pub struct Apply<Impl, A, B> {
    marker: PhantomData<fn(Impl, A) -> B>,
}

impl<Impl, A, B> Apply<Impl, A, B> {
    pub const fn new() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}

impl<Impl, A, B> Eval for Apply<Impl, A, B>
where
    Impl: Callable<A, Output = B>,
{
    type Input = Snoc<Snoc<Nil, Function<Hom<A, B>, Impl>>, A>;
    type Output = B;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        let ValueTensor(function, argument) = {
            let Snoc(Snoc(Nil, function), argument) = input;
            ValueTensor(function, argument)
        };
        function.implementation.call(argument)
    }
}

/// 複合対象を引数や戻り値に持つ Hom の評価。
#[derive_where(Debug, Clone, Copy, Default)]
pub struct ApplyObject<Impl, A, B> {
    marker: PhantomData<fn(Impl, A) -> B>,
}

impl<Impl, A, B> ApplyObject<Impl, A, B> {
    pub const fn new() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}

impl<Impl, A, B> Eval for ApplyObject<Impl, A, B>
where
    A: ValueRepresentation,
    B: ValueRepresentation,
    Impl: Callable<A::Value, Output = B::Value>,
    Single<HomObject<A, B, Impl>>: ObjectAppend<A::Output>,
    <Single<HomObject<A, B, Impl>> as ObjectAppend<A::Output>>::Output: CanonicalObject,
    Single<Function<Hom<A::Value, B::Value>, Impl>>: ValueAppend<A::ValueColumn>,
    TensorObject<HomObject<A, B, Impl>, A>: ValueRepresentation<
        ValueColumn = <Single<Function<Hom<A::Value, B::Value>, Impl>> as ValueAppend<
            A::ValueColumn,
        >>::Output,
    >,
{
    type Input = <TensorObject<HomObject<A, B, Impl>, A> as ObjectValue>::Value;
    type Output = B::Value;

    fn eval(&self, input: Self::Input) -> Self::Output {
        let values = TensorObject::<HomObject<A, B, Impl>, A>::normalize_value(input).0;
        let (Snoc(Nil, function), argument) =
            <Single<Function<Hom<A::Value, B::Value>, Impl>> as ValueAppend<A::ValueColumn>>::split(
                values,
            );
        function
            .implementation
            .call(A::denormalize_value(TensorValue::new(argument)))
    }
}
