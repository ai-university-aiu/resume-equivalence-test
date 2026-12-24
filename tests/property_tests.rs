// Import the property testing tools - Purpose: Try many generated inputs
use proptest::prelude::*;
// Import the pieces under test - Purpose: Comparison and the key reader
use resume_equivalence_test::{comparison::*, pickle_listing::pickle_listing_read_stream};
// Import the ordered map - Purpose: Step records are ordered by step
use std::collections::BTreeMap;

// Declare the property tests - Purpose: The library generates the inputs
proptest! {
    // Define a property - Purpose: A log is always equivalent to itself
    #[test]
    fn property_a_log_equals_itself(log in prop::collection::btree_map(0u64..1000, -1.0e9f64..1.0e9, 1..50)) {
        // Compare with itself at zero tolerance - Purpose: Nothing may be reported
        prop_assert!(comparison_compare_steps(&log, &log, &Tolerance { absolute: 0.0, relative: 0.0 }).is_empty(), "a log differed from itself");
    }

    // Define a property - Purpose: A change beyond tolerance is always found
    #[test]
    fn property_a_change_beyond_tolerance_is_found(log in prop::collection::btree_map(0u64..1000, -1.0e6f64..1.0e6, 1..50), change in 0.5f64..100.0) {
        // Copy the log - Purpose: One value will be changed
        let mut other: BTreeMap<u64, f64> = log.clone();
        // Change the last value - Purpose: Larger than the tolerance
        *other.values_mut().next_back().unwrap() += change;
        // Compare - Purpose: Exactly one finding
        prop_assert_eq!(comparison_compare_steps(&log, &other, &Tolerance { absolute: 0.1, relative: 0.0 }).len(), 1, "the change was not found");
    }

    // Define a property - Purpose: Random bytes never crash the key reader
    #[test]
    fn property_random_bytes_never_crash_the_key_reader(bytes in prop::collection::vec(any::<u8>(), 0..400)) {
        // Read the bytes - Purpose: Any answer is fine as long as it returns
        let _ = pickle_listing_read_stream(&bytes);
    }

    // Define a property - Purpose: Streams made of real instructions never crash the key reader
    #[test]
    fn property_instruction_soup_never_crashes_the_key_reader(picks in prop::collection::vec(prop::sample::select(b"}])(esua.bRqhtQ\x85\x86\x87\x88\x89N\x93\x94\x81".to_vec()), 0..300)) {
        // Read the instructions - Purpose: Any answer is fine as long as it returns
        let _ = pickle_listing_read_stream(&picks);
    }
}
