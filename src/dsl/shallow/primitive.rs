pub mod adapter;
pub mod traits;

#[cfg(test)]
mod tests;

pub use adapter::{Adapter, TypedAdapter};
pub use traits::{Kernel, Signature};

use super::{Eval, ObjectValue, ValueRepresentation};
use derive_where::derive_where;
use std::marker::PhantomData;

/// 具体的な処理を担う基本単位。
#[derive(Default, Debug, Clone, Copy)]
pub struct Primitive<K> {
    pub kernel: K,
}

impl<K: Kernel> Primitive<K> {
    /// KernelからPrimitiveを生成する。
    pub const fn new(kernel: K) -> Self {
        Self { kernel }
    }
}

impl<K: Kernel> Eval for Primitive<K> {
    type Input = <K::Signature as Signature>::Input;
    type Output = <K::Signature as Signature>::Output;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        self.kernel.execute(input)
    }
}

/// 入出力の圏の対象を明示した関数。
#[derive_where(Debug, Clone, Copy; F)]
pub struct ObjectPrimitive<I, O, F> {
    function: F,
    marker: PhantomData<fn(I) -> O>,
}

impl<I, O, F> ObjectPrimitive<I, O, F>
where
    I: ValueRepresentation,
    O: ValueRepresentation,
    F: Fn(I::Value) -> O::Value,
{
    pub const fn new(function: F) -> Self {
        Self {
            function,
            marker: PhantomData,
        }
    }
}

impl<I, O, F> Eval for ObjectPrimitive<I, O, F>
where
    I: ValueRepresentation,
    O: ValueRepresentation,
    F: Fn(I::Value) -> O::Value,
{
    type Input = <I as ObjectValue>::Value;
    type Output = <O as ObjectValue>::Value;

    fn eval(&self, input: Self::Input) -> Self::Output {
        (self.function)(input)
    }
}
