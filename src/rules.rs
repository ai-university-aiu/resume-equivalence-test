// Import the listing record - Purpose: Rules are applied to it
use crate::checkpoint::ListedFile;
// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the finding builder - Purpose: Report missing parts
use crate::report::{Finding, report_finding};
// Import the strict parser - Purpose: Refuse repeated keys
use crate::strict_json::strict_json_parse_as;
// Import the serde traits - Purpose: Read and print rule sets
use serde::{Deserialize, Serialize};

// Define a rule set - Purpose: What a resumable checkpoint must hold
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSet {
    // Hold the version - Purpose: Must be one
    pub schema_version: u32,
    // Hold the name - Purpose: Shown in reports
    pub name: String,
    // Hold the parts - Purpose: Each must be found
    pub required_parts: Vec<RequiredPart>,
}

// Define one required part - Purpose: A name and ways to recognise it
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RequiredPart {
    // Hold the part name - Purpose: Shown when missing
    pub part: String,
    // Hold the matchers - Purpose: Any one is enough
    pub any_of: Vec<Matcher>,
}

// Define one way to recognise a part - Purpose: A file pattern and maybe a key pattern
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Matcher {
    // Hold the file pattern - Purpose: A star matches any run of characters
    pub file: String,
    // Hold the key pattern - Purpose: Optional
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

// Define a function that reads a rule set - Purpose: From the user's file
pub fn rules_parse(bytes: &[u8], name: &str) -> Outcome<RuleSet> {
    // Parse strictly - Purpose: Refuse unknown fields and repeated keys
    let rules: RuleSet = strict_json_parse_as(bytes, name).map_err(|error| match error { ResumeError::Unreadable(message) => ResumeError::Configuration(message), other => other })?;
    // Refuse empty or unknown shapes - Purpose: A rule set that asks nothing would always pass
    if rules.schema_version != 1 || rules.required_parts.is_empty() || rules.required_parts.iter().any(|part| part.any_of.is_empty()) {
        // Report it - Purpose: A schema error
        return Err(ResumeError::Configuration(format!("{name}: need schema_version 1 and at least one part with at least one matcher")));
    }
    // Return the rules - Purpose: Done
    Ok(rules)
}

// Define a function that gives a shipped rule set - Purpose: Documented starting points
pub fn rules_default(name: &str) -> Outcome<&'static str> {
    // Choose by name - Purpose: Three are shipped
    match name {
        // Give the trainer folder rules - Purpose: One folder per checkpoint
        "hugging_face_trainer" => Ok(include_str!("../rules/hugging_face_trainer.json")),
        // Give the single dictionary rules - Purpose: One file holding a dictionary
        "pytorch_dictionary" => Ok(include_str!("../rules/pytorch_dictionary.json")),
        // Give the Lightning rules - Purpose: Its checkpoint files
        "pytorch_lightning" => Ok(include_str!("../rules/pytorch_lightning.json")),
        // Refuse other names - Purpose: List the choices
        other => Err(ResumeError::Configuration(format!("unknown rule set {other}; choose hugging_face_trainer, pytorch_dictionary, or pytorch_lightning"))),
    }
}

// Define a function that matches a star pattern - Purpose: Names of shards and ranks vary
pub fn rules_match_pattern(pattern: &str, text: &str) -> bool {
    // Split at the stars - Purpose: The fixed pieces must appear in order
    let pieces: Vec<&str> = pattern.split('*').collect();
    // Handle a pattern without stars - Purpose: Exact equality
    if pieces.len() == 1 {
        // Compare whole names - Purpose: Done
        return pattern == text;
    }
    // Require the first piece at the start - Purpose: Anchor the pattern
    let Some(mut rest) = text.strip_prefix(pieces[0]) else { return false };
    // Find every middle piece in order - Purpose: Leftmost match is enough
    for piece in &pieces[1..pieces.len() - 1] {
        // Locate the piece - Purpose: It must appear
        let Some(position) = rest.find(piece) else { return false };
        // Continue after it - Purpose: Keep order
        rest = &rest[position + piece.len()..];
    }
    // Require the last piece at the end - Purpose: Anchor the pattern
    rest.ends_with(pieces[pieces.len() - 1])
}

// Define a function that applies a rule set - Purpose: One finding per missing part
pub fn rules_apply(listing: &[ListedFile], rules: &RuleSet) -> Vec<Finding> {
    // Check every part - Purpose: In rule order
    rules.required_parts.iter().filter(|part| {
        // Keep the part when no matcher finds it - Purpose: That makes it missing
        !part.any_of.iter().any(|matcher| {
            // Look at nonempty files with a fitting name - Purpose: An empty file holds nothing
            listing.iter().filter(|file| file.size > 0).filter(|file| {
                // Match the whole name or its last piece - Purpose: Nested folders still match
                rules_match_pattern(&matcher.file, &file.name) || rules_match_pattern(&matcher.file, file.name.rsplit('/').next().unwrap_or(""))
            // Require a filled key when the matcher names one - Purpose: The content must be there
            }).any(|file| matcher.key.as_ref().is_none_or(|pattern| file.keys.iter().any(|key| !key.empty && rules_match_pattern(pattern, &key.path))))
        })
    // Turn each missing part into a finding - Purpose: Name it
    }).map(|part| report_finding("missing_part", format!("no file or key satisfies the required part {}", part.part), Some(&part.part), None)).collect()
}
