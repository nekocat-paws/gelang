use conlang_generator::dsl::ir::{Atom, atom, split_tensor, vtens};

fn main() {
    let value = vtens!(atom(1_i32), atom(true), atom('x'));
    let _ = split_tensor::<Atom<i32>, Atom<(bool, char)>>(value);
}
