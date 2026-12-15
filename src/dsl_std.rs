use crate::dsl::ir::*;

pub mod common;
pub mod core;
pub mod domain;
pub mod presets;

#[allow(unused_imports)]
pub use common::*;
pub use core::*;
#[allow(unused_imports)]
pub use domain::*;
#[allow(unused_imports)]
pub use presets::*;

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

#[cfg(test)]
mod tests {
    mod bind {
        use super::super::*;

        #[test]
        fn bind_single_input() {
            let f = fn_(|x: &i32| *x + 1);
            let bound = f.bind(&2);

            assert_eq!(bound.ev(unit()), 3);
        }

        #[test]
        fn bind_rightmost_tensor_input() {
            let f = fn_(|input: Tens!(&i32, &i32)| {
                let ptens!(x, y) = input;
                *x + *y
            });

            let f = fn_(move |x: &i32| {
                let g = f;
                g.ev(raw_vtens!(x, &2))
            });

            assert_eq!(f.ev(&3), 5);
        }
    }

    mod into_source {

        use super::super::*;

        fn assert_borrowed_source<'a, S>(source: &'a S, expected: &[char])
        where
            S: SourceCollection<Item<'a> = &'a char>,
        {
            let actual: Vec<_> = source.iter().copied().collect();
            assert_eq!(actual, expected);
        }

