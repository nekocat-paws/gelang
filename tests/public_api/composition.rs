use super::support::{add_one, add_ten, double};
use conlang_generator::dsl::ir::*;

#[test]
fn id_returns_the_input_unchanged() {
    assert_eq!(id().ev(42), 42);
    assert_eq!(id().ev("hello"), "hello");
    assert_eq!(id().ev((1, "hello")), (1, "hello"));
}

#[test]
fn id_is_polymorphic_over_input_types() {
    let _: i32 = id().ev(42);
    let _: String = id().ev(String::from("hello"));
    let _: (bool, i32) = id().ev((true, 42));
}

#[test]
fn id_composes_without_changing_behavior() {
    let add = fn_(add_one);
    let identity = id();
    let final_identity = id();

    let first = identity.then(add);
    let pipeline = first.then(final_identity);

    assert_eq!(pipeline.ev(3), 4);
    assert_eq!(add.ev(3), 4);
}

#[test]
fn id_is_the_identity_for_composition() {
    let add = fn_(add_one);
    let identity = id();

    let left = identity.then(add);
    let right = add.then(identity);

    assert_eq!(left.ev(3), add.ev(3));
    assert_eq!(right.ev(3), add.ev(3));
}

#[test]
fn primitive_can_fn_function_and_closure() {
    let add = fn_(add_one);
    let double = fn_(|x: i32| x * 2);

    assert_eq!(add.ev(3), 4);
    assert_eq!(double.ev(3), 6);
}

#[test]
fn then_composes_from_left_to_right() {
    let add = fn_(add_one);
    let mul = fn_(double);

    let pipeline = add.then(mul);

    assert_eq!(pipeline.ev(3), 8);
}

#[test]
fn non_copy_composition_can_borrow_arrows() {
    let offset = String::from("!");
    let first = fn_(move |value: i32| value + offset.len() as i32);
    let second = fn_(double);
    let pipeline = (&first).then(&second);

    assert_eq!(first.ev(3), 4);
    assert_eq!(pipeline.ev(3), 8);
}

#[test]
fn composition_chain_keeps_intermediate_alive() {
    let first = fn_(add_one);
    let second = fn_(double);
    let third = fn_(add_ten);
    let middle = first.then(second);
    let pipeline = middle.then(third);

    assert_eq!(middle.ev(3), 8);
    assert_eq!(pipeline.ev(3), 18);
}

#[test]
fn comp_composes_in_mathematical_order() {
    let add = fn_(add_one);
    let mul = fn_(double);

    let pipeline = mul.comp(add);

    assert_eq!(pipeline.ev(3), 8);
}

#[test]
fn composition_forms_preserve_newtype_stages_and_order() {
    #[derive(Debug, PartialEq, Eq)]
    struct RawText(String);
    #[derive(Debug, PartialEq, Eq)]
    struct NormalizedText(String);
    #[derive(Debug, PartialEq, Eq)]
    struct Tokens(Vec<String>);
    #[derive(Debug, PartialEq, Eq)]
    struct RenderedText(String);

    let normalize = || fn_(|input: RawText| NormalizedText(input.0.trim().to_lowercase()));
    let tokenize = || {
        fn_(|input: NormalizedText| Tokens(input.0.split_whitespace().map(str::to_owned).collect()))
    };
    let render = || fn_(|input: Tokens| RenderedText(input.0.join("-")));
    let input = RawText(" Hello   World ".to_owned());
    let expected = RenderedText("hello-world".to_owned());

    let via_then = normalize().then(tokenize()).then(render()).ev(input);
    let via_comp =
        comp(render(), comp(tokenize(), normalize())).ev(RawText(" Hello   World ".to_owned()));
    let via_pipe_macro =
        pipe!(normalize(), tokenize(), render()).ev(RawText(" Hello   World ".to_owned()));

    assert_eq!(via_then, expected);
    assert_eq!(via_comp, expected);
    assert_eq!(via_pipe_macro, expected);
}

#[test]
fn comp_macro_accepts_one_arrow() {
    let arrow = fn_(|x: i32| x + 1);

    let composed = pipe!(arrow);

    assert_eq!(composed.ev(10), 11);
}

#[test]
fn comp_macro_accepts_two_arrows() {
    let composed = pipe!(fn_(|x: i32| x + 1), fn_(|x: i32| x * 2),);

    assert_eq!(composed.ev(10), 22);
}

#[test]
fn comp_macro_accepts_three_arrows() {
    let composed = pipe!(
        fn_(|x: i32| x + 1),
        fn_(|x: i32| x * 2),
        fn_(|x: i32| x - 3),
    );

    assert_eq!(composed.ev(10), 19);
}

#[test]
fn comp_macro_accepts_many_arrows() {
    let composed = pipe!(
        fn_(|x: i32| x + 1),
        fn_(|x: i32| x * 2),
        fn_(|x: i32| x - 3),
        fn_(|x: i32| x * 4),
        fn_(|x: i32| x + 5),
    );

    assert_eq!(composed.ev(10), 81);
}

#[test]
fn comp_macro_accepts_trailing_comma() {
    let composed = pipe!(
        fn_(|x: i32| x + 1),
        fn_(|x: i32| x * 2),
        fn_(|x: i32| x - 3),
    );

    assert_eq!(composed.ev(10), 19);
}

