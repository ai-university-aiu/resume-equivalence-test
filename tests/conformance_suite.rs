// Define a test - Purpose: Every fixed case gives its exact exit code and report
#[test]
fn conformance_cases_give_exact_answers() {
    // Find the case folder - Purpose: One folder per case
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("conformance/cases");
    // Count the cases - Purpose: An empty suite must not pass
    let mut count = 0;
    // Visit every case - Purpose: Run each one
    for entry in std::fs::read_dir(&root).unwrap() {
        // Name the folder - Purpose: The program runs inside it
        let folder = entry.unwrap().path();
        // Read the case - Purpose: Arguments and expected answer
        let case: serde_json::Value = serde_json::from_slice(&std::fs::read(folder.join("case.json")).unwrap()).unwrap();
        // Collect the arguments - Purpose: As plain texts
        let arguments: Vec<&str> = case["arguments"].as_array().unwrap().iter().map(|argument| argument.as_str().unwrap()).collect();
        // Run the program - Purpose: The real command line
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_resume_equivalence_test")).current_dir(&folder).args(arguments).output().unwrap();
        // Check the exit code - Purpose: Scripts depend on it
        assert_eq!(output.status.code(), case["exit_code"].as_i64().map(|code| code as i32), "{}", folder.display());
        // Read the report or nothing - Purpose: Errors print no report
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap_or(serde_json::Value::Null);
        // Check the report - Purpose: Byte level meaning must not drift
        assert_eq!(report, case["report"], "{}", folder.display());
        // Count the case - Purpose: For the final check
        count += 1;
    }
    // Require the whole suite - Purpose: Catch lost cases
    assert!(count >= 8, "only {count} cases");
}
