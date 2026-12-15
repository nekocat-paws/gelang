use conlang_generator::dsl::shallow::{Eval, Kernel, Primitive, Signature};

struct StringSignature;

impl Signature for StringSignature {
    type Input = String;
    type Output = String;
}

struct StringKernel<F> {
    function: F,
}

impl<F> Kernel for StringKernel<F>
where
    F: Fn(String) -> String,
{
    type Signature = StringSignature;

    fn execute(&self, input: String) -> String {
        (self.function)(input)
    }
}

fn add_ten(input: i32) -> i32 {
    input + 10
}

fn main() {
    let primitive = Primitive::new(StringKernel { function: add_ten });

    let _ = primitive.eval(String::from("hello"));
}
