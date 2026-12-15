pub trait Signature {
    type Input;
    type Output;
}

pub trait Kernel {
    type Signature: Signature;

    fn execute(
        &self,
        input: <Self::Signature as Signature>::Input,
    ) -> <Self::Signature as Signature>::Output;
}
