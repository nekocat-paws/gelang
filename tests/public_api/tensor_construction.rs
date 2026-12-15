use super::support::{add_one, double};
use conlang_generator::dsl::ir::*;

#[test]
fn macros_work_through_ir_paths_without_helper_imports() {
    let pipeline = conlang_generator::dsl::ir::pipe!(fn_(|n: i32| n + 1), fn_(|n: i32| n * 2),);
    assert_eq!(pipeline.ev(3), 8);

    let tensor = conlang_generator::dsl::ir::tens!(fn_(|n: i32| n + 1), fn_(|n: i32| n * 2),);
    let input = conlang_generator::dsl::ir::raw_vtens!(3, 4);
    let conlang_generator::dsl::ir::ptens!(first, second) = tensor.ev(input);
    assert_eq!((first, second), (4, 8));
}

#[test]
fn tensor_ex_uses_tuple_input_and_output() {
    let left = fn_(|x: i32| x + 1);
    let right = fn_(|y: i32| y * 2);

    let result = tens(left, right).ev(raw_vtens!(10, 20));

    assert_eq!(result, raw_vtens!(11, 40));
}

#[test]
fn tensor3_ex_uses_tuple_input_and_output() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);

    let first = tens(f, g);
    let tensor = tens(first, h);

    assert_eq!(tensor.ev(raw_vtens!(10, 20, 30)), raw_vtens!(11, 40, 27));
}

#[test]
fn tensor3_ex_is_association_independent() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);

    let second = tens(g, h);
    let tensor = tens(f, second);

    assert_eq!(tensor.ev(raw_vtens!(10, 20, 30)), raw_vtens!(11, 40, 27));
}

#[test]
fn tensor_ex_uses_two_inputs_and_outputs() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);

    let tensor = tens(f, g);

    assert_eq!(tensor.ev(raw_vtens!(10, 20)), raw_vtens!(11, 40),);
}

#[test]
fn tensor3_ex_left_associated() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);

    let first = tens(f, g);
    let tensor = tens(first, h);

    assert_eq!(tensor.ev(raw_vtens!(10, 20, 30)), raw_vtens!(11, 40, 27),);
}

#[test]
fn tensor3_ex_right_associated() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);

    let second = tens(g, h);
    let tensor = tens(f, second);

    assert_eq!(tensor.ev(raw_vtens!(10, 20, 30)), raw_vtens!(11, 40, 27),);
}

#[test]
fn tensor3_ex_association_independent() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let left_pair = tens(f, g);
    let left = tens(left_pair, h);
    let right_pair = tens(g, h);
    let right = tens(f, right_pair);

    let input = raw_vtens!(10, 20, 30);
    let expected = raw_vtens!(11, 40, 27);

    assert_eq!(left.ev(input), expected);
    assert_eq!(right.ev(input), expected);
}

#[test]
fn tensor4_ex_mixed_association() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let i = fn_(|x: i32| x * 4);
    let left = tens(f, g);
    let right = tens(h, i);
    let tensor = tens(left, right);

    assert_eq!(
        tensor.ev(raw_vtens!(10, 20, 30, 40)),
        raw_vtens!(11, 40, 27, 160),
    );
}

#[test]
fn tensor4_ex_right_associated() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let i = fn_(|x: i32| x * 4);
    let inner = tens(h, i);
    let middle = tens(g, inner);
    let tensor = tens(f, middle);

    assert_eq!(
        tensor.ev(raw_vtens!(10, 20, 30, 40)),
        raw_vtens!(11, 40, 27, 160),
    );
}

#[test]
fn tensor4_ex_left_associated() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let i = fn_(|x: i32| x * 4);
    let first = tens(f, g);
    let second = tens(first, h);
    let tensor = tens(second, i);

    assert_eq!(
        tensor.ev(raw_vtens!(10, 20, 30, 40)),
        raw_vtens!(11, 40, 27, 160),
    );
}

#[test]
fn tensor5_ex_mixed_association() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let i = fn_(|x: i32| x * 4);
    let j = fn_(|x: i32| x / 5);
    let middle = tens(g, h);
    let left = tens(f, middle);
    let right = tens(i, j);
    let tensor = tens(left, right);

    assert_eq!(
        tensor.ev(raw_vtens!(10, 20, 30, 40, 50)),
        raw_vtens!(11, 40, 27, 160, 10),
    );
}

#[test]
fn tensor5_ex_right_associated() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let i = fn_(|x: i32| x * 4);
    let j = fn_(|x: i32| x / 5);
    let last = tens(i, j);
    let fourth = tens(h, last);
    let third = tens(g, fourth);
    let tensor = tens(f, third);

    assert_eq!(
        tensor.ev(raw_vtens!(10, 20, 30, 40, 50)),
        raw_vtens!(11, 40, 27, 160, 10),
    );
}

