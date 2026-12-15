use super::fixtures::*;
use super::*;
use std::sync::Mutex;

fn read_value(value: &i32) -> i32 {
    *value
}

#[test]
fn tensor_map_supports_two_immutable_borrows() {
    let read_left = function_primitive(read_value);
    let read_right = function_primitive(read_value);

    let combined = TensorMap::new_ref(&read_left, &read_right);

    let value = 10;

    assert_eq!(combined.eval(tensor2(&value, &value)), tensor2(10, 10));
}

#[test]
fn tensor_map_consumes_non_clone_factors() {
    fn string_length(value: String) -> usize {
        value.len()
    }

    let left = function_primitive(string_length);
    let right = function_primitive(string_length);
    let tensor = TensorMap::from_morphisms(Snoc(Snoc(Nil, left), right));

    assert_eq!(
        tensor.eval(Snoc(Snoc(Nil, String::from("abc")), String::from("de"))),
        Snoc(Snoc(Nil, 3), 2)
    );
}

fn increment(value: &mut i32) {
    *value += 1;
}

fn multiply_by_two(value: &mut i32) {
    *value *= 2;
}

#[test]
fn tensor_map_supports_mutable_access_to_independent_values() {
    let left = function_primitive(increment);
    let right = function_primitive(multiply_by_two);

    let combined = TensorMap::new_ref(&left, &right);

    let mut a = 10;
    let mut b = 20;

    combined.eval(tensor2(&mut a, &mut b));

    assert_eq!(a, 11);
    assert_eq!(b, 40);
}

fn record_left(input: &Mutex<Vec<&'static str>>) {
    input.lock().unwrap().push("left");
}

fn record_right(input: &Mutex<Vec<&'static str>>) {
    input.lock().unwrap().push("right");
}

#[test]
fn tensor_map_evaluates_left_before_right() {
    let left = function_primitive(record_left);
    let right = function_primitive(record_right);

    let combined = TensorMap::new_ref(&left, &right);

    let log = Mutex::new(Vec::new());

    combined.eval(tensor2(&log, &log));

    assert_eq!(*log.lock().unwrap(), vec!["left", "right"]);
}

fn record_middle(input: &Mutex<Vec<&'static str>>) {
    input.lock().unwrap().push("middle");
}

#[test]
fn tensor_map_evaluates_arbitrary_factor_lists_in_order() {
    let factors = Snoc(
        Snoc(
            Snoc(Nil, function_primitive(record_left)),
            function_primitive(record_middle),
        ),
        function_primitive(record_right),
    );
    let tensor = TensorMap::from_morphisms(factors);
    let log = Mutex::new(Vec::new());

    tensor.eval(Snoc(Snoc(Snoc(Nil, &log), &log), &log));

    assert_eq!(*log.lock().unwrap(), vec!["left", "middle", "right"]);
}

#[test]
fn reference_identity() {
    let identity = Identity::<i32>::new();
    let morphism = &identity;

    assert_eq!(morphism.eval(42), 42);
}

#[test]
fn reference_primitive() {
    let morphism = &Increment;

    assert_eq!(morphism.eval(41), 42);
}

#[test]
fn reference_compose() {
    let compose = Compose::new(&Increment, &Double);

    assert_eq!(compose.eval(20), 42);
}

#[test]
fn reference_tensor_map() {
    let tensor = TensorMap::new_ref(&Increment, &Double);

    assert_eq!(tensor.eval(tensor2(10, 20)), tensor2(11, 40));
}

#[test]
fn tensor_morphisms_new_pair_owns_its_factors() {
    let left = Increment;
    let right = Double;
    let tensor = TensorMorphisms::new_pair(left, right);

    assert_eq!(tensor.eval(tensor2(10, 20)), tensor2(11, 40));
    assert_eq!(left.eval(10), 11);
    assert_eq!(right.eval(20), 40);
}

#[test]
fn tensor_morphisms_new_pair_ref_borrows_its_factors() {
    let left = Increment;
    let right = Double;
    let tensor = TensorMorphisms::new_pair_ref(&left, &right);

    assert_eq!(tensor.eval(tensor2(10, 20)), tensor2(11, 40));
    assert_eq!(left.eval(10), 11);
    assert_eq!(right.eval(20), 40);
}

#[test]
fn tensor_morphisms_tens_ref_borrows_its_receiver() {
    let factors = TensorMorphisms::new(Snoc(Nil, &Increment));
    let tensor = factors.tens_ref(&Double);

    assert_eq!(tensor.eval(tensor2(10, 20)), tensor2(11, 40));
    assert_eq!(factors.eval(41), 42);
}

