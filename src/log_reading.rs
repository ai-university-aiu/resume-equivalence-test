// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the pattern type - Purpose: Read plain text lines
use regex::Regex;
// Import the ordered map - Purpose: Steps in order
use std::collections::BTreeMap;

// Name the default line pattern - Purpose: A step number followed by a loss
pub const LOG_READING_DEFAULT_PATTERN: &str = r"(?i)\bstep\b\W*(?P<step>\d+)\b.*?\bloss\b\s*[=:]?\s*(?P<loss>[-+]?(?:nan|inf|\d+(?:\.\d*)?(?:e[-+]?\d+)?))";

// Define how lines are read - Purpose: Part of the run policy
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LogFormat {
    // Hold the step name in JSON and tables - Purpose: Default is step
    pub step_key: Option<String>,
    // Hold the loss name in JSON and tables - Purpose: Default is loss
    pub loss_key: Option<String>,
    // Hold the text pattern - Purpose: Needs groups named step and loss
    pub line_pattern: Option<String>,
}

// Define a reader of lines - Purpose: Remember the table header between lines
#[derive(Clone)]
pub struct LogReader {
    // Hold the step name - Purpose: For JSON and tables
    step_key: String,
    // Hold the loss name - Purpose: For JSON and tables
    loss_key: String,
    // Hold the pattern - Purpose: For plain text
    pattern: Regex,
    // Hold the table columns once seen - Purpose: Read later rows
    columns: Option<(usize, usize, usize)>,
}

// Implement the reader - Purpose: Build it and feed it lines
impl LogReader {
    // Build a reader - Purpose: Check the pattern before any run
    pub fn log_reading_new(format: &LogFormat) -> Outcome<LogReader> {
        // Compile the pattern - Purpose: A bad one is a configuration error
        let pattern = Regex::new(format.line_pattern.as_deref().unwrap_or(LOG_READING_DEFAULT_PATTERN)).map_err(|error| ResumeError::Configuration(format!("line_pattern: {error}")))?;
        // Require both groups - Purpose: Otherwise nothing could be read
        if ["step", "loss"].iter().any(|group| !pattern.capture_names().flatten().any(|name| name == *group)) {
            // Report it - Purpose: A configuration error
            return Err(ResumeError::Configuration("line_pattern needs groups named step and loss".to_string()));
        }
        // Return the reader - Purpose: With default names
        Ok(LogReader { step_key: format.step_key.clone().unwrap_or_else(|| "step".to_string()), loss_key: format.loss_key.clone().unwrap_or_else(|| "loss".to_string()), pattern, columns: None })
    }

    // Read one line - Purpose: Answer a step and loss when the line holds them
    pub fn log_reading_read_line(&mut self, line: &str) -> Option<(u64, f64)> {
        // Trim the line - Purpose: Ignore spacing
        let line = line.trim();
        // Read a JSON object line - Purpose: One record per line
        if line.starts_with('{') && let Ok(value) = serde_json::from_str::<serde_json::Value>(line) {
            // Take both fields - Purpose: Both are needed
            return Some((value.get(&self.step_key)?.as_u64()?, value.get(&self.loss_key)?.as_f64()?));
        }
        // Split at commas - Purpose: Tables
        let fields: Vec<&str> = line.split(',').map(|field| field.trim().trim_matches('"')).collect();
        // Recognise a header - Purpose: It names both columns
        if let (Some(step), Some(loss)) = (fields.iter().position(|field| *field == self.step_key), fields.iter().position(|field| *field == self.loss_key)) {
            // Remember the columns - Purpose: Read the rows that follow
            self.columns = Some((step, loss, fields.len()));
            // Answer nothing - Purpose: A header is not a record
            return None;
        }
        // Read a table row of the same width - Purpose: Both cells must be numbers
        if let Some((step, loss, width)) = self.columns && fields.len() == width && let (Ok(step), Ok(loss)) = (fields[step].parse(), fields[loss].parse()) {
            // Answer the record - Purpose: Done
            return Some((step, loss));
        }
        // Read plain text with the pattern - Purpose: The general case
        let found = self.pattern.captures(line)?;
        // Convert both groups - Purpose: Skip a line that does not convert
        Some((found.name("step")?.as_str().parse().ok()?, found.name("loss")?.as_str().parse().ok()?))
    }
}

// Define a function that reads a whole log - Purpose: A later line for a step replaces an earlier one
pub fn log_reading_read_steps(text: &str, format: &LogFormat) -> Outcome<BTreeMap<u64, f64>> {
    // Build the reader - Purpose: Fresh state
    let mut reader = LogReader::log_reading_new(format)?;
    // Read every line - Purpose: Collect the records
    Ok(text.split(['\n', '\r']).filter_map(|line| reader.log_reading_read_line(line)).collect())
}
