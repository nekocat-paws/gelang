use conlang_generator::dsl::*;

fn main() {
    let primitive = fn_(|value: i32| value.to_string());
    let _: String = primitive.eval(String::from("wrong input"));
    let _: i32 = fn_(|value: i32| value.to_string()).eval(1);
}
