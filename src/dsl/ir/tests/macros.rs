use super::*;

#[test]
fn typed_tensor_values_normalize_through_variables_and_aliases() {
    type Pair = TensorObject<Atom<i32>, Atom<bool>>;
    type Triple = TensorObject<Pair, Atom<char>>;
    type PairValue = Tens!(@object Pair);

    fn same_type<T>(_: &T, _: &T) {}

    let pair: TypedValue<Pair> = vtens!(
        TypedValue::<Atom<i32>>::new(7),
        TypedValue::<Atom<bool>>::new(true)
    );
    let left: TypedValue<Triple> = vtens!(pair, TypedValue::<Atom<char>>::new('x'));
    let right = vtens!(
        TypedValue::<Atom<i32>>::new(7),
        vtens!(
            TypedValue::<Atom<bool>>::new(true),
            TypedValue::<Atom<char>>::new('x')
        ),
    );
    same_type(&left, &right);
    assert_eq!(left.into_inner(), right.into_inner());

    let pair_value: PairValue = raw_vtens!(7, true);
    let atom = TypedValue::<Atom<PairValue>>::new(pair_value);
    let preserved = vtens!(atom, TypedValue::<Atom<Unit>>::new(unit()));
    assert_eq!(preserved.into_inner(), raw_vtens!(pair_value, unit()));

    let value = TypedValue::<Atom<i32>>::new(7);
    let with_unit = vtens!(vtens!(), value, vtens!());
    let _: &TypedValue<Atom<i32>> = &with_unit;
    assert_eq!(with_unit.into_inner(), 7);
}

#[test]
fn tensor_values_split_at_explicit_object_boundaries() {
    type Pair = TensorObject<Atom<String>, Atom<Box<i32>>>;
    type Triple = TensorObject<Pair, Atom<bool>>;
    let pair = vtens!(atom(String::from("a")), atom(Box::new(2)));
    let values: TypedValue<Triple> = vtens!(pair, atom(true));

    let (pair, flag) = split_tensor::<Pair, Atom<bool>>(values);
    let (text, number) = split_tensor::<Atom<String>, Atom<Box<i32>>>(pair);
    assert_eq!(text.into_inner(), "a");
    assert_eq!(*number.into_inner(), 2);
    assert!(flag.into_inner());
}

#[test]
fn object_tensor_macro_normalizes_aliases_nesting_and_units() {
    type Pair = Tens!(@objects Atom<i32>, Atom<bool>);
    type Left = Tens!(@objects Pair, Atom<char>);
    type Right = Tens!(@objects Atom<i32>, Tens!(@objects Atom<bool>, Atom<char>));
    type WithUnits = Tens!(@objects Unit, Pair, Unit, Atom<char>, Unit);

    fn same_type<T>(_: &T, _: &T) {}
    let left: TypedValue<Left> = vtens!(vtens!(atom(7), atom(true)), atom('x'));
    let right: TypedValue<Right> = vtens!(atom(7), vtens!(atom(true), atom('x')));
    let with_units: TypedValue<WithUnits> = vtens!(vtens!(), atom(7), atom(true), atom('x'));
    same_type(&left, &right);
    same_type(&left, &with_units);
    assert_eq!(left.into_inner(), right.into_inner());

    let _: TypedValue<Tens!(@objects)> = vtens!();
    let _: TypedValue<Tens!(@objects Atom<i32>)> = atom(7);
}

#[test]
fn typed_tensor_pattern_splits_explicit_boundaries() {
    type Pair = Tens!(@objects Atom<String>, Atom<Box<i32>>);
    let pair = vtens!(atom(String::from("a")), atom(Box::new(2)));
    let values = vtens!(atom(true), pair, atom('x'));

    ptens!(@typed values; flag: Atom<bool>, pair: Pair, letter: Atom<char>);
    ptens!(@typed pair; text: Atom<String>, number: Atom<Box<i32>>);
    assert!(flag.into_inner());
    assert_eq!(text.into_inner(), "a");
    assert_eq!(*number.into_inner(), 2);
    assert_eq!(letter.into_inner(), 'x');

    let evaluations = std::cell::Cell::new(0);
    ptens!(@typed {
        evaluations.set(evaluations.get() + 1);
        vtens!(atom(1), atom(2))
    }; left: Atom<i32>, right: Atom<i32>);
    assert_eq!(evaluations.get(), 1);
    assert_eq!((left.into_inner(), right.into_inner()), (1, 2));
    ptens!(@typed vtens!(););
    ptens!(@typed atom(3); single: Atom<i32>);
    assert_eq!(single.into_inner(), 3);

    let text = String::from("borrowed");
    ptens!(@typed vtens!(atom(text.as_str()), atom(4)); borrowed: Atom<&str>, count: Atom<i32>);
    assert_eq!((borrowed.into_inner(), count.into_inner()), ("borrowed", 4));
}

