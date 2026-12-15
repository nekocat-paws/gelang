use super::*;

fn get_version() -> u32 {
    1
}

fn increment(value: i32) -> i32 {
    value + 1
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn zero_argument_function_can_be_adapted() {
    let primitive = fn_(|_| get_version());

    assert_eq!(primitive.ev(unit()), 1);
}

#[test]
fn single_argument_function_can_be_adapted() {
    let primitive = fn_(increment);

    assert_eq!(primitive.ev(10), 11);
}

#[test]
fn multi_argument_function_can_be_adapted() {
    let primitive = fn_(|input: Snoc<Snoc<Unit, i32>, i32>| {
        let Snoc(Snoc(_unit, a), b) = input;
        add(a, b)
    });

    assert_eq!(primitive.ev(raw_vtens!(10, 20)), 30);
}

#[test]
fn function_with_tensor_output_can_be_adapted() {
    let primitive = fn_(|value: i32| raw_vtens!(unit(), value, value + 1));

    assert_eq!(primitive.ev(10), raw_vtens!(unit(), 10, 11));
}

#[test]
fn adapted_function_can_be_used_as_an_atomic_tensor_factor() {
    let tensor = tens(id::<u8>(), factor(fn_(|input: u8| (input + 1, input + 2))));

    assert_eq!(tensor.ev(raw_vtens!(2, 3)), raw_vtens!(2, (4, 5)));
}

#[test]
fn explicitly_structured_function_consumes_tensor_factors() {
    type Pair = TensorObject<Atom<i32>, Atom<i32>>;
    let sum = fn_object::<Pair, Atom<i32>, _>(|ptens!(left, right)| left + right);
    let tensor = tens(sum, id::<bool>());

    assert_eq!(tensor.ev(raw_vtens!(20, 22, true)), raw_vtens!(42, true));
}

#[test]
fn explicitly_structured_function_produces_tensor_factors() {
    type Pair = TensorObject<Atom<i32>, Atom<i32>>;
    let split = fn_object::<Atom<i32>, Pair, _>(|value| raw_vtens!(value, value + 1));
    let tensor = tens(split, id::<bool>());

    assert_eq!(tensor.ev(raw_vtens!(41, true)), raw_vtens!(41, 42, true));
}

#[test]
fn ordinary_function_treats_a_tensor_value_as_one_atom() {
    type PairValue = Tens!(i32, i32);
    let sum = fn_(|ptens!(left, right): PairValue| left + right);
    let tensor = tens(sum, id::<bool>());
    let pair = raw_vtens!(20, 22);

    assert_eq!(tensor.ev(raw_vtens!(pair, true)), raw_vtens!(42, true));
}

#[test]
fn composition_accepts_differently_associated_tensor_objects() {
    type Left = TensorObject<TensorObject<Atom<i32>, Atom<bool>>, Atom<char>>;
    type Right = TensorObject<Atom<i32>, TensorObject<Atom<bool>, Atom<char>>>;
    let make = fn_object::<Atom<i32>, Left, _>(|value| raw_vtens!(value, true, 'x'));
    let consume =
        fn_object::<Right, Atom<i32>, _>(|ptens!(value, flag, _)| value + i32::from(flag));

    assert_eq!(make.then(consume).ev(41), 42);
}
