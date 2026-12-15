use conlang_generator::dsl::ir::{Atom, atom, ptens, raw_vtens};

fn main() {
    let value = atom(raw_vtens!(1_i32, true));
    ptens!(@typed value; number: Atom<i32>, flag: Atom<bool>);
}
