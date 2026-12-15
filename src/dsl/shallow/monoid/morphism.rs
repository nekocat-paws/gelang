use super::super::private::sealed;
use super::object::*;
use super::value::*;
use super::*;
use crate::dsl::shallow::*;

/// 正規化された射の列。
#[derive(Debug, Clone, Copy, Default)]
pub struct TensorMorphisms<M> {
    morphisms: M,
}

impl<M> TensorMorphisms<M> {
    pub const fn new(morphisms: M) -> Self {
        Self { morphisms }
    }

    pub fn into_inner(self) -> M {
        self.morphisms
    }

    pub fn as_inner(&self) -> &M {
        &self.morphisms
    }
}

pub trait MorphismColumn: sealed::MorphismColumn {
    type InputObject: ValueRepresentation;
    type OutputObject: ValueRepresentation;

    type InputValues: ValueColumn;
    type OutputValues: ValueColumn;

    fn apply(&self, inputs: TensorValue<Self::InputValues>) -> TensorValue<Self::OutputValues>;
}

/// 射をテンソル列に変換するトレイト。
pub trait IntoTensor: sealed::IntoTensor {
    type Morphisms: MorphismColumn;

    fn into_tensor(self) -> TensorMorphisms<Self::Morphisms>;
}

pub trait MorphismAppend<R: MorphismColumn>: MorphismColumn + sealed::MorphismAppend<R> {
    type Output: MorphismColumn;

    fn append(self, right: R) -> Self::Output;
}

impl sealed::MorphismColumn for Nil {}
impl MorphismColumn for Nil {
    type InputObject = Nil;
    type OutputObject = Nil;
    type InputValues = Nil;
    type OutputValues = Nil;

    #[inline]
    fn apply(&self, _: TensorValue<Nil>) -> TensorValue<Nil> {
        TensorValue(Nil)
    }
}

impl<P, F> sealed::MorphismColumn for Snoc<P, F>
where
    P: MorphismColumn,
    F: MorphismFactor,
    P::InputValues: ValueAppend<<F::InputObject as ValueRepresentation>::ValueColumn>,
    P::OutputValues: ValueAppend<<F::OutputObject as ValueRepresentation>::ValueColumn>,
{
}

impl<P, F> MorphismColumn for Snoc<P, F>
where
    P: MorphismColumn,
    F: MorphismFactor,
    P::InputValues: ValueAppend<<F::InputObject as ValueRepresentation>::ValueColumn>,
    P::OutputValues: ValueAppend<<F::OutputObject as ValueRepresentation>::ValueColumn>,
    <P::InputObject as ValueRepresentation>::ValueColumn:
        ValueAppend<<F::InputObject as ValueRepresentation>::ValueColumn>,
    <P::OutputObject as ValueRepresentation>::ValueColumn:
        ValueAppend<<F::OutputObject as ValueRepresentation>::ValueColumn>,
    <P::InputObject as Normalized>::Output: ObjectAppend<<F::InputObject as Normalized>::Output>,
    <P::OutputObject as Normalized>::Output: ObjectAppend<<F::OutputObject as Normalized>::Output>,
    <<P::InputObject as Normalized>::Output as ObjectAppend<
        <F::InputObject as Normalized>::Output,
    >>::Output: CanonicalObject,
    <<P::OutputObject as Normalized>::Output as ObjectAppend<
        <F::OutputObject as Normalized>::Output,
    >>::Output: CanonicalObject,
{
    type InputObject = TensorObject<P::InputObject, F::InputObject>;
    type OutputObject = TensorObject<P::OutputObject, F::OutputObject>;

    type InputValues = <P::InputValues as ValueAppend<
        <F::InputObject as ValueRepresentation>::ValueColumn,
    >>::Output;

    type OutputValues = <P::OutputValues as ValueAppend<
        <F::OutputObject as ValueRepresentation>::ValueColumn,
    >>::Output;

    fn apply(&self, inputs: TensorValue<Self::InputValues>) -> TensorValue<Self::OutputValues> {
        let (prefix_inputs, factor_inputs) = <P::InputValues as ValueAppend<
            <F::InputObject as ValueRepresentation>::ValueColumn,
        >>::split(inputs.0);

        let factor_input = F::InputObject::denormalize_value(TensorValue(factor_inputs));

        let prefix_outputs = self.0.apply(TensorValue(prefix_inputs));
        let factor_output = self.1.eval(factor_input);
        let factor_outputs = F::OutputObject::normalize_value(factor_output);

        TensorValue(<P::OutputValues as ValueAppend<
            <F::OutputObject as ValueRepresentation>::ValueColumn,
        >>::append(prefix_outputs.0, factor_outputs.0))
    }
}

