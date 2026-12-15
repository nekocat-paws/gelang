use conlang_generator::dsl_std::common::{ChaCha8, WeightedChoice, on_random, on_weighted};

pub fn run() {
    let generation = on_random::<ChaCha8>()
        .seed(42)
        .sample(on_weighted([('p', 5), ('t', 4), ('k', 3)]), WeightedChoice)
        .choose_next(['a', 'i', 'u'])
        .join_next();

    let (word, _next_state) = generation.ev(());
    println!("weighted onset: {word}");
}
