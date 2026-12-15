mod column;
mod morphism;
mod object;
mod value;

// 結合律を満たしたいために内部実装は左結合の正規化列が存在する。

use super::Eval;
use derive_where::derive_where;
pub use morphism::*;
pub use object::*;
use std::marker::PhantomData;
pub use value::*;

pub type Unit = Nil;

/// 左右の対象を正規化して得られるテンソル対象。
pub type TensorObject<L, R> = <<<L as Normalized>::Output as ObjectAppend<
    <R as Normalized>::Output,
>>::Output as CanonicalObject>::Object;

/// テンソル積を構成する射。
#[derive(Debug, Clone, Copy, Default)]
pub struct TensorMap<M> {
    morphisms: M,
}

impl<M> Eval for TensorMap<M>
where
    M: MorphismColumn,
    M::InputObject: ValueRepresentation<ValueColumn = M::InputValues>,
    M::OutputObject: ValueRepresentation<ValueColumn = M::OutputValues>,
{
    type Input = <M::InputObject as ObjectValue>::Value;
    type Output = <M::OutputObject as ObjectValue>::Value;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        let inputs = M::InputObject::normalize_value(input);
        let outputs = self.morphisms.apply(inputs);
        M::OutputObject::denormalize_value(outputs)
    }
}

#[derive_where(Debug, Clone, Copy, Default)]
pub struct Symmetry<L, R> {
    marker: PhantomData<fn(L, R)>,
}

impl<L, R> Symmetry<L, R> {
    pub const fn new() -> Self {
        Self {
            marker: PhantomData,
        }
    }
}

impl<L, R> Eval for Symmetry<L, R> {
    type Input = Snoc<Snoc<Nil, L>, R>;
    type Output = Snoc<Snoc<Nil, R>, L>;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        let Snoc(Snoc(Nil, left), right) = input;
        Snoc(Snoc(Nil, right), left)
    }
}

#[derive_where(Debug, Clone, Copy, Default)]
pub struct ObjectSymmetry<L, R>(PhantomData<fn(L, R)>);

impl<L, R> ObjectSymmetry<L, R> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<L, R> Eval for ObjectSymmetry<L, R>
where
    L: ValueRepresentation,
    R: ValueRepresentation,
    L::Output: ObjectAppend<R::Output>,
    R::Output: ObjectAppend<L::Output>,
    <L::Output as ObjectAppend<R::Output>>::Output: CanonicalObject,
    <R::Output as ObjectAppend<L::Output>>::Output: CanonicalObject,
    L::ValueColumn: ValueAppend<R::ValueColumn>,
    R::ValueColumn: ValueAppend<L::ValueColumn>,
    TensorObject<L, R>:
        ValueRepresentation<ValueColumn = <L::ValueColumn as ValueAppend<R::ValueColumn>>::Output>,
    TensorObject<R, L>:
        ValueRepresentation<ValueColumn = <R::ValueColumn as ValueAppend<L::ValueColumn>>::Output>,
{
    type Input = <TensorObject<L, R> as ObjectValue>::Value;
    type Output = <TensorObject<R, L> as ObjectValue>::Value;

    fn eval(&self, input: Self::Input) -> Self::Output {
        let values = TensorObject::<L, R>::normalize_value(input).0;
        let (left, right) = <L::ValueColumn as ValueAppend<R::ValueColumn>>::split(values);
        TensorObject::<R, L>::denormalize_value(TensorValue::new(right.append(left)))
    }
}

pub type Terminal = Unit;

#[derive_where(Debug, Clone, Copy, Default)]
pub struct TerminalMap<A>(PhantomData<fn(A) -> Terminal>);

impl<A> TerminalMap<A> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<A> Eval for TerminalMap<A> {
    type Input = A;
    type Output = Terminal;

    #[inline]
    fn eval(&self, _: A) -> Self::Output {
        Nil
    }
}

#[derive_where(Debug, Clone, Copy, Default)]
pub struct ObjectTerminal<O>(PhantomData<fn() -> O>);

impl<O> ObjectTerminal<O> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<O: ValueRepresentation> Eval for ObjectTerminal<O> {
    type Input = O::Value;
    type Output = Nil;

    fn eval(&self, _: Self::Input) -> Self::Output {
        Nil
    }
}

/// 終対象からの射。
///
/// 対象`B`の点を表す。
#[derive_where(Clone, Copy)]
pub struct Point<'a, B: ?Sized> {
    value: &'a B,
}

impl<B: ?Sized + std::fmt::Debug> std::fmt::Debug for Point<'_, B> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Point").field("value", &self.value).finish()
    }
}

impl<'a, B: ?Sized> Point<'a, B> {
    pub const fn new(value: &'a B) -> Self {
        Self { value }
    }
}

impl<'a, B: ?Sized> Eval for Point<'a, B> {
    type Input = Unit;
    type Output = &'a B;

    #[inline]
    fn eval(&self, _: Unit) -> Self::Output {
        self.value
    }
}
