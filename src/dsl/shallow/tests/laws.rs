use super::fixtures::*;
use super::*;
use proptest::prelude::*;

// 圏論的な法則の確認。

proptest! {
    #[test]
    fn arbitrary_factor_list_maps_each_input_position(
        first in -10_000i32..10_000,
        second in -10_000i32..10_000,
        third in -10_000i32..10_000,
        fourth in -10_000i32..10_000,
    ) {
        let tensor = TensorMap::from_morphisms(
            Snoc(Snoc(Snoc(Snoc(Nil, Increment), Double), AddTen), MultiplyTen)
        );

        prop_assert_eq!(
            tensor.eval(Snoc(Snoc(Snoc(Snoc(Nil, first), second), third), fourth)),
            Snoc(Snoc(Snoc(Snoc(Nil, first + 1), second * 2), third + 10), fourth * 10),
        );
    }

    #[test]
    fn composition_is_associative(
        x in -10_000i32..10_000
    ) {
        let left = Compose::new(
            Compose::new(Increment, Double),
            AddTen,
        );

        let right = Compose::new(
            Increment,
            Compose::new(Double, AddTen),
        );

        prop_assert_eq!(left.eval(x), right.eval(x));
    }

    #[test]
    fn identity_is_left_identity(
        x in any::<i32>()
    ) {
        let composition =
            Compose::new(Identity::new(), Increment);

        prop_assert_eq!(
            composition.eval(x),
            Increment.eval(x)
        );
    }

    #[test]
    fn identity_is_right_identity(
        x in any::<i32>()
    ) {
        let composition =
            Compose::new(Increment, Identity::new());

        prop_assert_eq!(
            composition.eval(x),
            Increment.eval(x)
        );
    }
}

// モノイド圏の法則

proptest! {
    #[test]
    fn tensor_map_preserves_identity(
        x in any::<i32>(),
        y in any::<i32>(),
    ) {
        let identity = Identity::new();
        let tensor = TensorMap::new_ref(&identity, &identity);

        prop_assert_eq!(
            tensor.eval(tensor2(x, y)),
            tensor2(x, y)
        );
    }

    #[test]
    fn tensor_map_preserves_composition(
        x in -100_000i32..100_000,
        y in -100_000i32..100_000,
    ) {
        let increment = Increment;
        let add_ten = AddTen;
        let double = Double;
        let multiply_ten = MultiplyTen;
        let left = Compose::new(
            TensorMap::new_ref(&increment, &add_ten),
            TensorMap::new_ref(&double, &multiply_ten),
        );

        let increment_then_double = Compose::new(&increment, &double);
        let add_then_multiply = Compose::new(&add_ten, &multiply_ten);
        let right = TensorMap::new(
            &increment_then_double,
            &add_then_multiply,
        );

        prop_assert_eq!(
            left.eval(tensor2(x, y)),
            right.eval(tensor2(x, y))
        );
    }
}

// 対称性の法則

proptest! {
    #[test]
    fn symmetry_is_self_inverse(
        x in any::<i32>(),
        y in any::<i32>(),
    ) {
        let symmetry = Symmetry::new();
        let composition = Compose::new(symmetry, symmetry);

        prop_assert_eq!(
            composition.eval(tensor2(x, y)),
            tensor2(x, y)
        );
    }

    #[test]
    fn symmetry_is_natural(
        x in -1_000_000i32..1_000_000,
        y in -1_000_000i32..1_000_000,
    ) {
        let increment = Increment;
        let add_ten = AddTen;
        let left = Compose::new(
            TensorMap::new_ref(&increment, &add_ten),
            Symmetry::new(),
        );

        let add_ten = AddTen;
        let increment = Increment;
        let right = Compose::new(
            Symmetry::new(),
            TensorMap::new_ref(&add_ten, &increment),
        );

        prop_assert_eq!(
            left.eval(tensor2(x, y)),
            right.eval(tensor2(x, y))
        );
    }
}

// 余積の法則

