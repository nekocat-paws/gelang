use conlang_generator::dsl::shallow::{Nil, ObjectColumn, Snoc};

fn accepts_object_column<C: ObjectColumn>() {}

fn main() {
    accepts_object_column::<Snoc<Nil, i32>>();
}
