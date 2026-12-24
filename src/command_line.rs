// Import the checkpoint reader - Purpose: The inspect command
use crate::checkpoint::{CHECKPOINT_JSON_LIMIT, checkpoint_parse_listing, checkpoint_read_listing};
// Import the comparison - Purpose: The compare command
use crate::comparison::{Tolerance, comparison_compare_steps, comparison_count_shared};
// Import the error types - Purpose: Exit codes
use crate::error_model::{Outcome, ResumeError, error_model_exit_code, error_model_to_json};
// Import the log reader - Purpose: The compare command
use crate::log_reading::{LogFormat, log_reading_read_steps};
// Import the policy reader - Purpose: The run command
use crate::policy::policy_parse;
// Import the real runner - Purpose: The run command
use crate::process_running::ShellRunner;
// Import the report types - Purpose: The answer
use crate::report::{Report, report_new};
// Import the rules - Purpose: The inspect command
use crate::rules::{rules_apply, rules_default, rules_parse};
// Import the harness - Purpose: The run command
use crate::run_harness::{RunRequest, run_harness_run};
// Import storage - Purpose: Read and write any location
use crate::storage::{storage_open_location, storage_read_all, storage_write_all};
// Import the argument parser - Purpose: Declare the commands
use clap::{Parser, Subcommand};

// Define the program arguments - Purpose: One command per run
#[derive(Parser)]
#[command(name = "resume_equivalence_test", version, about = "Check that a stopped and resumed training job behaves like one that never stopped.")]
struct Arguments {
    // Hold the output location - Purpose: Accepted by every command
    #[arg(long, global = true)]
    output: Option<String>,
    // Hold the command - Purpose: What to do
    #[command(subcommand)]
    command: Task,
}

// Define the commands - Purpose: Four of them
#[derive(Subcommand)]
enum Task {
    // Declare inspect - Purpose: Static check of a checkpoint
    #[command(name = "inspect", about = "Check a checkpoint for the parts a resume needs.")]
    Inspect {
        // Hold the checkpoint location - Purpose: A folder or file
        #[arg(long, required_unless_present = "listing", conflicts_with = "listing")]
        checkpoint: Option<String>,
        // Hold a listing file - Purpose: Instead of the checkpoint
        #[arg(long)]
        listing: Option<String>,
        // Hold the rule set file - Purpose: What is required
        #[arg(long)]
        rules: String,
    },
    // Declare compare - Purpose: Judge two saved logs
    #[command(name = "compare", about = "Compare the losses of an uninterrupted log and a resumed log.")]
    Compare {
        // Hold the reference log - Purpose: The uninterrupted run
        #[arg(long = "reference_log")]
        reference_log: String,
        // Hold the resumed log - Purpose: The interrupted and resumed run
        #[arg(long = "resumed_log")]
        resumed_log: String,
        // Hold the absolute tolerance - Purpose: Required
        #[arg(long)]
        tolerance: f64,
        // Hold the relative tolerance - Purpose: Optional
        #[arg(long = "relative_tolerance", default_value_t = 0.0)]
        relative_tolerance: f64,
        // Hold a line pattern - Purpose: For unusual text logs
        #[arg(long = "line_pattern")]
        line_pattern: Option<String>,
    },
    // Declare run - Purpose: Kill and resume a real command
    #[command(name = "run", about = "Run a training command, kill it, resume it, and compare.")]
    Run {
        // Hold the command - Purpose: Given to the system shell
        #[arg(long)]
        command: String,
        // Hold the kill step - Purpose: Where to interrupt
        #[arg(long = "kill_at_step")]
        kill_at_step: u64,
        // Hold the policy file - Purpose: Tolerance and options
        #[arg(long)]
        policy: String,
        // Hold the work folder - Purpose: A new one is made when absent
        #[arg(long = "work_folder")]
        work_folder: Option<std::path::PathBuf>,
    },
    // Declare default_rules - Purpose: Print a shipped rule set
    #[command(name = "default_rules", about = "Print a shipped rule set to start from.")]
    DefaultRules {
        // Hold the framework name - Purpose: Which set
        #[arg(long)]
        framework: String,
    },
}

