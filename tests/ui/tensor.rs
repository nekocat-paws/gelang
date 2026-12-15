use conlang_generator::dsl::shallow::{Nil, Snoc};
use conlang_generator::dsl::*;

fn main() {
    let left = fn_(|value: i32| value.to_string());
    let right = fn_(|value: bool| usize::from(value));
    let map = tens(
        &left,
        &right,
    );

    let _: Snoc<Snoc<Nil, String>, usize> = map.ev(Snoc(Snoc(Nil, true), 42_i32));
}
