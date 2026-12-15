use crate::dsl::{
    ir::{self, SyntaxClosed, SyntaxCompose, SyntaxExecute},
    shallow::{self, Eval},
};

struct IntUnary;
impl shallow::Signature for IntUnary {
    type Input = i32;
    type Output = i32;
}

type IntPair = shallow::Snoc<shallow::Snoc<shallow::Nil, i32>, i32>;
type IntPairObject = shallow::TensorObject<shallow::Atom<i32>, shallow::Atom<i32>>;

struct BoolUnary;
impl shallow::Signature for BoolUnary {
    type Input = bool;
    type Output = bool;
}

struct StringI32;
impl shallow::Signature for StringI32 {
    type Input = i32;
    type Output = String;
}

struct StringBool;
impl shallow::Signature for StringBool {
    type Input = bool;
    type Output = String;
}

fn shallow_primitive<S, F>(function: F) -> shallow::Primitive<shallow::TypedAdapter<S, F>>
where
    S: shallow::Signature,
    F: Fn(S::Input) -> S::Output,
{
    shallow::Primitive::new(shallow::TypedAdapter::new(function))
}

#[test]
fn function_primitive_matches_shallow_typed_adapter() {
    let ir_primitive = ir::fn_(|value: i32| value + 7);
    let shallow_primitive = shallow_primitive::<IntUnary, _>(|value| value + 7);

    assert_eq!(ir_primitive.ev(35), shallow_primitive.eval(35));
}

#[test]
fn composition_matches_shallow_compose() {
    let ir_pipeline = ir::fn_(|value: i32| value + 1).then(ir::fn_(|value: i32| value * 3));
    let shallow_pipeline = shallow::Compose::new(
        shallow_primitive::<IntUnary, _>(|value| value + 1),
        shallow_primitive::<IntUnary, _>(|value| value * 3),
    );

    assert_eq!(ir_pipeline.ev(13), shallow_pipeline.eval(13));
}

#[test]
fn tensor_matches_shallow_tensor_map() {
    let ir_tensor = ir::tens(
        ir::fn_(|value: i32| value + 1),
        ir::fn_(|value: bool| !value),
    );
    let shallow_tensor = shallow::TensorMap::new(
        shallow_primitive::<IntUnary, _>(|value| value + 1),
        shallow_primitive::<BoolUnary, _>(|value| !value),
    );
    let input = shallow::Snoc(shallow::Snoc(shallow::Nil, 41), true);

    assert_eq!(ir_tensor.ev(input), shallow_tensor.eval(input));
}

#[test]
fn coproduct_constructors_match_shallow_copair() {
    let ir_dispatch = ir::copair(
        ir::fn_(|value: i32| value.to_string()),
        ir::fn_(|value: bool| value.to_string()),
    );
    let shallow_dispatch = shallow::Copair::new(
        shallow_primitive::<StringI32, _>(|value| value.to_string()),
        shallow_primitive::<StringBool, _>(|value| value.to_string()),
    );

    assert_eq!(
        ir_dispatch.ev(shallow::Coproduct::Inl(42)),
        shallow_dispatch.eval(shallow::Coproduct::Inl(42)),
    );
    assert_eq!(
        ir_dispatch.ev(shallow::Coproduct::Inr(true)),
        shallow_dispatch.eval(shallow::Coproduct::Inr(true)),
    );
}

#[test]
fn curry_and_apply_match_shallow_implementation() {
    let ir_sum = ir::fn_object::<IntPairObject, shallow::Atom<i32>, _>(|values: IntPair| {
        let shallow::Snoc(shallow::Snoc(shallow::Nil, left), right) = values;
        left + right
    });
    let shallow_sum =
        shallow::ObjectPrimitive::<IntPairObject, shallow::Atom<i32>, _>::new(|values| {
            let shallow::Snoc(shallow::Snoc(shallow::Nil, left), right) = values;
            left + right
        });

    let ir_function = ir_sum.curry::<i32>().ev(10);
    let shallow_function = shallow::Curry::<_, shallow::Atom<i32>>::new(&shallow_sum).eval(10);
    let ir_result =
        ir::apply::<_, i32, i32>().ev(shallow::Snoc(shallow::Snoc(shallow::Nil, ir_function), 32));
    let shallow_result = shallow::Apply::<_, i32, i32>::new().eval(shallow::Snoc(
        shallow::Snoc(shallow::Nil, shallow_function),
        32,
    ));

    assert_eq!(ir_result, shallow_result);
}
