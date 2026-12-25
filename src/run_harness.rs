// Import the checkpoint reader - Purpose: Compare checkpoint contents
use crate::checkpoint::{ListedFile, checkpoint_read_listing};
// Import the comparison - Purpose: Judge the losses
use crate::comparison::{Tolerance, comparison_compare_steps, comparison_count_shared};
// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the line reader - Purpose: Each phase gets a fresh one
use crate::log_reading::LogReader;
// Import the policy - Purpose: How to judge
use crate::policy::RunPolicy;
// Import the runner interface - Purpose: Real or stand-in
use crate::process_running::{PhaseOutcome, PhaseRequest, ProcessRunner};
// Import the report types - Purpose: The answer
use crate::report::{Finding, Report, report_finding, report_new};
// Import the rules - Purpose: Inspect after the kill
use crate::rules::{rules_apply, rules_parse};
// Import storage - Purpose: Open checkpoint folders
use crate::storage::{storage_open_location, storage_read_all};
// Import the ordered map - Purpose: Steps in order
use std::collections::BTreeMap;
// Import the path types - Purpose: Name the work folders
use std::path::{Path, PathBuf};

// Define what the user asked for - Purpose: One run request
pub struct RunRequest {
    // Hold the command - Purpose: Starts the training
    pub command: String,
    // Hold the kill step - Purpose: Where to interrupt
    pub kill_at_step: u64,
    // Hold the policy - Purpose: How to judge
    pub policy: RunPolicy,
    // Hold the work folder - Purpose: Holds run folders and logs
    pub work_folder: PathBuf,
}

// Define a function that runs one phase - Purpose: Shared by the three phases
fn run_harness_phase(request: &RunRequest, runner: &dyn ProcessRunner, command: &str, folder: &Path, phase: &str, kill: Option<u64>) -> Outcome<PhaseOutcome> {
    // Describe the phase - Purpose: What the runner needs
    let phase_request = PhaseRequest { command: command.to_string(), run_folder: folder.to_path_buf(), phase: phase.to_string(), kill_at_step: kill, timeout_seconds: request.policy.timeout_seconds };
    // Run it with a fresh reader - Purpose: Table headers are per run
    runner.process_running_execute(&phase_request, LogReader::log_reading_new(&request.policy.log)?)
}

// Define a function that lists a checkpoint folder - Purpose: Absent folders list as empty
fn run_harness_listing(folder: &Path) -> Outcome<Vec<ListedFile>> {
    // Answer empty when absent - Purpose: Every part is then missing
    if !folder.exists() {
        // Return nothing - Purpose: No files
        return Ok(Vec::new());
    }
    // Read the listing - Purpose: Files and key names
    checkpoint_read_listing(storage_open_location(&folder.to_string_lossy())?.as_ref())
}

// Define a function that hides a run folder's own path in a key - Purpose: The two runs have different folders by design
fn run_harness_neutral_key(key: &str, folders: &[String]) -> String {
    // Replace each spelling of the folder with one fixed word - Purpose: Keys that name their own folder then match
    folders.iter().fold(key.to_string(), |text, folder| text.replace(folder, "<run_folder>"))
}

// Define a function that lists the spellings of a run folder - Purpose: A framework may store the path as given or with links followed
fn run_harness_spellings(folder: &Path) -> Vec<String> {
    // Start with the path as given to the command - Purpose: The environment variable holds this one
    let mut spellings = vec![folder.to_string_lossy().into_owned()];
    // Add the path with links followed - Purpose: Some frameworks resolve before storing
    spellings.extend(std::fs::canonicalize(folder).ok().map(|resolved| resolved.to_string_lossy().into_owned()));
    // Put the longest first - Purpose: A short spelling must not break a longer one apart
    spellings.sort_by_key(|spelling| std::cmp::Reverse(spelling.len()));
    // Return the spellings - Purpose: Ready to replace
    spellings
}

