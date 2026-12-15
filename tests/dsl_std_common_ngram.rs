use std::collections::HashMap;

use conlang_generator::dsl::ir::SyntaxExecute;
use conlang_generator::dsl_std::common::ngram::{NgramError, NgramModel};

#[test]
fn supplied_model_scores_boundaries_and_unknown_grams() {
    let scores = HashMap::from([(vec!['^', 'p'], 3.5), (vec!['a', '$'], 5.0)]);
    let model = NgramModel::new(2, scores, -2.0, vec!['^'], vec!['$']).unwrap();
    let scorer = model.into_scorer();

    assert_eq!(scorer.ev(vec!['p', 'a']), (vec!['p', 'a'], Ok(6.5)));
    assert_eq!(scorer.ev(vec![]), (vec![], Ok(-2.0)));
}

#[test]
fn invalid_models_and_overflow_are_reported() {
    assert!(matches!(
        NgramModel::<char>::new(0, HashMap::new(), 0.0, vec![], vec![]),
        Err(NgramError::ZeroOrder)
    ));
    assert!(matches!(
        NgramModel::new(2, HashMap::from([(vec!['a'], 1.0)]), 0.0, vec![], vec![]),
        Err(NgramError::WrongGramLength)
    ));
    assert!(matches!(
        NgramModel::<char>::new(1, HashMap::new(), f64::NAN, vec![], vec![]),
        Err(NgramError::NonFiniteScore)
    ));
    let model = NgramModel::new(1, HashMap::new(), f64::MAX, vec![], vec![]).unwrap();
    assert_eq!(model.score(&['a', 'b']), Err(NgramError::ScoreOverflow));
    assert_eq!(model.score(&[]), Ok(0.0));
}
