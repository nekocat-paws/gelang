use conlang_generator::dsl::*;
use conlang_generator::dsl::shallow::Coproduct;
struct UserId(u64);
struct WordId(u64);
fn main() {
    let left = inl::<i32, String>();
    let _: Coproduct<i32, String> = left.ev("text");
    let right = inr::<i32, String>();
    let _: Coproduct<i32, String> = right.ev(1_i32);

    let branch = copair(
        fn_(|_: i32| String::new()),
        fn_(|_: bool| String::new()),
    );
    let _: String = branch.ev(Coproduct::Inl(true));

    let left = fn_(|_: UserId| String::new());
    let right = fn_(|_: WordId| String::new());
    let _ = copair(left, right).ev(Coproduct::Inl(WordId(0)));
}
