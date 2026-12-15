use std::num::NonZeroU64;

pub mod arrow;
pub mod selection;
pub mod syntax;

pub use arrow::{bounded_below, bounded_once, random_u64, sample_candidates};
pub use selection::{
    EmptyValue, Selector, UniformChoice, WeightedCandidates, WeightedChoice, on_weighted,
};
pub use syntax::{RandomBuilder, RandomFlow, on_random};

/// 状態遷移が明示された決定的な乱数源。
///
/// 実装は同じ状態に対して同じ乱数値と次の状態を返さなければならない。
/// 棄却法によって剰余の偏りを避けるため、連続する `next_u64` の値は
/// 一様分布に従わなければならない。
pub trait RandomSource {
    type State: Clone;

    fn from_seed(seed: u64) -> Self::State;

    fn next_u64(state: &Self::State) -> (u64, Self::State);

    fn below(state: &Self::State, upper: NonZeroU64) -> (u64, Self::State) {
        let bound = upper.get();
        let threshold = bound.wrapping_neg() % bound;
        let mut current = state.clone();

        loop {
            let (value, next_state) = Self::next_u64(&current);
            current = next_state;

            if value >= threshold {
                return (value % bound, current);
            }
        }
    }
}

/// 広い整数範囲のために、結合された 128 ビットの乱数値を提供する乱数源。
///
/// 実装は一様分布に従う 128 ビットの値列を生成しなければならない。
/// `next_u64` の値を連結する場合、対としての一様性が必要であり、
/// それぞれの値が個別に一様であるだけでは不十分である。
pub trait WideRandomSource: RandomSource {
    fn next_u128(state: &Self::State) -> (u128, Self::State);
}

/// シードから初期化した不透明な状態を明示的に受け渡す ChaCha8 乱数源。
#[derive(Clone, Copy, Debug, Default)]
pub struct ChaCha8;

/// [`ChaCha8`] の不透明な所有状態。
#[derive(Clone)]
pub struct ChaCha8State(rand_chacha::ChaCha8Rng);

impl RandomSource for ChaCha8 {
    type State = ChaCha8State;

    fn from_seed(seed: u64) -> Self::State {
        use rand_core::SeedableRng;

        ChaCha8State(rand_chacha::ChaCha8Rng::seed_from_u64(seed))
    }

    fn next_u64(state: &Self::State) -> (u64, Self::State) {
        use rand_core::Rng;

        let mut next = state.0.clone();
        let value = next.next_u64();
        (value, ChaCha8State(next))
    }
}

impl WideRandomSource for ChaCha8 {
    fn next_u128(state: &Self::State) -> (u128, Self::State) {
        let (high, next) = Self::next_u64(state);
        let (low, next) = Self::next_u64(&next);

        ((u128::from(high) << 64) | u128::from(low), next)
    }
}

#[cfg(test)]
mod tests;
