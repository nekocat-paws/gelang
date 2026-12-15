use super::support::{add_one, add_ten, double};
use conlang_generator::dsl::ir::*;

#[test]
fn tensor2_is_normalized() {
    let first = fn_(add_one as fn(i32) -> i32);
    let second = fn_(double as fn(i32) -> i32);
    let tensor = tens(first, second);
    let _ = tensor;
}

#[test]
fn tensor_method_and_function_are_equivalent() {
    let first = fn_(add_one as fn(i32) -> i32);
    let second = fn_(double as fn(i32) -> i32);
    let method = first.tens(second);

    let left = fn_(add_one as fn(i32) -> i32);
    let right = fn_(double as fn(i32) -> i32);
    let function = tens(left, right);

    assert_eq!(method.ev(raw_vtens!(3, 4)), raw_vtens!(4, 8));
    assert_eq!(function.ev(raw_vtens!(3, 4)), raw_vtens!(4, 8));
}

#[test]
fn free_tens_owns_copyable_arrows() {
    let left = fn_(add_one);
    let right = fn_(double);
    let tensor = tens(left, right);

    assert_eq!(left.ev(3), 4);
    assert_eq!(right.ev(4), 8);
    assert_eq!(tensor.ev(raw_vtens!(3, 4)), raw_vtens!(4, 8));
}

#[test]
fn non_copy_tensor_can_borrow_arrows() {
    let offset = String::from("!");
    let first = fn_(move |value: i32| value + offset.len() as i32);
    let second = fn_(double);
    let tensor = (&first).tens(&second);

    assert_eq!(first.ev(3), 4);
    assert_eq!(tensor.ev(raw_vtens!(3, 4)), raw_vtens!(4, 8));
}

#[test]
fn tensor_composes_left_to_right() {
    let first_left = fn_(add_one as fn(i32) -> i32);
    let first_right = fn_(double as fn(i32) -> i32);
    let first = first_left.tens(first_right);
    let second_left = fn_(double as fn(i32) -> i32);
    let second_right = fn_(add_ten as fn(i32) -> i32);
    let second = second_left.tens(second_right);

    let pipeline = first.then(second);

    assert_eq!(pipeline.ev(raw_vtens!(3, 4)), raw_vtens!(8, 18));
}

#[test]
fn tensor_composition_order_is_consistent() {
    let first_left = fn_(add_one as fn(i32) -> i32);
    let first_right = fn_(double as fn(i32) -> i32);
    let first = first_left.tens(first_right);
    let second_left = fn_(double as fn(i32) -> i32);
    let second_right = fn_(add_ten as fn(i32) -> i32);
    let second = second_left.tens(second_right);

    let composed_first = first.then(second);
    let composed_second = second.comp(first);
    assert_eq!(
        composed_first.ev(raw_vtens!(3, 4)),
        composed_second.ev(raw_vtens!(3, 4))
    );
}

#[test]
fn tensor_supports_heterogeneous_types() {
    let stringify = fn_(|x: i32| x.to_string());
    let invert = fn_(|x: bool| !x);
    let count = fn_(|x: String| x.len());

    let first = stringify.tens(invert);
    let tensor = first.tens(count);

    assert_eq!(
        tensor.ev(raw_vtens!(42, true, "word".to_string())),
        raw_vtens!(String::from("42"), false, 4),
    );
}

#[test]
fn tensor_supports_four_factors() {
    let first = fn_(|x: i32| x + 1);
    let invert = fn_(|x: bool| !x);
    let length = fn_(|x: String| x.len());
    let uppercase = fn_(|x: char| x.to_ascii_uppercase());
    let second = first.tens(invert);
    let third = second.tens(length);
    let tensor = third.tens(uppercase);

    assert_eq!(
        tensor.ev(raw_vtens!(1, true, "abc".to_string(), 'q')),
        raw_vtens!(2, false, 3, 'Q'),
    );
}

#[test]
fn tensor_supports_five_factors() {
    let first = fn_(|x: i32| x + 1);
    let second_arrow = fn_(|x: i32| x + 2);
    let third_arrow = fn_(|x: i32| x + 3);
    let fourth_arrow = fn_(|x: i32| x + 4);
    let fifth_arrow = fn_(|x: i32| x + 5);
    let second = first.tens(second_arrow);
    let third = second.tens(third_arrow);
    let fourth = third.tens(fourth_arrow);
    let tensor = fourth.tens(fifth_arrow);

    assert_eq!(
        tensor.ev(raw_vtens!(1, 2, 3, 4, 5)),
        raw_vtens!(2, 4, 6, 8, 10)
    );
}

