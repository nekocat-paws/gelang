use conlang_generator::dsl::shallow::primitive::{Kernel, Signature};
use conlang_generator::dsl::shallow::{Curried, Primitive};

struct SignatureForKernel;

impl Signature for SignatureForKernel {
    type Input = ();
    type Output = ();
}

struct NonCopyKernel;

impl Kernel for NonCopyKernel {
    type Signature = SignatureForKernel;

    fn execute(&self, (): ()) {}
}

fn requires_copy<T: Copy>() {}

fn main() {
    requires_copy::<Primitive<NonCopyKernel>>();
    requires_copy::<Curried<'static, (), String, ()>>();
}
