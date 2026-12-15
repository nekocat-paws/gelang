use super::super::private::sealed;
use super::TensorObject;
use super::column::impl_column_append;
use super::object::*;
use crate::dsl::shallow::{Callable, Coproduct, CoproductObject, Function, Hom, HomObject};

/// 正規化された値列。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TensorValue<C>(pub(crate) C);

impl<C> TensorValue<C> {
    pub const fn new(value: C) -> Self {
        Self(value)
    }

    pub fn into_inner(self) -> C {
        self.0
    }

    pub fn as_inner(&self) -> &C {
        &self.0
    }
}

/// 二項テンソル対象式に対応する、二項構造の値。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValueTensor<L, R>(pub L, pub R);

impl<L, R> ValueTensor<L, R> {
    pub const fn new(left: L, right: R) -> Self {
        Self(left, right)
    }

    pub fn into_inner(self) -> (L, R) {
        (self.0, self.1)
    }
}

pub trait ValueColumn: sealed::ValueColumn {}

impl sealed::ValueColumn for Nil {}
impl ValueColumn for Nil {}

impl<P, A> sealed::ValueColumn for Snoc<P, A> where P: ValueColumn {}

impl<P, A> ValueColumn for Snoc<P, A> where P: ValueColumn {}

pub trait ValueAppend<R: ValueColumn>: ValueColumn + Sized {
    type Output: ValueColumn;

    fn append(self, right: R) -> Self::Output;

    fn split(value: Self::Output) -> (Self, R);
}

impl<P, A> sealed::NonEmptyValueColumn for Snoc<P, A> where P: ValueColumn {}

impl_column_append!(ValueColumn, ValueAppend);

pub trait ObjectValue {
    type Value;
    type Values: ValueColumn;
}

impl<A> ObjectValue for Atom<A> {
    type Value = A;
    type Values = Single<A>;
}

impl<L: ValueRepresentation, R: ValueRepresentation> ObjectValue for CoproductObject<L, R> {
    type Value = Coproduct<L::Value, R::Value>;
    type Values = Single<Self::Value>;
}

impl<A, B, Impl> ObjectValue for HomObject<A, B, Impl>
where
    A: ValueRepresentation,
    B: ValueRepresentation,
    Impl: Callable<A::Value, Output = B::Value>,
{
    type Value = Function<Hom<A::Value, B::Value>, Impl>;
    type Values = Single<Self::Value>;
}

impl ObjectValue for Nil {
    type Value = Nil;
    type Values = Nil;
}

pub trait ObjectColumnValues: ObjectColumn {
    type Values: ValueColumn;
}

impl ObjectColumnValues for Nil {
    type Values = Nil;
}

impl<P, A> ObjectColumnValues for Snoc<P, Atom<A>>
where
    P: ObjectColumnValues,
{
    type Values = Snoc<P::Values, A>;
}

impl<P, L, R> ObjectColumnValues for Snoc<P, CoproductObject<L, R>>
where
    P: ObjectColumnValues,
    L: ValueRepresentation,
    R: ValueRepresentation,
{
    type Values = Snoc<P::Values, Coproduct<L::Value, R::Value>>;
}

impl<P, A, B, Impl> ObjectColumnValues for Snoc<P, HomObject<A, B, Impl>>
where
    P: ObjectColumnValues,
    A: ValueRepresentation,
    B: ValueRepresentation,
    Impl: Callable<A::Value, Output = B::Value>,
{
    type Values = Snoc<P::Values, Function<Hom<A::Value, B::Value>, Impl>>;
}

impl<P, A, B> ObjectValue for TensorObjects<Snoc<Snoc<P, A>, B>>
where
    Snoc<Snoc<P, A>, B>: ObjectColumnValues,
{
    type Value = <Snoc<Snoc<P, A>, B> as ObjectColumnValues>::Values;
    type Values = <Snoc<Snoc<P, A>, B> as ObjectColumnValues>::Values;
}

pub trait ValueRepresentation: Normalized + ObjectValue<Values = Self::ValueColumn> {
    type ValueColumn: ValueColumn;

    fn normalize_value(value: Self::Value) -> TensorValue<Self::ValueColumn>;

    fn denormalize_value(value: TensorValue<Self::ValueColumn>) -> Self::Value;
}

/// 圏の対象を明示した値。テンソル値も Atom として包める。
pub struct TypedValue<O: ValueRepresentation> {
    value: O::Value,
}

#[doc(hidden)]
#[diagnostic::on_unimplemented(
    message = "`vtens!` requires a value with an explicit object",
    note = "wrap an atomic value with `atom(value)`, or pass an existing `TypedValue`"
)]
pub trait TensorOperand: sealed::TensorOperand {
    type Object: ValueRepresentation;

    fn into_typed(self) -> TypedValue<Self::Object>;
}

impl<O: ValueRepresentation> sealed::TensorOperand for TypedValue<O> {}

