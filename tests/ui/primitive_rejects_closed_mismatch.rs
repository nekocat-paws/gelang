use conlang_generator::dsl::shallow::{Nil, Snoc};
use conlang_generator::dsl::*;

struct UserId(u64);
struct WordId(u64);

fn main() {
    let pair = fn_object::<TensorObject<Atom<i32>, Atom<bool>>, Atom<i32>, _>(|input| {
        let Snoc(Snoc(_, x), y) = input;
        if y { x } else { 0 }
    });

    let _ = pair.curry::<String>().ev(1_i32);

    let curried = pair.curry::<bool>();

    let function = curried.ev(1_i32);
    let _: i32 = apply().ev(Snoc(Snoc(Nil, function), "wrong"));

    let identifiers = fn_object::<TensorObject<Atom<UserId>, Atom<WordId>>, Atom<u64>, _>(|input| {
        let Snoc(Snoc(_, x), y) = input;
        x.0 + y.0
    });
    let curried_ids = identifiers.curry::<WordId>();
    let uncurried = curried_ids.uncurry::<UserId, u64, _>();

    let _: u64 = uncurried.ev(Snoc(Snoc(Nil, UserId(0)), WordId(0)));
}
