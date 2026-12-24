// Import the finding builder - Purpose: Report differences
use crate::report::{Finding, report_finding};
// Import the ordered map - Purpose: Steps in order
use std::collections::BTreeMap;

// Define the allowed difference - Purpose: Arithmetic is not always exact
pub struct Tolerance {
    // Hold the absolute amount - Purpose: Always required
    pub absolute: f64,
    // Hold the relative amount - Purpose: Scales with the reference loss
    pub relative: f64,
}

// Define a function that counts shared steps - Purpose: Say how much was really compared
pub fn comparison_count_shared(reference: &BTreeMap<u64, f64>, resumed: &BTreeMap<u64, f64>) -> usize {
    // Count steps present in both - Purpose: Done
    resumed.keys().filter(|step| reference.contains_key(step)).count()
}

// Define a function that compares two series - Purpose: One finding per differing step
pub fn comparison_compare_steps(reference: &BTreeMap<u64, f64>, resumed: &BTreeMap<u64, f64>, tolerance: &Tolerance) -> Vec<Finding> {
    // Start the list - Purpose: Filled below
    let mut findings = Vec::new();
    // Find where the resumed series starts - Purpose: Earlier reference steps are not expected
    let first = resumed.keys().next().copied().unwrap_or(u64::MAX);
    // Check every expected reference step - Purpose: Missing and differing steps
    for (step, expected) in reference.range(first..) {
        // Look up the resumed loss - Purpose: It may be absent
        match resumed.get(step) {
            // Report an absent step - Purpose: A gap hides behaviour
            None => findings.push(report_finding("missing_step", format!("step {step} is in the reference run and not in the resumed run"), None, Some(*step))),
            // Report a loss that is not a number or is infinite - Purpose: It can never count as equal
            Some(actual) if !expected.is_finite() || !actual.is_finite() => findings.push(report_finding("non_finite_loss", format!("step {step}: reference {expected}, resumed {actual}"), None, Some(*step))),
            // Report a difference beyond both allowances - Purpose: The main check
            Some(actual) if (expected - actual).abs() > tolerance.absolute.max(tolerance.relative * expected.abs()) => findings.push(report_finding("loss_difference", format!("step {step}: reference {expected}, resumed {actual}"), None, Some(*step))),
            // Accept the step - Purpose: Equal within tolerance
            Some(_) => {}
        }
    }
    // Report resumed steps the reference never had - Purpose: The runs did not do the same work
    findings.extend(resumed.keys().filter(|step| !reference.contains_key(step)).map(|step| report_finding("unexpected_step", format!("step {step} is in the resumed run and not in the reference run"), None, Some(*step))));
    // Report an empty comparison - Purpose: Nothing compared is not success
    if comparison_count_shared(reference, resumed) == 0 {
        // Add the finding - Purpose: Say why
        findings.push(report_finding("nothing_compared", "no step is present in both runs".to_string(), None, None));
    }
    // Put the earliest step first - Purpose: It is where to look
    findings.sort_by_key(|finding| finding.step.unwrap_or(u64::MAX));
    // Return the findings - Purpose: Done
    findings
}
