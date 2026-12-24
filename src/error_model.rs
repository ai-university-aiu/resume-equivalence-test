// Define the error kinds - Purpose: Each kind has its own exit code
#[derive(Debug)]
pub enum ResumeError {
    // Name the configuration kind - Purpose: Wrong arguments, rules, policy, or command
    Configuration(String),
    // Name the unreadable kind - Purpose: An input could not be read or understood
    Unreadable(String),
    // Name the internal kind - Purpose: A fault of the tool itself
    Internal(String),
}

// Name the result type - Purpose: Every fallible function answers the same way
pub type Outcome<T> = Result<T, ResumeError>;

// Define a function that gives the exit code - Purpose: Scripts act on the number
pub fn error_model_exit_code(error: &ResumeError) -> i32 {
    // Choose by kind - Purpose: Two for configuration, three for input, four for internal
    match error {
        // Answer for configuration - Purpose: Exit code two
        ResumeError::Configuration(_) => 2,
        // Answer for unreadable input - Purpose: Exit code three
        ResumeError::Unreadable(_) => 3,
        // Answer for internal faults - Purpose: Exit code four
        ResumeError::Internal(_) => 4,
    }
}

// Define a function that describes an error - Purpose: The error stream carries JSON
pub fn error_model_to_json(error: &ResumeError) -> serde_json::Value {
    // Split the kind from the message - Purpose: Report both
    let (category, message) = match error {
        // Take the configuration message - Purpose: Name the category
        ResumeError::Configuration(message) => ("configuration", message),
        // Take the unreadable message - Purpose: Name the category
        ResumeError::Unreadable(message) => ("unreadable_input", message),
        // Take the internal message - Purpose: Name the category
        ResumeError::Internal(message) => ("internal", message),
    };
    // Build the document - Purpose: A stable machine readable shape
    serde_json::json!({"schema_version": 1, "error": {"category": category, "message": message}})
}
