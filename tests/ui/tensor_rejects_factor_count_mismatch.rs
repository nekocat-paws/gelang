use conlang_generator::dsl::shallow::{Eval, Nil, Snoc};
use conlang_generator::dsl::*;

fn assert_eval<M, Input>(_: &M)
where
    M: Eval<Input = Input>,
{
}

fn main() {
    let integer = fn_(|value: i32| value + 1);
    let boolean = fn_(|value: bool| !value);
    let map = tens(integer, boolean);
    assert_eval::<_, Snoc<Nil, i32>>(&map);
    assert_eval::<_, Snoc<Snoc<Snoc<Nil, i32>, bool>, &'static str>>(&map);
}
