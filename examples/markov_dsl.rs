use conlang_generator::dsl::ir::SyntaxExecute;
use conlang_generator::dsl_std::common::{ChaCha8, RandomSource};
use conlang_generator::dsl_std::domain::markov::{MarkovBuilder, generate};

fn main() {
    let model = MarkovBuilder::new(["start", "vowel", "end"], "start", ["end"])
        .edge("start", "vowel")
        .transition("vowel", "end", Some('a'), 3)
        .transition("vowel", "end", Some('i'), 1)
        .build()
        .expect("valid Markov model");

    let generation = generate(model.accepting().to_vec(), model.transition::<ChaCha8>());
    let (word, _state) = generation.ev((2, *model.initial(), ChaCha8::from_seed(42)));
    println!("Markov word: {:?}", word.expect("accepting state reached"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn example_runs() {
        super::main();
    }
}
