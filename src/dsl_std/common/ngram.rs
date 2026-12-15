use std::collections::HashMap;
use std::hash::Hash;
use std::num::NonZeroUsize;

use crate::dsl::ir::{Atom, MorphismFactor, fn_};

/// 呼び出し側が指定したN-gramの得点。
pub struct NgramModel<T> {
    order: NonZeroUsize,
    scores: HashMap<Vec<T>, f64>,
    unknown: f64,
    prefix: Vec<T>,
    suffix: Vec<T>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NgramError {
    ZeroOrder,
    WrongGramLength,
    NonFiniteScore,
    ScoreOverflow,
}

impl<T: Eq + Hash> NgramModel<T> {
    /// N、得点表、未知の組の得点、前後の境界トークンを指定する。
    ///
    /// 得点は有限の `f64` でなければならない。
    pub fn new(
        order: usize,
        scores: HashMap<Vec<T>, f64>,
        unknown: f64,
        prefix: Vec<T>,
        suffix: Vec<T>,
    ) -> Result<Self, NgramError> {
        let order = NonZeroUsize::new(order).ok_or(NgramError::ZeroOrder)?;
        if scores.keys().any(|gram| gram.len() != order.get()) {
            return Err(NgramError::WrongGramLength);
        }
        if !unknown.is_finite() || scores.values().any(|score| !score.is_finite()) {
            return Err(NgramError::NonFiniteScore);
        }
        Ok(Self {
            order,
            scores,
            unknown,
            prefix,
            suffix,
        })
    }

    /// 連続するN個の得点を合計する。N個未満の場合は0を返す。
    /// 加算結果が有限でない場合はエラーを返す。
    pub fn score(&self, tokens: &[T]) -> Result<f64, NgramError>
    where
        T: Clone,
    {
        let all: Vec<_> = self
            .prefix
            .iter()
            .chain(tokens)
            .chain(&self.suffix)
            .cloned()
            .collect();
        all.windows(self.order.get())
            .try_fold(0.0_f64, |sum, gram| {
                let next = sum + self.scores.get(gram).unwrap_or(&self.unknown);
                if next.is_finite() {
                    Ok(next)
                } else {
                    Err(NgramError::ScoreOverflow)
                }
            })
    }

    /// 候補を保持したまま得点を付けるIRの射。
    #[allow(clippy::type_complexity)]
    pub fn into_scorer(
        self,
    ) -> impl MorphismFactor<
        InputObject = Atom<Vec<T>>,
        OutputObject = Atom<(Vec<T>, Result<f64, NgramError>)>,
        Input = Vec<T>,
        Output = (Vec<T>, Result<f64, NgramError>),
    >
    where
        T: Clone,
    {
        fn_(move |tokens: Vec<T>| {
            let score = self.score(&tokens);
            (tokens, score)
        })
    }
}
