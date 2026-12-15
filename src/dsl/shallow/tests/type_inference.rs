use super::fixtures::*;
use super::*;

#[test]
fn primitive_infers_signature_types() {
    let primitive = Primitive::new(AddTenKernel);

    let result: i32 = primitive.eval(5);

    assert_eq!(result, 15);
}

#[test]
fn compose_infers_intermediate_type() {
    let compose = Compose::new(IntegerToString, StringLength);

    let result: usize = compose.eval(12345);

    assert_eq!(result, 5);
}

#[test]
fn tensor_map_infers_component_types() {
    let left = IntegerToString;
    let right = StringLength;
    let tensor = TensorMap::new_ref(&left, &right);

    let result: Snoc<Snoc<Nil, String>, usize> = tensor.eval(tensor2(123, String::from("hello")));

    assert_eq!(result, tensor2(String::from("123"), 5));
}

#[test]
fn copair_infers_output_type() {
    let copair = Copair::new(StringLengthFromInt, StringLength);

    let result: usize = copair.eval(Coproduct::Inl(12345));

    assert_eq!(result, 5);
}

#[test]
fn inl_infers_input_type() {
    let injection = Inl::<Atom<i32>, Atom<String>>::new();

    let result = injection.eval(42);

    let expected: Coproduct<i32, String> = Coproduct::Inl(42);

    assert_eq!(result, expected);
}

#[test]
fn inr_infers_input_type() {
    let injection = Inr::<Atom<i32>, Atom<String>>::new();

    let result = injection.eval(String::from("hello"));

    let expected: Coproduct<i32, String> = Coproduct::Inr(String::from("hello"));

    assert_eq!(result, expected);
}

#[test]
fn curry_infers_function_output_type() {
    let curry = Curry::<_, Atom<i32>>::new(&AddPair);

    let function = curry.eval(10);
    let result: i32 = Apply::new().eval(tensor2(function, 20));

    assert_eq!(result, 30);
}

#[test]
fn apply_infers_argument_and_output_types() {
    let curry = Curry::<_, Atom<i32>>::new(&AddPair);
    let function = curry.eval(100);

    let result = Apply::new().eval(tensor2(function, 1));

    let expected: i32 = 101;
    assert_eq!(result, expected);
}

#[test]
fn curry_accepts_a_structured_tensor_input() {
    let add =
        ObjectPrimitive::<PairObject, Atom<i32>, _>::new(|Snoc(Snoc(Nil, captured), argument)| {
            captured + argument
        });
    let function = Curry::<_, Atom<i32>>::new(&add).eval(10);

    let result: i32 = Apply::new().eval(tensor2(function, 20));

    assert_eq!(result, 30);
}
