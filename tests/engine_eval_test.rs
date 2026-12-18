use flagsmith_flag_engine::engine::get_evaluation_result;
use flagsmith_flag_engine::engine_eval::{EngineEvaluationContext, EvaluationResult};
use json_comments::StripComments;
use rstest::*;
use serde::Deserialize;
use serde_json::json;
use std::fs;
use std::io::Read;

#[derive(Deserialize)]
struct TestCase {
    context: EngineEvaluationContext,
    result: EvaluationResult,
}

#[rstest]
#[case::empty_key_outside_rollout("user", "", "env_user", false, "treatment")]
#[case::empty_key_inside_rollout("other", "", "env_other", true, "control")]
#[case::explicit_key_takes_precedence("user", "explicit", "explicit", true, "control")]
fn test_rollouts_use_the_identity_key(
    #[case] identifier: &str,
    #[case] key: &str,
    #[case] expected_key: &str,
    #[case] in_rollout: bool,
    #[case] expected_variant: &str,
) {
    // Given
    let context: EngineEvaluationContext = serde_json::from_value(json!({
        "environment": { "key": "env", "name": "Test" },
        "identity": { "identifier": identifier, "key": key },
        "features": {
            "experiment": {
                "name": "experiment", "key": "experiment-key", "enabled": true, "value": "original",
                "variants": [{ "key": "treatment", "value": "updated", "weight": 50 }]
            }
        },
        "segments": {
            "rollout": {
                "key": "rollout", "name": "rollout",
                "rules": [{ "type": "ALL", "conditions": [
                    { "operator": "PERCENTAGE_SPLIT", "property": "", "value": "75" }
                ] }]
            },
            "identity-key": {
                "key": "identity-key", "name": "identity-key",
                "rules": [{ "type": "ALL", "conditions": [
                    { "operator": "EQUAL", "property": "$.identity.key", "value": expected_key },
                    { "operator": "EQUAL", "property": "$.identity['key']", "value": expected_key }
                ] }]
            }
        }
    }))
    .unwrap();

    // When
    let result = get_evaluation_result(&context);

    // Then
    assert_eq!(
        result.flags["experiment"].variant.as_deref(),
        Some(expected_variant)
    );
    assert_eq!(
        result
            .segments
            .iter()
            .any(|segment| segment.name == "rollout"),
        in_rollout
    );
    assert!(result
        .segments
        .iter()
        .any(|segment| segment.name == "identity-key"));
}

#[rstest]
fn test_engine_evaluation() {
    // Get all test files
    let test_dir = "tests/engine_tests/engine-test-data/test_cases";
    let test_files = fs::read_dir(test_dir).expect("Failed to read test directory");

    for entry in test_files {
        let entry = entry.expect("Failed to read directory entry");
        let path = entry.path();

        // Only process JSON and JSONC files
        let extension = path.extension().and_then(|s| s.to_str());
        if extension != Some("json") && extension != Some("jsonc") {
            continue;
        }

        let test_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        // Read the test file
        let test_data =
            fs::read_to_string(&path).expect(&format!("Failed to read test file: {:?}", path));

        // Strip comments if it's a JSONC file
        let json_string = if extension == Some("jsonc") {
            let mut stripped = String::new();
            StripComments::new(test_data.as_bytes())
                .read_to_string(&mut stripped)
                .expect(&format!("Failed to strip comments from: {}", test_name));
            stripped
        } else {
            test_data
        };

        // Deserialize the context and the expected result, keeping segments in context order
        let TestCase {
            context,
            result: expected,
        } = serde_json::from_str(&json_string)
            .unwrap_or_else(|e| panic!("Failed to deserialize {}: {:?}", test_name, e));

        // Get the evaluation result
        let result = get_evaluation_result(&context);

        // Compare results - panic immediately on mismatch
        assert_eq!(
            result.flags, expected.flags,
            "Flags mismatch in {}",
            test_name
        );
        assert_eq!(
            result.segments, expected.segments,
            "Segments mismatch in {}",
            test_name
        );
    }
}
