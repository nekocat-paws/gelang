use super::*;
use crate::dsl::shallow::{Compose, Kernel, Primitive, Signature};

// テスト用の型
struct A;
struct B;
struct C;
struct D;

// A -> B
struct FirstSignature;

impl Signature for FirstSignature {
    type Input = A;
    type Output = B;
}

struct First;

impl Kernel for First {
    type Signature = FirstSignature;

    fn execute(&self, _: A) -> B {
        B
    }
}

// B -> C
struct SecondSignature;

impl Signature for SecondSignature {
    type Input = B;
    type Output = C;
}

struct Second;

impl Kernel for Second {
    type Signature = SecondSignature;

    fn execute(&self, _: B) -> C {
        C
    }
}

// C -> D
struct ThirdSignature;

impl Signature for ThirdSignature {
    type Input = C;
    type Output = D;
}

struct Third;

impl Kernel for Third {
    type Signature = ThirdSignature;

    fn execute(&self, _: C) -> D {
        D
    }
}

#[test]
fn primitive_then_primitive() {
    let first = Primitive::new(First);
    let second = Primitive::new(Second);

    let composed = first.then(second);

    let _: Compose<_, _> = composed;
}

#[test]
fn compose_then_primitive() {
    let first = Primitive::new(First);
    let second = Primitive::new(Second);
    let third = Primitive::new(Third);

    let first_two = first.then(second);
    let composed = first_two.then(third);

    let _: D = composed.ev(A);
}

#[test]
fn primitive_then_chain() {
    let first = Primitive::new(First);
    let second = Primitive::new(Second);
    let third = Primitive::new(Third);

    let second_three = second.then(third);
    let composed = first.then(second_three);

    let _: D = composed.ev(A);
}

#[test]
fn primitive_comp_chain() {
    let first = Primitive::new(First);
    let second = Primitive::new(Second);
    let third = Primitive::new(Third);

    let last_two = third.comp(second);
    let composed = last_two.comp(first);

    let _: D = composed.ev(A);
}

#[test]
fn syntax_compose_then() {
    let first = Primitive::new(First);
    let second = Primitive::new(Second);

    let composed: Compose<_, _> = first.then(second);
    let _: Compose<Primitive<First>, Primitive<Second>> = composed;
}

#[test]
fn syntax_compose_comp() {
    let first = Primitive::new(First);
    let second = Primitive::new(Second);

    let composed: Compose<_, _> = second.comp(first);
    let _: Compose<Primitive<First>, Primitive<Second>> = composed;
}

#[test]
fn syntax_tensor() {
    let left = Primitive::new(First);
    let right = Primitive::new(Second);

    let tensor: TensorMap<Snoc<Snoc<Unit, _>, _>> = left.tens(right);
    #[allow(clippy::type_complexity)]
    let _: TensorMap<Snoc<Snoc<Unit, Primitive<First>>, Primitive<Second>>> = tensor;
}

#[test]
fn syntax_curry() {
    type Pair = TensorObject<Atom<B>, Atom<A>>;
    let arrow = fn_object::<Pair, Atom<C>, _>(|_| C);

    let _: Curry<_, Atom<A>> = arrow.curry();
}
#[test]
fn syntax_comp_function() {
    let first = Primitive::new(First);
    let second = Primitive::new(Second);

    let composed: Compose<_, _> = comp(second, first);
    let _: Compose<Primitive<First>, Primitive<Second>> = composed;
}

#[test]
fn syntax_tensor_function() {
    let left = Primitive::new(First);
    let right = Primitive::new(Second);

    let tensor: TensorMap<Snoc<Snoc<Unit, _>, _>> = tens(left, right);
    #[allow(clippy::type_complexity)]
    let _: TensorMap<Snoc<Snoc<Unit, Primitive<First>>, Primitive<Second>>> = tensor;
}

#[test]
fn syntax_identity() {
    let identity: Identity<i32> = id();

    assert_eq!(identity.eval(42), 42);
}

#[test]
fn syntax_unit() {
    let _: Unit = unit();
}

#[test]
fn syntax_terminal() {
    let _: TerminalMap<A> = term::<A>();
}

#[test]
fn syntax_symmetry() {
    let _: Symmetry<A, B> = tswp::<A, B>();
}

#[test]
fn syntax_left_injection() {
    let _: Inl<Atom<A>, Atom<B>> = inl::<A, B>();
}

#[test]
fn syntax_right_injection() {
    let _: Inr<Atom<A>, Atom<B>> = inr::<A, B>();
}

#[test]
fn syntax_copair() {
    let left = Primitive::new(First);
    let right = Identity::<B>::new();

    let value: Copair<_, _> = copair(left, right);
    let _: Copair<Primitive<First>, Identity<B>> = value;
}

#[test]
fn syntax_coproduct_symmetry() {
    let value: CoproductSymmetry<B, A> = cswp::<B, A>();
    let _: CoproductSymmetry<B, A> = value;
}
