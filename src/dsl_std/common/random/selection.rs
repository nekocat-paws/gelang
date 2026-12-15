use std::num::{NonZeroU64, NonZeroU128};

use super::{RandomSource, WideRandomSource};

/// 候補を生成値に変換し、空の生成結果を表す。
///
/// 出力型は候補の型と異なってもよい。例えば `char` を `String` に変換すれば、
/// 文字の候補が空の場合も通常の空文字列を返せる。
pub trait EmptyValue: Sized {
    type Output;

    fn empty() -> Self::Output;

    fn into_output(self) -> Self::Output;
}

impl EmptyValue for String {
    type Output = String;

    fn empty() -> Self::Output {
        String::new()
    }

    fn into_output(self) -> Self::Output {
        self
    }
}

impl<'a> EmptyValue for &'a str {
    type Output = &'a str;

    fn empty() -> Self::Output {
        ""
    }

    fn into_output(self) -> Self::Output {
        self
    }
}

impl EmptyValue for char {
    type Output = String;

    fn empty() -> Self::Output {
        String::new()
    }

    fn into_output(self) -> Self::Output {
        self.to_string()
    }
}

impl<T> EmptyValue for Vec<T> {
    type Output = Vec<T>;

    fn empty() -> Self::Output {
        Vec::new()
    }

    fn into_output(self) -> Self::Output {
        self
    }
}

/// 候補と明示された乱数状態から出力を生成する選択方針。
pub trait Selector<Candidates, Item, R: RandomSource> {
    type Output;

    fn select(&self, candidates: &Candidates, state: &R::State) -> (Self::Output, R::State);
}

/// 候補を一様に一つ選択する。
#[derive(Clone, Copy, Debug, Default)]
pub struct UniformChoice;

impl<Candidates, Item, R> Selector<Candidates, Item, R> for UniformChoice
where
    Candidates: AsRef<[Item]>,
    Item: Clone + EmptyValue,
    R: RandomSource,
{
    type Output = <Item as EmptyValue>::Output;

    fn select(&self, candidates: &Candidates, state: &R::State) -> (Self::Output, R::State) {
        let candidates = candidates.as_ref();
        let Some(upper) = NonZeroU64::new(
            u64::try_from(candidates.len()).expect("candidate count must fit in u64"),
        ) else {
            return (Item::empty(), state.clone());
        };
        let (index, next_state) = R::below(state, upper);
        let index = usize::try_from(index).expect("selected index must fit in usize");

        (candidates[index].clone().into_output(), next_state)
    }
}

/// 値と整数の重みの組の集合。
pub struct WeightedCandidates<C>(C);

/// 重み付き候補を [`WeightedChoice`] で使えるように包む。
pub fn on_weighted<Candidates, Item>(candidates: Candidates) -> WeightedCandidates<Candidates>
where
    Candidates: AsRef<[(Item, u64)]>,
{
    WeightedCandidates(candidates)
}

/// 0 でない整数の重みに比例して候補を選択する。
///
/// 入力が空、または重みがすべて 0 の場合は、乱数状態を進めずに
/// 候補の型に対応する空の値を返す。
#[derive(Clone, Copy, Debug, Default)]
pub struct WeightedChoice;

impl<Candidates, Item, R> Selector<WeightedCandidates<Candidates>, Item, R> for WeightedChoice
where
    Candidates: AsRef<[(Item, u64)]>,
    Item: Clone + EmptyValue,
    R: WideRandomSource,
{
    type Output = <Item as EmptyValue>::Output;

    fn select(
        &self,
        candidates: &WeightedCandidates<Candidates>,
        state: &R::State,
    ) -> (Self::Output, R::State) {
        let candidates = candidates.0.as_ref();
        let total_weight = candidates
            .iter()
            .map(|(_, weight)| u128::from(*weight))
            .sum::<u128>();
        let Some(upper) = NonZeroU128::new(total_weight) else {
            return (Item::empty(), state.clone());
        };

        let (mut draw, next_state) = below_u128::<R>(state, upper);
        for (item, weight) in candidates {
            let weight = u128::from(*weight);
            if draw < weight {
                return (item.clone().into_output(), next_state);
            }
            draw -= weight;
        }

        unreachable!("draw is below the sum of candidate weights")
    }
}

pub(crate) fn below_u128<R: WideRandomSource>(
    state: &R::State,
    upper: NonZeroU128,
) -> (u128, R::State) {
    let bound = upper.get();
    let threshold = bound.wrapping_neg() % bound;
    let mut current = state.clone();

    loop {
        let (value, next) = R::next_u128(&current);
        current = next;

        if value >= threshold {
            return (value % bound, current);
        }
    }
}
