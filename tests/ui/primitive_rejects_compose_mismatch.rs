use conlang_generator::dsl::*;

struct A;
struct B;
struct C;
fn main() {
    let a_to_b = fn_(|_: A| B);
    let c_to_a = fn_(|_: C| A);
    let _ = a_to_b.then(c_to_a);
    let _ = c_to_a.comp(a_to_b);

    let b_to_c = fn_(|_: B| C);
    let d_to_c = fn_(|_: D| C);
    let first = a_to_b.then(b_to_c);
    let _ = first.then(d_to_c);
}
struct D;
