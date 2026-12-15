use conlang_generator::dsl::ir::*;

fn main() {
    type Pair = TensorObject<Atom<i32>, Atom<i32>>;
    let atomic_pair = fn_(|input: i32| raw_vtens!(input, input));
    let structured_sum = fn_object::<Pair, Atom<i32>, _>(|ptens!(a, b)| a + b);

    let _invalid = atomic_pair.then(structured_sum);
}