macro_rules! impl_into_tensor {
    ($([$($generics:tt)*] $ty:ty $(where [$($bounds:tt)*])?;)*) => {
        $(
            impl<$($generics)*> sealed::AtomicMorphism for $ty
            $(where $($bounds)*)?
            {}

            impl<$($generics)*> sealed::IntoTensor for $ty
            $(where $($bounds)*)?
            {}

            impl<$($generics)*> IntoTensor for $ty
            $(where $($bounds)*)?
            {
                type Morphisms = Single<Self>;

                #[inline]
                fn into_tensor(self) -> TensorMorphisms<Self::Morphisms> {
                    TensorMorphisms::new(Snoc(Nil, self))
                }
            }
        )*
    };
}

impl_into_tensor! {
    [F: Eval] AtomicFactor<F>;
    [K: Kernel] Primitive<K>;
    [I, O, F] ObjectPrimitive<I, O, F> where [ObjectPrimitive<I, O, F>: MorphismFactor];
    [A] Identity<A>;
    [O: ValueRepresentation] ObjectIdentity<O>;
    [L: ValueRepresentation, R: ValueRepresentation] Inl<L, R>;
    [L: ValueRepresentation, R: ValueRepresentation] Inr<L, R>;
    [F, G] Compose<F, G> where [Compose<F, G>: MorphismFactor];
    [F, S, B] BoundedIterate<F, S, B> where [BoundedIterate<F, S, B>: MorphismFactor];
    [F, G] Copair<F, G> where [Copair<F, G>: MorphismFactor];
    ['a, F, A] Curry<'a, F, A> where [Curry<'a, F, A>: MorphismFactor];
    [Impl, A, B] Apply<Impl, A, B> where [Apply<Impl, A, B>: MorphismFactor];
    [Impl, A, B] ApplyObject<Impl, A, B> where [
        A: ValueRepresentation,
        B: ValueRepresentation,
        Impl: Callable<A::Value, Output = B::Value>,
        Single<HomObject<A, B, Impl>>: ObjectAppend<A::Output>,
        <Single<HomObject<A, B, Impl>> as ObjectAppend<A::Output>>::Output: CanonicalObject,
        ApplyObject<Impl, A, B>: MorphismFactor,
        Single<ApplyObject<Impl, A, B>>: MorphismColumn
    ];
    [A, B] Symmetry<A, B>;
    [L, R] ObjectSymmetry<L, R> where [
        ObjectSymmetry<L, R>: MorphismFactor,
        Single<ObjectSymmetry<L, R>>: MorphismColumn
    ];
    [A] TerminalMap<A>;
    [O: ValueRepresentation] ObjectTerminal<O>;
    ['a, B: ?Sized] Point<'a, B>;
}

impl<F: MorphismFactor + sealed::AtomicMorphism> sealed::AtomicMorphism for &F {}
impl<F: MorphismFactor + sealed::AtomicMorphism> sealed::IntoTensor for &F {}

impl<F: MorphismFactor + sealed::AtomicMorphism> IntoTensor for &F {
    type Morphisms = Single<Self>;

    fn into_tensor(self) -> TensorMorphisms<Self::Morphisms> {
        TensorMorphisms::new(Snoc(Nil, self))
    }
}

impl<M: MorphismColumn> sealed::IntoTensor for TensorMap<M> {}

impl<M: MorphismColumn> IntoTensor for TensorMap<M> {
    type Morphisms = M;

    fn into_tensor(self) -> TensorMorphisms<M> {
        TensorMorphisms::new(self.morphisms)
    }
}

impl<M: MorphismColumn> sealed::IntoTensor for TensorMorphisms<M> {}

impl<M: MorphismColumn> IntoTensor for TensorMorphisms<M> {
    type Morphisms = M;

    fn into_tensor(self) -> TensorMorphisms<M> {
        self
    }
}

pub trait BorrowMorphismColumn<'a>: MorphismColumn {
    type Borrowed: MorphismColumn;

    fn borrow_morphisms(&'a self) -> Self::Borrowed;
}

impl<'a> BorrowMorphismColumn<'a> for Nil {
    type Borrowed = Nil;

    fn borrow_morphisms(&'a self) -> Self::Borrowed {
        Nil
    }
}

impl<'a, P, F> BorrowMorphismColumn<'a> for Snoc<P, F>
where
    P: BorrowMorphismColumn<'a>,
    F: MorphismFactor + 'a,
    Snoc<P, F>: MorphismColumn,
    Snoc<P::Borrowed, &'a F>: MorphismColumn,
{
    type Borrowed = Snoc<P::Borrowed, &'a F>;

    fn borrow_morphisms(&'a self) -> Self::Borrowed {
        Snoc(self.0.borrow_morphisms(), &self.1)
    }
}

impl<'a, M: BorrowMorphismColumn<'a>> sealed::IntoTensor for &'a TensorMap<M> {}

impl<'a, M: BorrowMorphismColumn<'a>> IntoTensor for &'a TensorMap<M> {
    type Morphisms = M::Borrowed;

    fn into_tensor(self) -> TensorMorphisms<Self::Morphisms> {
        TensorMorphisms::new(self.morphisms.borrow_morphisms())
    }
}

impl<'a, M: BorrowMorphismColumn<'a>> sealed::IntoTensor for &'a TensorMorphisms<M> {}

impl<'a, M: BorrowMorphismColumn<'a>> IntoTensor for &'a TensorMorphisms<M> {
    type Morphisms = M::Borrowed;

    fn into_tensor(self) -> TensorMorphisms<Self::Morphisms> {
        TensorMorphisms::new(self.morphisms.borrow_morphisms())
    }
}

#[doc(hidden)]
pub trait MorphismPrepend<L: MorphismColumn>: MorphismColumn {
    type Output: MorphismColumn;

    fn prepend(self, left: L) -> Self::Output;
}

impl<L: MorphismColumn> MorphismPrepend<L> for Nil {
    type Output = L;

    fn prepend(self, left: L) -> Self::Output {
        left
    }
}

impl<L, Prefix, Last> MorphismPrepend<L> for Snoc<Prefix, Last>
where
    L: MorphismColumn,
    Prefix: MorphismColumn + MorphismPrepend<L>,
    Last: MorphismFactor,
    Snoc<Prefix, Last>: MorphismColumn,
    Snoc<Prefix::Output, Last>: MorphismColumn,
{
    type Output = Snoc<Prefix::Output, Last>;

    fn prepend(self, left: L) -> Self::Output {
        Snoc(self.0.prepend(left), self.1)
    }
}

impl<L, R> sealed::MorphismAppend<R> for L
where
    L: MorphismColumn,
    R: MorphismColumn + MorphismPrepend<L>,
{
}

impl<L, R> MorphismAppend<R> for L
where
    L: MorphismColumn,
    R: MorphismColumn + MorphismPrepend<L>,
{
    type Output = R::Output;

    fn append(self, right: R) -> Self::Output {
        right.prepend(self)
    }
}

impl<M> TensorMap<M> {
    pub const fn from_morphisms(morphisms: M) -> Self {
        Self { morphisms }
    }

    pub fn into_inner(self) -> M {
        self.morphisms
    }

    pub fn as_inner(&self) -> &M {
        &self.morphisms
    }
}

impl<M: MorphismColumn> TensorMap<M> {
    pub fn tens<F>(self, morphism: F) -> TensorMap<<M as MorphismAppend<F::Morphisms>>::Output>
    where
        F: IntoTensor,
        M: MorphismAppend<F::Morphisms>,
    {
        TensorMap::new(self, morphism)
    }

    pub fn tens_ref<'a, 'b, F>(
        &'a self,
        morphism: &'b F,
    ) -> TensorMap<
        <<&'a Self as IntoTensor>::Morphisms as MorphismAppend<
            <&'b F as IntoTensor>::Morphisms,
        >>::Output,
    >
    where
        &'a Self: IntoTensor,
        &'b F: IntoTensor,
        <&'a Self as IntoTensor>::Morphisms: MorphismAppend<<&'b F as IntoTensor>::Morphisms>,
{
        TensorMap::new_ref(self, morphism)
    }
}

impl TensorMap<Nil> {
    pub fn new<F, G>(
        left: F,
        right: G,
    ) -> TensorMap<<F::Morphisms as MorphismAppend<G::Morphisms>>::Output>
    where
        F: IntoTensor,
        G: IntoTensor,
        F::Morphisms: MorphismAppend<G::Morphisms>,
    {
        TensorMap::from_morphisms(<F::Morphisms as MorphismAppend<G::Morphisms>>::append(
            left.into_tensor().into_inner(),
            right.into_tensor().into_inner(),
        ))
    }

    pub fn new_ref<'a, 'b, F, G>(
        left: &'a F,
        right: &'b G,
    ) -> TensorMap<
        <<&'a F as IntoTensor>::Morphisms as MorphismAppend<<&'b G as IntoTensor>::Morphisms>>::Output,
    >
    where
        &'a F: IntoTensor,
        &'b G: IntoTensor,
        <&'a F as IntoTensor>::Morphisms: MorphismAppend<<&'b G as IntoTensor>::Morphisms>,
{
        TensorMap::from_morphisms(<_ as MorphismAppend<_>>::append(
            left.into_tensor().into_inner(),
            right.into_tensor().into_inner(),
        ))
    }
}

impl<M: MorphismColumn> TensorMorphisms<M> {
    /// この射列と追加の射を所有して、テンソル積にする。
    pub fn tens<F>(
        self,
        morphism: F,
    ) -> TensorMorphisms<<M as MorphismAppend<F::Morphisms>>::Output>
    where
        F: IntoTensor,
        M: MorphismAppend<F::Morphisms>,
    {
        TensorMorphisms::new(<M as MorphismAppend<F::Morphisms>>::append(
            self.morphisms,
            morphism.into_tensor().into_inner(),
        ))
    }

    pub fn tens_ref<'a, 'b, F>(
        &'a self,
        morphism: &'b F,
    ) -> TensorMorphisms<
        <<&'a Self as IntoTensor>::Morphisms as MorphismAppend<
            <&'b F as IntoTensor>::Morphisms,
        >>::Output,
    >
    where
        &'a Self: IntoTensor,
        &'b F: IntoTensor,
        <&'a Self as IntoTensor>::Morphisms: MorphismAppend<<&'b F as IntoTensor>::Morphisms>,
{
        let factors = <&Self as IntoTensor>::into_tensor(self).into_inner();

        TensorMorphisms::new(<_ as MorphismAppend<_>>::append(
            factors,
            <&F as IntoTensor>::into_tensor(morphism).into_inner(),
        ))
    }
}

impl TensorMorphisms<Nil> {
    pub fn new_pair<F, G>(
        left: F,
        right: G,
    ) -> TensorMorphisms<<F::Morphisms as MorphismAppend<G::Morphisms>>::Output>
    where
        F: IntoTensor,
        G: IntoTensor,
        F::Morphisms: MorphismAppend<G::Morphisms>,
    {
        TensorMorphisms::new(<F::Morphisms as MorphismAppend<G::Morphisms>>::append(
            left.into_tensor().into_inner(),
            right.into_tensor().into_inner(),
        ))
    }

    pub fn new_pair_ref<'a, 'b, F, G>(
        left: &'a F,
        right: &'b G,
    ) -> TensorMorphisms<
        <<&'a F as IntoTensor>::Morphisms as MorphismAppend<<&'b G as IntoTensor>::Morphisms>>::Output,
    >
    where
        &'a F: IntoTensor,
        &'b G: IntoTensor,
        <&'a F as IntoTensor>::Morphisms: MorphismAppend<<&'b G as IntoTensor>::Morphisms>,
{
        TensorMorphisms::new(<_ as MorphismAppend<_>>::append(
            left.into_tensor().into_inner(),
            right.into_tensor().into_inner(),
        ))
    }
}

impl<M> Eval for TensorMorphisms<M>
where
    M: MorphismColumn,
    M::InputObject: ValueRepresentation<ValueColumn = M::InputValues>,
    M::OutputObject: ValueRepresentation<ValueColumn = M::OutputValues>,
{
    type Input = <M::InputObject as ObjectValue>::Value;
    type Output = <M::OutputObject as ObjectValue>::Value;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        let inputs = M::InputObject::normalize_value(input);
        let outputs = self.morphisms.apply(inputs);
        M::OutputObject::denormalize_value(outputs)
    }
}

