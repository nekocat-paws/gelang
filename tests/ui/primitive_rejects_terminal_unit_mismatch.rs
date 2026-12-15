use conlang_generator::dsl::shallow::Unit;
use conlang_generator::dsl::*;
fn main() {
    let terminal = term();
    let _: i32 = terminal.eval("anything");

    let from_unit = fn_object::<Unit, Atom<i32>, _>(|_| 1_i32);
    let _: String = terminal.then(from_unit).eval(42);
}
