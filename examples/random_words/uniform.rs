use conlang_generator::dsl_std::common::{ChaCha8, on_random};

pub fn run() {
    let generation = on_random::<ChaCha8>()
        .seed(42)
        .choose(['p', 't', 'k'])
        .choose_next(['a', 'e', 'i'])
        .join_next()
        .choose_next(['n', 'm'])
        .join_next();

    let (word, _next_state) = generation.ev(());
    println!("uniform: {word}");
}