// Define what a command produced - Purpose: A report or plain text
enum Product {
    // Hold a report - Purpose: Checking commands
    Checked(Report),
    // Hold text - Purpose: Printing a rule set
    Text(&'static str),
}

// Define a function that does the inspect command - Purpose: Static check
fn command_line_inspect(checkpoint: Option<String>, listing: Option<String>, rules: String) -> Outcome<Report> {
    // Read the rules first - Purpose: A bad rule file must fail early
    let rule_set = rules_parse(&storage_read_all(&rules, 1 << 20)?, &rules)?;
    // Build the listing from whichever was given - Purpose: A listing file or a checkpoint
    let files = match (listing, checkpoint) {
        // Read a listing file - Purpose: No checkpoint needed
        (Some(path), _) => checkpoint_parse_listing(&storage_read_all(&path, CHECKPOINT_JSON_LIMIT)?, &path)?,
        // Read the checkpoint - Purpose: The usual case
        (None, Some(location)) => checkpoint_read_listing(storage_open_location(&location)?.as_ref())?,
        // Refuse neither - Purpose: The parser already requires one
        (None, None) => return Err(ResumeError::Configuration("give --checkpoint or --listing".to_string())),
    };
    // Apply the rules - Purpose: Find missing parts
    let findings = rules_apply(&files, &rule_set);
    // Name the files that were not looked into - Purpose: Be open about the limits
    let unread: Vec<&str> = files.iter().filter(|file| !file.keys_read).map(|file| file.name.as_str()).collect();
    // Gather the facts - Purpose: What was looked at
    let details = serde_json::json!({"rule_set": rule_set.name, "file_count": files.len(), "files_without_read_keys": unread});
    // Return the report - Purpose: Done
    Ok(report_new("inspect", "complete", "incomplete", findings, details))
}

// Define a function that reads one log into steps - Purpose: Used for both logs
fn command_line_read_log(path: &str, format: &LogFormat) -> Outcome<std::collections::BTreeMap<u64, f64>> {
    // Read the bytes - Purpose: Local or cloud
    let bytes = storage_read_all(path, CHECKPOINT_JSON_LIMIT)?;
    // Read the records - Purpose: Bad characters are replaced
    log_reading_read_steps(&String::from_utf8_lossy(&bytes), format)
}

// Define a function that does the compare command - Purpose: Judge two logs
fn command_line_compare(reference_log: String, resumed_log: String, tolerance: Tolerance, format: LogFormat) -> Outcome<Report> {
    // Check the tolerances - Purpose: Negative or infinite ones are meaningless
    if [tolerance.absolute, tolerance.relative].iter().any(|value| !value.is_finite() || *value < 0.0) {
        // Report it - Purpose: A configuration error
        return Err(ResumeError::Configuration("tolerances must be zero or more".to_string()));
    }
    // Read both - Purpose: Reference and resumed
    let (reference, resumed) = (command_line_read_log(&reference_log, &format)?, command_line_read_log(&resumed_log, &format)?);
    // Require reference steps - Purpose: A wrong pattern must not look like a difference
    if reference.is_empty() {
        // Report it - Purpose: The input holds nothing to compare
        return Err(ResumeError::Unreadable(format!("{reference_log}: no step and loss were found")));
    }
    // Compare - Purpose: The main check
    let mut findings = comparison_compare_steps(&reference, &resumed, &tolerance);
    // Gather the facts - Purpose: The report shows the tolerance
    let details = serde_json::json!({"compared_steps": comparison_count_shared(&reference, &resumed), "difference_count": findings.len(), "first_differing_step": findings.iter().filter_map(|finding| finding.step).min(), "tolerance": tolerance.absolute, "relative_tolerance": tolerance.relative});
    // Keep the first fifty findings - Purpose: A readable report
    findings.truncate(50);
    // Return the report - Purpose: Done
    Ok(report_new("compare", "equivalent", "different", findings, details))
}

// Define a function that does one command - Purpose: Choose and call
fn command_line_dispatch(task: Task) -> Outcome<Product> {
    // Choose by command - Purpose: One arm each
    match task {
        // Inspect a checkpoint - Purpose: Static check
        Task::Inspect { checkpoint, listing, rules } => command_line_inspect(checkpoint, listing, rules).map(Product::Checked),
        // Compare two logs - Purpose: Judge saved output
        Task::Compare { reference_log, resumed_log, tolerance, relative_tolerance, line_pattern } => command_line_compare(reference_log, resumed_log, Tolerance { absolute: tolerance, relative: relative_tolerance }, LogFormat { line_pattern, ..LogFormat::default() }).map(Product::Checked),
        // Run the harness - Purpose: Kill and resume
        Task::Run { command, kill_at_step, policy, work_folder } => {
            // Read the policy - Purpose: Check it before any run
            let policy = policy_parse(&storage_read_all(&policy, 1 << 20)?)?;
            // Make a work folder name when absent - Purpose: A new one for each run
            let chosen = work_folder.unwrap_or_else(|| format!("resume_equivalence_work_{}_{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |time| time.as_nanos())).into());
            // Make it absolute - Purpose: The command may change folders
            let work_folder = std::path::absolute(&chosen).map_err(|error| ResumeError::Configuration(format!("{}: {error}", chosen.display())))?;
            // Run the three phases - Purpose: With real processes
            run_harness_run(&RunRequest { command, kill_at_step, policy, work_folder }, &ShellRunner).map(Product::Checked)
        }
        // Print a rule set - Purpose: A starting point
        Task::DefaultRules { framework } => rules_default(&framework).map(Product::Text),
    }
}

// Define a function that writes the product - Purpose: To a location or the screen
fn command_line_deliver(product: Product, output: Option<String>, screen: &mut dyn std::io::Write) -> Outcome<i32> {
    // Turn the product into text and a code - Purpose: One write path
    let (text, code) = match product {
        // Format a report - Purpose: Code one when there are findings
        Product::Checked(report) => (serde_json::to_string_pretty(&report).map_err(|error| ResumeError::Internal(error.to_string()))? + "\n", i32::from(!report.findings.is_empty())),
        // Pass text through - Purpose: Always success
        Product::Text(text) => (text.to_string(), 0),
    };
    // Write to the chosen place - Purpose: Deliver it
    match output {
        // Write to the location - Purpose: Local or cloud
        Some(location) => storage_write_all(&location, text.as_bytes())?,
        // Write to the screen - Purpose: A closed pipe is reported
        None => screen.write_all(text.as_bytes()).map_err(|error| ResumeError::Unreadable(format!("standard output: {error}")))?,
    }
    // Return the code - Purpose: Done
    Ok(code)
}

// Define the entry point of the library - Purpose: Tests and the program share it
pub fn command_line_execute(arguments: &[String], screen: &mut dyn std::io::Write, errors: &mut dyn std::io::Write) -> i32 {
    // Parse the arguments - Purpose: Help and version exit with zero
    let parsed = match Arguments::try_parse_from(arguments) {
        // Keep them - Purpose: Carry on
        Ok(parsed) => parsed,
        // Print the parser message - Purpose: Choose the stream and code
        Err(error) => {
            // Choose help or failure - Purpose: Help is not an error
            let failed = error.use_stderr();
            // Write to the right stream - Purpose: Ignore a closed stream
            let _ = if failed { write!(errors, "{error}") } else { write!(screen, "{error}") };
            // Answer the code - Purpose: Two for bad arguments
            return if failed { 2 } else { 0 };
        }
    };
    // Do the command and deliver the result - Purpose: One place handles errors
    match command_line_dispatch(parsed.command).and_then(|product| command_line_deliver(product, parsed.output, screen)) {
        // Answer the code - Purpose: Success or findings
        Ok(code) => code,
        // Report the error - Purpose: JSON on the error stream
        Err(error) => {
            // Write it - Purpose: Ignore a closed stream
            let _ = writeln!(errors, "{}", error_model_to_json(&error));
            // Answer its code - Purpose: Two, three, or four
            error_model_exit_code(&error)
        }
    }
}
