mod sealed {
    pub trait Sealed {}
}

use super::{
    Apply, ApplyObject, BoundedIterate, Compose, Copair, Curry, Identity, Inl, Inr, ObjectIdentity,
    ObjectPrimitive, ObjectSymmetry, ObjectTerminal, Point, Primitive, Symmetry, TensorMap,
    TensorMorphisms, TerminalMap, monoid::AtomicFactor,
};

impl<A> sealed::Sealed for Identity<A> {}
impl<O> sealed::Sealed for ObjectIdentity<O> {}
impl<F, G> sealed::Sealed for Compose<F, G> {}
impl<F, State, Output> sealed::Sealed for BoundedIterate<F, State, Output> {}
impl<F, G> sealed::Sealed for Copair<F, G> {}
impl<L, R> sealed::Sealed for Inl<L, R> {}
impl<L, R> sealed::Sealed for Inr<L, R> {}
impl<K> sealed::Sealed for Primitive<K> {}
impl<I, O, F> sealed::Sealed for ObjectPrimitive<I, O, F> {}
impl<M> sealed::Sealed for TensorMap<M> {}
impl<M> sealed::Sealed for TensorMorphisms<M> {}
impl<F> sealed::Sealed for AtomicFactor<F> {}
impl<L, R> sealed::Sealed for Symmetry<L, R> {}
impl<L, R> sealed::Sealed for ObjectSymmetry<L, R> {}
impl<A> sealed::Sealed for TerminalMap<A> {}
impl<O> sealed::Sealed for ObjectTerminal<O> {}
impl<B: ?Sized> sealed::Sealed for Point<'_, B> {}
impl<F, A> sealed::Sealed for Curry<'_, F, A> {}
impl<Impl, A, B> sealed::Sealed for Apply<Impl, A, B> {}
impl<Impl, A, B> sealed::Sealed for ApplyObject<Impl, A, B> {}
impl<T: Eval + ?Sized> sealed::Sealed for &T {}

/// 射の評価インターフェース。
///
/// 外部の関数やクロージャは、IR の `fn_` などを使って射に変換する。
/// 外部型に直接実装することはできない。
#[doc = concat!("```compile_fail\n", include_str!("../../../tests/ui/external_eval.rs"), "\n```")]
pub trait Eval: sealed::Sealed {
    type Input;
    type Output;

    fn eval(&self, input: Self::Input) -> Self::Output;
}

impl<T> Eval for &T
where
    T: Eval + ?Sized,
{
    type Input = T::Input;
    type Output = T::Output;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        (**self).eval(input)
    }
}
