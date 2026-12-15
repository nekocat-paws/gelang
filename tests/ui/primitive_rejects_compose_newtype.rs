use conlang_generator::dsl::*;
struct UserId(u64);
struct WordId(u64);
fn main() {
    let first = fn_(|_: UserId| 1_u64);
    let second = fn_(|_: WordId| UserId(1));
    let _ = first.then(second);
}