impl<F: MorphismFactor> sealed::MorphismFactor for &F {}

/// 既存の射をテンソルの一因子として表す。
///
/// 包んだ射を保ち、その因子には展開しない。
pub struct AtomicFactor<F> {
    morphism: F,
}

impl<F: Eval> AtomicFactor<F> {
    pub(crate) const fn new(morphism: F) -> Self {
        Self { morphism }
    }
}

impl<F: Eval> Eval for AtomicFactor<F> {
    type Input = F::Input;
    type Output = F::Output;

    #[inline]
    fn eval(&self, input: Self::Input) -> Self::Output {
        self.morphism.eval(input)
    }
}

impl<F: Eval> sealed::MorphismFactor for AtomicFactor<F> {}

impl<F: Eval> MorphismFactor for AtomicFactor<F> {
    type InputObject = Atom<F::Input>;
    type OutputObject = Atom<F::Output>;
}

impl<F, S, B> sealed::MorphismFactor for BoundedIterate<F, S, B>
where
    S: ValueRepresentation,
    B: ValueRepresentation,
    F: MorphismFactor<InputObject = S, OutputObject = CoproductObject<S, B>>
        + Eval<Input = S::Value, Output = Coproduct<S::Value, B::Value>>,
    Single<Atom<usize>>: ObjectAppend<S::Output>,
    <Single<Atom<usize>> as ObjectAppend<S::Output>>::Output: CanonicalObject,
    Single<usize>: ValueAppend<S::ValueColumn>,
    TensorObject<Atom<usize>, S>:
        ValueRepresentation<ValueColumn = <Single<usize> as ValueAppend<S::ValueColumn>>::Output>,
{
}

