// Load the shared helpers - Purpose: Run the built program
mod common;
// Import the helpers - Purpose: Use them by name
use common::*;

// Name the toy training command - Purpose: A real script that really gets killed
const TOY_COMMAND: &str = concat!("sh ", env!("CARGO_MANIFEST_DIR"), "/tests/toy_training.sh");

// Define a test - Purpose: Equal logs in three formats are equivalent
#[test]
fn chicago_compare_reads_text_json_lines_and_comma_separated_logs() {
    // Make the folder - Purpose: Hold the logs
    let folder = scratch_folder("formats");
    // Write a text log - Purpose: The default form
    std::fs::write(folder.join("text.log"), "noise\nstep 1 loss 0.5\nStep: 2, loss=0.25\n").unwrap();
    // Write a JSON lines log - Purpose: One object per line
    std::fs::write(folder.join("lines.jsonl"), "{\"step\":1,\"loss\":0.5}\n{\"step\":2,\"loss\":0.25}\n").unwrap();
    // Write a comma separated log - Purpose: A header and rows
    std::fs::write(folder.join("table.csv"), "step,loss\n1,0.5\n2,0.25\n").unwrap();
    // Compare every other form with the text form - Purpose: All must agree
    for other in ["text.log", "lines.jsonl", "table.csv"] {
        // Run the comparison - Purpose: Use the real command
        let (code, report, error) = run_program(&folder, &["compare", "--reference_log", "text.log", "--resumed_log", other, "--tolerance", "0.0001"]);
        // Check the outcome - Purpose: Two equal steps
        assert_eq!((code, report["details"]["compared_steps"].as_u64()), (0, Some(2)), "{other} {report} {error}");
    }
}

// Define a test - Purpose: Differences, gaps, and empty logs are findings
#[test]
fn chicago_compare_reports_differences_gaps_and_nothing_compared() {
    // Make the folder - Purpose: Hold the logs
    let folder = scratch_folder("differences");
    // Write the reference - Purpose: Four steps
    std::fs::write(folder.join("full.log"), "step 1 loss 4\nstep 2 loss 3\nstep 3 loss 2\nstep 4 loss 1\n").unwrap();
    // Write a resumed log that drifts and skips - Purpose: Step three differs and step four is absent
    std::fs::write(folder.join("resumed.log"), "step 3 loss 2.5\n").unwrap();
    // Run the comparison - Purpose: Use the real command
    let (code, report, _) = run_program(&folder, &["compare", "--reference_log", "full.log", "--resumed_log", "resumed.log", "--tolerance", "0.0001"]);
    // Check the outcome - Purpose: A finding naming the first differing step
    assert_eq!((code, report["details"]["first_differing_step"].as_u64()), (1, Some(3)), "{report}");
    // Write an empty log - Purpose: Nothing to compare must not pass
    std::fs::write(folder.join("empty.log"), "").unwrap();
    // Run the comparison again - Purpose: Use the real command
    assert_eq!(run_program(&folder, &["compare", "--reference_log", "full.log", "--resumed_log", "empty.log", "--tolerance", "1"]).0, 1);
    // Run with no tolerance - Purpose: The tolerance is required
    assert_eq!(run_program(&folder, &["compare", "--reference_log", "full.log", "--resumed_log", "full.log"]).0, 2);
}

// Define a function that runs the harness on the toy script - Purpose: Share the setup of three tests
fn chicago_run_toy(label: &str, prefix: &str, kill_step: &str) -> (i32, serde_json::Value, String) {
    // Make the folder - Purpose: Hold the policy and the work folder
    let folder = scratch_folder(label);
    // Write the policy - Purpose: Exact comparison and checkpoint comparison
    std::fs::write(folder.join("policy.json"), r#"{"schema_version":1,"tolerance":0,"checkpoint_folder":"checkpoint","timeout_seconds":60}"#).unwrap();
    // Run the harness - Purpose: Kill, resume, and compare for real
    run_program(&folder, &["run", "--command", &format!("{prefix}{TOY_COMMAND}"), "--kill_at_step", kill_step, "--policy", "policy.json"])
}

// Define a test - Purpose: A script that saves everything is equivalent
#[test]
fn chicago_run_complete_saving_is_equivalent_after_a_real_kill() {
    // Run the harness - Purpose: Kill at step ten
    let (code, report, error) = chicago_run_toy("equivalent", "", "10");
    // Check the outcome - Purpose: Equal on all thirty steps
    assert_eq!((code, report["verdict"].as_str(), report["details"]["compared_steps"].as_u64()), (0, Some("equivalent"), Some(30)), "{report} {error}");
    // Check the kill really happened early - Purpose: The run must not have finished first
    assert!(report["details"]["last_step_before_kill"].as_u64().unwrap() < 30);
}

// Define a test - Purpose: Forgotten optimizer memory is caught
#[test]
fn chicago_run_forgotten_optimizer_is_different() {
    // Run the harness - Purpose: The script does not save momentum
    let (code, report, error) = chicago_run_toy("forgotten", "FORGET_OPTIMIZER=1 ", "10");
    // Check the outcome - Purpose: A difference with its first step
    assert_eq!(code, 1, "{report} {error}");
    // Check the first differing step - Purpose: The first step after the last save
    assert_eq!(report["details"]["first_differing_step"].as_u64(), Some(9), "{report}");
}

// Define a test - Purpose: A kill step the run never reaches is a configuration error
#[test]
fn chicago_run_unreachable_kill_step_is_a_configuration_error() {
    // Run the harness with a step beyond the end - Purpose: Nothing could be tested
    assert_eq!(chicago_run_toy("unreachable", "", "99").0, 2);
}

// Define a test - Purpose: A script that starts over is not called equivalent
#[test]
fn chicago_run_restart_from_the_beginning_is_a_finding() {
    // Run a script that deletes its own save first - Purpose: It restarts from step one with equal losses
    let (code, report, _) = chicago_run_toy("restart", "rm -rf \"$RESUME_EQUIVALENCE_RUN_FOLDER/checkpoint\"; ", "10");
    // Check the outcome - Purpose: Equal numbers alone are not a resume
    assert_eq!((code, report["findings"][0]["kind"].as_str()), (1, Some("restarted_from_beginning")), "{report}");
}
