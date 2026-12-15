use super::*;

trait Same<T> {}
impl<T> Same<T> for T {}

fn assert_same_type<A: Same<B>, B>() {}

#[test]
fn tensor_objects_are_strictly_associative() {
    type Left = TensorObject<TensorObject<Atom<i32>, Atom<bool>>, Atom<char>>;
    type Right = TensorObject<Atom<i32>, TensorObject<Atom<bool>, Atom<char>>>;

    assert_same_type::<Left, Right>();
    assert_same_type::<<Left as ObjectValue>::Value, <Right as ObjectValue>::Value>();
}

#[test]
fn tensor_objects_have_strict_units_without_erasing_atomic_units() {
    type A = Atom<i32>;
    type AtomicUnit = Atom<Nil>;

    assert_same_type::<TensorObject<Nil, A>, A>();
    assert_same_type::<TensorObject<A, Nil>, A>();
    assert_same_type::<<TensorObject<Nil, A> as ObjectValue>::Value, i32>();
    assert_same_type::<<TensorObject<A, Nil> as ObjectValue>::Value, i32>();
    assert_same_type::<TensorObject<AtomicUnit, Nil>, AtomicUnit>();
    assert_same_type::<TensorObject<Nil, AtomicUnit>, AtomicUnit>();
    assert_same_type::<TensorObject<AtomicUnit, A>, TensorObject<Atom<Nil>, Atom<i32>>>();
}

#[test]
fn tensor_unit_is_strict_on_both_sides() {
    let value = Snoc(Nil, 42_i32);

    let left_unit: Single<i32> = ValueAppend::append(Nil, value);
    let right_unit: Single<i32> = ValueAppend::append(value, Nil);

    assert_eq!(left_unit, value);
    assert_eq!(right_unit, value);
}

#[test]
fn tensor_append_is_associative() {
    let a = Snoc(Nil, 1);
    let b = Snoc(Nil, true);
    let c = Snoc(Nil, 'x');

    let ab = ValueAppend::append(a, b);
    let left_associated: Snoc<Snoc<Snoc<Nil, i32>, bool>, char> = ValueAppend::append(ab, c);

    let bc = ValueAppend::append(b, c);
    let right_associated: Snoc<Snoc<Snoc<Nil, i32>, bool>, char> = ValueAppend::append(a, bc);

    assert_eq!(left_associated, right_associated);
}

#[test]
fn deeply_nested_tensor_is_normalized() {
    type Normal = Snoc<Snoc<Snoc<Nil, Atom<i32>>, Atom<bool>>, Atom<char>>;
    type LeftAssociated = TensorObject<TensorObject<Atom<i32>, Atom<bool>>, Atom<char>>;
    type RightAssociated = TensorObject<Atom<i32>, TensorObject<Atom<bool>, Atom<char>>>;

    fn assert_normalized<T: Normalized<Output = Normal>>() {}

    assert_normalized::<LeftAssociated>();
    assert_normalized::<RightAssociated>();
}

#[allow(clippy::upper_case_acronyms)]
#[test]
fn nested_tensor_can_be_extended() {
    type ABC = Snoc<Snoc<Snoc<Nil, i32>, bool>, char>;

    let ab = Snoc(Snoc(Nil, 42), true);
    let c = Snoc(Nil, 'x');

    let abc: ABC = ValueAppend::append(ab, c);

    let Snoc(Snoc(Snoc(Nil, value), flag), character) = abc;
    assert_eq!(value, 42);
    assert!(flag);
    assert_eq!(character, 'x');
}

#[test]
fn deeply_nested_tensor_with_units() {
    type Normal = Snoc<Snoc<Snoc<Nil, Atom<i32>>, Atom<bool>>, Atom<char>>;
    type NestedWithUnits = TensorObject<
        TensorObject<TensorObject<Atom<i32>, Nil>, TensorObject<Nil, Atom<bool>>>,
        TensorObject<Atom<char>, Nil>,
    >;

    fn assert_normalized<T: Normalized<Output = Normal>>() {}

    assert_normalized::<NestedWithUnits>();
}

#[test]
fn value_append_eliminates_units_and_preserves_order() {
    let a = Snoc(Nil, 42);
    let b = Snoc(Nil, true);
    let c = Snoc(Nil, 'x');

    let prefix = ValueAppend::append(Nil, a);
    let suffix = ValueAppend::append(b, c);
    let appended = ValueAppend::append(prefix, suffix);

    let normalized: Snoc<Snoc<Snoc<Nil, i32>, bool>, char> = appended;

    assert_eq!(normalized, Snoc(Snoc(Snoc(Nil, 42), true), 'x'));
}

