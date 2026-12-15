use conlang_generator::dsl::*;

struct UserId(u64);
struct WordId(u64);

fn take_raw(_: u64) -> u64 { 0 }
fn take_user(_: UserId) -> UserId { UserId(0) }

fn main() {
    let raw = fn_(take_raw);
    let _: u64 = raw.eval(UserId(1));

    let user = fn_(take_user);
    let _: UserId = user.eval(1_u64);

    let _: Primitive<_> = fn_(|_: UserId| WordId(0));
    let _: WordId = fn_(|id: UserId| id).eval(UserId(0));
}
