use conlang_generator::dsl::ir::{SyntaxExecute, fn_};
use conlang_generator::dsl_std::common::{ChaCha8, ChaCha8State, RandomSource};
use conlang_generator::dsl_std::domain::markov::{MarkovModel, Transition, generate};

pub fn run() {
    let edges = MarkovModel::<u8, char>::new(
        vec![0, 1, 2],
        0,
        vec![2],
        vec![
            Transition {
                from: 0,
                to: 1,
                emission: None,
                weight: 1,
            },
            Transition {
                from: 1,
                to: 2,
                emission: None,
                weight: 1,
            },
        ],
    )
    .expect("valid edge list");
    let tables = MarkovModel::from_tables(
        vec![0, 1, 2],
        0,
        vec![2],
        vec![(0, vec![(1, None, 1)]), (1, vec![(2, None, 1)])],
    )
    .expect("valid tables");
    let relation =
        MarkovModel::<u8, char>::from_edges(vec![0, 1, 2], 0, vec![2], vec![(0, 1), (1, 2)])
            .expect("valid state relation");
    let matrix = MarkovModel::<u8, char>::from_matrix(
        vec![0, 1, 2],
        0,
        vec![2],
        vec![vec![0, 1, 0], vec![0, 0, 1], vec![0, 0, 0]],
    )
    .expect("valid matrix");

    for model in [&edges, &tables, &relation, &matrix] {
        let word = generate(model.accepting().to_vec(), model.transition::<ChaCha8>())
            .ev((2, *model.initial(), ChaCha8::from_seed(42)))
            .0
            .expect("accepting state reached");
        assert!(word.is_empty());
    }

    let transition = fn_(|(state, rng): (u8, ChaCha8State)| {
        let next = match state {
            0 => Some((1, None::<char>)),
            1 => Some((2, None)),
            _ => None,
        };
        (next, rng)
    });
    let word = generate(vec![2], transition)
        .ev((2, 0, ChaCha8::from_seed(42)))
        .0
        .expect("IR transition reaches acceptance");
    println!("Markov inputs: {} emitted symbols", word.len());
}
