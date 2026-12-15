use conlang_generator::dsl::ir::Eval;

struct ExternalArrow;

impl Eval for ExternalArrow {
    type Input = i32;
    type Output = i32;

    fn eval(&self, input: i32) -> i32 {
        input + 1
    }
}

fn main() {}
