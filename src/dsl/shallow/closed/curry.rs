use super::super::monoid::*;
use super::super::private::sealed;

/// テンソル対象から末尾の対象を分離する。
pub trait CurryObject<A: ValueRepresentation>: ValueRepresentation {
    type Captured: ValueRepresentation;

    fn make_input(
        captured: <Self::Captured as ObjectValue>::Value,
        argument: A::Value,
    ) -> Self::Value;
}

impl<O, A> CurryObject<A> for O
where
    O: ValueRepresentation,
    A: ValueRepresentation,
    O::Output: ObjectSplit<A::Output>,
    <O::Output as ObjectSplit<A::Output>>::Left: CanonicalObject,
    <<<O::Output as ObjectSplit<A::Output>>::Left as CanonicalObject>::Object as ValueRepresentation>::ValueColumn:
        ValueAppend<A::ValueColumn, Output = O::ValueColumn>,
{
    type Captured = <<O::Output as ObjectSplit<A::Output>>::Left as CanonicalObject>::Object;

    fn make_input(
        captured: <Self::Captured as ObjectValue>::Value,
        argument: A::Value,
    ) -> Self::Value {
        let prefix = Self::Captured::normalize_value(captured).0;
        let values = prefix.append(A::normalize_value(argument).0);
        Self::denormalize_value(TensorValue::new(values))
    }
}

pub trait CurryPrefix: ValueColumn + sealed::CurryPrefix {
    type Captured;

    fn restore(captured: Self::Captured) -> Self;
}

impl sealed::CurryPrefix for Nil {}

impl CurryPrefix for Nil {
    type Captured = Nil;

    #[inline]
    fn restore(_: Nil) -> Self {
        Nil
    }
}

impl<X> sealed::CurryPrefix for Single<X> {}
impl<X> CurryPrefix for Single<X> {
    type Captured = X;

    #[inline]
    fn restore(captured: X) -> Self {
        Snoc(Nil, captured)
    }
}

impl<P, X> sealed::CurryPrefix for Snoc<P, X> where P: ValueColumn + sealed::NonEmptyValueColumn {}
impl<P, X> CurryPrefix for Snoc<P, X>
where
    P: ValueColumn + sealed::NonEmptyValueColumn,
{
    type Captured = Snoc<P, X>;

    #[inline]
    fn restore(captured: Self::Captured) -> Self {
        captured
    }
}

pub trait CurryInput {
    type Captured;
    type Argument;

    fn make_input(captured: Self::Captured, argument: Self::Argument) -> Self;
}

impl<P, A> CurryInput for Snoc<P, A>
where
    P: CurryPrefix,
{
    type Captured = P::Captured;
    type Argument = A;

    #[inline]
    fn make_input(captured: Self::Captured, argument: A) -> Self {
        Snoc(P::restore(captured), argument)
    }
}

impl<P, A> CurryInput for TensorValue<Snoc<P, A>>
where
    P: CurryPrefix,
{
    type Captured = P::Captured;
    type Argument = A;

    #[inline]
    fn make_input(captured: Self::Captured, argument: A) -> Self {
        TensorValue(Snoc(P::restore(captured), argument))
    }
}