impl<F, S, B> MorphismFactor for BoundedIterate<F, S, B>
where
    S: ValueRepresentation,
    B: ValueRepresentation,
    F: MorphismFactor<InputObject = S, OutputObject = CoproductObject<S, B>>
        + Eval<Input = S::Value, Output = Coproduct<S::Value, B::Value>>,
    Single<Atom<usize>>: ObjectAppend<S::Output>,
    <Single<Atom<usize>> as ObjectAppend<S::Output>>::Output: CanonicalObject,
    Single<usize>: ValueAppend<S::ValueColumn>,
    TensorObject<Atom<usize>, S>:
        ValueRepresentation<ValueColumn = <Single<usize> as ValueAppend<S::ValueColumn>>::Output>,
{
    type InputObject = TensorObject<Atom<usize>, S>;
    type OutputObject = CoproductObject<S, B>;
}

/// テンソル積を構成する射の因子。
pub trait MorphismFactor: Eval + sealed::MorphismFactor {
    type InputObject: ValueRepresentation<Value = <Self as Eval>::Input>;

    type OutputObject: ValueRepresentation<Value = <Self as Eval>::Output>;
}

impl<F: MorphismFactor> MorphismFactor for &F {
    type InputObject = F::InputObject;
    type OutputObject = F::OutputObject;
}

