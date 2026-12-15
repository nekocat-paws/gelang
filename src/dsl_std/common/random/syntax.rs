use std::marker::PhantomData;
use std::num::NonZeroU64;

use crate::dsl::ir::{
    Atom, Eval, MorphismFactor, SyntaxCompose, SyntaxExecute, TensorObject, fn_, fn_object, id,
    ptens, raw_vtens, tens,
};
use crate::dsl_std::core::SyntaxState;

use super::RandomSource;
use super::arrow::{bounded_once_ir, random_u64};
use super::selection::{Selector, UniformChoice};

/// 指定した乱数源の状態を受け渡す処理を開始する。
///
/// ```
/// use conlang_generator::dsl_std::common::{on_random, ChaCha8};
///
/// let draws = on_random::<ChaCha8>().seed(42).draw().draw_next();
/// let ((first, second), _state) = draws.ev(());
/// assert_eq!((first, second), {
///     let ((a, b), _) = draws.ev(());
///     (a, b)
/// });
/// ```
pub fn on_random<R: RandomSource>() -> RandomBuilder<R> {
    RandomBuilder(PhantomData)
}

pub struct RandomBuilder<R>(PhantomData<fn() -> R>);

#[allow(clippy::type_complexity)]
impl<R: RandomSource> RandomBuilder<R> {
    /// 完成した射の入力として既存の状態を受け取る。
    pub fn state(
        self,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Atom<R::State>,
            OutputObject = Atom<R::State>,
            Input = R::State,
            Output = R::State,
        >,
    > {
        RandomFlow {
            arrow: id::<R::State>(),
            random: PhantomData,
        }
    }

    pub fn seed(
        self,
        seed: u64,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Atom<()>,
            OutputObject = Atom<R::State>,
            Input = (),
            Output = R::State,
        >,
    > {
        RandomFlow {
            arrow: fn_(move |()| R::from_seed(seed)),
            random: PhantomData,
        }
    }
}

/// IR の射を構築し、乱数状態を明示的に保持する処理列。
pub struct RandomFlow<R, Arrow> {
    arrow: Arrow,
    random: PhantomData<fn() -> R>,
}

#[allow(clippy::type_complexity)]
impl<R: RandomSource, Arrow: MorphismFactor> RandomFlow<R, Arrow> {
    pub fn ev(&self, input: Arrow::Input) -> Arrow::Output {
        self.arrow.ev(input)
    }

    pub fn into_ir(self) -> Arrow {
        self.arrow
    }

    pub fn draw(
        self,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Arrow::InputObject,
            OutputObject = Atom<(u64, R::State)>,
            Input = Arrow::Input,
            Output = (u64, R::State),
        >,
    >
    where
        Arrow: Eval<Output = R::State> + MorphismFactor<OutputObject = Atom<R::State>>,
    {
        RandomFlow {
            arrow: self.arrow.then(random_u64::<R>()),
            random: PhantomData,
        }
    }

    pub fn draw_next<Value>(
        self,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Arrow::InputObject,
            OutputObject = Atom<((Value, u64), R::State)>,
            Input = Arrow::Input,
            Output = ((Value, u64), R::State),
        >,
    >
    where
        Arrow: Eval<Output = (Value, R::State)>
            + MorphismFactor<OutputObject = Atom<(Value, R::State)>>,
    {
        RandomFlow {
            arrow: self.arrow.then_state(random_u64::<R>()),
            random: PhantomData,
        }
    }

    /// 候補に選択方針を適用し、乱数状態を引き継ぐ。
    pub fn sample<Candidates, Item, Strategy>(
        self,
        candidates: Candidates,
        strategy: Strategy,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Arrow::InputObject,
            OutputObject = Atom<(
                <Strategy as Selector<Candidates, Item, R>>::Output,
                R::State,
            )>,
            Input = Arrow::Input,
            Output = (
                <Strategy as Selector<Candidates, Item, R>>::Output,
                R::State,
            ),
        >,
    >
    where
        Arrow: Eval<Output = R::State> + MorphismFactor<OutputObject = Atom<R::State>>,
        Strategy: Selector<Candidates, Item, R>,
    {
        let sample = fn_(move |state: R::State| strategy.select(&candidates, &state));
        RandomFlow {
            arrow: self.arrow.then(sample),
            random: PhantomData,
        }
    }

    /// 候補を一様に選択し、空の場合は候補の型に対応する空の値を返す。
    pub fn choose<Candidates, Item>(
        self,
        candidates: Candidates,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Arrow::InputObject,
            OutputObject = Atom<(<Item as super::selection::EmptyValue>::Output, R::State)>,
            Input = Arrow::Input,
            Output = (<Item as super::selection::EmptyValue>::Output, R::State),
        >,
    >
    where
        Arrow: Eval<Output = R::State> + MorphismFactor<OutputObject = Atom<R::State>>,
        Item: super::selection::EmptyValue,
        UniformChoice: Selector<Candidates, Item, R, Output = Item::Output>,
    {
        self.sample(candidates, UniformChoice)
    }

    /// 直前の生成値を保持しながら選択方針を適用する。
    pub fn sample_next<Value, Candidates, Item, Strategy>(
        self,
        candidates: Candidates,
        strategy: Strategy,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Arrow::InputObject,
            OutputObject = Atom<(
                (Value, <Strategy as Selector<Candidates, Item, R>>::Output),
                R::State,
            )>,
            Input = Arrow::Input,
            Output = (
                (Value, <Strategy as Selector<Candidates, Item, R>>::Output),
                R::State,
            ),
        >,
    >
    where
        Arrow: Eval<Output = (Value, R::State)>
            + MorphismFactor<OutputObject = Atom<(Value, R::State)>>,
        Strategy: Selector<Candidates, Item, R>,
    {
        let sample = fn_(move |state: R::State| strategy.select(&candidates, &state));

        RandomFlow {
            arrow: self.arrow.then_state(sample),
            random: PhantomData,
        }
    }

    /// 直前の生成値を保持しながら候補を一様に選択する。
    pub fn choose_next<Value, Candidates, Item>(
        self,
        candidates: Candidates,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Arrow::InputObject,
            OutputObject = Atom<(
                (Value, <Item as super::selection::EmptyValue>::Output),
                R::State,
            )>,
            Input = Arrow::Input,
            Output = (
                (Value, <Item as super::selection::EmptyValue>::Output),
                R::State,
            ),
        >,
    >
    where
        Arrow: Eval<Output = (Value, R::State)>
            + MorphismFactor<OutputObject = Atom<(Value, R::State)>>,
        Item: super::selection::EmptyValue,
        UniformChoice: Selector<Candidates, Item, R, Output = Item::Output>,
    {
        self.sample_next(candidates, UniformChoice)
    }

    /// 乱数状態を保持しながら二つの生成文字列を連結する。
    pub fn join_next<Left, Right>(
        self,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Arrow::InputObject,
            OutputObject = Atom<(String, R::State)>,
            Input = Arrow::Input,
            Output = (String, R::State),
        >,
    >
    where
        Arrow: Eval<Output = ((Left, Right), R::State)>
            + MorphismFactor<OutputObject = Atom<((Left, Right), R::State)>>,
        Left: AsRef<str>,
        Right: AsRef<str>,
    {
        let join = fn_(|((left, right), state): ((Left, Right), R::State)| {
            let mut joined = left.as_ref().to_owned();
            joined.push_str(right.as_ref());
            (joined, state)
        });

        RandomFlow {
            arrow: self.arrow.then(join),
            random: PhantomData,
        }
    }

    /// 範囲付きの抽選を一度試み、棄却時も進めた状態を保持する。
    pub fn below_once(
        self,
        upper: NonZeroU64,
    ) -> RandomFlow<
        R,
        impl MorphismFactor<
            InputObject = Arrow::InputObject,
            OutputObject = Atom<(Option<u64>, R::State)>,
            Input = Arrow::Input,
            Output = (Option<u64>, R::State),
        >,
    >
    where
        Arrow: Eval<Output = R::State> + MorphismFactor<OutputObject = Atom<R::State>>,
    {
        let pair = fn_object::<Atom<(u64, R::State)>, TensorObject<Atom<u64>, Atom<R::State>>, _>(
            |(draw, state)| raw_vtens!(draw, state),
        );
        let bound = tens(bounded_once_ir!(upper), id::<R::State>());
        let unpack = fn_object::<
            TensorObject<Atom<Option<u64>>, Atom<R::State>>,
            Atom<(Option<u64>, R::State)>,
            _,
        >(|values| {
            let ptens!(draw, state) = values;
            (draw, state)
        });
        RandomFlow {
            arrow: self
                .arrow
                .then(random_u64::<R>())
                .then(pair)
                .then(bound)
                .then(unpack),
            random: PhantomData,
        }
    }
}
