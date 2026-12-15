use std::num::NonZeroU64;

use conlang_generator::dsl_std::common::{ChaCha8, RandomSource, Selector, on_random};

struct FirstBiased;

impl<'a, R: RandomSource> Selector<[&'a str; 2], &'a str, R> for FirstBiased {
    type Output = &'a str;

    fn select(&self, candidates: &[&'a str; 2], state: &R::State) -> (Self::Output, R::State) {
        let (draw, next) = R::below(state, NonZeroU64::new(4).expect("nonzero"));
        let index = usize::from(draw == 3);
        (candidates[index], next)
    }
}

pub fn run() {
    let word = on_random::<ChaCha8>()
        .seed(42)
        .sample(["p", "t"], FirstBiased)
        .choose_next(["a", "i"])
        .join_next();
    println!("custom selection: {}", word.ev(()).0);
}
