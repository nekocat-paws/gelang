use conlang_generator::dsl::shallow::{Signature, TypedAdapter};

struct StringSignature;

impl Signature for StringSignature {
    type Input = String;
    type Output = String;
}

fn normalize(input: String) -> i32 {
    input.len() as i32
}

fn main() {
    let _kernel = TypedAdapter::<StringSignature, _>::new(normalize);
}