#[test]
fn typed_tensor_pattern_preserves_atomic_tensor_and_units() {
    type Pair = Tens!(@objects Atom<i32>, Atom<bool>);
    type RawPair = Tens!(@object Pair);
    let raw = raw_vtens!(7, true);
    let values = vtens!(atom(raw), atom(unit()));

    ptens!(@typed values; wrapped: Atom<RawPair>, atomic_unit: Atom<Unit>);
    assert_eq!(wrapped.into_inner(), raw);
    assert_eq!(atomic_unit.into_inner(), unit());

    ptens!(@typed atom(7); left: Unit, number: Atom<i32>, right: Unit);
    assert_eq!(left.into_inner(), unit());
    assert_eq!(number.into_inner(), 7);
    assert_eq!(right.into_inner(), unit());
}

#[test]
fn raw_tensor_macros_keep_flat_and_directly_nested_forms() {
    let flat: Tens!(i32, bool, char) = raw_vtens!(7, true, 'x');
    let nested = raw_vtens!(7, raw_vtens!(true, 'x'));
    assert_eq!(flat, nested);
    let ptens!(number, ptens!(flag, letter)) = nested;
    assert_eq!((number, flag, letter), (7, true, 'x'));
}

#[test]
fn tensor_values_evaluate_operands_once_in_order() {
    let order = std::cell::RefCell::new(Vec::new());
    let value = |n| {
        order.borrow_mut().push(n);
        atom(n)
    };
    let result = vtens!(value(1), value(2), value(3));
    assert_eq!(result.into_inner(), raw_vtens!(1, 2, 3));
    assert_eq!(*order.borrow(), [1, 2, 3]);
}

#[test]
fn tensor_values_preserve_units_atomic_tensors_and_borrows() {
    type Pair = TensorObject<Atom<i32>, Atom<bool>>;
    type RawPair = Tens!(@object Pair);
    let pair = vtens!(atom(7), atom(true));
    let opaque = atom(pair.into_inner());
    let value = vtens!(vtens!(), opaque, atom(unit()), vtens!());
    let (opaque, atomic_unit) = split_tensor::<Atom<RawPair>, Atom<Unit>>(value);
    assert_eq!(opaque.into_inner(), raw_vtens!(7, true));
    assert_eq!(atomic_unit.into_inner(), unit());

    let text = String::from("cat");
    let borrowed = vtens!(atom(text.as_str()), atom(3));
    let (name, count) = split_tensor::<Atom<&str>, Atom<i32>>(borrowed);
    assert_eq!(name.into_inner(), "cat");
    assert_eq!(count.into_inner(), 3);

    let single = vtens!(atom(42));
    let (left_unit, single) = split_tensor::<Unit, Atom<i32>>(single);
    assert_eq!(left_unit.into_inner(), unit());
    let (single, right_unit) = split_tensor::<Atom<i32>, Unit>(single);
    assert_eq!(single.into_inner(), 42);
    assert_eq!(right_unit.into_inner(), unit());
}

#[test]
fn structural_identity_symmetry_and_terminal_preserve_object_boundaries() {
    type Pair = TensorObject<Atom<i32>, Atom<bool>>;
    let input = raw_vtens!(7, true, 'x');
    let swap = tswp_object::<Pair, Atom<char>>();
    let restored = swap.then(tswp_object::<Atom<char>, Pair>());
    assert_eq!(restored.ev(input), input);

    let pair = raw_vtens!(7, true);
    assert_eq!(id_object::<Pair>().ev(pair), pair);
    assert_eq!(term_object::<Pair>().ev(pair), unit());
    assert_eq!(tswp_object::<Unit, Pair>().ev(pair), pair,);

    type OwnedPair = TensorObject<Atom<String>, Atom<Box<i32>>>;
    let swap = tens(tswp_object::<OwnedPair, Atom<char>>(), id::<bool>());
    assert_eq!(
        swap.ev(raw_vtens!(String::from("a"), Box::new(1), 'x', true)),
        raw_vtens!('x', String::from("a"), Box::new(1), true)
    );
}

#[test]
fn pipe_macro_matches_left_to_right_composition() {
    let first = fn_(|value: i32| value + 2);
    let second = fn_(|value: i32| value * 4);

    let macro_pipeline = pipe!(first, second);
    let method_pipeline = fn_(|value: i32| value + 2).then(fn_(|value: i32| value * 4));

    assert_eq!(macro_pipeline.ev(5), method_pipeline.ev(5));
}