#[test]
fn tensor3_ex_accepts_right_nested_input() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);

    let gh = tens(g, h);
    let tensor = tens(f, gh);

    assert_eq!(
        tensor.ev(raw_vtens!(10, raw_vtens!(20, 30))),
        raw_vtens!(11, 40, 27)
    );
}

#[test]
fn tensor3_ex_accepts_left_nested_input() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);

    let fg = tens(f, g);
    let tensor = tens(fg, h);

    assert_eq!(
        tensor.ev(raw_vtens!(raw_vtens!(10, 20), 30)),
        raw_vtens!(11, 40, 27)
    );
}

#[test]
fn tensor3_ex_accepts_differently_associated_input() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);

    let gh = tens(g, h);
    let tensor = tens(f, gh);

    assert_eq!(
        tensor.ev(raw_vtens!(raw_vtens!(10, 20), 30)),
        raw_vtens!(11, 40, 27)
    );
}

#[test]
fn tensor4_ex_accepts_balanced_nested_input() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let i = fn_(|x: i32| x * 4);

    let hi = tens(h, i);
    let ghi = tens(g, hi);
    let tensor = tens(f, ghi);

    assert_eq!(
        tensor.ev(raw_vtens!(raw_vtens!(10, 20), raw_vtens!(30, 40))),
        raw_vtens!(11, 40, 27, 160),
    );
}

#[test]
fn tensor4_ex_accepts_deeply_right_nested_input() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let i = fn_(|x: i32| x * 4);

    let hi = tens(h, i);
    let ghi = tens(g, hi);
    let tensor = tens(f, ghi);

    assert_eq!(
        tensor.ev(raw_vtens!(10, raw_vtens!(20, raw_vtens!(30, 40)))),
        raw_vtens!(11, 40, 27, 160),
    );
}

#[test]
fn tensor4_ex_accepts_mixed_nested_input() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let i = fn_(|x: i32| x * 4);

    let fg = tens(f, g);
    let hi = tens(h, i);
    let tensor = tens(fg, hi);

    assert_eq!(
        tensor.ev(raw_vtens!(10, raw_vtens!(20, 30), 40)),
        raw_vtens!(11, 40, 27, 160),
    );
}

#[test]
fn tensor5_ex_accepts_nested_input_with_different_grouping() {
    let f = fn_(|x: i32| x + 1);
    let g = fn_(|x: i32| x * 2);
    let h = fn_(|x: i32| x - 3);
    let i = fn_(|x: i32| x * 4);
    let j = fn_(|x: i32| x / 5);

    let ij = tens(i, j);
    let hij = tens(h, ij);
    let ghij = tens(g, hij);
    let tensor = tens(f, ghij);

    assert_eq!(
        tensor.ev(raw_vtens!(raw_vtens!(10, 20), 30, raw_vtens!(40, 50))),
        raw_vtens!(11, 40, 27, 160, 10),
    );
}

#[test]
fn vtens_normalizes_right_nested_input() {
    assert_eq!(raw_vtens!(10, raw_vtens!(20, 30)), raw_vtens!(10, 20, 30),);
}

#[test]
fn vtens_normalizes_left_nested_input() {
    assert_eq!(raw_vtens!(raw_vtens!(10, 20), 30), raw_vtens!(10, 20, 30),);
}

#[test]
fn vtens_normalizes_mixed_nested_input() {
    assert_eq!(
        raw_vtens!(raw_vtens!(10, 20), raw_vtens!(30, 40)),
        raw_vtens!(10, 20, 30, 40),
    );
}

#[test]
fn vtens_normalizes_nested_input_with_trailing_commas() {
    assert_eq!(raw_vtens!(10, raw_vtens!(20, 30,),), raw_vtens!(10, 20, 30),);
}

#[test]
fn tensor_macro_flat_construction() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: i32| x * 2);
    let third = fn_(|x: i32| x - 3);
    let tensor = tens!(first, second, third);

    assert_eq!(tensor.ev(raw_vtens!(10, 20, 30)), raw_vtens!(11, 40, 27));
}

#[test]
fn tensor_macro_reuses_copy_arrows() {
    let first = fn_(add_one);
    let second = fn_(double);
    let tensor = tens!(first, second);
    let single = tens!(first);

    assert_eq!(first.ev(3), 4);
    assert_eq!(second.ev(4), 8);
    assert_eq!(tensor.ev(raw_vtens!(3, 4)), raw_vtens!(4, 8));
    assert_eq!(single.ev(3), 4);
}

#[test]
fn temporary_copy_arrows_produce_owned_ir() {
    let pipeline = fn_(add_one).then(fn_(double));
    let tensor = tens(fn_(add_one), fn_(double));

    assert_eq!(pipeline.ev(3), 8);
    assert_eq!(tensor.ev(raw_vtens!(3, 4)), raw_vtens!(4, 8));
}

