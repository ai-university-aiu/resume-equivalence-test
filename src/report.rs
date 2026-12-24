// Import the writing trait - Purpose: Reports become JSON
use serde::Serialize;

// Define one problem - Purpose: Every finding has the same fields
#[derive(Debug, Clone, Default, Serialize)]
pub struct Finding {
    // Hold the kind - Purpose: A stable word that scripts can match
    pub kind: String,
    // Hold the sentence - Purpose: Tell a person what happened
    pub detail: String,
    // Hold the part when one is concerned - Purpose: Name what is missing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    // Hold the step when one is concerned - Purpose: Name where it happened
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<u64>,
}

// Define a whole answer - Purpose: One shape for every command
#[derive(Debug, Serialize)]
pub struct Report {
    // Hold the shape version - Purpose: Readers can check it
    pub schema_version: u32,
    // Hold the tool name - Purpose: Say who wrote the report
    pub tool: String,
    // Hold the command - Purpose: Say what was asked
    pub command: String,
    // Hold the verdict - Purpose: One word summary
    pub verdict: String,
    // Hold the problems - Purpose: Empty means success
    pub findings: Vec<Finding>,
    // Hold the extra facts - Purpose: Numbers the reader may want
    pub details: serde_json::Value,
}

// Define a function that builds a finding - Purpose: Keep callers short
pub fn report_finding(kind: &str, detail: String, part: Option<&str>, step: Option<u64>) -> Finding {
    // Build the finding - Purpose: Copy the texts
    Finding { kind: kind.to_string(), detail, part: part.map(str::to_string), step }
}

// Define a function that builds a report - Purpose: The verdict follows from the findings
pub fn report_new(command: &str, passing: &str, failing: &str, findings: Vec<Finding>, details: serde_json::Value) -> Report {
    // Choose the verdict - Purpose: No findings means the passing word
    let verdict = if findings.is_empty() { passing } else { failing };
    // Build the report - Purpose: Fill the fixed fields
    Report { schema_version: 1, tool: "resume_equivalence_test".to_string(), command: command.to_string(), verdict: verdict.to_string(), findings, details }
}