#[test]
fn tensor_macros_build_ordered_values_and_morphisms() {
    let tensor = tens!(fn_(|value: i32| value + 1), fn_(|value: bool| !value));
    let output = tensor.ev(raw_vtens!(41, true));
    let ptens!(number, flag) = output;

    assert_eq!((number, flag), (42, false));
}

#[test]
fn tensor_value_macros_normalize_nested_values() {
    let flat = raw_vtens!(1, 2, 3);
    let nested = raw_vtens!(1, raw_vtens!(2), 3);

    assert_eq!(flat, nested);
    let ptens!(first, second, third) = nested;
    assert_eq!((first, second, third), (1, 2, 3));
}

#[test]
fn tensor_type_macro_matches_tensor_values() {
    let values: Tens!(i32, bool, char) = raw_vtens!(7, true, 'x');
    let ptens!(number, flag, letter) = values;

    assert_eq!((number, flag, letter), (7, true, 'x'));
}

#[test]
fn owned_tensor_arrows_flatten_in_all_construction_forms() {
    fn increment(value: i32) -> i32 {
        value + 1
    }
    fn double(value: i32) -> i32 {
        value * 2
    }
    fn negate(value: i32) -> i32 {
        -value
    }
    fn same_type<T>(_: &T, _: &T) {}

    let left = tens(tens(fn_(increment), fn_(double)), fn_(negate));
    let right = tens(fn_(increment), tens(fn_(double), fn_(negate)));
    let method = tens(fn_(increment), fn_(double)).tens(fn_(negate));
    let macro_value = tens!(fn_(increment), tens!(fn_(double), fn_(negate)));

    same_type(&left, &right);
    same_type(&left, &method);
    same_type(&left, &macro_value);
    for output in [
        left.ev(raw_vtens!(1, 2, 3)),
        right.ev(raw_vtens!(1, 2, 3)),
        method.ev(raw_vtens!(1, 2, 3)),
        macro_value.ev(raw_vtens!(1, 2, 3)),
    ] {
        assert_eq!(output, raw_vtens!(2, 4, -3));
    }
}

#[test]
fn explicitly_atomic_tensor_arrow_is_not_flattened() {
    let pair = tens(fn_(|x: i32| x + 1), fn_(|x: i32| x * 2));
    let arrow = tens(factor(pair), id::<i32>());
    let pair_input = raw_vtens!(1, 2);
    let pair_output = raw_vtens!(2, 4);

    assert_eq!(
        arrow.ev(raw_vtens!(pair_input, 3)),
        raw_vtens!(pair_output, 3)
    );
}

#[test]
fn borrowed_tensor_arrows_flatten_without_consuming_the_originals() {
    let first = fn_(|value: i32| value + 1);
    let second = fn_(|value: i32| value * 2);
    let third = fn_(|value: i32| -value);
    let left_pair = tens(&first, &second);
    let right_pair = tens(&second, &third);

    let left = tens(&left_pair, &third);
    let right = tens(&first, &right_pair);
    let method = left_pair.tens_ref(&third);

    let Snoc(Snoc(Snoc(Nil, _), _), _) = left.as_inner();
    let Snoc(Snoc(Snoc(Nil, _), _), _) = right.as_inner();
    let Snoc(Snoc(Snoc(Nil, _), _), _) = method.as_inner();
    assert_eq!(left.ev(raw_vtens!(1, 2, 3)), raw_vtens!(2, 4, -3));
    assert_eq!(right.ev(raw_vtens!(1, 2, 3)), raw_vtens!(2, 4, -3));
    assert_eq!(method.ev(raw_vtens!(1, 2, 3)), raw_vtens!(2, 4, -3));
    assert_eq!(left_pair.ev(raw_vtens!(1, 2)), raw_vtens!(2, 4));
    assert_eq!(right_pair.ev(raw_vtens!(2, 3)), raw_vtens!(4, -3));
}

#[test]
fn borrowed_tensor_factors_can_capture_non_static_data() {
    let text = String::from("cat");
    let add_length = fn_(|value: usize| value + text.len());
    let double = fn_(|value: usize| value * 2);
    let identity = id::<usize>();
    let pair = tens(&add_length, &double);
    let tensor = tens(&pair, &identity);

    assert_eq!(tensor.ev(raw_vtens!(1, 2, 3)), raw_vtens!(4, 4, 3));
    assert_eq!(pair.ev(raw_vtens!(1, 2)), raw_vtens!(4, 4));
}
