use std::collections::HashMap;

use conlang_generator::dsl::ir::{
    Atom, CoproductObject, SyntaxCompose, SyntaxExecute, TensorObject, copair, factor, fn_,
    fn_object, id, linj, ptens, raw_vtens, rinj, tens,
};
use conlang_generator::dsl_std::common::collection::{
    IterationError, TryMapError, filter, try_map,
};
use conlang_generator::dsl_std::common::constraint::regex_ban;
use conlang_generator::dsl_std::common::ngram::{NgramError, NgramModel};
use conlang_generator::dsl_std::common::ranking::{
    best, by_score, ranked_violations, weighted_score,
};

#[derive(Debug)]
enum EvaluationError {
    Iteration(IterationError),
    Ngram(NgramError),
}

impl std::fmt::Display for EvaluationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Iteration(error) => write!(formatter, "iteration failed: {error:?}"),
            Self::Ngram(error) => write!(formatter, "N-gram scoring failed: {error:?}"),
        }
    }
}

type Scored = (String, f64);

fn evaluate(candidates: Vec<String>) -> Result<Vec<Scored>, EvaluationError> {
    let banned = filter(regex_ban::<String>("[ŋ][p-t]").expect("valid regex"));
    let scorer = NgramModel::new(
        2,
        HashMap::from([(vec!['^', 'p'], 1.0), (vec!['a', '$'], 0.5)]),
        -1.0,
        vec!['^'],
        vec!['$'],
    )
    .expect("valid model")
    .into_scorer();

    let tokenize =
        fn_object::<Atom<String>, TensorObject<Atom<Vec<char>>, Atom<String>>, _>(|word| {
            let tokens = word.chars().collect();
            raw_vtens!(tokens, word)
        });
    let keep_word = fn_object::<
        TensorObject<Atom<(Vec<char>, Result<f64, NgramError>)>, Atom<String>>,
        Atom<Result<Scored, NgramError>>,
        _,
    >(|ptens!((_, score), word)| score.map(|value| (word, value)));
    let score_one = tokenize
        .then(tens(factor(scorer), id::<String>()))
        .then(keep_word);
    let flatten = fn_(|result: Result<Vec<Scored>, TryMapError<NgramError>>| {
        result.map_err(|error| match error {
            TryMapError::Iteration(error) => EvaluationError::Iteration(error),
            TryMapError::Mapping(error) => EvaluationError::Ngram(error),
        })
    });
    let scored_branch = fn_object::<
        Atom<Result<Vec<Scored>, EvaluationError>>,
        CoproductObject<Atom<Vec<Scored>>, Atom<EvaluationError>>,
        _,
    >(|result| match result {
        Ok(values) => linj(values),
        Err(error) => rinj(error),
    });
    let compare = fn_(|(left, right): (Scored, Scored)| {
        let ordering = left.1.total_cmp(&right.1);
        (left, right, ordering)
    });
    let rank = best(compare).then(fn_(|result: Result<Vec<Scored>, IterationError>| {
        result.map_err(EvaluationError::Iteration)
    }));
    let score_and_rank = try_map(score_one)
        .then(flatten)
        .then(scored_branch)
        .then(copair(rank, fn_(Err)));
    let filtered_branch = fn_object::<
        Atom<Result<Vec<String>, IterationError>>,
        CoproductObject<Atom<Vec<String>>, Atom<EvaluationError>>,
        _,
    >(|result| match result {
        Ok(values) => linj(values),
        Err(error) => rinj(EvaluationError::Iteration(error)),
    });
    banned
        .then(filtered_branch)
        .then(copair(score_and_rank, fn_(Err)))
        .ev(candidates)
}

pub fn run() {
    let winners =
        evaluate(vec!["pata".into(), "aŋp".into(), "kana".into()]).expect("evaluation completes");
    println!("N-gram winners: {winners:?}");

    let ot = best(ranked_violations::<2>())
        .ev(vec![[1, 0], [0, 9], [0, 2]])
        .expect("ranking completes");
    let score = weighted_score([2, -3]);
    let weighted = best(by_score())
        .ev(vec![score.ev([3, 1]).unwrap(), score.ev([4, 2]).unwrap()])
        .expect("ranking completes");
    println!("OT: {ot:?}; weighted: {weighted:?}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn filters_scores_and_selects_through_ir() {
        let result = super::evaluate(vec!["pata".into(), "aŋp".into(), "kana".into()]).unwrap();
        assert_eq!(result, vec![("pata".into(), -1.5)]);
        assert!(super::evaluate(vec!["aŋp".into()]).unwrap().is_empty());
    }
}
