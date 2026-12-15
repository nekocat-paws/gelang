use conlang_generator::dsl::ir::{SyntaxExecute, fn_};
use conlang_generator::dsl_std::common::ngram::NgramModel;
use conlang_generator::dsl_std::common::ranking::{
    WeightedScoreOverflow, best, by_score, first, ranked_violations, select_best, select_best_with,
    weighted_score,
};

#[test]
fn custom_ir_comparison_keeps_all_ties_in_input_order() {
    let compare = fn_(|(left, right): (&str, &str)| (left, right, left.len().cmp(&right.len())));
    let rank = best(compare);
    assert_eq!(
        rank.ev(vec!["a", "cat", "dog", "ox"]),
        Ok(vec!["cat", "dog"])
    );
    assert_eq!(rank.ev(Vec::new()), Ok(Vec::new()));
    assert_eq!(first::<&str>().ev(vec!["cat", "dog"]), "cat");
    assert_eq!(first::<&str>().ev(Vec::new()), "");
    let last = fn_(|items: Vec<&str>| items.into_iter().last());
    assert_eq!(last.ev(rank.ev(vec!["cat", "dog"]).unwrap()), Some("dog"));
    let compare = fn_(|(left, right): (&str, &str)| (left, right, left.len().cmp(&right.len())));
    assert_eq!(select_best(compare).ev(vec!["cat", "dog"]), Ok("cat"));
    assert_eq!(select_best(compare).ev(Vec::new()), Ok(""));
    assert_eq!(
        select_best_with(compare, last).ev(vec!["cat", "dog"]),
        Ok(Some("dog"))
    );
}

#[test]
fn supplied_ngram_scores_can_be_ranked_with_a_custom_ir_comparison() {
    let model = NgramModel::new(
        1,
        std::collections::HashMap::from([(vec!['a'], 0.5), (vec!['b'], 1.0)]),
        -1.0,
        vec![],
        vec![],
    )
    .unwrap();
    let score = model.into_scorer();
    let scored: Vec<_> = ["aa", "b", "c"]
        .into_iter()
        .map(|word| {
            let (_, result) = score.ev(word.chars().collect());
            (word, result.unwrap())
        })
        .collect();
    let compare = fn_(|(left, right): ((&str, f64), (&str, f64))| {
        let ordering = left.1.total_cmp(&right.1);
        (left, right, ordering)
    });
    assert_eq!(best(compare).ev(scored), Ok(vec![("aa", 1.0), ("b", 1.0)]));
}

#[test]
fn ranked_violations_use_strict_lexicographic_priority() {
    let rank = best(ranked_violations::<2>());
    assert_eq!(
        rank.ev(vec![[1, 0], [0, 9], [0, 2], [0, 2]]),
        Ok(vec![[0, 2], [0, 2]])
    );
}

#[test]
fn weighted_scores_choose_the_highest_and_report_overflow() {
    let score = weighted_score([2, -3]);
    let candidates = vec![
        score.ev([3, 1]).unwrap(),
        score.ev([4, 2]).unwrap(),
        score.ev([3, 1]).unwrap(),
    ];
    assert_eq!(
        best(by_score()).ev(candidates),
        Ok(vec![([3, 1], 3), ([3, 1], 3)])
    );

    let overflow = weighted_score([i64::MIN; 3]);
    assert_eq!(overflow.ev([i64::MIN; 3]), Err(WeightedScoreOverflow));
}