#[test]
fn tensor_morphisms_borrow_nested_columns_without_consuming_them() {
    let first = TensorMorphisms::new_pair(Increment, Double);
    let second = TensorMorphisms::new_pair(AddTen, MultiplyTen);
    let combined = first.tens_ref(&second);
    let Snoc(Snoc(Snoc(Snoc(Nil, _), _), _), _) = combined.as_inner();

    assert_eq!(
        combined.eval(Snoc(Snoc(Snoc(Snoc(Nil, 1), 2), 3), 4)),
        Snoc(Snoc(Snoc(Snoc(Nil, 2), 4), 13), 40)
    );
    assert_eq!(first.eval(tensor2(1, 2)), tensor2(2, 4));
    assert_eq!(second.eval(tensor2(3, 4)), tensor2(13, 40));
}

#[test]
fn reference_tensor_factors() {
    let factors = Snoc(Snoc(Nil, &Increment), &Double);
    let tensor = TensorMap::from_morphisms(factors);

    assert_eq!(tensor.eval(tensor2(10, 20)), tensor2(11, 40));
}

#[test]
fn reference_copair() {
    let copair = Copair::new(&Increment, &Double);

    assert_eq!(copair.eval(Coproduct::Inl(41)), 42);
    assert_eq!(copair.eval(Coproduct::Inr(21)), 42);
}

#[test]
fn reference_symmetry() {
    let symmetry = Symmetry::<i32, bool>::new();
    let morphism = &symmetry;

    assert_eq!(morphism.eval(tensor2(42, true)), tensor2(true, 42),);
}

#[test]
fn reference_inl() {
    let injection = Inl::<Atom<i32>, Atom<bool>>::new();
    let morphism = &injection;

    assert_eq!(morphism.eval(42), Coproduct::Inl(42));
}

#[test]
fn reference_inr() {
    let injection = Inr::<Atom<i32>, Atom<bool>>::new();
    let morphism = &injection;

    assert_eq!(morphism.eval(true), Coproduct::Inr(true));
}

#[test]
fn reference_terminal_map() {
    let terminal = TerminalMap::<i32>::new();
    let morphism = &terminal;

    assert_eq!(morphism.eval(42), Nil);
}

#[test]
fn reference_curry() {
    let curry = Curry::<_, Atom<i32>>::new(&AddPair);

    let function = curry.eval(10);
    let result = Apply::new().eval(tensor2(function, 32));

    assert_eq!(result, 42);
}

#[test]
fn point_evaluates_to_reference() {
    let point = Point::new(&42);

    let result = point.eval(Nil);

    assert_eq!(*result, 42);
}

#[test]
fn point_preserves_reference() {
    let value = 42;
    let point = Point::new(&value);

    let result = point.eval(Nil);

    assert!(std::ptr::eq(result, &value));
}

#[test]
fn point_can_be_used_as_tensor_factor() {
    let value = 42;
    let point = Point::new(&value);

    let tensor = TensorMap::new(Identity::<i32>::new(), point);

    let Snoc(Snoc(Nil, left), right) = tensor.eval(10);

    assert_eq!(left, 10);
    assert!(std::ptr::eq(right, &value));
}

#[test]
fn point_can_be_appended_to_multiple_tensor_factors() {
    let value = 42;
    let tensor = TensorMap::new(
        TensorMap::new(Identity::<i32>::new(), Identity::<bool>::new()),
        Point::new(&value),
    );

    let result = tensor.eval(Snoc(Snoc(Nil, 10), true));

    let Snoc(Snoc(Snoc(Nil, left), middle), right) = result;

    assert_eq!(left, 10);
    assert!(middle);
    assert!(std::ptr::eq(right, &value));
}

#[test]
fn tensor_with_point_can_be_composed() {
    let value = 42;

    let tensor = TensorMap::new(Identity::<i32>::new(), Point::new(&value));

    type Pair<'a> = TensorObject<Atom<i32>, Atom<&'a i32>>;
    let identity = ObjectPrimitive::<Pair<'_>, Pair<'_>, _>::new(|value| value);
    let composed = Compose::new(tensor, identity);

    let result = composed.eval(10);

    let Snoc(Snoc(Nil, left), right) = result;

    assert_eq!(left, 10);
    assert!(std::ptr::eq(right, &value));
}

#[test]
fn tensor_with_point_can_be_evaluated_repeatedly() {
    let value = 42;

    let tensor = TensorMap::new(Identity::<i32>::new(), Point::new(&value));

    let first = tensor.eval(10);
    let second = tensor.eval(20);

    let Snoc(Snoc(Nil, first_left), first_right) = first;
    let Snoc(Snoc(Nil, second_left), second_right) = second;

    assert_eq!(first_left, 10);
    assert_eq!(second_left, 20);
    assert!(std::ptr::eq(first_right, &value));
    assert!(std::ptr::eq(second_right, &value));
}

struct NormalizeSignature;

impl Signature for NormalizeSignature {
    type Input = String;
    type Output = String;
}

struct Normalize;

impl Kernel for Normalize {
    type Signature = NormalizeSignature;

    fn execute(&self, input: String) -> String {
        input.trim().to_string()
    }
}

#[test]
fn primitive_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}

    assert_send_sync::<Primitive<Normalize>>();
}