impl<K: Kernel> sealed::MorphismFactor for Primitive<K> where K::Signature: Signature {}

impl<K: Kernel> MorphismFactor for Primitive<K>
where
    K::Signature: Signature,
{
    type InputObject = Atom<<K::Signature as Signature>::Input>;
    type OutputObject = Atom<<K::Signature as Signature>::Output>;
}

impl<I, O, F> sealed::MorphismFactor for ObjectPrimitive<I, O, F>
where
    I: ValueRepresentation,
    O: ValueRepresentation,
    F: Fn(I::Value) -> O::Value,
{
}

impl<I, O, F> MorphismFactor for ObjectPrimitive<I, O, F>
where
    I: ValueRepresentation,
    O: ValueRepresentation,
    F: Fn(I::Value) -> O::Value,
{
    type InputObject = I;
    type OutputObject = O;
}

impl<F, G> sealed::MorphismFactor for Compose<F, G>
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Input = F::Output>,
    G::InputObject: Normalized,
    F::OutputObject:
        SameObject<G::InputObject> + Normalized<Output = <G::InputObject as Normalized>::Output>,
{
}

impl<F, G> MorphismFactor for Compose<F, G>
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Input = F::Output>,
    G::InputObject: Normalized,
    F::OutputObject:
        SameObject<G::InputObject> + Normalized<Output = <G::InputObject as Normalized>::Output>,
{
    type InputObject = F::InputObject;
    type OutputObject = G::OutputObject;
}

