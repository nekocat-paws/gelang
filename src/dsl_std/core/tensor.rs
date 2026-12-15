use crate::dsl::ir::*;

/// 2要素の Rust タプルとテンソル対象の間の同型を返す。
///
/// 順方向と逆方向の射を、この順番で返す。タプルの各要素は
/// テンソルの独立した `Atom` として扱う。
///
/// ```
/// use conlang_generator::dsl::ir::*;
/// use conlang_generator::dsl_std::core::tuple_tensor_iso;
///
/// let (to_tensor, to_tuple) = tuple_tensor_iso::<i32, bool>();
/// let tensor = to_tensor.ev((42, true));
/// assert_eq!(tensor, raw_vtens!(42, true));
/// assert_eq!(to_tuple.ev(tensor), (42, true));
/// ```
#[allow(clippy::type_complexity)]
pub fn tuple_tensor_iso<A, B>() -> (
    impl MorphismFactor<
        InputObject = Atom<(A, B)>,
        OutputObject = TensorObject<Atom<A>, Atom<B>>,
        Input = (A, B),
        Output = Tens!(A, B),
    >,
    impl MorphismFactor<
        InputObject = TensorObject<Atom<A>, Atom<B>>,
        OutputObject = Atom<(A, B)>,
        Input = Tens!(A, B),
        Output = (A, B),
    >,
) {
    (
        fn_object::<Atom<(A, B)>, TensorObject<Atom<A>, Atom<B>>, _>(|(a, b)| raw_vtens!(a, b)),
        fn_object::<TensorObject<Atom<A>, Atom<B>>, Atom<(A, B)>, _>(|ptens!(a, b)| (a, b)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuple_and_tensor_round_trip_without_cloning() {
        let (to_tensor, to_tuple) = tuple_tensor_iso::<Box<i32>, String>();
        let round_trip = to_tensor.then(to_tuple);
        assert_eq!(
            round_trip.ev((Box::new(42), String::from("cat"))),
            (Box::new(42), String::from("cat"))
        );

        let (to_tensor, to_tuple) = tuple_tensor_iso::<Box<i32>, String>();
        let round_trip = to_tuple.then(to_tensor);
        assert_eq!(
            round_trip.ev(raw_vtens!(Box::new(42), String::from("cat"))),
            raw_vtens!(Box::new(42), String::from("cat"))
        );
    }

    #[test]
    fn tensor_output_composes_with_tensor_morphisms() {
        let (to_tensor, to_tuple) = tuple_tensor_iso::<i32, bool>();
        let transform = tens(fn_(|n: i32| n + 1), fn_(|b: bool| !b));
        assert_eq!(
            to_tensor.then(transform).then(to_tuple).ev((41, true)),
            (42, false)
        );
    }
}
