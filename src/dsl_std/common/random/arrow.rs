use std::num::NonZeroU64;

use crate::dsl::ir::{
    Atom, CoproductObject, Eval, FunctionPrimitive, MorphismFactor, SyntaxCompose, TensorObject,
    bounded_iterate, copair, fn_, fn_object, id, linj, ptens, raw_vtens, rinj, tens,
};

use super::{RandomSource, Selector};

/// 明示された乱数状態を一度進める IR の基本射。
pub fn random_u64<R: RandomSource>() -> FunctionPrimitive<R::State, (u64, R::State)> {
    fn_(|state: R::State| R::next_u64(&state))
}

/// 実行時に与えた候補に選択方針を適用し、乱数状態を引き継ぐ。
#[allow(clippy::type_complexity)]
pub fn sample_candidates<R, Candidates, Item, Strategy>(
    strategy: Strategy,
) -> impl MorphismFactor<
    InputObject = Atom<(Candidates, R::State)>,
    OutputObject = Atom<(Strategy::Output, R::State)>,
    Input = (Candidates, R::State),
    Output = (Strategy::Output, R::State),
>
where
    R: RandomSource,
    Strategy: Selector<Candidates, Item, R>,
{
    fn_(move |(candidates, state): (Candidates, R::State)| strategy.select(&candidates, &state))
}

// shallow の型を指定せず、テンソル合成に必要な具体的な IR の型を保つ。
macro_rules! bounded_once_ir {
    ($upper:expr) => {{
        let bound = $upper.get();
        let threshold = bound.wrapping_neg() % bound;
        let classify = $crate::dsl::ir::fn_object::<
            $crate::dsl::ir::Atom<u64>,
            $crate::dsl::ir::CoproductObject<$crate::dsl::ir::Atom<()>, $crate::dsl::ir::Atom<u64>>,
            _,
        >(move |draw| {
            if draw >= threshold {
                $crate::dsl::ir::rinj(draw)
            } else {
                $crate::dsl::ir::linj(())
            }
        });
        let rejected = $crate::dsl::ir::fn_(|()| None::<u64>);
        let accepted = $crate::dsl::ir::fn_(move |draw| Some(draw % bound));
        $crate::dsl::ir::pipe(classify, $crate::dsl::ir::copair(rejected, accepted))
    }};
}

pub(super) use bounded_once_ir;

/// 乱数値を範囲内に写すか、再抽選が必要な場合は棄却する。
///
/// 乱数値が一様分布に従う場合、採用された値に偏りはない。
/// `None` を抽選結果として扱ってはならない。
pub fn bounded_once(upper: NonZeroU64) -> impl Eval<Input = u64, Output = Option<u64>> {
    bounded_once_ir!(upper)
}

/// 棄却抽選を入力の回数まで試みる。上限到達時も乱数状態を返す。
#[allow(clippy::type_complexity)]
pub fn bounded_below<R: RandomSource>(
    upper: NonZeroU64,
) -> impl MorphismFactor<
    InputObject = Atom<(usize, R::State)>,
    OutputObject = Atom<Result<(u64, R::State), R::State>>,
    Input = (usize, R::State),
    Output = Result<(u64, R::State), R::State>,
> {
    let input = fn_object::<Atom<(usize, R::State)>, TensorObject<Atom<usize>, Atom<R::State>>, _>(
        |(limit, state)| raw_vtens!(limit, state),
    );
    let split = fn_object::<Atom<(u64, R::State)>, TensorObject<Atom<u64>, Atom<R::State>>, _>(
        |(value, state)| raw_vtens!(value, state),
    );
    let classify = fn_object::<
        TensorObject<Atom<Option<u64>>, Atom<R::State>>,
        CoproductObject<Atom<R::State>, Atom<(u64, R::State)>>,
        _,
    >(|ptens!(value, state)| match value {
        Some(value) => rinj((value, state)),
        None => linj(state),
    });
    let step = random_u64::<R>()
        .then(split)
        .then(tens(bounded_once_ir!(upper), id::<R::State>()))
        .then(classify);
    let result = copair(fn_(Err), fn_(Ok));
    input.then(bounded_iterate(step)).then(result)
}
