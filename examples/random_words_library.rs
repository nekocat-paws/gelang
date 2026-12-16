#[path = "random_words/core_state.rs"]
mod core_state;
#[path = "random_words/custom_selection.rs"]
mod custom_selection;
#[path = "random_words/evaluation.rs"]
mod evaluation;
#[path = "random_words/phonotactics.rs"]
mod phonotactics;

fn main() {
    core_state::run();
    custom_selection::run();
    evaluation::run();
    phonotactics::run();
}

#[cfg(test)]
mod tests {
    #[test]
    fn example_runs() {
        super::main();
    }
}
