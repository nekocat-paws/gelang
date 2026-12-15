use conlang_generator::dsl::shallow::{Signature, TypedAdapter};

struct StringSignature;

impl Signature for StringSignature {
    type Input = String;
    type Output = String;
}

fn add_ten(input: i32) -> i32 {
    input + 10
}

fn main() {
    let _kernel = TypedAdapter::<StringSignature, _>::new(add_ten);
}
