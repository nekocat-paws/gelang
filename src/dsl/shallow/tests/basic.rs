use super::fixtures::*;
use super::*;

#[test]
fn identity_preserves_value() {
    let identity = Identity::new();

    assert_eq!(identity.eval(42), 42);
    assert_eq!(identity.eval(i32::MIN), i32::MIN);
    assert_eq!(identity.eval(i32::MAX), i32::MAX);
}

#[test]
fn compose_applies_in_order() {
    let compose = Compose::new(Increment, Double);

    assert_eq!(compose.eval(10), 22);
}

#[test]
fn tensor_map_applies_to_both_components() {
    let left = Increment;
    let right = Double;
    let tensor = TensorMap::new(left, right);

    assert_eq!(tensor.eval(tensor2(10, 20)), tensor2(11, 40));
    assert_eq!(left.eval(10), 11);
    assert_eq!(right.eval(20), 40);
}

#[test]
fn tensor_map_applies_to_an_arbitrary_length_factor_list() {
    let tensor = TensorMap::from_morphisms(Snoc(Snoc(Snoc(Nil, Increment), Double), AddTen));

    assert_eq!(tensor.eval(tensor3(1, 2, 3)), tensor3(2, 4, 13));
}

#[test]
fn morphism_append_preserves_empty_and_nonempty_columns() {
    let factors = MorphismAppend::append(Nil, Snoc(Snoc(Nil, Increment), Double));
    let factors = MorphismAppend::append(factors, Nil);
    let factors = MorphismAppend::append(factors, Snoc(Nil, AddTen));
    let tensor = TensorMap::from_morphisms(factors);

    assert_eq!(tensor.eval(tensor3(1, 2, 3)), tensor3(2, 4, 13));
}

#[test]
fn nested_owned_morphism_columns_are_flattened() {
    let first = TensorMorphisms::new_pair(Increment, Double);
    let second = TensorMorphisms::new_pair(AddTen, MultiplyTen);
    let combined = first.tens(second);
    let tensor = TensorMap::from_morphisms(combined.into_inner());

    assert_eq!(
        tensor.eval(Snoc(Snoc(Snoc(Snoc(Nil, 1), 2), 3), 4)),
        Snoc(Snoc(Snoc(Snoc(Nil, 2), 4), 13), 40)
    );
}

#[test]
fn empty_tensor_map_accepts_only_the_empty_factor_list() {
    let tensor = TensorMap::from_morphisms(Nil);

    let result = tensor.eval(Nil);

    assert_eq!(result, Nil);
}

#[test]
fn one_factor_tensor_map_has_the_factor_value_type() {
    let tensor = TensorMap::from_morphisms(Snoc(Nil, Increment));

    let result = tensor.eval(41);

    assert_eq!(result, 42);
}

#[test]
fn appending_factors_can_borrow_the_existing_tensor_map() {
    let left = Increment;
    let right = Double;
    let first = TensorMap::new_ref(&left, &right);
    let add_ten = AddTen;
    let tensor = first.tens_ref(&add_ten);

    assert_eq!(tensor.eval(tensor3(1, 2, 3)), tensor3(2, 4, 13));
    assert_eq!(first.eval(tensor2(1, 2)), tensor2(2, 4));
}

#[test]
fn symmetry_swaps_components() {
    let symmetry = Symmetry::new();

    assert_eq!(symmetry.eval(tensor2(10, "hello")), tensor2("hello", 10));
}

#[test]
fn terminal_map_discards_input() {
    assert_eq!(TerminalMap::new().eval(42), Nil);
    assert_eq!(TerminalMap::new().eval("hello".to_string()), Nil);
    assert_eq!(TerminalMap::new().eval((10, 20)), Nil);
}

#[test]
fn point_returns_reference() {
    let value = 42;
    let point = Point::new(&value);

    let result = point.eval(Nil);

    assert_eq!(*result, 42);
    assert!(std::ptr::eq(result, &value));
}

#[test]
fn point_returns_same_reference_repeatedly() {
    let value = 42;
    let point = Point::new(&value);

    let first = point.eval(Nil);
    let second = point.eval(Nil);

    assert!(std::ptr::eq(first, second));
}