#[test]
fn normalize_and_denormalize_nested_tensor_object() {
    type Expr = TensorObject<
        TensorObject<Atom<u32>, Nil>,
        TensorObject<Nil, TensorObject<Atom<bool>, Atom<&'static str>>>,
    >;
    type NormalValue = Snoc<Snoc<Snoc<Nil, u32>, bool>, &'static str>;

    let nested = Snoc(Snoc(Snoc(Nil, 10_u32), true), "hello");

    let normalized: TensorValue<NormalValue> =
        <Expr as ValueRepresentation>::normalize_value(nested);

    let expected = TensorValue(Snoc(Snoc(Snoc(Nil, 10_u32), true), "hello"));

    assert_eq!(normalized, expected);

    let restored = <Expr as ValueRepresentation>::denormalize_value(normalized);

    assert_eq!(restored, Snoc(Snoc(Snoc(Nil, 10_u32), true), "hello"));

    let normalized_again = <Expr as ValueRepresentation>::normalize_value(restored);

    assert_eq!(normalized_again, expected);
}

#[test]
fn different_tensor_associations_have_same_normal_form() {
    type LeftAssociated = TensorObject<TensorObject<Atom<u32>, Atom<bool>>, Atom<&'static str>>;

    type RightAssociated = TensorObject<Atom<u32>, TensorObject<Atom<bool>, Atom<&'static str>>>;
    type NormalValue = Snoc<Snoc<Snoc<Nil, u32>, bool>, &'static str>;

    let normal = Snoc(Snoc(Snoc(Nil, 10_u32), true), "hello");

    let left_normalized: TensorValue<NormalValue> =
        <LeftAssociated as ValueRepresentation>::normalize_value(normal);
    let right_normalized: TensorValue<NormalValue> =
        <RightAssociated as ValueRepresentation>::normalize_value(normal);

    assert_eq!(left_normalized, right_normalized);
}

#[test]
fn empty_tensor_value_normalizes_and_round_trips() {
    let normalized = <Nil as ValueRepresentation>::normalize_value(Nil);

    assert_eq!(normalized, TensorValue(Nil));
    assert_eq!(
        <Nil as ValueRepresentation>::denormalize_value(normalized),
        Nil
    );
}

#[test]
fn atom_value_normalizes_to_a_singleton_and_round_trips() {
    let normalized = <Atom<i32> as ValueRepresentation>::normalize_value(42);

    assert_eq!(normalized, TensorValue(Snoc(Nil, 42)));
    assert_eq!(
        <Atom<i32> as ValueRepresentation>::denormalize_value(normalized),
        42
    );
}

#[test]
fn nested_object_has_flat_value_column_and_canonical_object_column() {
    type Expr =
        TensorObject<TensorObject<Atom<u32>, Nil>, TensorObject<Atom<bool>, Atom<&'static str>>>;
    type ObjectNormal = Snoc<Snoc<Snoc<Nil, Atom<u32>>, Atom<bool>>, Atom<&'static str>>;
    type ValueNormal = Snoc<Snoc<Snoc<Nil, u32>, bool>, &'static str>;

    fn assert_object_normal<T: Normalized<Output = ObjectNormal>>() {}
    fn assert_value_normal<T: ValueRepresentation<ValueColumn = ValueNormal>>() {}

    assert_object_normal::<Expr>();
    assert_value_normal::<Expr>();
}

#[test]
fn primitive_accepts_normalized_tensor() {
    type Input = Snoc<Snoc<Nil, i32>, bool>;
    type Output = Snoc<Snoc<Nil, String>, bool>;

    let primitive = function_primitive(|input: Input| -> Output {
        let Snoc(Snoc(Nil, value), flag) = input;
        Snoc(Snoc(Nil, value.to_string()), flag)
    });

    let input: Input = Snoc(Snoc(Nil, 42), true);
    let output: Output = primitive.eval(input);

    let Snoc(Snoc(Nil, value), flag) = output;
    assert_eq!(value, "42");
    assert!(flag);
}

#[test]
fn tensor_unit_is_eliminated_on_both_sides() {
    let value: Single<i32> = Snoc(Nil, 42);

    let left = ValueAppend::append(Nil, value);
    let right = ValueAppend::append(left, Nil);

    let _: Single<i32> = left;
    let _: Single<i32> = right;

    assert_eq!(right, Snoc(Nil, 42));
}
