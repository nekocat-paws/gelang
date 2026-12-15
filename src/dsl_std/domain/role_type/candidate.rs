use crate::dsl::ir::*;

#[cfg(test)]
mod tests;

/// 入力データを候補集合へ変換するトレイト。
pub trait IntoSource {
    type Source: SourceCollection;

    fn into_source(self) -> Self::Source;
}

pub trait SourceCollection {
    type Owned;

    type Item<'a>
    where
        Self: 'a;

    type Iter<'a>: Iterator<Item = Self::Item<'a>>
    where
        Self: 'a;

    fn iter(&self) -> Self::Iter<'_>;

    fn into_owned<'a>(item: Self::Item<'a>) -> Self::Owned
    where
        Self: 'a;
}

impl<S: SourceCollection> SourceCollection for Source<S> {
    type Owned = S::Owned;

    type Item<'a>
        = S::Item<'a>
    where
        Self: 'a;

    type Iter<'a>
        = S::Iter<'a>
    where
        Self: 'a;

    fn iter(&self) -> Self::Iter<'_> {
        self.inner.iter()
    }

    fn into_owned<'a>(item: Self::Item<'a>) -> Self::Owned
    where
        Self: 'a,
    {
        S::into_owned(item)
    }
}

// スライス &'a [T]
impl<T: Clone> SourceCollection for &[T] {
    type Owned = T;

    type Item<'a>
        = &'a T
    where
        Self: 'a;

    type Iter<'a>
        = std::slice::Iter<'a, T>
    where
        Self: 'a;

    fn iter(&self) -> Self::Iter<'_> {
        <[T]>::iter(self)
    }

    fn into_owned<'a>(item: Self::Item<'a>) -> Self::Owned
    where
        Self: 'a,
    {
        item.clone()
    }
}

impl<'a, T: Clone> IntoSource for &'a [T] {
    type Source = &'a [T];

    fn into_source(self) -> Self::Source {
        self
    }
}

// 配列 [T; N]
impl<T: Clone, const N: usize> SourceCollection for [T; N] {
    type Owned = T;

    type Item<'a>
        = &'a T
    where
        Self: 'a;
    type Iter<'a>
        = std::slice::Iter<'a, T>
    where
        Self: 'a;

    fn iter(&self) -> Self::Iter<'_> {
        self.as_slice().iter()
    }

    fn into_owned<'a>(item: Self::Item<'a>) -> Self::Owned
    where
        Self: 'a,
    {
        item.clone()
    }
}

impl<T: Clone, const N: usize> IntoSource for [T; N] {
    type Source = [T; N];

    fn into_source(self) -> Self::Source {
        self
    }
}

// Vec<T>
impl<T: Clone> SourceCollection for Vec<T> {
    type Owned = T;

    type Item<'a>
        = &'a T
    where
        Self: 'a;
    type Iter<'a>
        = std::slice::Iter<'a, T>
    where
        Self: 'a;

    fn iter(&self) -> Self::Iter<'_> {
        <[T]>::iter(self)
        // Clippy避け
    }

    fn into_owned<'a>(item: Self::Item<'a>) -> Self::Owned
    where
        Self: 'a,
    {
        item.clone()
    }
}

impl<T: Clone> IntoSource for Vec<T> {
    type Source = Vec<T>;

    fn into_source(self) -> Self::Source {
        self
    }
}

// Range<T>
impl<T> SourceCollection for std::ops::Range<T>
where
    std::ops::Range<T>: Iterator<Item = T> + Clone,
{
    type Owned = T;

    type Item<'a>
        = T
    where
        Self: 'a;
    type Iter<'a>
        = std::ops::Range<T>
    where
        Self: 'a;

    fn iter(&self) -> Self::Iter<'_> {
        self.clone()
    }

    fn into_owned<'a>(item: Self::Item<'a>) -> Self::Owned
    where
        Self: 'a,
    {
        item
    }
}

impl<T> IntoSource for std::ops::Range<T>
where
    std::ops::Range<T>: Iterator<Item = T> + Clone,
{
    type Source = Self;

    fn into_source(self) -> Self::Source {
        self
    }
}

pub struct Source<S> {
    inner: S,
}

pub type SourceOutput<D> = Source<<D as IntoSource>::Source>;

pub fn source<D>() -> FunctionPrimitive<D, SourceOutput<D>>
where
    D: IntoSource,
{
    fn_(|data: D| Source {
        inner: data.into_source(),
    })
}
