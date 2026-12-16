use crate::dsl::ir::{
    Atom, CoproductObject, Eval, MorphismFactor, SyntaxCompose, TensorObject, bounded_iterate,
    copair, factor, fn_, fn_object, id, inr, linj, ptens, raw_vtens, rinj, tens,
};

type State<T, A> = (std::vec::IntoIter<T>, A);
type Entry<T, A> = ((T, A), std::vec::IntoIter<T>);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IterationError {
    IterationLimit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TryMapError<E> {
    Iteration(IterationError),
    Mapping(E),
}

/// 有限の入力を一度収集し、要素を入力順に射で畳み込む。
#[allow(clippy::type_complexity)]
pub fn fold<I, T, A, Step>(
    step: Step,
) -> impl MorphismFactor<
    InputObject = Atom<(I, A)>,
    OutputObject = Atom<Result<A, IterationError>>,
    Input = (I, A),
    Output = Result<A, IterationError>,
>
where
    I: IntoIterator<Item = T>,
    Step: MorphismFactor<InputObject = Atom<(T, A)>, OutputObject = Atom<A>>
        + Eval<Input = (T, A), Output = A>,
{
    let initialize = fn_object::<Atom<(I, A)>, TensorObject<Atom<usize>, Atom<State<T, A>>>, _>(
        |(input, accumulator)| {
            let items: Vec<T> = input.into_iter().collect();
            let limit = items.len().max(1);
            raw_vtens!(limit, (items.into_iter(), accumulator))
        },
    );
    let next = fn_object::<Atom<State<T, A>>, CoproductObject<Atom<Entry<T, A>>, Atom<A>>, _>(
        |(mut remaining, accumulator)| match remaining.next() {
            Some(item) => linj(((item, accumulator), remaining)),
            None => rinj(accumulator),
        },
    );
    let split =
        fn_object::<Atom<Entry<T, A>>, TensorObject<Atom<(T, A)>, Atom<std::vec::IntoIter<T>>>, _>(
            |(entry, remaining)| raw_vtens!(entry, remaining),
        );
    let collect = fn_object::<
        TensorObject<Atom<A>, Atom<std::vec::IntoIter<T>>>,
        CoproductObject<Atom<State<T, A>>, Atom<A>>,
        _,
    >(|ptens!(accumulator, remaining)| {
        if remaining.len() == 0 {
            rinj(accumulator)
        } else {
            linj((remaining, accumulator))
        }
    });
    let process = split
        .then(tens(factor(step), id::<std::vec::IntoIter<T>>()))
        .then(collect);
    let body = next.then(copair(process, inr::<State<T, A>, A>()));
    let finish = copair(
        fn_(|_: State<T, A>| Err(IterationError::IterationLimit)),
        fn_(Ok),
    );
    initialize.then(bounded_iterate(body)).then(finish)
}

/// 入力を列挙し、値と判定を返す射により絞り込む。
///
/// 評価は入力順で行う。入力の全要素が除外された場合は空の `Vec` を返す。
pub fn filter<I, T, Predicate>(
    predicate: Predicate,
) -> impl MorphismFactor<
    InputObject = Atom<I>,
    OutputObject = Atom<Result<Vec<T>, IterationError>>,
    Input = I,
    Output = Result<Vec<T>, IterationError>,
>
where
    I: IntoIterator<Item = T>,
    Predicate: MorphismFactor<InputObject = Atom<T>, OutputObject = Atom<(T, bool)>>
        + Eval<Input = T, Output = (T, bool)>,
{
    let initialize = fn_(|input: I| (input, Vec::<T>::new()));
    let split =
        fn_object::<Atom<(T, Vec<T>)>, TensorObject<Atom<T>, Atom<Vec<T>>>, _>(|(item, kept)| {
            raw_vtens!(item, kept)
        });
    let collect = fn_object::<TensorObject<Atom<(T, bool)>, Atom<Vec<T>>>, Atom<Vec<T>>, _>(
        |ptens!((item, allowed), mut kept)| {
            if allowed {
                kept.push(item);
            }
            kept
        },
    );
    let step = split.then(tens(factor(predicate), id())).then(collect);
    initialize.then(fold(step))
}

/// 入力の各要素を射に通し、`Some` の結果だけを入力順に集める。
pub fn filter_map<I, T, U, Map>(
    mapping: Map,
) -> impl MorphismFactor<
    InputObject = Atom<I>,
    OutputObject = Atom<Result<Vec<U>, IterationError>>,
    Input = I,
    Output = Result<Vec<U>, IterationError>,
>
where
    I: IntoIterator<Item = T>,
    Map: MorphismFactor<InputObject = Atom<T>, OutputObject = Atom<Option<U>>>
        + Eval<Input = T, Output = Option<U>>,
{
    let initialize = fn_(|input: I| (input, Vec::<U>::new()));
    let split =
        fn_object::<Atom<(T, Vec<U>)>, TensorObject<Atom<T>, Atom<Vec<U>>>, _>(|(item, values)| {
            raw_vtens!(item, values)
        });
    let collect = fn_object::<TensorObject<Atom<Option<U>>, Atom<Vec<U>>>, Atom<Vec<U>>, _>(
        |ptens!(value, mut values)| {
            if let Some(value) = value {
                values.push(value);
            }
            values
        },
    );
    let step = split.then(tens(factor(mapping), id())).then(collect);
    initialize.then(fold(step))
}

/// 入力の各要素に射を適用し、結果を入力順に集める。
pub fn map<I, T, U, Map>(
    mapping: Map,
) -> impl MorphismFactor<
    InputObject = Atom<I>,
    OutputObject = Atom<Result<Vec<U>, IterationError>>,
    Input = I,
    Output = Result<Vec<U>, IterationError>,
>
where
    I: IntoIterator<Item = T>,
    Map:
        MorphismFactor<InputObject = Atom<T>, OutputObject = Atom<U>> + Eval<Input = T, Output = U>,
{
    let initialize = fn_(|input: I| (input, Vec::<U>::new()));
    let split =
        fn_object::<Atom<(T, Vec<U>)>, TensorObject<Atom<T>, Atom<Vec<U>>>, _>(|(item, values)| {
            raw_vtens!(item, values)
        });
    let collect = fn_object::<TensorObject<Atom<U>, Atom<Vec<U>>>, Atom<Vec<U>>, _>(
        |ptens!(value, mut values)| {
            values.push(value);
            values
        },
    );
    let step = split.then(tens(factor(mapping), id())).then(collect);
    initialize.then(fold(step))
}

/// 入力の各要素に失敗しうる射を適用し、最初の失敗で反復を終了する。
#[allow(clippy::type_complexity)]
pub fn try_map<I, T, U, E, Map>(
    mapping: Map,
) -> impl MorphismFactor<
    InputObject = Atom<I>,
    OutputObject = Atom<Result<Vec<U>, TryMapError<E>>>,
    Input = I,
    Output = Result<Vec<U>, TryMapError<E>>,
>
where
    I: IntoIterator<Item = T>,
    Map: MorphismFactor<InputObject = Atom<T>, OutputObject = Atom<Result<U, E>>>
        + Eval<Input = T, Output = Result<U, E>>,
{
    let classify = fn_object::<
        Atom<(T, Result<Vec<U>, E>)>,
        CoproductObject<TensorObject<Atom<T>, Atom<Vec<U>>>, Atom<E>>,
        _,
    >(|(item, result)| match result {
        Ok(values) => linj(raw_vtens!(item, values)),
        Err(error) => rinj(error),
    });
    let collect =
        fn_object::<TensorObject<Atom<Result<U, E>>, Atom<Vec<U>>>, Atom<Result<Vec<U>, E>>, _>(
            |ptens!(result, mut values)| match result {
                Ok(value) => {
                    values.push(value);
                    Ok(values)
                }
                Err(error) => Err(error),
            },
        );
    let process = classify.then(copair(
        tens(factor(mapping), id::<Vec<U>>()).then(collect),
        fn_(Err),
    ));
    let normalize = fn_(
        |result: Result<Result<Vec<U>, E>, IterationError>| match result {
            Ok(Ok(values)) => Ok(values),
            Ok(Err(error)) => Err(TryMapError::Mapping(error)),
            Err(error) => Err(TryMapError::Iteration(error)),
        },
    );

    let initialize = fn_(|input: I| (input, Ok(Vec::<U>::new())));
    initialize.then(fold(process)).then(normalize)
}
