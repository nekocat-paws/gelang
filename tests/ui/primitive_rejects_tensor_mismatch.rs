use conlang_generator::dsl::shallow::{Eval, Nil, Snoc};
use conlang_generator::dsl::*;

struct UserId(u64);

fn assert_eval<M, Input, Output>(_: &M)
where
    M: Eval<Input = Input, Output = Output>,
{
}

fn main() {
    let number = fn_(|n: i32| n.to_string());
    let boolean = fn_(|b: bool| !b);
    let map = tens(number, boolean);

    assert_eval::<_, Snoc<Snoc<Nil, bool>, i32>, Snoc<Snoc<Nil, String>, bool>>(&map);

    let newtype = fn_(|_: UserId| UserId(1));
    let boolean = fn_(|value: bool| !value);
    let newtype_map = tens(newtype, boolean);

    assert_eval::<_, Snoc<Snoc<Nil, UserId>, bool>, Snoc<Snoc<Nil, u64>, bool>>(&newtype_map);
}
