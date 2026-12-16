//! バックエンドに依存しない圏論的操作。

/// 射の始域と終域。
pub trait Morphism {
    type InputObject;
    type OutputObject;
}

/// 中間対象が一致する射の合成。
pub trait Composition<Rhs>: Morphism
where
    Rhs: Morphism<InputObject = Self::OutputObject>,
{
    type Output: Morphism<InputObject = Self::InputObject, OutputObject = Rhs::OutputObject>;

    fn compose(self, rhs: Rhs) -> Self::Output;
}

/// 射が属するバックエンドの合成を使って、二つの射を合成する。
pub fn compose<F, G>(first: F, second: G) -> <F as Composition<G>>::Output
where
    F: Composition<G>,
    G: Morphism<InputObject = F::OutputObject>,
{
    first.compose(second)
}

#[cfg(test)]
mod tests {
    use super::{Composition, Morphism};
    use crate::dsl::ir::SyntaxCompose;
    use std::marker::PhantomData;

    struct AstArrow<Input, Output> {
        name: &'static str,
        marker: PhantomData<fn(Input) -> Output>,
    }

    impl<Input, Output> AstArrow<Input, Output> {
        fn new(name: &'static str) -> Self {
            Self {
                name,
                marker: PhantomData,
            }
        }
    }

    impl<Input, Output> Morphism for AstArrow<Input, Output> {
        type InputObject = Input;
        type OutputObject = Output;
    }

    struct AstCompose<First, Second> {
        first: First,
        second: Second,
    }

    impl<First, Second> Morphism for AstCompose<First, Second>
    where
        First: Morphism,
        Second: Morphism<InputObject = First::OutputObject>,
    {
        type InputObject = First::InputObject;
        type OutputObject = Second::OutputObject;
    }

    impl<Input, Middle, Output> Composition<AstArrow<Middle, Output>> for AstArrow<Input, Middle> {
        type Output = AstCompose<Self, AstArrow<Middle, Output>>;

        fn compose(self, rhs: AstArrow<Middle, Output>) -> Self::Output {
            AstCompose {
                first: self,
                second: rhs,
            }
        }
    }

    impl<First, Second, Next> Composition<Next> for AstCompose<First, Second>
    where
        First: Morphism,
        Second: Morphism<InputObject = First::OutputObject>,
        Next: Morphism<InputObject = Second::OutputObject>,
    {
        type Output = AstCompose<Self, Next>;

        fn compose(self, rhs: Next) -> Self::Output {
            AstCompose {
                first: self,
                second: rhs,
            }
        }
    }

    #[test]
    fn syntax_composition_builds_backend_owned_terms_without_evaluation() {
        let composed = AstArrow::<char, u32>::new("char_to_u32")
            .then(AstArrow::<u32, bool>::new("is_ascii"))
            .then(AstArrow::<bool, &'static str>::new("classify"));

        assert_eq!(composed.first.first.name, "char_to_u32");
        assert_eq!(composed.first.second.name, "is_ascii");
        assert_eq!(composed.second.name, "classify");
    }

    #[test]
    fn pipe_macro_builds_backend_owned_terms_without_evaluation() {
        let composed = crate::pipe!(
            AstArrow::<char, u32>::new("char_to_u32"),
            AstArrow::<u32, bool>::new("is_ascii"),
            AstArrow::<bool, &'static str>::new("classify"),
        );

        assert_eq!(composed.first.first.name, "char_to_u32");
        assert_eq!(composed.first.second.name, "is_ascii");
        assert_eq!(composed.second.name, "classify");
    }
}