#[test]
fn non_copy_arrows_can_use_borrowed_composition_and_tensor_apis() {
    let offset = String::from("!");
    let first = fn_(move |value: i32| value + offset.len() as i32);
    let second = fn_(double);

    let pipeline = (&first).then(&second);
    let reverse = (&second).comp(&first);
    let free_pipeline = comp(&second, &first);
    let tensor = (&first).tens(&second);
    let free_tensor = tens(&first, &second);
    let macro_tensor = tens!(&first, &second);

    assert_eq!(first.ev(3), 4);
    assert_eq!(pipeline.ev(3), 8);
    assert_eq!(reverse.ev(3), 8);
    assert_eq!(free_pipeline.ev(3), 8);
    assert_eq!(tensor.ev(raw_vtens!(3, 4)), raw_vtens!(4, 8));
    assert_eq!(free_tensor.ev(raw_vtens!(3, 4)), raw_vtens!(4, 8));
    assert_eq!(macro_tensor.ev(raw_vtens!(3, 4)), raw_vtens!(4, 8));
}

#[test]
fn tensor_macro_right_nested_construction() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: i32| x * 2);
    let third = fn_(|x: i32| x - 3);
    let nested = tens!(second, third);
    let tensor = tens!(first, nested);

    assert_eq!(tensor.ev(raw_vtens!(10, 20, 30)), raw_vtens!(11, 40, 27));
}

#[test]
fn tensor_macro_left_nested_construction() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: i32| x * 2);
    let third = fn_(|x: i32| x - 3);
    let nested = tens!(first, second);
    let tensor = tens!(nested, third);

    assert_eq!(tensor.ev(raw_vtens!(10, 20, 30)), raw_vtens!(11, 40, 27));
}

#[test]
fn tensor_macro_mixed_nested_construction() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: i32| x * 2);
    let third = fn_(|x: i32| x - 3);
    let fourth = fn_(|x: i32| x * 4);
    let left = tens!(first, second);
    let right = tens!(third, fourth);
    let tensor = tens!(left, right);

    assert_eq!(
        tensor.ev(raw_vtens!(10, 20, 30, 40)),
        raw_vtens!(11, 40, 27, 160),
    );
}

#[test]
fn tensor_macro_deeply_nested_construction() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: i32| x * 2);
    let third = fn_(|x: i32| x - 3);
    let fourth = fn_(|x: i32| x * 4);
    let innermost = tens!(third, fourth);
    let middle = tens!(second, innermost);
    let tensor = tens!(first, middle);

    assert_eq!(
        tensor.ev(raw_vtens!(10, 20, 30, 40)),
        raw_vtens!(11, 40, 27, 160),
    );
}

#[test]
fn tensor_function_and_macro_are_equivalent() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: i32| x * 2);
    let third = fn_(|x: i32| x - 3);
    let nested_function = tens(second, third);
    let function = tens(first, nested_function);
    let nested_macro = tens!(second, third);
    let macro_result = tens!(first, nested_macro);

    let input = raw_vtens!(10, 20, 30);

    assert_eq!(function.ev(input), macro_result.ev(input),);
}

#[test]
fn tensor_type_matches_value_construction() {
    type T = Tens!(i32, bool, char);

    let value: T = raw_vtens!(10, true, 'x');

    assert_eq!(value, raw_vtens!(10, true, 'x'));
}

// #[test]
// fn tensor_type_is_associatively_normalized() {
//     type Flat = Tens!(i32, bool, char);
//     type LeftNested = Tens!(Tens!(i32, bool), char);
//     type RightNested = Tens!(i32, Tens!(bool, char));
//
//     let value: Flat = raw_vtens!(10, true, 'x');
//
//     let _: LeftNested = value;
//     let _: RightNested = value;
// }

#[test]
fn tensor_morphism_accepts_matching_tensor_value() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: bool| !x);
    let third = fn_(|x: char| x.to_ascii_uppercase());
    let morphism = tens!(first, second, third);

    let input = raw_vtens!(10, true, 'x');

    assert_eq!(morphism.ev(input), raw_vtens!(11, false, 'X'),);
}

#[test]
fn nested_tensor_morphism_accepts_flat_tensor_value() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: bool| !x);
    let third = fn_(|x: char| x.to_ascii_uppercase());
    let nested = tens!(second, third);
    let morphism = tens!(first, nested);

    let input = raw_vtens!(10, true, 'x');

    assert_eq!(morphism.ev(input), raw_vtens!(11, false, 'X'),);
}

#[test]
fn left_nested_tensor_morphism_accepts_flat_tensor_value() {
    let first = fn_(|x: i32| x + 1);
    let second = fn_(|x: bool| !x);
    let third = fn_(|x: char| x.to_ascii_uppercase());
    let nested = tens!(first, second);
    let morphism = tens!(nested, third);

    let input = raw_vtens!(10, true, 'x');

    assert_eq!(morphism.ev(input), raw_vtens!(11, false, 'X'),);
}
