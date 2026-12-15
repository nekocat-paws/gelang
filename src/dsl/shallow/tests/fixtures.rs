use super::*;

macro_rules! def_morphisms {
    (
        $(
            $in:ty => $out:ty {
                $(
                    $name:ident : $kernel:ident, $signature:ident =
                        |$arg:pat_param| $body:expr;
                )*
            }
        )*
    ) => {
        $(
            $(
                #[derive(Debug, Clone, Copy, Default)]
                pub(super) struct $kernel;

                #[derive(Debug, Clone, Default)]
                pub(super) struct $signature;

                impl Signature for $signature {
                    type Input = $in;
                    type Output = $out;
                }

                impl Kernel for $kernel {
                    type Signature = $signature;

                    #[inline]
                    fn execute(&self, $arg: $in) -> $out {
                        $body
                    }
                }

                #[allow(non_upper_case_globals)]
                pub(super) const $name: Primitive<$kernel> = Primitive::new($kernel);
            )*
        )*
    };
}

def_morphisms! {
    i32 => i32 {
        Increment: IncrementKernel, IncrementSignature = |x| x + 1;
        Double: DoubleKernel, DoubleSignature = |x| x * 2;
        AddTen: AddTenFixtureKernel, AddTenFixtureSignature = |x| x + 10;
        MultiplyTen: MultiplyTenKernel, MultiplyTenSignature = |x| x * 10;
    }

    i32 => String {
        IntegerToString: IntegerToStringKernel, IntegerToStringSignature = |x| x.to_string();
    }

    String => usize {
        StringLength: StringLengthKernel, StringLengthSignature = |s| s.len();
    }

    i32 => usize {
        StringLengthFromInt: StringLengthFromIntKernel, StringLengthFromIntSignature =
            |x| x.to_string().len();
    }

    String => String {
        StringToString: StringToStringKernel, StringToStringSignature =
            |s| s.len().to_string();
    }
}

pub(super) type PairObject = TensorObject<Atom<i32>, Atom<i32>>;
type PairValue = Snoc<Snoc<Nil, i32>, i32>;

fn add_pair(Snoc(Snoc(Nil, left), right): PairValue) -> i32 {
    left + right
}

#[allow(non_upper_case_globals)]
pub(super) const AddPair: ObjectPrimitive<PairObject, Atom<i32>, fn(PairValue) -> i32> =
    ObjectPrimitive::new(add_pair);

// Primitive専用のKernel

pub(super) struct AddTenSignature;

impl Signature for AddTenSignature {
    type Input = i32;
    type Output = i32;
}

pub(super) struct AddTenKernel;

impl Kernel for AddTenKernel {
    type Signature = AddTenSignature;

    #[inline]
    fn execute(&self, input: i32) -> i32 {
        input + 10
    }
}
