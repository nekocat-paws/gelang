use super::support::{add_one, double};
use conlang_generator::dsl::ir::*;

#[test]
fn copair_left() {
    let f = fn_(|n: i32| n.to_string());
    let g = fn_(|b: bool| b.to_string());

    assert_eq!(copair(f, g).ev(linj::<i32, bool>(42)), "42");
}

#[test]
fn copair_right() {
    let f = fn_(|n: i32| n.to_string());
    let g = fn_(|b: bool| b.to_string());

    assert_eq!(copair(f, g).ev(rinj::<i32, bool>(true)), "true");
}

#[test]
fn coprod_left() {
    let f = fn_(|n: i32| n * 2);
    let g = fn_(|s: String| s.len());

    assert_eq!(
        coprod(f, g).ev(linj::<i32, String>(21)),
        linj::<i32, usize>(42),
    );
}

#[test]
fn coprod_right() {
    let f = fn_(|n: i32| n * 2);
    let g = fn_(|s: String| s.len());

    assert_eq!(
        coprod(f, g).ev(rinj::<i32, String>("meow".to_string())),
        rinj::<i32, usize>(4),
    );
}

#[test]
fn tensor_preserves_coproduct_computations() {
    let branches = copair(
        fn_(|x: i32| format!("number:{x}")),
        fn_(|flag: bool| format!("flag:{flag}")),
    );

    let increment = fn_(|x: u8| x + 1);
    let combined = branches.tens(increment);

    assert_eq!(
        combined.ev(raw_vtens!(linj(7_i32), 4_u8)),
        raw_vtens!(String::from("number:7"), 5_u8),
    );

    assert_eq!(
        combined.ev(raw_vtens!(rinj(true), 9_u8)),
        raw_vtens!(String::from("flag:true"), 10_u8),
    );
}

#[test]
fn tensor_preserves_coproduct_injections() {
    let left_injection = inl::<i32, String>();
    let right_injection = inr::<i32, String>();
    let invert = fn_(|flag: bool| !flag);
    let left = left_injection.tens(invert);
    let right = right_injection.tens(invert);

    assert_eq!(
        left.ev(raw_vtens!(7_i32, true)),
        raw_vtens!(linj(7_i32), false)
    );
    assert_eq!(
        right.ev(raw_vtens!(String::from("hello"), true)),
        raw_vtens!(rinj(String::from("hello")), false),
    );
}

#[test]
fn tensor_preserves_coproduct_symmetry() {
    let symmetry = cswp::<i32, String>();
    let invert = fn_(|flag: bool| !flag);
    let combined = symmetry.tens(invert);

    assert_eq!(
        combined.ev(raw_vtens!(linj(7_i32), true)),
        raw_vtens!(rinj(7_i32), false),
    );
}

#[test]
fn inl_injects_into_left() {
    let injection = inl();
    let branch = copair(fn_(|value: i32| value), fn_(|_: String| -1));

    assert_eq!(branch.ev(injection.ev(42)), 42);
}

#[test]
fn inr_injects_into_right() {
    let injection = inr();
    let branch = copair(fn_(|_: i32| -1), fn_(|value: &str| value.len() as i32));

    assert_eq!(branch.ev(injection.ev("hello")), 5);
}

#[test]
fn copair_handles_left_and_right() {
    let left = fn_(add_one);
    let right = fn_(double);

    let branch = copair(left, right);

    let left_input = inl();
    let right_input = inr();

    assert_eq!(branch.ev(left_input.ev(3)), 4);
    assert_eq!(branch.ev(right_input.ev(3)), 6);
}

#[test]
fn copair_supports_heterogeneous_inputs() {
    fn number_to_string(input: i32) -> String {
        input.to_string()
    }

    fn bool_to_string(input: bool) -> String {
        input.to_string()
    }

    let branch = copair(fn_(number_to_string), fn_(bool_to_string));

    let left = inl();
    let right = inr();

    assert_eq!(branch.ev(left.ev(42)), String::from("42"));
    assert_eq!(branch.ev(right.ev(true)), String::from("true"));
}

#[test]
fn cswp_swaps_coproduct_variants() {
    let swap = cswp::<i32, String>();

    let left = inl();
    let right = inr();

    let branch = copair(
        fn_(|value: String| format!("left:{value}")),
        fn_(|value: i32| format!("right:{value}")),
    );

    assert_eq!(branch.ev(swap.ev(left.ev(42))), "right:42");

    assert_eq!(
        branch.ev(swap.ev(right.ev(String::from("hello")))),
        "left:hello"
    );
}
