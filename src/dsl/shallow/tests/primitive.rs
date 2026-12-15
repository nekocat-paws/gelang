use super::fixtures::*;
use super::*;

#[test]
fn primitive_evaluates_kernel() {
    let primitive = Primitive::new(AddTenKernel);

    let input: <AddTenSignature as Signature>::Input = 5;
    let output: <AddTenSignature as Signature>::Output = primitive.eval(input);

    assert_eq!(output, 15);
}

struct AddTenSignature;

impl Signature for AddTenSignature {
    type Input = i32;
    type Output = i32;
}

struct AddTenKernel<F> {
    function: F,
}

impl<F> Kernel for AddTenKernel<F>
where
    F: Fn(i32) -> i32,
{
    type Signature = AddTenSignature;

    #[inline]
    fn execute(&self, input: i32) -> i32 {
        (self.function)(input)
    }
}

fn add_ten(input: i32) -> i32 {
    input + 10
}

#[test]
fn primitive_executes_stored_function() {
    let primitive = Primitive::new(AddTenKernel { function: add_ten });

    assert_eq!(primitive.eval(5), 15);
}

#[test]
fn primitive_executes_stored_closure() {
    let offset = 10;

    let primitive = Primitive::new(AddTenKernel {
        function: move |input| input + offset,
    });

    assert_eq!(primitive.eval(5), 15);
}

#[test]
fn primitive_infers_signature_types() {
    let primitive = Primitive::new(AddTenKernel { function: add_ten });

    let input: <AddTenSignature as Signature>::Input = 5;
    let output: <AddTenSignature as Signature>::Output = primitive.eval(input);

    assert_eq!(output, 15);
}
