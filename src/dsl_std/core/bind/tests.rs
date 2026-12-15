use super::*;
use crate::dsl::ir::{SyntaxExecute, fn_, unit};

#[test]
fn bind_borrows_input() {
    let value = String::from("meow");
    let morphism = fn_(|input: &String| input.len());

    let bound = morphism.bind(&value);

    assert_eq!(bound.ev(unit()), 4);
}

#[test]
fn bind_preserves_input() {
    let value = String::from("meow");
    let morphism = fn_(|input: &String| input.to_uppercase());

    let bound = morphism.bind(&value);

    assert_eq!(value, "meow");
    assert_eq!(bound.ev(unit()), "MEOW");
}

#[test]
fn bind_can_evaluate_multiple_times() {
    let value = String::from("meow");
    let morphism = fn_(|input: &String| input.len());

    let bound = morphism.bind(&value);

    assert_eq!(bound.ev(unit()), 4);
    assert_eq!(bound.ev(unit()), 4);
}

#[test]
fn bind_preserves_morphism_behavior() {
    let value = 42;
    let morphism = fn_(|input: &i32| input * 2);

    let bound = morphism.bind(&value);

    assert_eq!(bound.ev(unit()), 84);
}

#[test]
fn bind_single_input() {
    let f = fn_(|x: &i32| *x + 1);
    let bound = f.bind(&2);

    assert_eq!(bound.ev(unit()), 3);
}

#[test]
fn bind_supports_unsized_inputs() {
    let length = fn_(|input: &str| input.len());
    assert_eq!(length.bind("meow").ev(unit()), 4);
}

#[test]
fn bind_rightmost_tensor_input() {
    let f = fn_(|input: Tens!(&i32, &i32)| {
        let ptens!(x, y) = input;
        *x + *y
    });

    let f = fn_(move |x: &i32| {
        let g = f;
        g.ev(raw_vtens!(x, &2))
    });

    assert_eq!(f.ev(&3), 5);
}
