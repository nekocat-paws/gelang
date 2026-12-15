use crate::dsl::ir::*;

/// 生成された各値を保持しながら、状態を持つ射を合成する。
///
/// `first` が `I → (A, S)`、`next` が `S → (B, S)` のとき、
/// 結果は `I → ((A, B), S)` となる。
#[allow(clippy::type_complexity)]
pub trait SyntaxState: MorphismFactor + Sized {
    fn then_state<State, Value, NextValue, Next>(
        self,
        next: Next,
    ) -> impl MorphismFactor<
        InputObject = Self::InputObject,
        OutputObject = Atom<((Value, NextValue), State)>,
        Input = Self::Input,
        Output = ((Value, NextValue), State),
    >
    where
        Self: Eval<Output = (Value, State)> + MorphismFactor<OutputObject = Atom<(Value, State)>>,
        Next: Eval<Input = State, Output = (NextValue, State)>
            + MorphismFactor<InputObject = Atom<State>, OutputObject = Atom<(NextValue, State)>>,
    {
        let split = fn_object::<Atom<(Value, State)>, TensorObject<Atom<Value>, Atom<State>>, _>(
            |(value, state)| raw_vtens!(value, state),
        );
        let join = fn_object::<
            TensorObject<Atom<Value>, Atom<(NextValue, State)>>,
            Atom<((Value, NextValue), State)>,
            _,
        >(|ptens!(value, (next_value, state))| ((value, next_value), state));

        self.then(split)
            .then(tens(id::<Value>(), factor(next)))
            .then(join)
    }
}

impl<T: MorphismFactor> SyntaxState for T {}

#[cfg(test)]
mod tests;