// Define a function that compares two checkpoint listings - Purpose: Names and shapes, never values
fn run_harness_compare_listings(reference: &[ListedFile], resumed: &[ListedFile], reference_folder: &Path, resumed_folder: &Path) -> Vec<Finding> {
    // Describe a listing as a set of lines - Purpose: Order independent comparison
    let describe = |listing: &[ListedFile], folder: &Path| -> std::collections::BTreeSet<String> {
        // Find the spellings of this run's folder - Purpose: They are hidden in every key
        let spellings = run_harness_spellings(folder);
        // Name each file and each key with its shape - Purpose: One line each
        listing.iter().flat_map(|file| std::iter::once(file.name.clone()).chain(file.keys.iter().map(|key| format!("{} key {} shape {:?} empty {}", file.name, run_harness_neutral_key(&key.path, &spellings), key.shape, key.empty)))).collect()
    };
    // Describe both - Purpose: Compare the sets
    let (before, after) = (describe(reference, reference_folder), describe(resumed, resumed_folder));
    // Report entries on one side only - Purpose: The first fifty are enough to act on
    before.symmetric_difference(&after).take(50).map(|entry| report_finding("checkpoint_listing_difference", format!("only in the {} checkpoint: {entry}", if before.contains(entry) { "reference" } else { "resumed" }), None, None)).chain(before.is_empty().then(|| report_finding("checkpoint_listing_difference", "the reference run left no files in checkpoint_folder".to_string(), None, None))).collect()
}

