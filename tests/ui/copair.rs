use conlang_generator::dsl::*;
use conlang_generator::dsl::shallow::Coproduct;

fn main() {
    let left = fn_(|value: i32| value.to_string());
    let right = fn_(|value: bool| usize::from(value));
    let branch = copair(left, right);

    let _: usize = branch.eval(Coproduct::Inl(42));
}