proptest! {
    #[test]
    fn copair_respects_left_injection(
        x in any::<i32>()
    ) {
        let copair = Copair::new(AddTen, MultiplyTen);
        let injection = Inl::<Atom<i32>, Atom<i32>>::new();

        let composition = Compose::new(injection, copair);

        prop_assert_eq!(
            composition.eval(x),
            AddTen.eval(x)
        );
    }

    #[test]
    fn copair_respects_right_injection(
        x in -100_000i32..100_000
    ) {
        let copair = Copair::new(AddTen, MultiplyTen);
        let injection = Inr::<Atom<i32>, Atom<i32>>::new();

        let composition = Compose::new(injection, copair);

        prop_assert_eq!(
            composition.eval(x),
            MultiplyTen.eval(x)
        );
    }

    #[test]
    fn copair_is_natural_in_its_output(
        x in -100_000i32..100_000,
        y in -100_000i32..100_000,
    ) {
        let left = Copair::new(AddTen, MultiplyTen);
        let post = Double;

        let compose_after_copair = Compose::new(left, post);
        let compose_each_branch = Copair::new(
            Compose::new(AddTen, Double),
            Compose::new(MultiplyTen, Double),
        );

        prop_assert_eq!(
            compose_after_copair.eval(Coproduct::Inl(x)),
            compose_each_branch.eval(Coproduct::Inl(x)),
        );
        prop_assert_eq!(
            compose_after_copair.eval(Coproduct::Inr(y)),
            compose_each_branch.eval(Coproduct::Inr(y)),
        );
    }

    #[test]
    fn terminal_map_is_unique_after_any_morphism(
        x in any::<i32>()
    ) {
        let discard_after_increment = Compose::new(Increment, TerminalMap::new());
        let discard = TerminalMap::new();

        prop_assert_eq!(discard_after_increment.eval(x), discard.eval(x));
    }
}

// 閉構造

proptest! {
    #[test]
    fn curry_satisfies_beta_law(
        x in -100_000i32..100_000,
        y in -100_000i32..100_000,
    ) {
        let curry = Curry::<_, Atom<i32>>::new(&AddPair);
        let function = curry.eval(x);

        let apply = Apply::<_, i32, i32>::new();
        let actual = apply.eval(tensor2(function, y));
        let expected = AddPair.eval(tensor2(x, y));

        prop_assert_eq!(actual, expected);
    }

    #[test]
    fn curry_is_natural_in_output(
        x in -10_000i32..10_000,
        y in -10_000i32..10_000,
    ) {
        let curried = Curry::<_, Atom<i32>>::new(&AddPair);
        let left_apply = Apply::<_, i32, i32>::new();
        let left = MultiplyTen.eval(
            left_apply.eval(tensor2(curried.eval(x), y))
        );

        let composed = Compose::new(AddPair, MultiplyTen);
        let right_apply = Apply::<_, i32, i32>::new();
        let right = right_apply.eval(tensor2(
            Curry::<_, Atom<i32>>::new(&composed).eval(x),
            y,
        ));

        prop_assert_eq!(left, right);
    }

    #[test]
    fn curry_is_natural_in_input(
        x in -10_000i32..10_000,
        y in -10_000i32..10_000,
    ) {
        let double_first = ObjectPrimitive::<PairObject, PairObject, _>::new(
            |Snoc(Snoc(Nil, first), second): Snoc<Snoc<Nil, i32>, i32>| {
                Snoc(Snoc(Nil, first * 2), second)
            },
        );
        let transformed = Compose::new(double_first, AddPair);

        let left_apply = Apply::<_, i32, i32>::new();
        let left = left_apply.eval(tensor2(
            Curry::<_, Atom<i32>>::new(&transformed).eval(x),
            y,
        ));

        let right_apply = Apply::<_, i32, i32>::new();
        let right = right_apply.eval(tensor2(
            Curry::<_, Atom<i32>>::new(&AddPair).eval(Double.eval(x)),
            y,
        ));

        prop_assert_eq!(left, right);
    }
}