        fn assert_owned_source<'a, S>(source: &'a S, expected: &[char])
        where
            S: SourceCollection<Item<'a> = char>,
        {
            let actual: Vec<_> = source.iter().collect();
            assert_eq!(actual, expected);
        }

        #[test]
        fn array_can_be_converted_into_source() {
            let data = ['a', 'b', 'c'];
            let source = data.into_source();

            assert_borrowed_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn vec_can_be_converted_into_source() {
            let data = vec!['a', 'b', 'c'];
            let source = data.into_source();

            assert_borrowed_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn slice_can_be_converted_into_source() {
            let data = ['a', 'b', 'c'];
            let source = (&data[..]).into_source();

            assert_borrowed_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn range_can_be_converted_into_source() {
            let source = ('a'..'d').into_source();

            assert_owned_source(&source, &['a', 'b', 'c']);
        }

        struct CustomSource {
            values: Vec<char>,
        }

        impl SourceCollection for CustomSource {
            type Owned = char;

            type Item<'a> = char;

            type Iter<'a>
                = std::iter::Copied<std::slice::Iter<'a, char>>
            where
                Self: 'a;

            fn iter(&self) -> Self::Iter<'_> {
                self.values.iter().copied()
            }

            fn into_owned<'a>(item: Self::Item<'a>) -> Self::Owned
            where
                Self: 'a,
            {
                item
            }
        }

        struct CustomData(Vec<char>);

        impl IntoSource for CustomData {
            type Source = CustomSource;

            fn into_source(self) -> Self::Source {
                CustomSource { values: self.0 }
            }
        }

        #[test]
        fn custom_type_can_be_converted_into_source() {
            let data = CustomData(vec!['a', 'b', 'c']);
            let source = data.into_source();

            assert_owned_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn source_primitive_can_be_constructed() {
            let _source = source::<&[char]>();
        }

        #[test]
        fn empty_array_can_be_converted_into_source() {
            let source = <[char; 0]>::default().into_source();

            assert_borrowed_source(&source, &[]);
        }

        #[test]
        fn empty_vec_can_be_converted_into_source() {
            let source = Vec::<char>::new().into_source();

            assert_borrowed_source(&source, &[]);
        }

        #[test]
        fn slice_source_borrows_original_data() {
            let data = ['a', 'b', 'c'];

            let source = (&data[..]).into_source();

            assert_borrowed_source(&source, &['a', 'b', 'c']);

            assert_eq!(source.iter().next().unwrap(), &data[0]);
        }

        #[test]
        fn source_can_be_iterated_multiple_times() {
            let source = vec!['a', 'b', 'c'].into_source();

            assert_borrowed_source(&source, &['a', 'b', 'c']);
            assert_borrowed_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn range_source_can_be_iterated_multiple_times() {
            let source = ('a'..'d').into_source();

            assert_owned_source(&source, &['a', 'b', 'c']);
            assert_owned_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn source_wrapper_preserves_collection_behavior() {
            let source = Source {
                inner: vec!['a', 'b', 'c'],
            };

            assert_borrowed_source(&source, &['a', 'b', 'c']);
        }

        pub fn extract_all<S>() -> FunctionPrimitive<Source<S>, Vec<S::Owned>>
        where
            S: SourceCollection,
        {
            fn_(|source: Source<S>| source.iter().map(S::into_owned).collect())
        }

        #[test]
        fn extract_all_from_empty_vec() {
            let data: Vec<char> = vec![];

            let result = extract_all().ev(Source { inner: data });

            assert_eq!(result, vec![]);
        }

        #[test]
        fn extract_all_from_vec_with_multiple_items() {
            let data = vec!['a', 'b', 'c', 'd'];

            let result = extract_all().ev(Source { inner: data });

            assert_eq!(result, vec!['a', 'b', 'c', 'd']);
        }

        #[test]
        fn source_extract_all() {
            let data = vec!['a', 'b', 'c'];
            let source = source::<Vec<char>>();
            let extract = extract_all();

            let generate = source.then(extract);

            let result = generate.ev(data);

            assert_eq!(result, vec!['a', 'b', 'c']);
        }

        #[test]
        fn bind_source() {
            let data = vec!['a', 'b', 'c'];
            let source = source();

            let bound_source = source.bind(&data);
            let extract = extract_all();
            let generate = bound_source.then(extract);

            let result = generate.ev(unit());

            assert_eq!(result, vec!['a', 'b', 'c']);
        }

        #[test]
        fn source_primitive_evaluates_array_input() {
            let data = ['a', 'b', 'c'];

            let source = source::<[char; 3]>().ev(data);

            assert_borrowed_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn source_primitive_evaluates_vec_input() {
            let data = vec!['a', 'b', 'c'];

            let source = source::<Vec<char>>().ev(data);

            assert_borrowed_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn source_primitive_evaluates_slice_input() {
            let data = ['a', 'b', 'c'];

            let source = source::<&[char]>().ev(&data[..]);

            assert_borrowed_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn source_primitive_evaluates_range_input() {
            let source = source::<std::ops::Range<char>>().ev('a'..'d');

            assert_owned_source(&source, &['a', 'b', 'c']);
        }

        #[test]
        fn source_primitive_evaluates_empty_input() {
            let source = source::<Vec<char>>().ev(Vec::new());

            assert_borrowed_source(&source, &[]);
        }

        #[test]
        fn vec_source_converts_borrowed_items_into_owned_values() {
            let data = vec![
                String::from("alpha"),
                String::from("beta"),
                String::from("gamma"),
            ];

            let source = data.into_source();

            let owned = source
                .iter()
                .map(<Vec<String> as SourceCollection>::into_owned)
                .collect::<Vec<_>>();

            assert_eq!(
                owned,
                vec![
                    String::from("alpha"),
                    String::from("beta"),
                    String::from("gamma"),
                ]
            );
        }

        #[test]
        fn slice_source_converts_borrowed_items_into_owned_values() {
            let data = [String::from("alpha"), String::from("beta")];

            let source = (&data[..]).into_source();

            let owned = source
                .iter()
                .map(<&[String] as SourceCollection>::into_owned)
                .collect::<Vec<_>>();

            assert_eq!(owned, vec![String::from("alpha"), String::from("beta"),]);

            assert_eq!(data[0], "alpha");
            assert_eq!(data[1], "beta");
        }

        #[test]
        fn range_source_returns_owned_items() {
            let source = (1..4).into_source();

            let owned = source
                .iter()
                .map(<std::ops::Range<i32> as SourceCollection>::into_owned)
                .collect::<Vec<_>>();

            assert_eq!(owned, vec![1, 2, 3]);
        }

        #[test]
        fn source_and_extract_all_work_with_array_input() {
            let source = source::<[char; 3]>();
            let extract = extract_all();
            let generate = source.then(extract);

            let result = generate.ev(['a', 'b', 'c']);

            assert_eq!(result, vec!['a', 'b', 'c']);
        }

        #[test]
        fn source_and_extract_all_work_with_range_input() {
            let source = source::<std::ops::Range<char>>();
            let extract = extract_all();
            let generate = source.then(extract);

            let result = generate.ev('a'..'d');

            assert_eq!(result, vec!['a', 'b', 'c']);
        }

        #[test]
        fn source_and_extract_all_work_with_non_copy_items() {
            let data = vec![String::from("alpha"), String::from("beta")];
            let source = source::<Vec<String>>();
            let extract = extract_all();

            let generate = source.then(extract);

            let result = generate.ev(data);

            assert_eq!(result, vec![String::from("alpha"), String::from("beta"),]);
        }

        #[test]
        fn source_and_extract_all_work_with_custom_source() {
            let data = CustomData(vec!['a', 'b', 'c']);
            let source = source::<CustomData>();
            let extract = extract_all::<CustomSource>();

            let generate = source.then(extract);

            let result = generate.ev(data);

            assert_eq!(result, vec!['a', 'b', 'c']);
        }

        #[test]
        fn source_and_extract_all_work_with_empty_range() {
            let source = source::<std::ops::Range<char>>();
            let extract = extract_all();
            let generate = source.then(extract);

            let result = generate.ev('a'..'a');

            assert_eq!(result, Vec::<char>::new());
        }

        fn double(n: i32) -> i32 {
            n * 2
        }

        #[test]
        fn bind_binds_a_value_as_input() {
            let value = 41;
            let increment = fn_(|input: &i32| input + 1);

            let bound = increment.bind(&value);

            assert_eq!(bound.ev(unit()), 42);
        }

        #[test]
        fn bind_composes_with_then() {
            let value = 20;
            let increment = fn_(|input: &i32| input + 1);
            let double = fn_(double);

            let bound_increment = increment.bind(&value);
            let pipeline = bound_increment.then(double);

            assert_eq!(pipeline.ev(unit()), 42);
        }

        #[test]
        fn bind_composes_with_comp() {
            let value = 20;
            let increment = fn_(|input: &i32| input + 1);
            let double = fn_(double);

            let bound_increment = increment.bind(&value);
            let pipeline = double.comp(bound_increment);

            assert_eq!(pipeline.ev(unit()), 42);
        }

        #[test]
        fn bind_and_composition_are_equivalent() {
            let value = 20;
            let add_one = fn_(|input: &i32| input + 1);

            let bound = add_one.bind(&value);
            let double = fn_(double);
            let pipeline = bound.then(double);

            let composed = fn_(|input: i32| (input + 1) * 2);

            assert_eq!(pipeline.ev(unit()), composed.ev(value));
        }

        #[test]
        fn bind_can_be_evaluated_multiple_times() {
            let value = 42;
            let identity = fn_(|input: &i32| *input);

            let bound = identity.bind(&value);

            assert_eq!(bound.ev(unit()), 42);
            assert_eq!(bound.ev(unit()), 42);
        }

        #[test]
        fn bind_preserves_the_original_value() {
            let value = String::from("hello");
            let length = fn_(|input: &String| input.len());

            let bound = length.bind(&value);

            assert_eq!(bound.ev(unit()), 5);
            assert_eq!(value, "hello");
        }

        #[test]
        fn bind_supports_non_clone_inputs() {
            struct NonClone(i32);

            let value = NonClone(42);
            let get_value = fn_(|input: &NonClone| input.0);

            let bound = get_value.bind(&value);

            assert_eq!(bound.ev(unit()), 42);
        }

        #[test]
        fn bind_supports_unsized_inputs() {
            let data = [1, 2, 3];
            let value: &[i32] = &data;

            let length = fn_(|input: &[i32]| input.len());

            let bound = length.bind(value);

            assert_eq!(bound.ev(unit()), 3);
        }
    }
}
