macro_rules! impl_column_append {
    ($column:ident, $append:ident $(, $factor:ident)?) => {
        impl<R: $column> $append<R> for Nil {
            type Output = R;

            #[inline]
            fn append(self, right: R) -> Self::Output {
                right
            }

            #[inline]
            fn split(value: Self::Output) -> (Self, R) {
                (Nil, value)
            }
        }

        impl<T, A> $append<Nil> for Snoc<T, A>
        where
            Snoc<T, A>: $column,
        {
            type Output = Snoc<T, A>;

            #[inline]
            fn append(self, _: Nil) -> Self::Output {
                self
            }

            #[inline]
            fn split(value: Self::Output) -> (Self, Nil) {
                (value, Nil)
            }
        }

        impl<T, A, Prefix, Last> $append<Snoc<Prefix, Last>> for Snoc<T, A>
        where
            Snoc<T, A>: $column + $append<Prefix>,
            Prefix: $column,
            Last: $($factor +)? Sized,
        {
            type Output = Snoc<<Snoc<T, A> as $append<Prefix>>::Output, Last>;

            fn append(self, Snoc(prefix, last): Snoc<Prefix, Last>) -> Self::Output {
                Snoc(<Snoc<T, A> as $append<Prefix>>::append(self, prefix), last)
            }

            fn split(value: Self::Output) -> (Self, Snoc<Prefix, Last>) {
                let Snoc(prefix, last) = value;
                let (left, right_prefix) = <Snoc<T, A> as $append<Prefix>>::split(prefix);

                (left, Snoc(right_prefix, last))
            }
        }
    };
}

pub(super) use impl_column_append;
