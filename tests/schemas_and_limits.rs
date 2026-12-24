// Load the shared helpers - Purpose: Build inputs
mod common;
// Import the helpers - Purpose: Use them by name
use common::*;

// Define a function that checks a document against a schema - Purpose: Shared by the tests
fn schemas_check(schema: &str, document: &serde_json::Value) {
    // Read the schema file - Purpose: The published description
    let text = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas").join(schema)).unwrap();
    // Build the checker - Purpose: From the schema
    let validator = jsonschema::validator_for(&serde_json::from_slice(&text).unwrap()).unwrap();
    // Check the document - Purpose: It must fit
    assert!(validator.is_valid(document), "{schema}: {document}");
}

// Define a test - Purpose: Shipped rule sets and real reports fit their schemas
#[test]
fn schemas_fit_rule_sets_policy_listing_and_reports() {
    // Check every shipped rule set - Purpose: They are the examples users copy
    for name in ["hugging_face_trainer", "pytorch_dictionary", "pytorch_lightning"] {
        // Read the rule set - Purpose: From the source tree
        let text = std::fs::read(format!("{}/rules/{name}.json", env!("CARGO_MANIFEST_DIR"))).unwrap();
        // Check it - Purpose: Against the rule set schema
        schemas_check("rule_set.schema.json", &serde_json::from_slice(&text).unwrap());
    }
    // Check a policy - Purpose: Every field
    schemas_check("run_policy.schema.json", &serde_json::json!({"schema_version":1,"tolerance":0.1,"relative_tolerance":0.0,"resume_command":"x","log":{"step_key":"a","loss_key":"b","line_pattern":"c"},"timeout_seconds":5,"checkpoint_folder":"c","rules_file":"r"}));
    // Check a listing - Purpose: The listing form
    schemas_check("checkpoint_listing.schema.json", &serde_json::json!({"schema_version":1,"files":[{"name":"a","size":1,"keys":["k"]}]}));
    // Make a folder - Purpose: Hold two logs
    let folder = scratch_folder("schemas");
    // Write a reference - Purpose: One step
    std::fs::write(folder.join("a.log"), "step 1 loss 1\n").unwrap();
    // Write a differing log - Purpose: To get findings
    std::fs::write(folder.join("b.log"), "step 1 loss 2\n").unwrap();
    // Compare them - Purpose: Get a real report
    let (_, report, _) = run_program(&folder, &["compare", "--reference_log", "a.log", "--resumed_log", "b.log", "--tolerance", "0"]);
    // Check the report - Purpose: Against the report schema
    schemas_check("report.schema.json", &report);
    // Ask for a missing file - Purpose: Get a real error
    let (_, _, error) = run_program(&folder, &["compare", "--reference_log", "no", "--resumed_log", "no", "--tolerance", "0"]);
    // Check the error - Purpose: Against the error schema
    schemas_check("error_response.schema.json", &serde_json::from_str(&error).unwrap());
}

// Define a test - Purpose: A file cut short by a stop is refused
#[test]
fn limits_truncated_safetensors_is_unreadable() {
    // Make the folder - Purpose: Hold the inputs
    let folder = scratch_folder("truncated");
    // Write a header that promises more data than exists - Purpose: A half saved file
    std::fs::write(folder.join("model.safetensors"), safetensors_bytes(r#"{"w":{"dtype":"F32","shape":[4],"data_offsets":[0,16]}}"#, 3)).unwrap();
    // Write rules - Purpose: Any file
    std::fs::write(folder.join("rules.json"), r#"{"schema_version":1,"name":"x","required_parts":[{"part":"m","any_of":[{"file":"*"}]}]}"#).unwrap();
    // Inspect - Purpose: It must be refused
    assert_eq!(run_program(&folder, &["inspect", "--checkpoint", "model.safetensors", "--rules", "rules.json"]).0, 3);
}

// Define a test - Purpose: A hung command ends at the time limit and a used work folder is refused
#[test]
fn limits_timeout_and_used_work_folder_are_configuration_errors() {
    // Make the folder - Purpose: Hold the policy
    let folder = scratch_folder("timeout");
    // Write a short limit - Purpose: One second
    std::fs::write(folder.join("policy.json"), r#"{"schema_version":1,"tolerance":0,"timeout_seconds":1}"#).unwrap();
    // Note the time - Purpose: Prove it did not wait
    let start = std::time::Instant::now();
    // Run a command that hangs after one line - Purpose: With a child process too
    let (code, _, _) = run_program(&folder, &["run", "--command", "echo step 1 loss 1; sleep 30", "--kill_at_step", "1", "--policy", "policy.json", "--work_folder", "work"]);
    // Check the code and the time - Purpose: Ended by the limit
    assert!(code == 2 && start.elapsed().as_secs() < 15);
    // Run again in the same work folder - Purpose: Old files would mislead
    let (code, _, error) = run_program(&folder, &["run", "--command", "true", "--kill_at_step", "1", "--policy", "policy.json", "--work_folder", "work"]);
    // Check the refusal - Purpose: It says why
    assert!(code == 2 && error.contains("not empty"), "{error}");
}

// Define a test - Purpose: The checkpoint left by the kill is inspected with the rules
#[test]
fn limits_rules_file_is_applied_to_the_checkpoint_left_by_the_kill() {
    // Make the folder - Purpose: Hold the inputs
    let folder = scratch_folder("after_kill");
    // Write rules that want an optimizer file - Purpose: The script never writes one when forgetting
    std::fs::write(folder.join("rules.json"), r#"{"schema_version":1,"name":"toy","required_parts":[{"part":"optimizer_state","any_of":[{"file":"optimizer.json","key":"momentum"}]}]}"#).unwrap();
    // Write the policy - Purpose: Point at the rules and the folder
    std::fs::write(folder.join("policy.json"), r#"{"schema_version":1,"tolerance":0,"checkpoint_folder":"checkpoint","rules_file":"rules.json"}"#).unwrap();
    // Run the forgetful script - Purpose: Both checks should speak
    let command = format!("FORGET_OPTIMIZER=1 sh {}/tests/toy_training.sh", env!("CARGO_MANIFEST_DIR"));
    // Run the harness - Purpose: Kill at step ten
    let (code, report, error) = run_program(&folder, &["run", "--command", &command, "--kill_at_step", "10", "--policy", "policy.json"]);
    // Check the missing part is named - Purpose: Static and behavioural findings together
    assert!(code == 1 && report["findings"].as_array().unwrap().iter().any(|finding| finding["part"] == "optimizer_state"), "{report} {error}");
}

// Define a test - Purpose: Default builds refuse cloud addresses plainly
#[cfg(not(feature = "cloud_storage"))]
#[test]
fn limits_default_build_refuses_cloud_addresses() {
    // Make the folder - Purpose: Hold the rules
    let folder = scratch_folder("no_cloud");
    // Write rules - Purpose: Any file
    std::fs::write(folder.join("rules.json"), r#"{"schema_version":1,"name":"x","required_parts":[{"part":"m","any_of":[{"file":"*"}]}]}"#).unwrap();
    // Inspect a cloud address - Purpose: It must say what is needed
    let (code, _, error) = run_program(&folder, &["inspect", "--checkpoint", "s3://bucket/folder", "--rules", "rules.json"]);
    // Check the refusal - Purpose: Code three
    assert!(code == 3 && error.contains("cloud_storage"));
}