impl<O: ValueRepresentation> TensorOperand for TypedValue<O> {
    type Object = O;

    fn into_typed(self) -> TypedValue<O> {
        self
    }
}

impl<O: ValueRepresentation> TypedValue<O> {
    pub const fn new(value: O::Value) -> Self {
        Self { value }
    }

    pub fn into_inner(self) -> O::Value {
        self.value
    }

    pub fn as_inner(&self) -> &O::Value {
        &self.value
    }
}

/// Rust の値を一つの Atom として扱う。
pub const fn atom<T>(value: T) -> TypedValue<Atom<T>> {
    TypedValue::new(value)
}

/// 明示された対象に従って値を正規化して結合する。
pub fn tensor_value<L, R>(
    left: TypedValue<L>,
    right: TypedValue<R>,
) -> TypedValue<TensorObject<L, R>>
where
    L: ValueRepresentation,
    R: ValueRepresentation,
    L::Output: ObjectAppend<R::Output>,
    <L::Output as ObjectAppend<R::Output>>::Output: CanonicalObject,
    L::ValueColumn: ValueAppend<R::ValueColumn>,
    TensorObject<L, R>:
        ValueRepresentation<ValueColumn = <L::ValueColumn as ValueAppend<R::ValueColumn>>::Output>,
{
    let values = L::normalize_value(left.value)
        .0
        .append(R::normalize_value(right.value).0);
    TypedValue::new(TensorObject::<L, R>::denormalize_value(TensorValue(values)))
}

/// 正規化されたテンソル値を、指定した対象の境界で分割する。
pub fn split_tensor<L, R>(value: TypedValue<TensorObject<L, R>>) -> (TypedValue<L>, TypedValue<R>)
where
    L: ValueRepresentation,
    R: ValueRepresentation,
    L::Output: ObjectAppend<R::Output>,
    <L::Output as ObjectAppend<R::Output>>::Output: CanonicalObject,
    L::ValueColumn: ValueAppend<R::ValueColumn>,
    TensorObject<L, R>:
        ValueRepresentation<ValueColumn = <L::ValueColumn as ValueAppend<R::ValueColumn>>::Output>,
{
    let values = TensorObject::<L, R>::normalize_value(value.value).0;
    let (left, right) = <L::ValueColumn as ValueAppend<R::ValueColumn>>::split(values);
    (
        TypedValue::new(L::denormalize_value(TensorValue(left))),
        TypedValue::new(R::denormalize_value(TensorValue(right))),
    )
}

impl<A> ValueRepresentation for Atom<A> {
    type ValueColumn = Single<A>;

    #[inline]
    fn normalize_value(value: A) -> TensorValue<Self::ValueColumn> {
        TensorValue(Snoc(Nil, value))
    }

    #[inline]
    fn denormalize_value(value: TensorValue<Self::ValueColumn>) -> A {
        let Snoc(Nil, value) = value.0;
        value
    }
}

impl<L: ValueRepresentation, R: ValueRepresentation> ValueRepresentation for CoproductObject<L, R> {
    type ValueColumn = Single<Self::Value>;

    fn normalize_value(value: Self::Value) -> TensorValue<Self::ValueColumn> {
        TensorValue(Snoc(Nil, value))
    }

    fn denormalize_value(value: TensorValue<Self::ValueColumn>) -> Self::Value {
        let Snoc(Nil, value) = value.0;
        value
    }
}

impl<A, B, Impl> ValueRepresentation for HomObject<A, B, Impl>
where
    A: ValueRepresentation,
    B: ValueRepresentation,
    Impl: Callable<A::Value, Output = B::Value>,
{
    type ValueColumn = Single<Self::Value>;

    fn normalize_value(value: Self::Value) -> TensorValue<Self::ValueColumn> {
        TensorValue(Snoc(Nil, value))
    }

    fn denormalize_value(value: TensorValue<Self::ValueColumn>) -> Self::Value {
        let Snoc(Nil, value) = value.0;
        value
    }
}

impl ValueRepresentation for Nil {
    type ValueColumn = Nil;

    #[inline]
    fn normalize_value(_: Nil) -> TensorValue<Nil> {
        TensorValue(Nil)
    }

    #[inline]
    fn denormalize_value(_: TensorValue<Nil>) -> Nil {
        Nil
    }
}

impl<P, A, B> ValueRepresentation for TensorObjects<Snoc<Snoc<P, A>, B>>
where
    Snoc<Snoc<P, A>, B>: ObjectColumnValues,
{
    type ValueColumn = <Snoc<Snoc<P, A>, B> as ObjectColumnValues>::Values;

    #[inline]
    fn normalize_value(value: Self::Value) -> TensorValue<Self::ValueColumn> {
        TensorValue(value)
    }

    #[inline]
    fn denormalize_value(value: TensorValue<Self::ValueColumn>) -> Self::Value {
        value.0
    }
}
