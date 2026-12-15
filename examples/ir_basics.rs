use conlang_generator::dsl::ir::*;

fn main() {
    type Parts = Tens!(@objects Atom<String>, Atom<String>);

    let normalize = tens(
        fn_(|onset: &str| onset.to_lowercase()),
        fn_(|vowel: &str| vowel.to_lowercase()),
    );
    let combine =
        fn_object::<Parts, Atom<String>, _>(|ptens!(onset, vowel)| format!("{onset}{vowel}"));
    let syllable = normalize.then(&combine);

    let input = vtens!(atom("K"), atom("A"));
    let result = syllable.ev_typed(input).into_inner();
    assert_eq!(result, "ka");
    println!("音節: {result}");

    let parts = vtens!(atom(String::from("k")), atom(String::from("a")));
    ptens!(@typed parts; onset: Atom<String>, vowel: Atom<String>);
    assert_eq!(
        (onset.into_inner(), vowel.into_inner()),
        ("k".into(), "a".into())
    );

    let with_onset = combine.curry::<String>();
    let function = with_onset.ev_typed(atom(String::from("k")));
    let input = vtens!(function, atom(String::from("i")));
    let result = apply::<_, String, String>().ev_typed(input).into_inner();
    assert_eq!(result, "ki");
    println!("カリー化した射: {result}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn example_runs() {
        super::main();
    }
}