// Define the whole harness - Purpose: Reference, kill, resume, compare
pub fn run_harness_run(request: &RunRequest, runner: &dyn ProcessRunner) -> Outcome<Report> {
    // Read the rules before any run - Purpose: A bad file must fail early
    let rules = match &request.policy.rules_file { Some(path) => Some(rules_parse(&storage_read_all(path, 1 << 20)?, path)?), None => None };
    // Refuse a used work folder - Purpose: Old checkpoints would fake a resume
    if std::fs::read_dir(&request.work_folder).is_ok_and(|mut entries| entries.next().is_some()) {
        // Report it - Purpose: A configuration error
        return Err(ResumeError::Configuration(format!("{}: the work folder is not empty", request.work_folder.display())));
    }
    // Name the two run folders - Purpose: The reference never shares checkpoints
    let (reference_folder, interrupted_folder) = (request.work_folder.join("reference"), request.work_folder.join("interrupted"));
    // Create both - Purpose: The command writes into them
    for folder in [&reference_folder, &interrupted_folder] {
        // Create one - Purpose: A failure is a configuration error
        std::fs::create_dir_all(folder).map_err(|error| ResumeError::Configuration(format!("{}: {error}", folder.display())))?;
    }
    // Run without interruption - Purpose: The behaviour to match
    let reference = run_harness_phase(request, runner, &request.command, &reference_folder, "reference", None)?;
    // Collect its steps - Purpose: Later lines win
    let expected: BTreeMap<u64, f64> = reference.records.iter().copied().collect();
    // Require a working command - Purpose: Nothing can be judged otherwise
    if !reference.exit_success || expected.is_empty() {
        // Report it - Purpose: A configuration error with the log to read
        return Err(ResumeError::Configuration(format!("the reference run failed, timed out, or printed no step and loss; see reference_output.log in {}", request.work_folder.display())));
    }
    // Find the range of steps - Purpose: The kill step must fall inside
    let (first, last) = (*expected.keys().next().unwrap_or(&0), *expected.keys().next_back().unwrap_or(&0));
    // Refuse a kill step outside the run - Purpose: It could not be exercised
    if request.kill_at_step < first || request.kill_at_step > last {
        // Report it - Purpose: A configuration error
        return Err(ResumeError::Configuration(format!("kill_at_step {} is outside the steps {first} to {last} of the reference run", request.kill_at_step)));
    }
    // Run again and kill - Purpose: The interruption
    let interrupted = run_harness_phase(request, runner, &request.command, &interrupted_folder, "interrupted", Some(request.kill_at_step))?;
    // Require that the step was reached - Purpose: Otherwise nothing was interrupted
    if !interrupted.reached_kill_step {
        // Report it - Purpose: A configuration error
        return Err(ResumeError::Configuration("the interrupted run ended or timed out before printing the kill step".to_string()));
    }
    // Find the last step printed before the kill - Purpose: A late kill must be visible
    let last_before_kill = interrupted.records.iter().map(|record| record.0).max().unwrap_or(0);
    // Start the findings - Purpose: Filled below
    let mut findings = Vec::new();
    // Flag a kill that changed nothing - Purpose: The run had already finished its work
    if !interrupted.killed_by_tool || last_before_kill >= last {
        // Add the finding - Purpose: It proves nothing about resuming
        findings.push(report_finding("interruption_not_exercised", "the interrupted run finished before the kill took effect".to_string(), None, Some(last_before_kill)));
    }
    // Name the checkpoint folders - Purpose: Only when the policy gives one
    let inner = request.policy.checkpoint_folder.as_deref();
    // Inspect what the kill left behind - Purpose: This is what a resume would load
    if let (Some(rules), Some(inner)) = (&rules, inner) {
        // List the folder - Purpose: A half written file is itself a finding
        match run_harness_listing(&interrupted_folder.join(inner)) {
            // Apply the rules - Purpose: Name missing parts
            Ok(listing) => findings.extend(rules_apply(&listing, rules)),
            // Report a damaged checkpoint - Purpose: The job was stopped during a save
            Err(ResumeError::Unreadable(message)) => findings.push(report_finding("unreadable_checkpoint_after_kill", message, None, None)),
            // Pass other errors on - Purpose: They are not about the job
            Err(other) => return Err(other),
        }
    }
    // Choose the resume command - Purpose: The same one unless the policy says otherwise
    let resume_command = request.policy.resume_command.as_deref().unwrap_or(&request.command);
    // Resume in the same folder - Purpose: The job finds its checkpoint
    let resumed = run_harness_phase(request, runner, resume_command, &interrupted_folder, "resumed", None)?;
    // Flag a failing resume - Purpose: It is the worst finding
    if !resumed.exit_success {
        // Add the finding - Purpose: Point to the log
        findings.push(report_finding("resumed_run_failed", "the resumed run failed or timed out; see resumed_output.log".to_string(), None, None));
    }
    // Flag a restart - Purpose: Equal numbers from step one are not a resume
    if let Some((step, _)) = resumed.records.first() && *step <= first {
        // Add the finding - Purpose: Say what happened
        findings.push(report_finding("restarted_from_beginning", format!("the resumed run printed step {step} first"), None, Some(*step)));
    }
    // Join the two halves - Purpose: A replayed step takes its resumed value
    let combined: BTreeMap<u64, f64> = interrupted.records.iter().chain(resumed.records.iter()).copied().collect();
    // Set the tolerance - Purpose: From the policy
    let tolerance = Tolerance { absolute: request.policy.tolerance, relative: request.policy.relative_tolerance };
    // Compare the losses - Purpose: The main check
    let differences = comparison_compare_steps(&expected, &combined, &tolerance);
    // Find the first differing step - Purpose: Where to look
    let first_differing = differences.iter().filter_map(|finding| finding.step).min();
    // Keep the first fifty differences - Purpose: A readable report
    findings.extend(differences.iter().take(50).cloned());
    // Require resumed evidence - Purpose: Interrupted lines alone prove nothing
    if !resumed.records.iter().any(|record| expected.contains_key(&record.0)) {
        // Add the finding - Purpose: Nothing was compared after the kill
        findings.push(report_finding("nothing_compared", "the resumed run printed no step of the reference run".to_string(), None, None));
    }
    // Compare the final checkpoints - Purpose: Same files, keys, and shapes
    if let Some(inner) = inner {
        // List both and compare - Purpose: Values are not read
        findings.extend(run_harness_compare_listings(&run_harness_listing(&reference_folder.join(inner))?, &run_harness_listing(&interrupted_folder.join(inner))?, &reference_folder, &interrupted_folder));
    }
    // Gather the facts - Purpose: The report shows the tolerance and the kill
    let details = serde_json::json!({"kill_at_step": request.kill_at_step, "last_step_before_kill": last_before_kill, "compared_steps": comparison_count_shared(&expected, &combined), "difference_count": differences.len(), "first_differing_step": first_differing, "tolerance": tolerance.absolute, "relative_tolerance": tolerance.relative, "work_folder": request.work_folder.to_string_lossy()});
    // Return the report - Purpose: Done
    Ok(report_new("run", "equivalent", "different", findings, details))
}
