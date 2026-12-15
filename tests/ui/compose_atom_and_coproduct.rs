use conlang_generator::dsl::ir::*;

fn main() {
    let atomic_sum = fn_(|input: i32| linj::<i32, bool>(input));
    let dispatch = copair(fn_(|input: i32| input), fn_(|flag: bool| i32::from(flag)));

    let _invalid = atomic_sum.then(dispatch);
}
