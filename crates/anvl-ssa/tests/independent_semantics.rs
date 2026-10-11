#![forbid(unsafe_code)]

mod m1f_adapter;

use m1f_adapter::{detects_u24, run_case};
use serde_json::Value;

#[test]
fn source_and_ssa_match_the_independent_smoke_observations() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../experiments/independent-semantics-001/adapter-smoke.json"
    )))
    .expect("fixed M1F adapter fixture");
    assert_eq!(fixture["cases"].as_array().unwrap().len(), 9);
    for row in fixture["cases"].as_array().expect("fixed case array") {
        let expected = &row["expected"];
        let id = row["program"]["id"].as_str().expect("fixed case id");
        let observations = run_case(&row["program"])
            .unwrap_or_else(|error| panic!("valid fixed M1F program {id}: {error}"));
        assert_eq!(&observations.source, expected);
        assert_eq!(&observations.ssa, expected);
    }
}

#[test]
fn source_and_ssa_match_the_frozen_production_corpus() {
    let corpus: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../experiments/independent-semantics-001/production-corpus.json"
    )))
    .expect("frozen M1F production corpus");
    for (group, minimum) in [("fixed", 48), ("holdouts", 8), ("generated", 256)] {
        assert!(
            corpus[group].as_array().unwrap().len() >= minimum,
            "{group}"
        );
        for row in corpus[group].as_array().expect("production case array") {
            assert_case(row);
        }
    }
    assert_eq!(corpus["metamorphics"].as_array().unwrap().len(), 8);
    for row in corpus["metamorphics"]
        .as_array()
        .expect("metamorphic case array")
    {
        assert_case(&row["base"]);
        assert_case(&row["variant"]);
        assert_eq!(
            without_id(&row["base"]["expected"]),
            without_id(&row["variant"]["expected"])
        );
    }
}

#[test]
fn source_to_ssa_read_to_take_mutation_is_rejected() {
    let corpus: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../experiments/independent-semantics-001/production-corpus.json"
    )))
    .expect("frozen M1F production corpus");
    let case = corpus["fixed"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["program"]["id"] == "F01-read-call")
        .unwrap();
    assert_case(case);
    assert!(detects_u24(&case["program"]));
    // The detector must not count malformed fixture/setup failures as kills.
    let mut malformed = case["program"].clone();
    malformed["schema"] = Value::from("unknown");
    assert!(!detects_u24(&malformed));
}

fn assert_case(row: &Value) {
    let expected = &row["expected"];
    let id = row["program"]["id"].as_str().expect("production case id");
    let observations = run_case(&row["program"])
        .unwrap_or_else(|error| panic!("valid production M1F program {id}: {error}"));
    assert_eq!(&observations.source, expected, "source case {id}");
    assert_eq!(&observations.ssa, expected, "SSA case {id}");
}

fn without_id(value: &Value) -> Value {
    let mut value = value.clone();
    value
        .as_object_mut()
        .expect("observation object")
        .remove("id");
    value
}
