use conlang_generator::dsl::ir::SyntaxExecute;
use conlang_generator::dsl_std::common::collection::filter;
use conlang_generator::dsl_std::common::constraint::regex_ban;

#[test]
fn regex_ban_preserves_input_and_reports_matches() {
    let constraint = regex_ban::<String>("[ŋ][p-t]").unwrap();
    assert_eq!(constraint.ev(String::from("aŋp")), ("aŋp".into(), false));
    assert_eq!(constraint.ev(String::from("kana")), ("kana".into(), true));
}

#[test]
fn invalid_regex_is_reported() {
    assert!(regex_ban::<String>("[a").is_err());
}

#[test]
fn filtering_composes_with_regex_and_preserves_input_order() {
    let pipeline = filter(regex_ban::<&str>("[ŋ][p-t]").unwrap());
    assert_eq!(
        pipeline.ev(vec!["aŋp", "kana", "taŋs", "pata"]),
        Ok(vec!["kana", "pata"])
    );
    assert_eq!(pipeline.ev(vec!["aŋp", "taŋs"]), Ok(vec![]));
    assert_eq!(pipeline.ev(vec![]), Ok(vec![]));
}
