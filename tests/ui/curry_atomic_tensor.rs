use conlang_generator::dsl::ir::{SyntaxClosed, fn_, ptens};
use conlang_generator::Tens;

fn main() {
    let atomic = fn_(|ptens!(x, y): Tens!(i32, i32)| x + y);
    let _ = atomic.curry::<i32>();
}
