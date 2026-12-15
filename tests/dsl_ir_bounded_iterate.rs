use std::cell::Cell;

use conlang_generator::dsl::ir::{
    Atom, CoproductObject, SyntaxCompose, SyntaxExecute, TensorObject, bounded_iterate, copair,
    fn_, fn_object, linj, ptens, raw_vtens, rinj,
};

#[test]
fn runtime_bound_reuses_step_and_preserves_unfinished_state() {
    let calls = Cell::new(0);
    let step = fn_object::<Atom<u32>, CoproductObject<Atom<u32>, Atom<u32>>, _>(|n| {
        calls.set(calls.get() + 1);
        if n <= 1 { rinj(42) } else { linj(n - 1) }
    });
    let repeat = bounded_iterate(&step);

    assert_eq!(repeat.ev(raw_vtens!(0, 3)), linj(3));
    assert_eq!(calls.get(), 0);
    assert_eq!(repeat.ev(raw_vtens!(2, 3)), linj(1));
    assert_eq!(repeat.ev(raw_vtens!(3, 3)), rinj(42));
    assert_eq!(repeat.ev(raw_vtens!(7, 1)), rinj(42));
    assert_eq!(calls.get(), 6);
}

#[test]
fn structured_state_and_result_compose_without_cloning() {
    struct Token(u32);
    type State = TensorObject<Atom<Token>, Atom<usize>>;
    type ResultObject = CoproductObject<State, Atom<Token>>;
    let step = fn_object::<State, ResultObject, _>(|ptens!(value, count)| {
        if count == 0 {
            rinj(value)
        } else {
            linj(raw_vtens!(value, count - 1))
        }
    });
    let result = bounded_iterate(step).then(copair(
        fn_object::<State, Atom<u32>, _>(|ptens!(value, _)| value.0),
        fn_(|value: Token| value.0 + 1),
    ));

    assert_eq!(result.ev(raw_vtens!(1, Token(10), 1)), 10);
    assert_eq!(result.ev(raw_vtens!(2, Token(10), 1)), 11);
}
