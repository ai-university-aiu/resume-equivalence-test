// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the log format - Purpose: Part of the policy
use crate::log_reading::{LogFormat, LogReader};
// Import the strict parser - Purpose: Refuse repeated keys
use crate::strict_json::strict_json_parse_as;

// Name the longest allowed timeout - Purpose: Thirty days
const POLICY_TIMEOUT_LIMIT: u64 = 30 * 24 * 3600;

// Define the default timeout - Purpose: One hour per phase
fn policy_default_timeout() -> u64 {
    // Answer the seconds - Purpose: Documented
    3600
}

// Define the run policy - Purpose: How the three runs are judged
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunPolicy {
    // Hold the version - Purpose: Must be one
    pub schema_version: u32,
    // Hold the absolute tolerance - Purpose: Required
    pub tolerance: f64,
    // Hold the relative tolerance - Purpose: Zero unless given
    #[serde(default)]
    pub relative_tolerance: f64,
    // Hold the resume command - Purpose: Same command unless given
    #[serde(default)]
    pub resume_command: Option<String>,
    // Hold the log format - Purpose: How lines are read
    #[serde(default)]
    pub log: LogFormat,
    // Hold the time limit of each phase - Purpose: A hung job must end
    #[serde(default = "policy_default_timeout")]
    pub timeout_seconds: u64,
    // Hold the checkpoint folder inside the run folder - Purpose: Compare checkpoint contents
    #[serde(default)]
    pub checkpoint_folder: Option<String>,
    // Hold a rule set file - Purpose: Inspect the checkpoint left by the kill
    #[serde(default)]
    pub rules_file: Option<String>,
}

// Define a function that reads a policy - Purpose: Check every value before any run
pub fn policy_parse(bytes: &[u8]) -> Outcome<RunPolicy> {
    // Parse strictly - Purpose: Refuse unknown fields and repeated keys
    let policy: RunPolicy = strict_json_parse_as(bytes, "policy").map_err(|error| match error { ResumeError::Unreadable(message) => ResumeError::Configuration(message), other => other })?;
    // Check the version and the tolerances - Purpose: Negative or missing tolerances are meaningless
    if policy.schema_version != 1 || [policy.tolerance, policy.relative_tolerance].iter().any(|value| !value.is_finite() || *value < 0.0) {
        // Report it - Purpose: A schema error
        return Err(ResumeError::Configuration("policy: need schema_version 1 and tolerances of zero or more".to_string()));
    }
    // Check the time limit - Purpose: Positive and bounded
    if policy.timeout_seconds == 0 || policy.timeout_seconds > POLICY_TIMEOUT_LIMIT {
        // Report it - Purpose: A schema error
        return Err(ResumeError::Configuration("policy: timeout_seconds must be from 1 to 2592000".to_string()));
    }
    // Require a folder for the rules - Purpose: The rules need something to inspect
    if policy.rules_file.is_some() && policy.checkpoint_folder.is_none() {
        // Report it - Purpose: A schema error
        return Err(ResumeError::Configuration("policy: rules_file needs checkpoint_folder".to_string()));
    }
    // Check the log format - Purpose: Fail before starting the job
    LogReader::log_reading_new(&policy.log)?;
    // Return the policy - Purpose: Done
    Ok(policy)
}
