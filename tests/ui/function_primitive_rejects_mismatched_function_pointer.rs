use conlang_generator::dsl::*;

fn number(_: i32) -> String {
    String::new()
}

fn text(_: String) -> i32 {
    0
}

fn main() {
    let _: FunctionPrimitive<String, String> = fn_(number);
    let _: FunctionPrimitive<String, String> = fn_(text);
}