impl<L: ValueRepresentation, R: ValueRepresentation> sealed::MorphismFactor for Inl<L, R> {}

impl<L: ValueRepresentation, R: ValueRepresentation> MorphismFactor for Inl<L, R> {
    type InputObject = L;
    type OutputObject = CoproductObject<L, R>;
}

impl<L: ValueRepresentation, R: ValueRepresentation> sealed::MorphismFactor for Inr<L, R> {}

impl<L: ValueRepresentation, R: ValueRepresentation> MorphismFactor for Inr<L, R> {
    type InputObject = R;
    type OutputObject = CoproductObject<L, R>;
}

impl<F, G> sealed::MorphismFactor for Copair<F, G>
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Output = F::Output>,
    G::OutputObject: Normalized,
    F::OutputObject:
        SameObject<G::OutputObject> + Normalized<Output = <G::OutputObject as Normalized>::Output>,
{
}

impl<F, G> MorphismFactor for Copair<F, G>
where
    F: MorphismFactor,
    G: MorphismFactor + Eval<Output = F::Output>,
    G::OutputObject: Normalized,
    F::OutputObject:
        SameObject<G::OutputObject> + Normalized<Output = <G::OutputObject as Normalized>::Output>,
{
    type InputObject = CoproductObject<F::InputObject, G::InputObject>;
    type OutputObject = F::OutputObject;
}

impl<A> sealed::MorphismFactor for Identity<A> {}

impl<A> MorphismFactor for Identity<A> {
    type InputObject = Atom<A>;
    type OutputObject = Atom<A>;
}

impl<O> sealed::MorphismFactor for ObjectIdentity<O> {}

impl<O: ValueRepresentation> MorphismFactor for ObjectIdentity<O> {
    type InputObject = O;
    type OutputObject = O;
}

impl<M> sealed::MorphismFactor for TensorMap<M> where TensorMap<M>: Eval {}

impl<M> MorphismFactor for TensorMap<M>
where
    TensorMap<M>: Eval,
    M: MorphismColumn,
    M::InputObject: ValueRepresentation<Value = <TensorMap<M> as Eval>::Input>,
    M::OutputObject: ValueRepresentation<Value = <TensorMap<M> as Eval>::Output>,
{
    type InputObject = M::InputObject;
    type OutputObject = M::OutputObject;
}

impl<M> sealed::MorphismFactor for TensorMorphisms<M>
where
    TensorMorphisms<M>: Eval,
    M: MorphismColumn,
    M::InputObject: ValueRepresentation<Value = <TensorMorphisms<M> as Eval>::Input>,
    M::OutputObject: ValueRepresentation<Value = <TensorMorphisms<M> as Eval>::Output>,
{
}

impl<M> MorphismFactor for TensorMorphisms<M>
where
    TensorMorphisms<M>: Eval,
    M: MorphismColumn,
    M::InputObject: ValueRepresentation<Value = <TensorMorphisms<M> as Eval>::Input>,
    M::OutputObject: ValueRepresentation<Value = <TensorMorphisms<M> as Eval>::Output>,
{
    type InputObject = M::InputObject;
    type OutputObject = M::OutputObject;
}

