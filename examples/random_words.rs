#[path = "random_words/core_state.rs"]
mod core_state;
#[path = "random_words/custom_selection.rs"]
mod custom_selection;
#[path = "random_words/evaluation.rs"]
mod evaluation;
#[path = "random_words/markov_models.rs"]
mod markov_models;
#[path = "random_words/phonotactics.rs"]
mod phonotactics;
#[path = "random_words/uniform.rs"]
mod uniform;
#[path = "random_words/weighted.rs"]
mod weighted;

fn main() {
    core_state::run();
    custom_selection::run();
    evaluation::run();
    markov_models::run();
    phonotactics::run();
    uniform::run();
    weighted::run();
}

#[cfg(test)]
mod tests {
    #[test]
    fn example_runs() {
        super::main();
    }
}
