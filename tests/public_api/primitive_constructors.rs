use conlang_generator::dsl::ir::*;

// Primitive の構築

#[derive(Debug, Clone, PartialEq, Eq)]
struct UserId(u64);

impl std::ops::Deref for UserId {
    type Target = u64;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct WordId(u64);

// fn_

fn user_id_to_u64(id: UserId) -> u64 {
    id.0
}

fn u64_to_word_id(id: u64) -> WordId {
    WordId(id)
}

#[test]
fn primitive_fn_accepts_function() {
    let primitive = fn_(user_id_to_u64);

    assert_eq!(primitive.ev(UserId(100)), 100);
}

#[test]
fn primitive_fn_accepts_closure() {
    let primitive = fn_(|x: i32| x as u64);

    assert_eq!(primitive.ev(42), 42_u64);
}

#[test]
fn primitive_fn_accepts_capturing_closure() {
    let offset = 100_u64;

    let primitive = fn_(move |x: u64| x + offset);

    assert_eq!(primitive.ev(42), 142);
}

// fn one_zero_argument() -> i32 {
//     1
// }

fn one_unit_argument(_: ()) -> i32 {
    1
}

fn one_unit_type_argument(_: Unit) -> i32 {
    1
}

fn one(_: i32) -> i32 {
    1
}

// #[test]
// fn zero_argument_function_item_can_be_adapted() {
//     let primitive = fn_(one_zero_argument);
//     assert_eq!(primitive.ev(unit()), 1);
// }
//
// #[test]
// fn zero_argument_function_item_can_be_evaluated_with_unit_value() {
//     let primitive = fn_(one_zero_argument);
//     assert_eq!(primitive.ev(()), 1);
// }
//
// #[test]
// fn zero_argument_closure_can_be_adapted() {
//     let primitive = fn_(|| 1);
//     assert_eq!(primitive.ev(unit()), 1);
// }

#[test]
fn rust_unit_argument_function_item_can_be_adapted() {
    let primitive = fn_(one_unit_argument);
    assert_eq!(primitive.ev(()), 1);
}

#[test]
fn rust_unit_argument_closure_can_be_adapted() {
    let primitive = fn_(|_: ()| 1);
    assert_eq!(primitive.ev(()), 1);
}

#[test]
fn inferred_rust_unit_argument_closure_can_be_adapted() {
    let primitive = fn_(|_| 1);
    assert_eq!(primitive.ev(()), 1);
}

#[test]
fn dsl_unit_argument_function_item_can_be_adapted() {
    let primitive = fn_(one_unit_type_argument);
    assert_eq!(primitive.ev(unit()), 1);
}

#[test]
fn dsl_unit_argument_closure_can_be_adapted() {
    let primitive = fn_(|_: Unit| 1);
    assert_eq!(primitive.ev(unit()), 1);
}

#[test]
fn inferred_dsl_unit_argument_closure_can_be_adapted() {
    let primitive = fn_(|_: Unit| 1);
    assert_eq!(primitive.ev(unit()), 1);
}

#[test]
fn ignored_argument_function_item_can_be_adapted() {
    let primitive = fn_(one);
    assert_eq!(primitive.ev(42), 1);
}

#[test]
fn ignored_argument_closure_can_be_adapted() {
    let primitive = fn_(|_: i32| 1);
    assert_eq!(primitive.ev(42), 1);
}

#[test]
fn inferred_ignored_argument_closure_can_be_adapted() {
    let primitive = fn_(|_| 1);
    assert_eq!(primitive.ev(42), 1);
}

#[test]
fn ignored_rust_unit_argument_can_be_adapted() {
    let primitive = fn_(|_: ()| 1);
    assert_eq!(primitive.ev(()), 1);
}

#[test]
fn ignored_dsl_unit_argument_can_be_adapted() {
    let primitive = fn_(|_: Unit| 1);
    assert_eq!(primitive.ev(unit()), 1);
}

#[test]
fn primitive_fn_accepts_function_pointer() {
    let function: fn(UserId) -> u64 = user_id_to_u64;
    let primitive = fn_(function);

    assert_eq!(primitive.ev(UserId(42)), 42);
}

#[test]
fn primitive_fn_accepts_non_capturing_closure() {
    let primitive = fn_(|x: i32| x * 2);

    assert_eq!(primitive.ev(21), 42);
}

// さまざまな Rust の型

#[test]
fn primitive_constructors_support_various_rust_types() {
    let integer = fn_(|x: i32| x as u64);
    let float = fn_(|x: f64| x * 2.0);
    let boolean = fn_(|x: bool| !x);
    let character = fn_(|x: char| x.to_ascii_uppercase());
    let string = fn_(|x: String| x.len());

    assert_eq!(integer.ev(42), 42_u64);
    assert_eq!(float.ev(2.5), 5.0);
    assert!(!boolean.ev(true));
    assert_eq!(character.ev('a'), 'A');
    assert_eq!(string.ev(String::from("hello")), 5);
}

#[test]
fn primitive_constructors_support_tensor_values() {
    let primitive = fn_(|input: Tens!(UserId, String)| {
        let ptens!(id, name) = input;
        raw_vtens!(id.0, name.len())
    });

    assert_eq!(
        primitive.ev(raw_vtens!(UserId(42), String::from("hello"))),
        raw_vtens!(42, 5)
    );
}

// NewType と Deref

#[test]
fn primitive_preserves_newtype_distinction() {
    let user_id_to_raw = fn_(|id: UserId| *id);
    let raw_to_user_id = fn_(|id: u64| UserId(id));

    assert_eq!(user_id_to_raw.ev(UserId(42)), 42_u64);
    assert_eq!(raw_to_user_id.ev(42), UserId(42));
}

// 合成

#[test]
fn newly_created_primitives_can_be_composed() {
    let first = fn_(user_id_to_u64);
    let second = fn_(u64_to_word_id);

    let pipeline = first.then(second);

    assert_eq!(pipeline.ev(UserId(42)), WordId(42));
}

// const での構築

const USER_ID_TO_U64: fn(UserId) -> u64 = user_id_to_u64;

const CONST_FROM_FN: FunctionPrimitive<UserId, u64> = fn_::<UserId, u64, _>(USER_ID_TO_U64);

const CONST_DEFINE: FunctionPrimitive<UserId, u64> = fn_(USER_ID_TO_U64);

#[test]
fn primitive_constructors_are_const_usable() {
    assert_eq!(CONST_FROM_FN.ev(UserId(3)), 3);
    assert_eq!(CONST_DEFINE.ev(UserId(4)), 4);
}
