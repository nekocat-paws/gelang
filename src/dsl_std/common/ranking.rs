use std::cmp::Ordering;

use crate::dsl::ir::{
    Atom, CoproductObject, Eval, MorphismFactor, SyntaxCompose, TensorObject, copair, factor, fn_,
    fn_object, id, linj, ptens, raw_vtens, rinj, tens,
};

use super::collection::{IterationError, fold};
use super::random::EmptyValue;

/// 比較射を用いて最良の値をすべて入力順に返す。
///
/// 比較射は `(新しい値, 既存の最良値)` を受け取り、両方の値と比較結果を返す。
/// `Greater` は新しい値が優れていることを表す。比較射は一貫した順序を定める。
#[allow(clippy::type_complexity)]
pub fn best<I, T, Compare>(
    compare: Compare,
) -> impl MorphismFactor<
    InputObject = Atom<I>,
    OutputObject = Atom<Result<Vec<T>, IterationError>>,
    Input = I,
    Output = Result<Vec<T>, IterationError>,
>
where
    I: IntoIterator<Item = T>,
    Compare: MorphismFactor<InputObject = Atom<(T, T)>, OutputObject = Atom<(T, T, Ordering)>>
        + Eval<Input = (T, T), Output = (T, T, Ordering)>,
{
    let initialize = fn_(|input: I| (input, Vec::<T>::new()));
    let classify = fn_object::<
        Atom<(T, Vec<T>)>,
        CoproductObject<Atom<(T, Vec<T>)>, TensorObject<Atom<(T, T)>, Atom<Vec<T>>>>,
        _,
    >(|(candidate, mut current)| match current.pop() {
        Some(previous) => rinj(raw_vtens!((candidate, previous), current)),
        None => linj((candidate, current)),
    });
    let first = fn_(|(candidate, mut current): (T, Vec<T>)| {
        current.push(candidate);
        current
    });
    let choose = fn_object::<TensorObject<Atom<(T, T, Ordering)>, Atom<Vec<T>>>, Atom<Vec<T>>, _>(
        |ptens!((candidate, previous, ordering), mut current)| {
            match ordering {
                Ordering::Greater => {
                    current.clear();
                    current.push(candidate);
                }
                Ordering::Equal => {
                    current.push(previous);
                    current.push(candidate);
                }
                Ordering::Less => current.push(previous),
            }
            current
        },
    );
    let compared = tens(factor(compare), id::<Vec<T>>()).then(choose);
    let step = classify.then(copair(first, compared));
    initialize.then(fold(step))
}

/// 同点候補から先頭を選ぶ。空の場合は型に対応する空値を返す。
pub fn first<T: EmptyValue>() -> impl MorphismFactor<
    InputObject = Atom<Vec<T>>,
    OutputObject = Atom<T::Output>,
    Input = Vec<T>,
    Output = T::Output,
> {
    fn_(|items: Vec<T>| match items.into_iter().next() {
        Some(item) => item.into_output(),
        None => T::empty(),
    })
}

/// 最良候補群の選択を別の射に委ねる。
#[allow(clippy::type_complexity)]
pub fn select_best_with<I, T, Output, Compare, Select>(
    compare: Compare,
    select: Select,
) -> impl MorphismFactor<
    InputObject = Atom<I>,
    OutputObject = Atom<Result<Output, IterationError>>,
    Input = I,
    Output = Result<Output, IterationError>,
>
where
    I: IntoIterator<Item = T>,
    Compare: MorphismFactor<InputObject = Atom<(T, T)>, OutputObject = Atom<(T, T, Ordering)>>
        + Eval<Input = (T, T), Output = (T, T, Ordering)>,
    Select: MorphismFactor<InputObject = Atom<Vec<T>>, OutputObject = Atom<Output>>
        + Eval<Input = Vec<T>, Output = Output>,
{
    let branch = fn_object::<
        Atom<Result<Vec<T>, IterationError>>,
        CoproductObject<Atom<Vec<T>>, Atom<IterationError>>,
        _,
    >(|result| match result {
        Ok(items) => linj(items),
        Err(error) => rinj(error),
    });
    best(compare)
        .then(branch)
        .then(copair(select.then(fn_(Ok)), fn_(Err)))
}

/// 最良候補が同点の場合は先頭を選ぶ。
#[allow(clippy::type_complexity)]
pub fn select_best<I, T, Compare>(
    compare: Compare,
) -> impl MorphismFactor<
    InputObject = Atom<I>,
    OutputObject = Atom<Result<T::Output, IterationError>>,
    Input = I,
    Output = Result<T::Output, IterationError>,
>
where
    I: IntoIterator<Item = T>,
    T: EmptyValue,
    Compare: MorphismFactor<InputObject = Atom<(T, T)>, OutputObject = Atom<(T, T, Ordering)>>
        + Eval<Input = (T, T), Output = (T, T, Ordering)>,
{
    select_best_with(compare, first::<T>())
}

/// 同じ数の制約を持つ違反ベクトルを、辞書順で比較する。
/// 違反数が少ない方を優先する。
#[allow(clippy::type_complexity)]
pub fn ranked_violations<const N: usize>() -> impl MorphismFactor<
    InputObject = Atom<([u64; N], [u64; N])>,
    OutputObject = Atom<([u64; N], [u64; N], Ordering)>,
    Input = ([u64; N], [u64; N]),
    Output = ([u64; N], [u64; N], Ordering),
> {
    fn_(|(left, right): ([u64; N], [u64; N])| {
        let ordering = right.cmp(&left);
        (left, right, ordering)
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeightedScoreOverflow;

/// 重み付き整数スコアを計算する。得点が大きいほど優れている。
#[allow(clippy::type_complexity)]
pub fn weighted_score<const N: usize>(
    weights: [i64; N],
) -> impl MorphismFactor<
    InputObject = Atom<[i64; N]>,
    OutputObject = Atom<Result<([i64; N], i128), WeightedScoreOverflow>>,
    Input = [i64; N],
    Output = Result<([i64; N], i128), WeightedScoreOverflow>,
> {
    fn_(move |values: [i64; N]| {
        let score =
            values
                .iter()
                .zip(weights.iter())
                .try_fold(0_i128, |sum, (&value, &weight)| {
                    sum.checked_add(i128::from(value) * i128::from(weight))
                        .ok_or(WeightedScoreOverflow)
                })?;
        Ok((values, score))
    })
}

/// 値を保持しながら、順序を持つスコアを比較する。
#[allow(clippy::type_complexity)]
pub fn by_score<T, Score: Ord>() -> impl MorphismFactor<
    InputObject = Atom<((T, Score), (T, Score))>,
    OutputObject = Atom<((T, Score), (T, Score), Ordering)>,
    Input = ((T, Score), (T, Score)),
    Output = ((T, Score), (T, Score), Ordering),
> {
    fn_(|(left, right): ((T, Score), (T, Score))| {
        let ordering = left.1.cmp(&right.1);
        (left, right, ordering)
    })
}
