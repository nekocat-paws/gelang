#[path = "random_words/uniform.rs"]
mod uniform;
#[path = "random_words/weighted.rs"]
mod weighted;

fn main() {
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
