use super::*;

fn tensor2<A, B>(first: A, second: B) -> Snoc<Snoc<Nil, A>, B> {
    Snoc(Snoc(Nil, first), second)
}

fn tensor3<A, B, C>(first: A, second: B, third: C) -> Snoc<Snoc<Snoc<Nil, A>, B>, C> {
    Snoc(Snoc(Snoc(Nil, first), second), third)
}

struct FunctionSignature<I, O>(std::marker::PhantomData<fn(I) -> O>);

impl<I, O> Signature for FunctionSignature<I, O> {
    type Input = I;
    type Output = O;
}

fn function_primitive<I, O, F>(function: F) -> Primitive<TypedAdapter<FunctionSignature<I, O>, F>>
where
    F: Fn(I) -> O,
{
    Primitive::new(TypedAdapter::new(function))
}

mod basic;
mod clone;
mod coproduct;
mod fixtures;
mod laws;
mod ownership;
mod primitive;
mod tensor_strictness;
mod type_combinations;
mod type_inference;
mod typed_adapter;
