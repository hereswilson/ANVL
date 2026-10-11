//! B10 actual graph-observation bridge; no new theorem or production semantics.
#![forbid(unsafe_code)]
#[path = "../../crates/anvl-ssa/tests/m1f_adapter.rs"]
mod adapter;
use serde_json::{Value, json};

const IDS: [&str; 3] = [
    "F03-inout-success",
    "F04-inout-panic",
    "X07-resource-abort-committed-entry-inout",
];
fn program(id: &str) -> Value {
    let corpus: Value = serde_json::from_str(include_str!(
        "../independent-semantics-001/production-corpus.json"
    ))
    .unwrap();
    corpus["fixed"]
        .as_array()
        .unwrap()
        .iter()
        .chain(corpus["holdouts"].as_array().unwrap())
        .find(|row| row["program"]["id"] == id)
        .unwrap()["program"]
        .clone()
}
fn expected(id: &str) -> Value {
    let signed = json!({"kind":"signed","width":"i8","value":9});
    let (outcome, allocation) = match id {
        "F03-inout-success" => (json!({"return":signed}), json!([])),
        "F04-inout-panic" => (
            json!({"panic":{"definition":"helper","node_ordinal":2,"payload":"Explicit:boom"}}),
            json!([]),
        ),
        "X07-resource-abort-committed-entry-inout" => (
            json!({"resource_abort":"OutOfMemory"}),
            json!([{"ordinal":0,"operation":"box","fallible":false,"logical_extent":1,"response":"failure"}]),
        ),
        _ => panic!("unknown frozen case"),
    };
    json!({"schema":"anvl-m1f-observation/1","id":id,"status":"complete","outcome":outcome,
        "limit":null,"invalid":null,"host_events":[],"allocation_events":allocation,"inout_outputs":[signed]})
}
fn accepts(id: &str, observation: &Value) -> bool {
    if cfg!(weak_acceptance) {
        return weak_projection(observation);
    }
    observation == &expected(id)
}
fn weak_projection(observation: &Value) -> bool {
    observation["status"] == "complete"
        && observation["inout_outputs"]
            .as_array()
            .is_some_and(|v| v.len() == 1)
}
fn main() {
    for id in IDS {
        let observations = adapter::run_case(&program(id)).unwrap();
        for (engine, observation) in [("source", observations.source), ("ssa", observations.ssa)] {
            assert!(accepts(id, &observation), "literal outcome {id}/{engine}");
            let mut wrong = observation.clone();
            wrong["inout_outputs"][0]["value"] = json!(4);
            assert!(weak_projection(&wrong));
            assert!(!accepts(id, &wrong), "wrong value {id}/{engine}");
            println!(
                "{}",
                json!({"id":id,"engine":engine,"observation":observation,"wrong_value_weak_accepts":true,"wrong_value_exact_accepts":false})
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_observations_match_literal_program_meaning() {
        main();
    }
    #[test]
    fn extra_missing_or_misbound_observations_reject() {
        for id in IDS {
            for kind in ["missing", "id", "event"] {
                let mut wrong = expected(id);
                match kind {
                    "missing" => wrong["inout_outputs"] = json!([]),
                    "id" => wrong["id"] = json!("stale"),
                    _ => wrong["host_events"] = json!([{"ordinal":0}]),
                }
                assert!(!accepts(id, &wrong), "{id}/{kind}");
            }
        }
    }
    #[test]
    fn malformed_input_is_setup_failure_not_mutation_detection() {
        let mut bad = program(IDS[0]);
        bad["schema"] = json!("unknown");
        assert_eq!(
            adapter::run_case(&bad).err().as_deref(),
            Some("unknown M1F program schema")
        );
    }
}
