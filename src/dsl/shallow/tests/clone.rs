use super::fixtures::*;
use super::*;

fn assert_clone_type<T: Clone>() {}

fn assert_clone<T: Clone>(_: &T) {}

fn assert_copy<T: Copy>() {}

struct NonCopy;

#[derive(Clone, Copy)]
struct CopySignature;

impl Signature for CopySignature {
    type Input = i32;
    type Output = i32;
}

#[derive(Clone, Copy)]
struct CopyKernel;

impl Kernel for CopyKernel {
    type Signature = CopySignature;

    fn execute(&self, input: i32) -> i32 {
        input + 1
    }
}

#[derive(Debug)]
struct NonClone;

#[test]
fn basic_computations_implement() {
    assert_clone_type::<Symmetry<String, String>>();
    assert_clone_type::<TerminalMap<String>>();
    assert_clone_type::<Apply<String, String, String>>();
}

#[test]
fn product_and_coproduct_types_implement() {
    assert_clone_type::<Identity<String>>();
    assert_clone_type::<Coproduct<String, Vec<i32>>>();

    assert_clone_type::<Inl<String, String>>();
    assert_clone_type::<Inr<String, String>>();

    assert_clone_type::<Copair<Identity<String>, Identity<String>>>();

    assert_clone_type::<TensorMap<Snoc<Snoc<Nil, Identity<String>>, Identity<String>>>>();
}

#[test]
fn basic_computations_implement_copy() {
    assert_copy::<Identity<NonCopy>>();
    assert_copy::<TerminalMap<NonCopy>>();
    assert_copy::<Symmetry<NonCopy, NonCopy>>();
    assert_copy::<Inl<NonCopy, NonCopy>>();
    assert_copy::<Inr<NonCopy, NonCopy>>();
    assert_copy::<Hom<NonCopy, NonCopy>>();
    assert_copy::<Apply<NonCopy, NonCopy, NonCopy>>();
    assert_copy::<Curry<'static, NonCopy, NonCopy>>();
}

#[test]
fn arrow_composites_are_copy_when_their_contents_are_copy() {
    type Primitive = super::super::Primitive<CopyKernel>;
    type Arrow = Compose<Identity<NonCopy>, Primitive>;
    type FactorColumn = Snoc<Nil, Arrow>;

    assert_copy::<Primitive>();
    assert_copy::<Arrow>();
    assert_copy::<FactorColumn>();
    assert_copy::<TensorMap<FactorColumn>>();
    assert_copy::<TensorMorphisms<FactorColumn>>();
    assert_copy::<Copair<Identity<NonCopy>, Identity<NonCopy>>>();
    assert_copy::<Adapter<fn(i32) -> i32>>();
    assert_copy::<TypedAdapter<NonCopy, fn(i32) -> i32>>();
    assert_copy::<Function<Hom<NonCopy, NonCopy>, u32>>();
    assert_copy::<Curried<'static, NonCopy, u32, NonCopy>>();

    let primitive = Primitive::new(CopyKernel);
    let copied_primitive = primitive;
    assert_eq!(primitive.eval(3), copied_primitive.eval(3));

    let offset = 10;
    let adapter = Adapter::new(move |value| value + offset);
    let copied_adapter = adapter;
    assert_eq!(adapter.call(3), copied_adapter.call(3));
}

#[test]
fn composition_types_implement() {
    assert_clone_type::<Compose<Identity<String>, Identity<String>>>();
}

#[test]
fn hom_types_implement() {
    assert_clone_type::<Hom<i32, String>>();

    assert_clone_type::<Function<Hom<i32, String>, fn(i32) -> String>>();
}

#[test]
fn currying_types_implement() {
    assert_clone_type::<Curry<NonClone, i32>>();

    assert_clone_type::<Curried<NonClone, String, i32>>();
}

#[test]
fn primitive_supports() {
    let add = Increment;

    assert_clone(&add);
}

#[test]
fn phantom_types_do_not_require() {
    assert_clone_type::<Inl<NonClone, NonClone>>();
    assert_clone_type::<Inr<NonClone, NonClone>>();

    assert_clone_type::<Hom<NonClone, NonClone>>();

    assert_clone_type::<Function<Hom<NonClone, NonClone>, fn(NonClone) -> NonClone>>();
}

#[test]
fn composition_supports() {
    let add = Increment;
    let mul = Double;

    let left = Compose::new(add, mul);

    let pipeline_a = Compose::new(left, add);
    let pipeline_b = Compose::new(left, add);

    assert_eq!(pipeline_a.eval(3), pipeline_b.eval(3));
}

#[test]
fn then_and_comp_are_equivalent() {
    let add = Increment;
    let mul = Double;

    let left = Compose::new(add, mul);
    let right = Compose::new(add, mul);

    assert_eq!(left.eval(3), right.eval(3));
}
