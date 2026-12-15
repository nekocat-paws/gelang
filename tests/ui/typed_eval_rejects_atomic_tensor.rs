use conlang_generator::dsl::ir::{SyntaxExecute, atom, fn_, raw_vtens, tens};

fn main() {
    let arrow = tens(fn_(|x: i32| x + 1), fn_(|b: bool| !b));
    let pair_as_atom = atom(raw_vtens!(1, true));
    let _ = arrow.ev_typed(pair_as_atom);
}
