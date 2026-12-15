use super::support::add_ten;
use conlang_generator::dsl::ir::*;

#[test]
fn tensor_preserves_curry() {
    let add = fn_object::<TensorObject<Atom<i32>, Atom<i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });
    let curried = add.curry::<i32>();
    let identity = id::<i32>();
    let invert = fn_(|flag: bool| !flag);
    let first = curried.tens(identity);
    let combined = first.tens(invert);

    let apply_arrow = apply();
    let bool_identity = id::<bool>();
    let apply_with_bool = apply_arrow.tens(bool_identity);
    let applied = combined.then(apply_with_bool);
    let ptens!(result, flag) = applied.ev(raw_vtens!(3, 4, true));

    assert_eq!(result, 7);
    assert!(!flag);
}

#[test]
fn curry_can_be_applied() {
    let add = fn_object::<TensorObject<Atom<&i32>, Atom<&i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });

    let curried = add.curry::<&i32>();
    let constant = fn_(|_| &2);

    let mor = tens(constant, id()).then(tens(curried, id())).then(apply());

    let result = mor.ev(raw_vtens!(unit(), &3));

    assert_eq!(result, 5);
}

#[test]
fn curry_uncurry_roundtrip() {
    let add = fn_object::<TensorObject<Atom<&i32>, Atom<&i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });

    let curried = add.curry::<&i32>();
    let uncurried = curried.uncurry();
    let input = raw_vtens!(&1, &2);

    assert_eq!(uncurried.ev(input), add.ev(input));
}

#[test]
fn tensor_with_uncurried_morphism() {
    let add = fn_object::<TensorObject<Atom<&i32>, Atom<&i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });

    let curried = add.curry::<&i32>();
    let uncurried = curried.uncurry();
    let add_ten = fn_(add_ten as fn(i32) -> i32);
    let combined = uncurried.tens(add_ten);

    assert_eq!(combined.ev(raw_vtens!(&1, &2, 3)), raw_vtens!(3, 13));
}

#[test]
fn curry_method_converts_an_arrow_into_a_curried_arrow() {
    let add = fn_object::<TensorObject<Atom<&i32>, Atom<&i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });

    let curried = add.curry::<&i32>();
    let function = curried.ev(&10);

    assert_eq!(apply().ev(raw_vtens!(function, &20)), 30);
}

#[test]
fn curry_can_produce_multiple_functions() {
    let add = fn_object::<TensorObject<Atom<&i32>, Atom<&i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });
    let curried = add.curry::<&i32>();

    let first = curried.ev(&10);
    let second = curried.ev(&20);

    assert_eq!(apply().ev(raw_vtens!(first, &1)), 11);
    assert_eq!(apply().ev(raw_vtens!(second, &1)), 21);
}

#[test]
fn apply_evaluates_a_curried_function() {
    let add = fn_object::<TensorObject<Atom<&i32>, Atom<&i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });
    let function = add.curry::<&i32>().ev(&10);

    let result = apply().ev(raw_vtens!(function, &20));

    assert_eq!(result, 30);
}

#[test]
fn uncurry_method_converts_a_curried_arrow_into_an_uncurried_arrow() {
    let add = fn_object::<TensorObject<Atom<&i32>, Atom<&i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });
    let curried = add.curry::<&i32>();
    let uncurried = curried.uncurry();

    assert_eq!(uncurried.ev(raw_vtens!(&10, &20)), 30);
}

#[test]
fn uncurry_supports_multiple_inputs() {
    let add = fn_object::<TensorObject<Atom<i32>, Atom<i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });

    let curried = add.curry::<i32>();
    let uncurried = curried.uncurry();

    assert_eq!(uncurried.ev(raw_vtens!(1, 2)), 3);
    assert_eq!(uncurried.ev(raw_vtens!(10, 20)), 30);
}

#[test]
fn curry_and_uncurry_are_equivalent_to_the_original_arrow() {
    let add = fn_object::<TensorObject<Atom<i32>, Atom<i32>>, Atom<i32>, _>(|input| {
        let ptens!(x, y) = input;
        x + y
    });

    let original = &add;
    let curried = add.curry::<i32>();
    let converted = curried.uncurry();

    for (x, y) in [(1, 2), (10, 20), (-5, 8)] {
        assert_eq!(
            original.ev(raw_vtens!(x, y)),
            converted.ev(raw_vtens!(x, y)),
        );
    }
}

#[test]
fn uncurry_borrows_the_curried_arrow() {
    let add = fn_object::<TensorObject<Atom<i32>, Atom<i32>>, Atom<i32>, _>(|input| {
        let ptens!(left, right) = input;
        left + right
    });
    let curried = add.curry::<i32>();
    let uncurried = curried.uncurry();

    let function = curried.ev(10);
    assert_eq!(uncurried.ev(raw_vtens!(10, 32)), 42);
    assert_eq!(apply().ev(raw_vtens!(function, 32)), 42);
}
