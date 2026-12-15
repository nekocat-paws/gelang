//! 関数を`Primitive`として利用するラッパー。

use derive_where::derive_where;
use std::marker::PhantomData;

use super::{Kernel, Signature};

#[derive(Default, Debug, Clone, Copy)]
pub struct Adapter<F> {
    function: F,
}

impl<F> Adapter<F> {
    pub const fn new(function: F) -> Self {
        Self { function }
    }

    pub fn call<Input, Output>(&self, input: Input) -> Output
    where
        F: Fn(Input) -> Output,
    {
        (self.function)(input)
    }
}

impl<F> From<F> for Adapter<F> {
    fn from(function: F) -> Self {
        Self::new(function)
    }
}

#[derive_where(Debug, Clone, Copy, Default; F)]
pub struct TypedAdapter<S, F> {
    adapter: Adapter<F>,
    signature: PhantomData<fn() -> S>,
}

impl<S, F> TypedAdapter<S, F>
where
    S: Signature,
    F: Fn(S::Input) -> S::Output,
{
    pub const fn new(function: F) -> Self {
        Self {
            adapter: Adapter::new(function),
            signature: PhantomData,
        }
    }
}

impl<S, F> Kernel for TypedAdapter<S, F>
where
    S: Signature,
    F: Fn(S::Input) -> S::Output,
{
    type Signature = S;

    #[inline]
    fn execute(&self, input: S::Input) -> S::Output {
        self.adapter.call(input)
    }
}
