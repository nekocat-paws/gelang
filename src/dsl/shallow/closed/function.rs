use super::super::{MorphismFactor, ObjectValue, ValueRepresentation};
use super::curry::CurryObject;
use derive_where::derive_where;
use std::marker::PhantomData;

#[derive_where(Debug, Clone, Copy, PartialEq, Eq; F)]
pub struct Function<H, F> {
    pub(super) implementation: F,
    marker: PhantomData<fn() -> H>,
}

impl<H, F> Function<H, F> {
    pub(super) fn new(implementation: F) -> Self {
        Self {
            implementation,
            marker: PhantomData,
        }
    }
}

#[derive_where(Debug; F, X)]
#[derive_where(Clone; X)]
#[derive_where(Copy; X)]
pub struct Curried<'a, F, X, A> {
    pub(super) function: &'a F,
    pub(super) captured: X,
    pub(super) marker: PhantomData<fn(A)>,
}

mod private {
    pub trait Sealed {}
}

pub trait Callable<A>: private::Sealed {
    type Output;

    fn call(self, argument: A) -> Self::Output;
}

impl<'a, F, X, A> private::Sealed for Curried<'a, F, X, A>
where
    F: MorphismFactor,
    A: ValueRepresentation,
    F::InputObject: CurryObject<A>,
    <F::InputObject as CurryObject<A>>::Captured: ObjectValue<Value = X>,
{
}

impl<'a, F, X, A> Callable<A::Value> for Curried<'a, F, X, A>
where
    F: MorphismFactor,
    A: ValueRepresentation,
    F::InputObject: CurryObject<A>,
    <F::InputObject as CurryObject<A>>::Captured: ObjectValue<Value = X>,
{
    type Output = F::Output;

    #[inline]
    fn call(self, argument: A::Value) -> Self::Output {
        self.function
            .eval(F::InputObject::make_input(self.captured, argument))
    }
}
