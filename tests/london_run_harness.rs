// Load the shared helpers - Purpose: Make work folders
mod common;
// Import the helpers - Purpose: Use them by name
use common::*;
// Import the pieces under test - Purpose: The harness and the parts it talks to
use resume_equivalence_test::{error_model::Outcome, log_reading::LogReader, policy::policy_parse, process_running::*, run_harness::*};
// Import the shared cell - Purpose: The stand-in records its calls
use std::cell::RefCell;

// Name the record of one call - Purpose: Command, phase, kill step, and folder
type SeenCall = (String, String, Option<u64>, std::path::PathBuf);

// Define a stand-in runner - Purpose: Script what each phase prints without starting any process
struct ScriptedRunner {
    // Hold the scripted outcomes - Purpose: One for each phase in order
    outcomes: RefCell<Vec<PhaseOutcome>>,
    // Hold the calls seen - Purpose: Tests check what the harness asked for
    calls: RefCell<Vec<SeenCall>>,
}

// Implement the runner interface - Purpose: The harness cannot tell it from the real one
impl ProcessRunner for ScriptedRunner {
    // Define the execute function - Purpose: Record the request and replay the script
    fn process_running_execute(&self, request: &PhaseRequest, _reader: LogReader) -> Outcome<PhaseOutcome> {
        // Record the call - Purpose: Keep command, phase, kill step, and folder
        self.calls.borrow_mut().push((request.command.clone(), request.phase.clone(), request.kill_at_step, request.run_folder.clone()));
        // Replay the next outcome - Purpose: Phases run in order
        Ok(self.outcomes.borrow_mut().remove(0))
    }
}

// Define a function that builds an outcome - Purpose: Keep tests short
fn london_outcome(steps: std::ops::RangeInclusive<u64>, killed: bool) -> PhaseOutcome {
    // Build the outcome - Purpose: Loss is the step number
    PhaseOutcome { records: steps.map(|step| (step, step as f64)).collect(), exit_success: !killed, killed_by_tool: killed, reached_kill_step: killed, timed_out: false }
}

// Define a test - Purpose: The harness asks for three phases in the right way
#[test]
fn london_run_harness_runs_reference_interrupted_and_resumed() {
    // Script the three phases - Purpose: A clean resume
    let runner = ScriptedRunner { outcomes: RefCell::new(vec![london_outcome(1..=8, false), london_outcome(1..=5, true), london_outcome(5..=8, false)]), calls: RefCell::new(Vec::new()) };
    // Read a policy with its own resume command - Purpose: The harness must use it
    let policy = policy_parse(br#"{"schema_version":1,"tolerance":0.1,"resume_command":"again"}"#).unwrap();
    // Run the harness - Purpose: Kill at step five
    let report = run_harness_run(&RunRequest { command: "train".into(), kill_at_step: 5, policy, work_folder: scratch_folder("london") }, &runner).unwrap();
    // Read the calls - Purpose: Check the order and contents
    let calls = runner.calls.borrow();
    // Check the commands - Purpose: Resume uses the resume command
    assert_eq!(calls.iter().map(|call| call.0.as_str()).collect::<Vec<_>>(), ["train", "train", "again"]);
    // Check only the second phase is killed - Purpose: The kill step goes to one phase
    assert_eq!(calls.iter().map(|call| call.2).collect::<Vec<_>>(), [None, Some(5), None]);
    // Check the folders - Purpose: Resume shares the interrupted folder and not the reference one
    assert!(calls[1].3 == calls[2].3 && calls[0].3 != calls[1].3);
    // Check the verdict - Purpose: Equal steps are equivalent
    assert_eq!(report.verdict, "equivalent");
}

// Define a test - Purpose: A failing reference stops before anything is killed
#[test]
fn london_run_harness_stops_when_the_reference_fails() {
    // Script a failed first phase - Purpose: The command does not work
    let runner = ScriptedRunner { outcomes: RefCell::new(vec![PhaseOutcome::default()]), calls: RefCell::new(Vec::new()) };
    // Read a plain policy - Purpose: Only the tolerance
    let policy = policy_parse(br#"{"schema_version":1,"tolerance":0}"#).unwrap();
    // Run the harness - Purpose: It must refuse
    let result = run_harness_run(&RunRequest { command: "train".into(), kill_at_step: 5, policy, work_folder: scratch_folder("london_fail") }, &runner);
    // Check the refusal and the single call - Purpose: Nothing further was started
    assert!(result.is_err() && runner.calls.borrow().len() == 1);
}

// Define a test - Purpose: A kill that lands after the end proves nothing
#[test]
fn london_run_harness_flags_an_interruption_that_was_not_exercised() {
    // Script an interrupted run that already finished - Purpose: The kill came too late
    let runner = ScriptedRunner { outcomes: RefCell::new(vec![london_outcome(1..=8, false), london_outcome(1..=8, true), london_outcome(8..=8, false)]), calls: RefCell::new(Vec::new()) };
    // Read a plain policy - Purpose: Only the tolerance
    let policy = policy_parse(br#"{"schema_version":1,"tolerance":0}"#).unwrap();
    // Run the harness - Purpose: Kill at step eight
    let report = run_harness_run(&RunRequest { command: "train".into(), kill_at_step: 8, policy, work_folder: scratch_folder("london_late") }, &runner).unwrap();
    // Check the finding - Purpose: It must not pass silently
    assert!(report.findings.iter().any(|finding| finding.kind == "interruption_not_exercised"));
}
