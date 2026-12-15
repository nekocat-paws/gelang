use conlang_generator::dsl::*;

struct Signature;
impl conlang_generator::dsl::shallow::Signature for Signature {
    type Input = String;
    type Output = String;
}

fn number(_: i32) -> String {
    String::new()
}
fn text(_: String) -> i32 {
    0
}

fn main() {
    let _ = fn_::<String, String, _>(number);
    let _ = fn_::<String, String, _>(text);
}
