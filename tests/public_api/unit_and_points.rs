use conlang_generator::dsl::ir::*;

#[test]
fn term_discards_input_and_returns_unit() {
    assert_eq!(term().ev(42_i32), unit());
    assert_eq!(term().ev("hello"), unit());
    assert_eq!(term().ev((1, "hello")), unit());
}

#[test]
fn point_returns_reference() {
    let value = 42;
    let create = pt(&value);

    let result = create.ev(unit());

    assert_eq!(*result, 42);
    assert!(std::ptr::eq(result, &value));
}

#[test]
fn point_returns_same_reference_repeatedly() {
    let value = 42;
    let create = pt(&value);

    let first = create.ev(unit());
    let second = create.ev(unit());

    assert!(std::ptr::eq(first, second));
}
