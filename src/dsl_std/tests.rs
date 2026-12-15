use conlang_generator::dsl::ir::*;
use conlang_generator::dsl_std::common::*;

fn assert_reproducible<T: PartialEq + std::fmt::Debug>(run: impl Fn() -> T) {
    assert_eq!(run(), run());
}

#[test]
fn random_generation_from_transition_data_is_reproducible() {
    assert_reproducible(|| {
        let transitions = on_data().from([
            ("start", "onset"),
            ("start", "nucleus"),
            ("onset", "nucleus"),
            ("nucleus", "coda"),
            ("nucleus", "end"),
            ("coda", "end"),
        ]);

        on_value()
            .value("start")
            .repeat(transitions)
            .until("end")
            .generate(100)
            .seed::<ChaCha8>(42)
            .collect()
            .ev(())
    });
}

#[test]
fn random_generation_from_transition_map_is_reproducible() {
    assert_reproducible(|| {
        let transitions = on_map().from([
            ("start", ["onset", "nucleus"]),
            ("onset", ["nucleus"]),
            ("nucleus", ["coda", "end"]),
            ("coda", ["end"]),
        ]);

        on_value()
            .value("start")
            .repeat(transitions)
            .until("end")
            .generate(100)
            .seed::<ChaCha8>(42)
            .collect()
            .ev(())
    });
}

#[test]
fn random_generation_from_structure_is_reproducible() {
    assert_reproducible(|| {
        let states = on_data().from(["start", "onset", "nucleus", "coda", "end"]);

        let transitions = on_relation().from([
            ("start", "onset"),
            ("start", "nucleus"),
            ("onset", "nucleus"),
            ("nucleus", "coda"),
            ("nucleus", "end"),
            ("coda", "end"),
        ]);

        on_structure()
            .elements(states)
            .relation(transitions)
            .initial("start")
            .accepting(["end"])
            .generate(100)
            .seed::<ChaCha8>(42)
            .collect()
            .ev(())
    });
}

#[test]
fn random_generation_from_transition_function_is_reproducible() {
    assert_reproducible(|| {
        let next = fn_(|state: &str| match state {
            "start" => vec!["onset", "nucleus"],
            "onset" => vec!["nucleus"],
            "nucleus" => vec!["coda", "end"],
            "coda" => vec!["end"],
            _ => vec![],
        });

        on_value()
            .value("start")
            .repeat(next)
            .until("end")
            .generate(100)
            .seed::<ChaCha8>(42)
            .collect()
            .ev(())
    });
}

#[test]
fn weighted_random_generation_is_reproducible() {
    assert_reproducible(|| {
        let transitions = on_map().from([
            ("start", [("onset", 0.7), ("nucleus", 0.3)]),
            ("onset", [("nucleus", 1.0)]),
            ("nucleus", [("coda", 0.6), ("end", 0.4)]),
            ("coda", [("end", 1.0)]),
        ]);

        on_value()
            .value("start")
            .repeat(transitions)
            .select(WeightedIndex)
            .until("end")
            .generate(100)
            .seed::<ChaCha8>(42)
            .collect()
            .ev(())
    });
}

#[test]
fn random_generation_from_adjacency_matrix_is_reproducible() {
    assert_reproducible(|| {
        let adjacency = on_matrix().from([
            [0, 1, 1, 0, 0],
            [0, 0, 1, 0, 0],
            [0, 0, 0, 1, 1],
            [0, 0, 0, 0, 1],
            [0, 0, 0, 0, 0],
        ]);

        let states = on_data().from(["start", "onset", "nucleus", "coda", "end"]);

        on_graph()
            .vertices(states)
            .adjacency(adjacency)
            .initial("start")
            .accepting(["end"])
            .generate(100)
            .seed::<ChaCha8>(42)
            .collect()
            .ev(())
    });
}

#[test]
fn random_generation_from_composed_relations_is_reproducible() {
    assert_reproducible(|| {
        let start_transitions = on_relation().from([("start", "onset"), ("start", "nucleus")]);

        let middle_transitions = on_relation().from([("onset", "nucleus"), ("nucleus", "coda")]);

        let end_transitions = on_relation().from([("nucleus", "end"), ("coda", "end")]);

        let transitions = on_relation()
            .combine(start_transitions)
            .combine(middle_transitions)
            .combine(end_transitions);

        on_value()
            .value("start")
            .repeat(transitions)
            .until("end")
            .generate(100)
            .seed::<ChaCha8>(42)
            .collect()
            .ev(())
    });
}
