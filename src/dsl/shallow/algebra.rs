use crate::dsl::ir::algebra::{Composition, Morphism};

use super::monoid::Normalized;
use super::{Eval, MorphismFactor, SameObject, category::Compose};

impl<T: MorphismFactor> Morphism for T {
    type InputObject = <T::InputObject as Normalized>::Output;
    type OutputObject = <T::OutputObject as Normalized>::Output;
}

impl<F, G> Composition<G> for F
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Input = F::Output>,
    F::OutputObject:
        SameObject<G::InputObject> + Normalized<Output = <G::InputObject as Normalized>::Output>,
{
    type Output = Compose<F, G>;

    fn compose(self, rhs: G) -> Self::Output {
        Compose::new(self, rhs)
    }
}