#[test]
fn comp_macro_composes_left_to_right() {
    let composed = pipe!(
        fn_(|x: i32| x - 10),
        fn_(|x: i32| x * 3),
        fn_(|x: i32| x + 5),
    );

    // (10 - 10) * 3 + 5
    assert_eq!(composed.ev(10), 5);
}

#[test]
fn comp_macro_matches_nested_comp_function() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: i32| x * 2);
    let third = fn_(|x: i32| x - 3);

    let actual = pipe!(first, second, third);
    let expected = comp(third, comp(second, first));

    assert_eq!(actual.ev(10), expected.ev(10));
}

#[test]
fn comp_macro_handles_different_signatures() {
    let composed = pipe!(
        fn_(|x: i32| x.to_string()),
        fn_(|x: String| x.len()),
        fn_(|x: usize| x as i64 * 2),
    );

    assert_eq!(composed.ev(123), 6);
}

#[test]
fn comp_macro_evaluates_each_expression_once() {
    use std::cell::Cell;

    let first_count = Cell::new(0);
    let second_count = Cell::new(0);
    let third_count = Cell::new(0);

    let composed = pipe!(
        {
            first_count.set(first_count.get() + 1);
            fn_(|x: i32| x + 1)
        },
        {
            second_count.set(second_count.get() + 1);
            fn_(|x: i32| x * 2)
        },
        {
            third_count.set(third_count.get() + 1);
            fn_(|x: i32| x - 3)
        },
    );

    assert_eq!(first_count.get(), 1);
    assert_eq!(second_count.get(), 1);
    assert_eq!(third_count.get(), 1);

    assert_eq!(composed.ev(10), 19);

    // 評価時に射の構築式が再実行されないことも確認する。
    assert_eq!(first_count.get(), 1);
    assert_eq!(second_count.get(), 1);
    assert_eq!(third_count.get(), 1);
}

#[test]
fn comp_macro_owns_copyable_arrows() {
    fn increment(x: i32) -> i32 {
        x + 1
    }

    fn double(x: i32) -> i32 {
        x * 2
    }

    let first = fn_(increment);
    let second = fn_(double);

    let composed = pipe!(first, second);

    // 元の射も再利用できる。
    assert_eq!(first.ev(10), 11);
    assert_eq!(second.ev(10), 20);

    assert_eq!(composed.ev(10), 22);
}

#[test]
fn comp_macro_accepts_non_copy_arrows() {
    let captured = String::from("hello");

    let first = fn_(move |x: i32| x + captured.len() as i32);
    let second = fn_(|x: i32| x * 2);

    let composed = pipe!(first, second);

    assert_eq!(composed.ev(10), 30);
}

#[test]
fn comp_macro_accepts_temporary_arrows() {
    let composed = pipe!(
        fn_(|x: i32| x + 1),
        fn_(|x: i32| x * 2),
        fn_(|x: i32| x - 3),
    );

    assert_eq!(composed.ev(10), 19);
}

#[test]
fn then_and_comp_are_equivalent() {
    let add = fn_(add_one);
    let mul = fn_(double);

    let left = add.then(mul);
    let right = mul.comp(add);

    assert_eq!(left.ev(3), right.ev(3));
}

#[test]
fn then_supports_multiple_compositions() {
    let add = fn_(add_one);
    let mul = fn_(double);
    let offset = fn_(add_ten);

    let first = add.then(mul);
    let pipeline = first.then(offset);

    assert_eq!(pipeline.ev(3), 18);
}

#[test]
fn comp_supports_multiple_compositions() {
    let add = fn_(add_one);
    let mul = fn_(double);
    let offset = fn_(add_ten);

    let first = offset.comp(mul);
    let pipeline = first.comp(add);

    assert_eq!(pipeline.ev(3), 18);
}

#[test]
fn comp_supports_reusing_receiver() {
    let add = fn_(add_one);
    let mul = fn_(double);

    let left = add.then(mul);
    let pipeline_a = left.then(add);
    let pipeline_b = left.then(add);

    assert_eq!(pipeline_a.ev(3), pipeline_b.ev(3))
}

#[test]
fn comp_function_composes_in_mathematical_order() {
    let add = fn_(add_one);
    let mul = fn_(double);

    let pipeline = comp(mul, add);

    assert_eq!(pipeline.ev(3), 8);
}

#[test]
fn comp_function_and_method_are_equivalent() {
    let add = fn_(add_one);
    let mul = fn_(double);

    let method = mul.comp(add);
    let function = comp(mul, add);

    assert_eq!(method.ev(3), function.ev(3));
}

#[test]
fn free_comp_owns_copyable_arrows() {
    let first = fn_(add_one);
    let second = fn_(double);
    let pipeline = comp(second, first);

    assert_eq!(first.ev(3), 4);
    assert_eq!(second.ev(3), 6);
    assert_eq!(pipeline.ev(3), 8);
}

#[test]
fn comp_function_supports_multiple_compositions() {
    let add = fn_(add_one);
    let mul = fn_(double);
    let offset = fn_(add_ten);

    let inner = comp(mul, add);
    let pipeline = comp(offset, inner);

    assert_eq!(pipeline.ev(3), 18);
}

#[test]
fn comp_function_supports_reusing_receiver() {
    let add = fn_(add_one);
    let mul = fn_(double);

    let left = comp(mul, add);

    let next = fn_(add_one);
    let pipeline_a = left.then(next);
    let pipeline_b = left.then(next);

    assert_eq!(pipeline_a.ev(3), pipeline_b.ev(3));
}