#[test]
fn tensor_preserves_unit_factors() {
    let increment = fn_(add_one as fn(i32) -> i32);
    let identity = id();

    let left = identity.tens(increment);
    let right = increment.tens(identity);

    assert_eq!(left.ev(raw_vtens!((), 41)), raw_vtens!((), 42));
    assert_eq!(right.ev(raw_vtens!(41, ())), raw_vtens!(42, ()));
}

#[test]
fn tensor_of_identities_preserves_both_factors() {
    let identity = id();
    let other_identity = id();
    let tensor = identity.tens(other_identity);

    assert_eq!(tensor.ev(raw_vtens!((), ())), raw_vtens!((), ()));
}

#[test]
fn tensor_pattern_nesting() {
    let ptens!(a, ptens!(b, c)) = raw_vtens!(1, 2, 3);

    assert_eq!(a, 1);
    assert_eq!((b, c), (2, 3));
}

#[test]
fn tensor_pattern_deep_nesting() {
    let ptens!(a, ptens!(b, ptens!(c, d))) = raw_vtens!(1, 2, 3, 4);

    assert_eq!((a, b, c, d), (1, 2, 3, 4));
}

#[test]
fn tensor_pattern_nested_with_wildcard() {
    let ptens!(_, ptens!(b, _)) = raw_vtens!(1, 2, 3);

    assert_eq!(b, 2);
}

#[test]
fn tensor_pattern_flat() {
    let ptens!(a, b, c) = raw_vtens!(1, 2, 3);

    assert_eq!((a, b, c), (1, 2, 3));
}

#[test]
fn tensor_pattern_nested() {
    let ptens!(a, ptens!(b, c)) = raw_vtens!(1, 2, 3);

    assert_eq!((a, b, c), (1, 2, 3));
}

#[test]
fn tensor_pattern_deeply_nested() {
    let ptens!(a, ptens!(b, ptens!(c, d))) = raw_vtens!(1, 2, 3, 4);

    assert_eq!((a, b, c, d), (1, 2, 3, 4));
}

#[test]
fn tensor_pattern_nested_with_tuple() {
    let ptens!(a, ptens!((b, c), d)) = raw_vtens!(1, (2, 3), 4);

    assert_eq!((a, b, c, d), (1, 2, 3, 4));
}

#[test]
fn tensor_preserves_symmetry() {
    let symmetry = tswp::<i32, String>();
    let increment = fn_(add_one as fn(i32) -> i32);
    let combined = symmetry.tens(increment);

    assert_eq!(
        combined.ev(raw_vtens!(2, "x".to_string(), 9)),
        raw_vtens!("x".to_string(), 2, 10)
    );
}

#[test]
fn symmetry_composes_with_tensor_morphism() {
    let symmetry = tswp::<i32, String>();

    let increment = fn_(add_one as fn(i32) -> i32);
    let after = tens!(fn_(|s: String| s.len()), increment);

    let combined = symmetry.then(after);

    assert_eq!(
        combined.ev(raw_vtens!(2, "x".to_string())),
        raw_vtens!(1_usize, 3),
    );
}

#[test]
fn symmetry_composes_with_morphism_from_swapped_object() {
    let symmetry = tswp::<i32, String>();

    type Swapped = TensorObject<Atom<String>, Atom<i32>>;
    let next = fn_object::<Swapped, Atom<(usize, i32)>, _>(|ptens!(s, n)| (s.len(), n + 1));

    let combined = symmetry.then(next);

    assert_eq!(combined.ev(raw_vtens!(2, "hello".to_string())), (5, 3),);
}

#[test]
fn tensor_preserves_discarded_unit_output() {
    let increment = fn_(add_one as fn(i32) -> i32);
    let terminal = term::<String>();
    let combined = increment.tens(terminal);

    assert_eq!(
        combined.ev(raw_vtens!(41, String::from("discard me"))),
        raw_vtens!(42)
    );
}

#[test]
fn symmetry_swaps_tensor_components() {
    assert_eq!(tswp().ev(raw_vtens!(3, "hello")), raw_vtens!("hello", 3));
}
