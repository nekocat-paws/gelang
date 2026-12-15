use conlang_generator::dsl::ir::*;

fn main() {
    let increment = fn_(|input: i32| input + 1);
    let length = fn_(|input: String| input.len());

    let _invalid = pipe(increment, length);
}
