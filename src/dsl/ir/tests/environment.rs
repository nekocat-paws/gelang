use super::*;

struct TestEnvironment {
    offset: i32,
}

fn effect_add(env: &TestEnvironment, a: i32, b: i32) -> i32 {
    a + b + env.offset
}

#[test]
fn effect_function_can_be_adapted() {
    let primitive = fn_(|Snoc(Snoc(Snoc(_unit, env), a), b): _| effect_add(env, a, b));

    let env = TestEnvironment { offset: 5 };
    assert_eq!(primitive.ev(raw_vtens!(&env, 10, 20)), 35);
}

#[test]
fn zero_argument_effect_function_can_be_adapted() {
    fn get_offset(env: &TestEnvironment) -> i32 {
        env.offset
    }

    let primitive = fn_(|env: &TestEnvironment| get_offset(env));
    let env = TestEnvironment { offset: 42 };

    assert_eq!(primitive.ev(&env), 42);
}

#[test]
fn single_argument_effect_function_can_be_adapted() {
    fn add_offset(env: &TestEnvironment, value: i32) -> i32 {
        env.offset + value
    }

    let primitive = fn_(|ptens!(env, value): _| add_offset(env, value));

    let env = TestEnvironment { offset: 5 };
    assert_eq!(primitive.ev(raw_vtens!(&env, 10)), 15);
}

// TODO: ライフタイムとPrimitive
// 環境はInputでは無く受け取る、つまり、思想としては、エフェクトシステム
// #[test]
// fn mutable_reference_environment_can_be_adapted() {
//     fn increment_offset(env: &mut TestEnvironment, value: i32) -> i32 {
//         env.offset += value;
//         env.offset
//     }
//
//     let primitive = fn_(|ptens!(env, value): _| increment_offset(env, value));
//
//     let mut env = TestEnvironment { offset: 10 };
//         assert_eq!(primitive.ev(raw_vtens!(&mut env, 5)), 15);
//         assert_eq!(primitive.ev(raw_vtens!(&mut env, 3)), 18);
// }

// #[test]
// fn mutable_reference_environment_can_be_adapted_with_fn_() {
//     fn increment_offset(env: &mut TestEnvironment, value: i32) -> i32 {
//         env.offset += value;
//         env.offset
//     }
//
//     let function = |ptens!(env, value): _| increment_offset(env, value);
//     let primitive = fn_(function);
//
//     let mut env = TestEnvironment { offset: 10 };
//     assert_eq!(primitive.ev(raw_vtens!(&mut env, 5)), 15);
//     assert_eq!(primitive.ev(raw_vtens!(&mut env, 3)), 18);
// }

#[test]
fn immutable_reference_environment_can_be_adapted_with_fn_() {
    fn read_offset(env: &TestEnvironment, value: i32) -> i32 {
        env.offset + value
    }

    let primitive = fn_(|ptens!(env, value): _| read_offset(env, value));

    let env = TestEnvironment { offset: 10 };
    assert_eq!(primitive.ev(raw_vtens!(&env, 5)), 15);
    assert_eq!(primitive.ev(raw_vtens!(&env, 3)), 13);
}

#[test]
fn captured_closure_can_be_adapted_with_fn_() {
    let offset = 100;

    let primitive = fn_(move |value: i32| value + offset);

    assert_eq!(primitive.ev(23), 123);
}

#[test]
fn captured_string_can_be_adapted_with_fn_() {
    let prefix = String::from("Result");

    let primitive = fn_(move |input: Tens!(TestEnvironment, i32)| {
        let ptens!(env, value) = input;
        format!("{prefix}: {}", env.offset + value)
    });

    let env = TestEnvironment { offset: 100 };
    assert_eq!(primitive.ev(raw_vtens!(env, 23)), "Result: 123");
}
