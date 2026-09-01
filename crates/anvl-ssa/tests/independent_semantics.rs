#![forbid(unsafe_code)]

mod m1f_adapter;

use m1f_adapter::run_case;
use serde_json::Value;

#[test]
fn source_and_ssa_match_the_independent_smoke_observations() {
    let fixture: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../experiments/independent-semantics-001/adapter-smoke.json"
    )))
    .expect("fixed M1F adapter fixture");
    for row in fixture["cases"].as_array().expect("fixed case array") {
        let expected = &row["expected"];
        let id = row["program"]["id"].as_str().expect("fixed case id");
        let observations = run_case(&row["program"])
            .unwrap_or_else(|error| panic!("valid fixed M1F program {id}: {error}"));
        assert_eq!(&observations.source, expected);
        assert_eq!(&observations.ssa, expected);
    }
}
