// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the line reader - Purpose: Watch for the kill step
use crate::log_reading::LogReader;
// Import the reading and writing traits - Purpose: Copy output to a file
use std::io::{BufRead, Read, Write};
// Import the process group option - Purpose: Kill the command and all its children
use std::os::unix::process::{CommandExt, ExitStatusExt};
// Import the path type - Purpose: Name the run folder
use std::path::PathBuf;
// Import the channel - Purpose: Receive lines with a time limit
use std::sync::mpsc::{RecvTimeoutError, sync_channel};
// Import the time types - Purpose: Enforce the limit
use std::time::{Duration, Instant};

// Name the most output kept from one phase - Purpose: Bound disk use
const PROCESS_RUNNING_OUTPUT_LIMIT: u64 = 64 << 20;

// Define what to run - Purpose: One phase
pub struct PhaseRequest {
    // Hold the shell command - Purpose: As the user wrote it
    pub command: String,
    // Hold the run folder - Purpose: Checkpoints belong there
    pub run_folder: PathBuf,
    // Hold the phase name - Purpose: reference, interrupted, or resumed
    pub phase: String,
    // Hold the step to kill at - Purpose: Only for the interrupted phase
    pub kill_at_step: Option<u64>,
    // Hold the time limit - Purpose: A hung job must end
    pub timeout_seconds: u64,
}

// Define what happened - Purpose: One phase
#[derive(Debug, Default, Clone)]
pub struct PhaseOutcome {
    // Hold the printed records in order - Purpose: Steps and losses
    pub records: Vec<(u64, f64)>,
    // Hold whether it ended well - Purpose: Exit code zero
    pub exit_success: bool,
    // Hold whether the tool's kill ended it - Purpose: The interruption really happened
    pub killed_by_tool: bool,
    // Hold whether the kill step was printed - Purpose: Tell a late kill from no kill
    pub reached_kill_step: bool,
    // Hold whether time ran out - Purpose: Report it
    pub timed_out: bool,
}

// Define what a runner does - Purpose: Tests can stand in for real processes
pub trait ProcessRunner {
    // Run one phase - Purpose: Feed each output line to the reader
    fn process_running_execute(&self, request: &PhaseRequest, reader: LogReader) -> Outcome<PhaseOutcome>;
}

// Define the real runner - Purpose: Uses the system shell
pub struct ShellRunner;

// Define a function that kills a whole process group - Purpose: Children must not keep training
fn process_running_kill_group(identifier: u32) {
    // Send the signal that cannot be caught - Purpose: Imitate a machine taken away
    unsafe { libc::kill(-(identifier as libc::pid_t), libc::SIGKILL) };
}

