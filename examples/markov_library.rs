#[path = "random_words/markov_models.rs"]
mod markov_models;

fn main() {
    markov_models::run();
}

#[cfg(test)]
mod tests {
    #[test]
    fn example_runs() {
        super::main();
    }
}
