use crate::dsl::shallow::{Kernel, Primitive, Signature, TypedAdapter};

struct StringSignature;

impl Signature for StringSignature {
    type Input = String;
    type Output = String;
}

struct AddTenSignature;

impl Signature for AddTenSignature {
    type Input = i32;
    type Output = i32;
}

fn normalize(input: String) -> String {
    input.trim().to_string()
}

fn add_ten(input: i32) -> i32 {
    input + 10
}

#[test]
fn accepts_function_matching_signature() {
    let kernel = TypedAdapter::<StringSignature, _>::new(normalize);

    let output = kernel.execute("  hello  ".to_string());

    assert_eq!(output, "hello");
}

#[test]
fn accepts_closure_matching_signature() {
    let offset = 10;

    let kernel = TypedAdapter::<AddTenSignature, _>::new(move |input| input + offset);

    assert_eq!(kernel.execute(5), 15);
}

#[test]
fn works_through_primitive() {
    let primitive = Primitive::new(TypedAdapter::<AddTenSignature, _>::new(add_ten));

    assert_eq!(primitive.kernel.execute(5), 15);
}
