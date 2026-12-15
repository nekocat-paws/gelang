use super::*;

#[test]
fn curry_input_single_factor() {
    let input = <Snoc<Nil, i32> as CurryInput>::make_input(Nil, 42);

    assert_eq!(input, Snoc(Nil, 42));
}

#[test]
fn curry_input_two_factors_preserves_existing_behavior() {
    let input = <Snoc<Snoc<Nil, i32>, bool> as CurryInput>::make_input(42, true);

    assert_eq!(input, Snoc(Snoc(Nil, 42), true));
}

#[test]
fn curry_input_three_factors_captures_prefix() {
    type Input = Snoc<Snoc<Snoc<Nil, i32>, bool>, char>;

    let captured = Snoc(Snoc(Nil, 42), true);
    let input = <Input as CurryInput>::make_input(captured, 'x');

    assert_eq!(input, Snoc(Snoc(Snoc(Nil, 42), true), 'x'));
}

#[test]
fn curry_input_four_factors_captures_prefix() {
    type Input = Snoc<Snoc<Snoc<Snoc<Nil, i32>, bool>, char>, u8>;

    let captured = Snoc(Snoc(Snoc(Nil, 42), true), 'x');
    let input = <Input as CurryInput>::make_input(captured, 7);

    assert_eq!(input, Snoc(Snoc(Snoc(Snoc(Nil, 42), true), 'x'), 7));
}

#[test]
fn curry_input_tensor_value_two_factors() {
    type Input = TensorValue<Snoc<Snoc<Nil, i32>, bool>>;

    let input = <Input as CurryInput>::make_input(42, true);

    assert_eq!(input, TensorValue(Snoc(Snoc(Nil, 42), true)));
}

#[test]
fn curry_input_tensor_value_three_factors() {
    type Input = TensorValue<Snoc<Snoc<Snoc<Nil, i32>, bool>, char>>;

    let captured = Snoc(Snoc(Nil, 42), true);
    let input = <Input as CurryInput>::make_input(captured, 'x');

    assert_eq!(input, TensorValue(Snoc(Snoc(Snoc(Nil, 42), true), 'x')));
}
fn sum_triple(input: Snoc<Snoc<Snoc<Nil, i32>, bool>, char>) -> i32 {
    let Snoc(Snoc(Snoc(Nil, a), b), c) = input;
    a + i32::from(b) + c as i32
}

type TripleTensorInput = TensorValue<Snoc<Snoc<Snoc<Nil, i32>, bool>, char>>;

fn sum_triple_tensor(input: TripleTensorInput) -> i32 {
    let TensorValue(Snoc(Snoc(Snoc(Nil, a), b), c)) = input;
    a + i32::from(b) + c as i32
}

type QuadInput = Snoc<Snoc<Snoc<Snoc<Nil, i32>, bool>, char>, u8>;

fn sum_quad(input: QuadInput) -> i32 {
    let Snoc(Snoc(Snoc(Snoc(Nil, a), b), c), d) = input;
    a + i32::from(b) + c as i32 + i32::from(d)
}

#[test]
fn curry_and_apply_with_three_raw_factors() {
    let captured = Snoc(Snoc(Nil, 10), true);
    type Triple = TensorObject<TensorObject<Atom<i32>, Atom<bool>>, Atom<char>>;
    let arrow = fn_object::<Triple, Atom<i32>, _>(sum_triple);
    let function = Curry::<_, Atom<char>>::new(&arrow).eval(captured);

    let input = Snoc(Snoc(Nil, function), 'A');
    assert_eq!(Apply::new().eval(input), 76);
}

#[test]
fn curry_and_apply_with_three_tensor_value_factors() {
    let captured = Snoc(Snoc(Nil, 10), true);
    type Triple = TensorObject<TensorObject<Atom<i32>, Atom<bool>>, Atom<char>>;
    let arrow =
        fn_object::<Triple, Atom<i32>, _>(|input| sum_triple_tensor(TensorValue::new(input)));
    let function = Curry::<_, Atom<char>>::new(&arrow).eval(captured);

    let input = Snoc(Snoc(Nil, function), 'A');
    assert_eq!(Apply::new().eval(input), 76);
}

#[test]
fn curry_and_apply_with_four_factors() {
    let captured = Snoc(Snoc(Snoc(Nil, 10), true), 'A');
    type Quad =
        TensorObject<TensorObject<TensorObject<Atom<i32>, Atom<bool>>, Atom<char>>, Atom<u8>>;
    let arrow = fn_object::<Quad, Atom<i32>, _>(sum_quad);
    let function = Curry::<_, Atom<u8>>::new(&arrow).eval(captured);

    let input = Snoc(Snoc(Nil, function), 7);
    assert_eq!(Apply::new().eval(input), 83);
}

#[test]
fn curry_and_uncurry_structured_arguments_and_results() {
    type Pair = TensorObject<Atom<i32>, Atom<i32>>;
    type Input = TensorObject<Atom<i32>, Pair>;

    let arrow = fn_object::<Input, Pair, _>(|ptens!(x, y, z)| raw_vtens!(x + y, x + z));
    let curried = arrow.curry_object::<Pair>();
    let function = curried.ev(10);
    let apply = apply_object::<_, Pair, Pair>();
    assert_eq!(apply.ev(raw_vtens!(function, 20, 30)), raw_vtens!(30, 40));

    let uncurried = curried.uncurry_object::<Pair, Pair, _>();
    assert_eq!(uncurried.ev(raw_vtens!(10, 20, 30)), raw_vtens!(30, 40));

    let function = curried.ev(10);
    let mapped = tens(apply_object::<_, Pair, Pair>(), id::<bool>());
    assert_eq!(
        mapped.ev(raw_vtens!(function, 20, 30, true)),
        raw_vtens!(30, 40, true)
    );
}

#[test]
fn curry_accepts_coproduct_and_unit_arguments() {
    type Choice = CoproductObject<Atom<i32>, Atom<bool>>;
    type Input = TensorObject<Atom<i32>, Choice>;
    let arrow = fn_object::<Input, Atom<i32>, _>(|ptens!(x, choice)| match choice {
        Coproduct::Inl(n) => x + n,
        Coproduct::Inr(flag) => x + i32::from(flag),
    });
    let curried = arrow.curry_object::<Choice>();
    let function = curried.ev(10);
    assert_eq!(
        apply_object::<_, Choice, Atom<i32>>().ev(raw_vtens!(function, Coproduct::Inr(true))),
        11
    );

    let increment = fn_(|x: i32| x + 1);
    let curried_unit = increment.curry_object::<Unit>();
    let function = curried_unit.ev(10);
    assert_eq!(apply_object::<_, Unit, Atom<i32>>().ev(function), 11);
}
