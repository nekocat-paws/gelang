use super::*;

#[test]
fn coproduct_preserves_structured_branch_objects() {
    type Pair = TensorObject<Atom<i32>, Atom<i32>>;
    let sum = fn_object::<Pair, Atom<i32>, _>(|ptens!(a, b)| a + b);
    let fallback = fn_(|flag: bool| i32::from(flag));
    let dispatch = copair(sum, fallback);
    let inject = inl_object::<Pair, Atom<bool>>();

    assert_eq!(inject.then(dispatch).ev(raw_vtens!(20, 22)), 42);
}

#[test]
fn coproduct_object_is_a_single_tensor_factor() {
    type Pair = TensorObject<Atom<i32>, Atom<i32>>;
    let inject = inl_object::<Pair, Atom<bool>>();
    let arrow = tens(inject, id::<char>());
    let pair = raw_vtens!(1, 2);

    assert_eq!(
        arrow.ev(raw_vtens!(1, 2, 'x')),
        raw_vtens!(linj::<_, bool>(pair), 'x')
    );
}

#[test]
fn copair_applies_left_morphism() {
    let left = fn_(|n: i32| n.to_string());
    let right = fn_(|b: bool| b.to_string());

    let morphism = copair(left, right);

    assert_eq!(morphism.ev(Coproduct::Inl(42)), "42".to_string(),);
}

#[test]
fn copair_applies_right_morphism() {
    let left = fn_(|n: i32| n.to_string());
    let right = fn_(|b: bool| b.to_string());

    let morphism = copair(left, right);

    assert_eq!(morphism.ev(Coproduct::Inr(true)), "true".to_string(),);
}

#[test]
fn coprod_preserves_left_branch() {
    let left = fn_(|n: i32| n * 2);
    let right = fn_(|s: String| s.len());

    let morphism = coprod(left, right);

    assert_eq!(morphism.ev(Coproduct::Inl(21)), Coproduct::Inl(42),);
}

#[test]
fn coprod_preserves_right_branch() {
    let left = fn_(|n: i32| n * 2);
    let right = fn_(|s: String| s.len());

    let morphism = coprod(left, right);

    assert_eq!(
        morphism.ev(Coproduct::Inr("meow".to_string())),
        Coproduct::Inr(4),
    );
}
