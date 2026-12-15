use super::super::private::sealed;
use super::column::impl_column_append;
use super::*;
use crate::dsl::shallow::{Callable, CoproductObject, HomObject};
use std::marker::PhantomData;

/// 左結合の列。
///
/// `Snoc<P, H>` は、列 `P` の末尾に `H` を追加した列を表す。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Snoc<P, H>(pub P, pub H);

/// 空列。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Nil;

/// 単一要素の列。
pub type Single<T> = Snoc<Nil, T>;

pub trait SameObject<R>: sealed::SameObject<R>
where
    Self: Normalized,
    R: Normalized<Output = <Self as Normalized>::Output>,
{
}

impl<L, R> sealed::SameObject<R> for L
where
    L: Normalized,
    R: Normalized<Output = L::Output>,
{
}

impl<L, R> SameObject<R> for L
where
    L: Normalized,
    R: Normalized<Output = L::Output>,
{
}

/// 正規化された対象列。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TensorObjects<C>(PhantomData<fn() -> C>);

impl<C> TensorObjects<C> {
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

/// 単一の対象。
pub struct Atom<A>(PhantomData<fn() -> A>);

/// 対象式を正規化された対象列に変換する。
pub trait Normalized: sealed::Normalized {
    type Output: ObjectColumn + CanonicalObject;
}

pub trait ObjectColumn: sealed::ObjectColumn {}

impl sealed::ObjectColumn for Nil {}
impl ObjectColumn for Nil {}

/// 正規化列の各因子として許される対象。
pub trait ObjectFactor: sealed::ObjectFactor {}

impl<A> sealed::ObjectFactor for Atom<A> {}
impl<A> ObjectFactor for Atom<A> {}

impl<L: ValueRepresentation, R: ValueRepresentation> sealed::ObjectFactor
    for CoproductObject<L, R>
{
}
impl<L: ValueRepresentation, R: ValueRepresentation> ObjectFactor for CoproductObject<L, R> {}

impl<A, B, Impl> sealed::ObjectFactor for HomObject<A, B, Impl>
where
    A: ValueRepresentation,
    B: ValueRepresentation,
    Impl: Callable<A::Value, Output = B::Value>,
{
}
impl<A, B, Impl> ObjectFactor for HomObject<A, B, Impl>
where
    A: ValueRepresentation,
    B: ValueRepresentation,
    Impl: Callable<A::Value, Output = B::Value>,
{
}

impl<P: ObjectColumn, A: ObjectFactor> sealed::ObjectColumn for Snoc<P, A> {}
impl<P: ObjectColumn, A: ObjectFactor> ObjectColumn for Snoc<P, A> {}

impl sealed::Normalized for Nil {}

impl Normalized for Nil {
    type Output = Nil;
}

impl<A> sealed::Normalized for Atom<A> {}

impl<A> Normalized for Atom<A> {
    type Output = Single<Atom<A>>;
}

impl<L: ValueRepresentation, R: ValueRepresentation> sealed::Normalized for CoproductObject<L, R> {}

impl<L: ValueRepresentation, R: ValueRepresentation> Normalized for CoproductObject<L, R> {
    type Output = Single<Self>;
}

impl<A, B, Impl> sealed::Normalized for HomObject<A, B, Impl>
where
    A: ValueRepresentation,
    B: ValueRepresentation,
    Impl: Callable<A::Value, Output = B::Value>,
{
}

impl<A, B, Impl> Normalized for HomObject<A, B, Impl>
where
    A: ValueRepresentation,
    B: ValueRepresentation,
    Impl: Callable<A::Value, Output = B::Value>,
{
    type Output = Single<Self>;
}

impl<P, A, B> sealed::Normalized for TensorObjects<Snoc<Snoc<P, A>, B>> where
    Snoc<Snoc<P, A>, B>: ObjectColumnValues
{
}

impl<P, A, B> Normalized for TensorObjects<Snoc<Snoc<P, A>, B>>
where
    Snoc<Snoc<P, A>, B>: ObjectColumnValues,
{
    type Output = Snoc<Snoc<P, A>, B>;
}

/// 正規化された対象列を一意な対象型に戻す。
pub trait CanonicalObject: ObjectColumn {
    type Object: ValueRepresentation;
}

impl CanonicalObject for Nil {
    type Object = Nil;
}

impl<A> CanonicalObject for Single<A>
where
    A: ObjectFactor + ValueRepresentation + Normalized<Output = Single<A>>,
{
    type Object = A;
}

impl<P, A, B> CanonicalObject for Snoc<Snoc<P, A>, B>
where
    Snoc<Snoc<P, A>, B>: ObjectColumnValues,
{
    type Object = TensorObjects<Self>;
}

pub trait ObjectAppend<R: ObjectColumn>: ObjectColumn + Sized {
    type Output: ObjectColumn;

    fn append(self, right: R) -> Self::Output;

    fn split(value: Self::Output) -> (Self, R);
}

impl_column_append!(ObjectColumn, ObjectAppend, ObjectFactor);

pub trait ObjectSplit<R: ObjectColumn>: ObjectColumn + Sized {
    type Left: ObjectColumn;

    fn split(self) -> (Self::Left, R);
}

impl<L: ObjectColumn> ObjectSplit<Nil> for L {
    type Left = L;

    #[inline]
    fn split(self) -> (L, Nil) {
        (self, Nil)
    }
}

impl<T, Prefix, Last> ObjectSplit<Snoc<Prefix, Last>> for Snoc<T, Last>
where
    T: ObjectColumn + ObjectSplit<Prefix>,
    Prefix: ObjectColumn,
    Last: ObjectFactor,
{
    type Left = <T as ObjectSplit<Prefix>>::Left;

    #[inline]
    fn split(self) -> (Self::Left, Snoc<Prefix, Last>) {
        let Snoc(prefix, last) = self;
        let (left, right_prefix) = prefix.split();

        (left, Snoc(right_prefix, last))
    }
}
