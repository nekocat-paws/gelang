#[test]
fn external_functions_can_be_adapted_as_arrows() {
    use conlang_generator::dsl::ir::{SyntaxExecute, fn_};

    fn increment(input: i32) -> i32 {
        input + 1
    }

    assert_eq!(fn_(increment).ev(41), 42);
}
