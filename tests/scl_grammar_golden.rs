//! Golden tests for the owner-approved local `scl_subset_v1` grammar.
//! These tests specify parser behavior only; they do not assert Siemens
//! semantic validation or TIA compilation.

use serde::Deserialize;
use serde_json::json;

use opentia_mcp::engine::Engine;

#[derive(Debug, Deserialize)]
struct GoldenCase {
    id: String,
    source: String,
    status: String,
    syntax_valid: bool,
    complete: bool,
    required_diagnostic_codes: Vec<String>,
}

#[test]
fn approved_scl_subset_v1_golden_vectors() {
    let cases: Vec<GoldenCase> =
        serde_json::from_str(include_str!("vectors/scl_subset_v1/golden.json"))
            .expect("golden JSON must parse");
    assert!(!cases.is_empty());

    let engine = Engine::new();
    for case in cases {
        let args = json!({
            "source": case.source,
            "profile": "scl_subset_v1"
        });
        let result = engine.run("validate_scl", Some(&args));
        assert!(!result.is_error, "{}: tool error: {}", case.id, result.json);
        assert_eq!(
            result.json["status"], case.status,
            "{}: wrong status",
            case.id
        );
        assert_eq!(
            result.json["syntax_valid"], case.syntax_valid,
            "{}: wrong syntax_valid",
            case.id
        );
        assert_eq!(
            result.json["coverage"]["complete"], case.complete,
            "{}: wrong coverage.complete",
            case.id
        );
        let codes: Vec<&str> = result.json["diagnostics"]
            .as_array()
            .expect("diagnostics array")
            .iter()
            .filter_map(|d| d["code"].as_str())
            .collect();
        for expected in &case.required_diagnostic_codes {
            assert!(
                codes.contains(&expected.as_str()),
                "{}: missing diagnostic {}; got {:?}",
                case.id,
                expected,
                codes
            );
        }
    }
}