impl<A, B> sealed::MorphismFactor for Symmetry<A, B> {}

impl<A, B> MorphismFactor for Symmetry<A, B> {
    type InputObject = TensorObject<Atom<A>, Atom<B>>;
    type OutputObject = TensorObject<Atom<B>, Atom<A>>;
}

impl<L, R> sealed::MorphismFactor for ObjectSymmetry<L, R> {}

impl<L, R> MorphismFactor for ObjectSymmetry<L, R>
where
    L: ValueRepresentation,
    R: ValueRepresentation,
    L::Output: ObjectAppend<R::Output>,
    R::Output: ObjectAppend<L::Output>,
    <L::Output as ObjectAppend<R::Output>>::Output: CanonicalObject,
    <R::Output as ObjectAppend<L::Output>>::Output: CanonicalObject,
    TensorObject<L, R>: ValueRepresentation,
    TensorObject<R, L>: ValueRepresentation,
    ObjectSymmetry<L, R>: Eval<
            Input = <TensorObject<L, R> as ObjectValue>::Value,
            Output = <TensorObject<R, L> as ObjectValue>::Value,
        >,
{
    type InputObject = TensorObject<L, R>;
    type OutputObject = TensorObject<R, L>;
}

impl<A> sealed::MorphismFactor for TerminalMap<A> {}

impl<A> MorphismFactor for TerminalMap<A> {
    type InputObject = Atom<A>;
    type OutputObject = Nil;
}

impl<O> sealed::MorphismFactor for ObjectTerminal<O> {}

impl<O: ValueRepresentation> MorphismFactor for ObjectTerminal<O> {
    type InputObject = O;
    type OutputObject = Nil;
}

impl<'a, B: ?Sized> sealed::MorphismFactor for Point<'a, B> {}

impl<'a, B: ?Sized> MorphismFactor for Point<'a, B> {
    type InputObject = Nil;
    type OutputObject = Atom<&'a B>;
}

impl<'a, F, A> sealed::MorphismFactor for Curry<'a, F, A>
where
    F: MorphismFactor,
    A: ValueRepresentation,
    F::InputObject: CurryObject<A>,
{
}

impl<'a, F, A> MorphismFactor for Curry<'a, F, A>
where
    F: MorphismFactor,
    A: ValueRepresentation,
    F::InputObject: CurryObject<A>,
{
    type InputObject = <F::InputObject as CurryObject<A>>::Captured;

    type OutputObject =
        HomObject<A, F::OutputObject, Curried<'a, F, <Self::InputObject as ObjectValue>::Value, A>>;
}

impl<Impl, A, B> sealed::MorphismFactor for Apply<Impl, A, B> where Impl: Callable<A, Output = B> {}

impl<Impl, A, B> MorphismFactor for Apply<Impl, A, B>
where
    Impl: Callable<A, Output = B>,
{
    type InputObject = TensorObject<HomObject<Atom<A>, Atom<B>, Impl>, Atom<A>>;
    type OutputObject = Atom<B>;
}

impl<Impl, A, B> sealed::MorphismFactor for ApplyObject<Impl, A, B> {}

impl<Impl, A, B> MorphismFactor for ApplyObject<Impl, A, B>
where
    A: ValueRepresentation,
    B: ValueRepresentation,
    Impl: Callable<A::Value, Output = B::Value>,
    Single<HomObject<A, B, Impl>>: ObjectAppend<A::Output>,
    <Single<HomObject<A, B, Impl>> as ObjectAppend<A::Output>>::Output: CanonicalObject,
    TensorObject<HomObject<A, B, Impl>, A>: ValueRepresentation,
    ApplyObject<Impl, A, B>: Eval<
            Input = <TensorObject<HomObject<A, B, Impl>, A> as ObjectValue>::Value,
            Output = B::Value,
        >,
{
    type InputObject = TensorObject<HomObject<A, B, Impl>, A>;
    type OutputObject = B;
}