// Implement the real runner - Purpose: Start, watch, and kill
impl ProcessRunner for ShellRunner {
    // Run one phase - Purpose: Watch every line as it arrives
    fn process_running_execute(&self, request: &PhaseRequest, mut reader: LogReader) -> Outcome<PhaseOutcome> {
        // Name the log file beside the run folders - Purpose: The user can read what was printed
        let log_path = request.run_folder.with_file_name(format!("{}_output.log", request.phase));
        // Create the log file - Purpose: A failure is unreadable input
        let mut log = std::fs::File::create(&log_path).map_err(|error| ResumeError::Unreadable(format!("{}: {error}", log_path.display())))?;
        // Start the shell in its own group - Purpose: Both output streams share one pipe
        let mut child = std::process::Command::new("sh").arg("-c").arg(format!("exec 2>&1\n{}", request.command)).env("RESUME_EQUIVALENCE_RUN_FOLDER", &request.run_folder).env("RESUME_EQUIVALENCE_PHASE", &request.phase).env("PYTHONUNBUFFERED", "1").process_group(0).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).spawn().map_err(|error| ResumeError::Configuration(format!("the shell could not be started: {error}")))?;
        // Take the output pipe - Purpose: Read it on another thread
        let pipe = child.stdout.take().ok_or_else(|| ResumeError::Internal("no output pipe".to_string()))?;
        // Make a bounded channel - Purpose: A fast writer cannot fill memory
        let (sender, receiver) = sync_channel::<Vec<u8>>(1024);
        // Read lines on a thread - Purpose: The main thread keeps the clock
        std::thread::spawn(move || {
            // Buffer the pipe - Purpose: Efficient reading
            let mut source = std::io::BufReader::new(pipe);
            // Read pieces until the end - Purpose: Each ends at a newline or the length limit
            loop {
                // Prepare one piece - Purpose: Hold the bytes
                let mut piece = Vec::new();
                // Read it with a limit - Purpose: An endless line cannot fill memory
                let read = (&mut source).take(1 << 20).read_until(b'\n', &mut piece);
                // Stop at the end or when nobody listens - Purpose: Finish the thread
                if !matches!(read, Ok(count) if count > 0) || sender.send(piece).is_err() {
                    // Leave the loop - Purpose: Done
                    break;
                }
            }
        });
        // Start the outcome - Purpose: Filled while watching
        let mut outcome = PhaseOutcome::default();
        // Fix the deadline - Purpose: The time limit
        let deadline = Instant::now() + Duration::from_secs(request.timeout_seconds);
        // Remember when the shell ended - Purpose: Stray children may hold the pipe
        let mut ended: Option<Instant> = None;
        // Remember whether a kill was sent - Purpose: Send it once
        let mut sent = false;
        // Count the output - Purpose: Enforce the limit
        let mut total: u64 = 0;
        // Watch until the pipe closes - Purpose: See every line
        loop {
            // Wait a short while for a line - Purpose: Check the clock often
            match receiver.recv_timeout(Duration::from_millis(50)) {
                // Handle a line - Purpose: Log it and read it
                Ok(piece) => {
                    // Count it - Purpose: Enforce the limit
                    total += piece.len() as u64;
                    // Refuse endless output - Purpose: Bound disk use
                    if total > PROCESS_RUNNING_OUTPUT_LIMIT {
                        // Stop the job - Purpose: Do not leave it running
                        process_running_kill_group(child.id());
                        // Collect it - Purpose: No leftover process
                        let _ = child.wait();
                        // Report it - Purpose: The limit is documented
                        return Err(ResumeError::Unreadable(format!("the {} run printed more than the limit", request.phase)));
                    }
                    // Keep the raw bytes - Purpose: The user can read them
                    log.write_all(&piece).map_err(|error| ResumeError::Unreadable(format!("{}: {error}", log_path.display())))?;
                    // Read each part of the line - Purpose: Progress bars use carriage returns
                    for part in String::from_utf8_lossy(&piece).split(['\n', '\r']) {
                        // Take a record when present - Purpose: Step and loss
                        let Some((step, loss)) = reader.log_reading_read_line(part) else { continue };
                        // Keep it - Purpose: In printed order
                        outcome.records.push((step, loss));
                        // Kill once the step is reached - Purpose: The interruption
                        if request.kill_at_step.is_some_and(|wanted| step >= wanted) && !sent {
                            // Note the step was reached - Purpose: For the report
                            outcome.reached_kill_step = true;
                            // Kill the group - Purpose: No warning is given
                            process_running_kill_group(child.id());
                            // Note the kill - Purpose: Send once
                            sent = true;
                        }
                    }
                }
                // Leave when the pipe closed - Purpose: No more output
                Err(RecvTimeoutError::Disconnected) => break,
                // Carry on after a quiet moment - Purpose: The checks follow
                Err(RecvTimeoutError::Timeout) => {}
            }
            // Notice that the shell has ended - Purpose: Start the grace period
            if ended.is_none() && child.try_wait().is_ok_and(|status| status.is_some()) {
                // Remember the moment - Purpose: Measure the grace
                ended = Some(Instant::now());
            }
            // Stop stray children after a grace period - Purpose: They would block forever
            if ended.is_some_and(|moment| moment.elapsed() > Duration::from_secs(2)) {
                // Kill the group - Purpose: Close the pipe
                process_running_kill_group(child.id());
                // Stop watching - Purpose: The shell already ended
                break;
            }
            // Enforce the time limit - Purpose: A hung job must end
            if Instant::now() > deadline {
                // Note it - Purpose: For the report
                outcome.timed_out = true;
                // Kill the group - Purpose: Stop the job
                process_running_kill_group(child.id());
                // Stop watching - Purpose: Time is up
                break;
            }
        }
        // Wait for the shell within the limit - Purpose: It may have closed its output early
        let status = loop {
            // Ask whether it ended - Purpose: Without blocking
            if let Some(status) = child.try_wait().map_err(|error| ResumeError::Internal(error.to_string()))? {
                // Take the status - Purpose: Done
                break status;
            }
            // Enforce the time limit again - Purpose: Never wait forever
            if Instant::now() > deadline {
                // Note it - Purpose: For the report
                outcome.timed_out = true;
                // Kill the group - Purpose: Stop the job
                process_running_kill_group(child.id());
            }
            // Pause briefly - Purpose: Do not spin
            std::thread::sleep(Duration::from_millis(10));
        };
        // Record success - Purpose: Exit code zero in time
        outcome.exit_success = status.success() && !outcome.timed_out;
        // Record a real interruption - Purpose: The signal that ended it was ours
        outcome.killed_by_tool = sent && status.signal() == Some(libc::SIGKILL);
        // Return what happened - Purpose: Done
        Ok(outcome)
    }
}
