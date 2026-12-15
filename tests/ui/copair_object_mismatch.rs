use conlang_generator::dsl::ir::{Atom, TensorObject, fn_, fn_object, raw_vtens};
use conlang_generator::dsl::shallow::{Copair, Coproduct, Eval};

fn main() {
    type Pair = TensorObject<Atom<i32>, Atom<i32>>;
    let atomic = fn_(|_: i32| raw_vtens!(1, 2));
    let structured = fn_object::<Atom<bool>, Pair, _>(|_| raw_vtens!(1, 2));
    let invalid = Copair::new(atomic, structured);
    invalid.eval(Coproduct::Inl(0));
}
