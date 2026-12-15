use super::fixtures::*;
use super::*;

#[test]
fn injections_preserve_values_and_variants() {
    let left = Inl::<Atom<i32>, Atom<String>>::new();
    let right = Inr::<Atom<i32>, Atom<String>>::new();

    assert_eq!(left.eval(10), Coproduct::<i32, String>::Inl(10));

    assert_eq!(
        right.eval(String::from("hello")),
        Coproduct::<i32, String>::Inr(String::from("hello"))
    );
}

#[test]
fn copair_selects_the_corresponding_morphism() {
    let copair = Copair::new(
        Primitive::new(AddTenFixtureKernel),
        Primitive::new(MultiplyTenKernel),
    );

    assert_eq!(copair.eval(Coproduct::<i32, i32>::Inl(5)), 15);
    assert_eq!(copair.eval(Coproduct::<i32, i32>::Inr(5)), 50);
}

#[test]
fn coproduct_supports_different_input_types() {
    let copair = Copair::new(IntegerToString, StringToString);

    assert_eq!(copair.eval(Coproduct::<i32, String>::Inl(12345)), "12345");

    assert_eq!(
        copair.eval(Coproduct::<i32, String>::Inr(String::from("hello"))),
        "5"
    );
}
