use std::cell::Cell;

use conlang_generator::dsl::ir::{SyntaxExecute, fn_};
use conlang_generator::dsl_std::common::collection::{TryMapError, filter_map, try_map};

#[test]
fn filter_map_maps_each_input_once_and_keeps_some_values_in_order() {
    let calls = Cell::new(0);
    let positive_even = fn_(|value: i32| {
        calls.set(calls.get() + 1);
        (value > 0 && value % 2 == 0).then_some(value * 10)
    });

    assert_eq!(
        filter_map(positive_even).ev(vec![-2, 1, 2, 4]),
        Ok(vec![20, 40])
    );
    assert_eq!(calls.get(), 4);
}

#[test]
fn try_map_stops_at_the_first_mapping_error() {
    let calls = Cell::new(0);
    let double = fn_(|value: u8| {
        calls.set(calls.get() + 1);
        if value == 2 {
            Err("invalid value")
        } else {
            Ok(value * 2)
        }
    });

    assert_eq!(
        try_map(double).ev(vec![1, 2, 3]),
        Err(TryMapError::Mapping("invalid value"))
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn try_map_collects_successful_mappings() {
    let double = fn_(|value: u8| Ok::<_, ()>(value * 2));

    assert_eq!(try_map(double).ev(vec![1, 2, 3]), Ok(vec![2, 4, 6]));
    assert_eq!(
        try_map(fn_(|_: u8| Ok::<_, ()>(0))).ev(Vec::new()),
        Ok(vec![])
    );
}
