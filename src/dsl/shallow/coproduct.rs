use super::{Eval, MorphismFactor, Normalized, ObjectValue, SameObject, ValueRepresentation};
use derive_where::derive_where;
use std::marker::PhantomData;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Coproduct<A, B> {
    Inl(A),
    Inr(B),
}

/// 二つの圏の対象の余積。
#[derive_where(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CoproductObject<L, R>(PhantomData<fn() -> (L, R)>);

#[derive(Debug, Clone, Copy, Default)]
pub struct Copair<F, G> {
    pub left: F,
    pub right: G,
}

impl<F, G> Copair<F, G> {
    pub const fn new(left: F, right: G) -> Self {
        Self { left, right }
    }
}

impl<F, G> Eval for Copair<F, G>
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Output = F::Output>,
    F::OutputObject:
        SameObject<G::OutputObject> + Normalized<Output = <G::OutputObject as Normalized>::Output>,
{
    type Input = Coproduct<F::Input, G::Input>;
    type Output = F::Output;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        match input {
            Coproduct::Inl(value) => self.left.eval(value),
            Coproduct::Inr(value) => self.right.eval(value),
        }
    }
}

#[derive_where(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Inl<L, R>(PhantomData<fn(L) -> R>);

impl<L, R> Inl<L, R> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<L: ValueRepresentation, R: ValueRepresentation> Eval for Inl<L, R> {
    type Input = <L as ObjectValue>::Value;
    type Output = Coproduct<L::Value, R::Value>;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        Coproduct::Inl(input)
    }
}

#[derive_where(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Inr<L, R>(PhantomData<fn(L) -> R>);

impl<L, R> Inr<L, R> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<L: ValueRepresentation, R: ValueRepresentation> Eval for Inr<L, R> {
    type Input = <R as ObjectValue>::Value;
    type Output = Coproduct<L::Value, R::Value>;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        Coproduct::Inr(input)
    }
}
