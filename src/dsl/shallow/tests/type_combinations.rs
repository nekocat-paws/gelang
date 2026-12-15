use super::fixtures::*;
use super::*;

#[test]
fn compose_supports_different_input_and_output_types() {
    let compose = Compose::new(IntegerToString, StringLength);

    assert_eq!(compose.eval(12345), 5);
}

#[test]
fn tensor_map_supports_different_component_types() {
    let left = IntegerToString;
    let right = StringLength;
    let tensor = TensorMap::new_ref(&left, &right);

    assert_eq!(
        tensor.eval(tensor2(123, String::from("hello"))),
        tensor2(String::from("123"), 5)
    );
}

#[test]
fn a_tensor_input_can_be_one_opaque_factor() {
    let opaque =
        function_primitive(|Snoc(Snoc(Nil, left), right): Snoc<Snoc<Nil, i32>, i32>| left + right);
    let tensor = TensorMap::from_morphisms(Snoc(Nil, opaque));

    let result = tensor.eval(tensor2(20, 22));

    assert_eq!(result, 42);
}

#[test]
fn a_tensor_output_remains_one_opaque_factor() {
    let duplicate = function_primitive(|value: i32| tensor2(value, value + 1));
    let tensor = TensorMap::from_morphisms(Snoc(Nil, duplicate));

    let result: Snoc<Snoc<Nil, i32>, i32> = tensor.eval(41);

    assert_eq!(result, tensor2(41, 42));
}

struct UserId(u64);
struct WordId(u64);

struct UserIdToWordId;

impl Kernel for UserIdToWordId {
    type Signature = UserIdToWordIdSignature;

    fn execute(&self, input: UserId) -> WordId {
        WordId(input.0)
    }
}

struct UserIdToWordIdSignature;

impl Signature for UserIdToWordIdSignature {
    type Input = UserId;
    type Output = WordId;
}

struct BoolNot;

impl Kernel for BoolNot {
    type Signature = BoolNotSignature;

    fn execute(&self, input: bool) -> bool {
        !input
    }
}

struct BoolNotSignature;

impl Signature for BoolNotSignature {
    type Input = bool;
    type Output = bool;
}

#[test]
fn tensor_map_preserves_newtype_component_types() {
    let left = Primitive::new(UserIdToWordId);
    let right = Primitive::new(BoolNot);
    let tensor = TensorMap::new_ref(&left, &right);

    let result: Snoc<Snoc<Nil, WordId>, bool> = tensor.eval(tensor2(UserId(42), true));

    let Snoc(Snoc(Nil, word_id), flag) = result;
    assert_eq!(word_id.0, 42);
    assert!(!flag);
}
