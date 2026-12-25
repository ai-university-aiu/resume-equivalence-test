// Load the shared helpers - Purpose: Build checkpoint files
mod common;
// Import the helpers - Purpose: Use them by name
use common::*;
// Import the key reader - Purpose: Test it on its own
use resume_equivalence_test::pickle_listing::pickle_listing_read_stream;

// Define a test - Purpose: A complete checkpoint passes
#[test]
fn chicago_inspect_complete_checkpoint_passes() {
    // Make the folder - Purpose: Hold the checkpoint
    let folder = scratch_folder("complete");
    // Create the checkpoint folder - Purpose: Keep rules outside it
    std::fs::create_dir(folder.join("checkpoint")).unwrap();
    // Fill it completely - Purpose: Nothing is left out
    trainer_checkpoint(&folder.join("checkpoint"), "");
    // Print the default rules to a file - Purpose: Use the shipped rule set
    run_program(&folder, &["default_rules", "--framework", "hugging_face_trainer", "--output", "rules.json"]);
    // Inspect the checkpoint - Purpose: Run the real command
    let (code, report, _) = run_program(&folder, &["inspect", "--checkpoint", "checkpoint", "--rules", "rules.json"]);
    // Check the outcome - Purpose: Success and the complete verdict
    assert_eq!((code, report["verdict"].as_str()), (0, Some("complete")), "{report}");
}

// Define a test - Purpose: A missing optimizer file is named
#[test]
fn chicago_inspect_missing_optimizer_is_named() {
    // Make the folder - Purpose: Hold the checkpoint
    let folder = scratch_folder("missing");
    // Fill the folder without the optimizer - Purpose: The classic mistake
    trainer_checkpoint(&folder, "optimizer.pt");
    // Print the default rules elsewhere - Purpose: Use the shipped rule set
    let rules = scratch_folder("missing_rules").join("rules.json");
    // Write the rules - Purpose: The inspect command reads a file
    run_program(&folder, &["default_rules", "--framework", "hugging_face_trainer", "--output", rules.to_str().unwrap()]);
    // Inspect the checkpoint - Purpose: Run the real command
    let (code, report, _) = run_program(&folder, &["inspect", "--checkpoint", ".", "--rules", rules.to_str().unwrap()]);
    // Check the exit code - Purpose: A missing part is a finding
    assert_eq!(code, 1, "{report}");
    // Check the named part - Purpose: The user must learn what is missing
    assert_eq!(report["findings"][0]["part"], "optimizer_state");
    // Check there is only one finding - Purpose: The other parts are present
    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
}

// Define a test - Purpose: An empty value counts as missing
#[test]
fn chicago_inspect_empty_key_counts_as_missing() {
    // Make the folder - Purpose: Hold the checkpoint
    let folder = scratch_folder("empty_key");
    // Write a single file checkpoint with an empty optimizer - Purpose: Present but holding nothing
    std::fs::write(folder.join("last.pt"), pickle_archive(&dictionary_pickle(&[("model", true), ("optimizer", false), ("scheduler", true), ("rng_state", true), ("step", true), ("epoch", true)]))).unwrap();
    // Write the rules elsewhere - Purpose: Use the shipped rule set
    let rules = scratch_folder("empty_key_rules").join("rules.json");
    // Print the rules - Purpose: The inspect command reads a file
    run_program(&folder, &["default_rules", "--framework", "pytorch_dictionary", "--output", rules.to_str().unwrap()]);
    // Inspect the single file - Purpose: A file location is allowed
    let (code, report, _) = run_program(&folder, &["inspect", "--checkpoint", "last.pt", "--rules", rules.to_str().unwrap()]);
    // Check the outcome - Purpose: Only the optimizer is missing
    assert_eq!((code, report["findings"][0]["part"].as_str()), (1, Some("optimizer_state")), "{report}");
}

// Define a test - Purpose: A hostile pickle runs nothing
#[test]
fn chicago_inspect_hostile_pickle_runs_nothing() {
    // Make the folder - Purpose: The marker file would appear here
    let folder = scratch_folder("hostile");
    // Name the marker - Purpose: Its existence would prove code ran
    let marker = folder.join("ran");
    // Build a stream that calls the system shell when loaded - Purpose: The classic attack
    let mut stream = b"\x80\x02}(X\x05\x00\x00\x00modelcos\nsystem\nX".to_vec();
    // Build the shell command - Purpose: It would create the marker
    let command = format!("touch {}", marker.display());
    // Add the command length - Purpose: Complete the text item
    stream.extend((command.len() as u32).to_le_bytes());
    // Add the command - Purpose: The argument of the call
    stream.extend(command.as_bytes());
    // Call it and close the dictionary - Purpose: Finish the hostile stream
    stream.extend(b"\x85Ru.");
    // Read the key names - Purpose: This must only read
    let keys = pickle_listing_read_stream(&stream).unwrap();
    // Check the key is listed - Purpose: Reading still works
    assert!(keys.iter().any(|key| key.path == "model"));
    // Check nothing ran - Purpose: The promise of the tool
    assert!(!marker.exists());
}

// Define a test - Purpose: Broken input is refused with the right code
#[test]
fn chicago_inspect_broken_archive_and_duplicate_keys_are_refused() {
    // Make the folder - Purpose: Hold the inputs
    let folder = scratch_folder("broken");
    // Write a truncated archive - Purpose: A half saved file after a stop
    std::fs::write(folder.join("half.pt"), &pickle_archive(&dictionary_pickle(&[("model", true)]))[..30]).unwrap();
    // Write rules with a repeated key - Purpose: The tool refuses these
    std::fs::write(folder.join("repeated.json"), r#"{"schema_version":1,"schema_version":1,"name":"x","required_parts":[]}"#).unwrap();
    // Write good rules - Purpose: Needed to reach the checkpoint
    std::fs::write(folder.join("good.json"), r#"{"schema_version":1,"name":"x","required_parts":[{"part":"model","any_of":[{"file":"*"}]}]}"#).unwrap();
    // Inspect the truncated file - Purpose: It cannot be read
    assert_eq!(run_program(&folder, &["inspect", "--checkpoint", "half.pt", "--rules", "good.json"]).0, 3);
    // Inspect with the repeated key - Purpose: A schema error
    assert_eq!(run_program(&folder, &["inspect", "--checkpoint", "half.pt", "--rules", "repeated.json"]).0, 2);
    // Inspect a location that is not there - Purpose: Unreadable input
    assert_eq!(run_program(&folder, &["inspect", "--checkpoint", "absent", "--rules", "good.json"]).0, 3);
}

// Define a test - Purpose: A listing made elsewhere can be inspected
#[test]
fn chicago_inspect_accepts_a_checkpoint_listing() {
    // Make the folder - Purpose: Hold the inputs
    let folder = scratch_folder("listing");
    // Write a listing - Purpose: File names and keys without any checkpoint
    std::fs::write(folder.join("listing.json"), r#"{"schema_version":1,"files":[{"name":"last.ckpt","size":10,"keys":["state_dict","global_step"]}]}"#).unwrap();
    // Write rules - Purpose: Ask for two parts, one absent
    std::fs::write(folder.join("rules.json"), r#"{"schema_version":1,"name":"x","required_parts":[{"part":"weights","any_of":[{"file":"*.ckpt","key":"state_dict"}]},{"part":"optimizer","any_of":[{"file":"*.ckpt","key":"optimizer_states"}]}]}"#).unwrap();
    // Inspect the listing - Purpose: Run the real command
    let (code, report, _) = run_program(&folder, &["inspect", "--listing", "listing.json", "--rules", "rules.json"]);
    // Check the outcome - Purpose: Exactly the absent part
    assert_eq!((code, report["findings"][0]["part"].as_str()), (1, Some("optimizer")), "{report}");
}

// Define a test - Purpose: Streams written by Python's own saver are read, with keys and shapes
#[test]
fn chicago_inspect_reads_streams_written_by_the_python_saver() {
    // Check both protocols - Purpose: Older and newer instructions
    for name in ["protocol_2.pt", "protocol_4.pt"] {
        // Open the fixture - Purpose: Made by the script beside it
        let file = std::fs::File::open(format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap();
        // Read the keys - Purpose: Without unpickling
        let keys = resume_equivalence_test::pickle_listing::pickle_listing_read_archive(file).unwrap();
        // Define a lookup - Purpose: Find one path
        let find = |path: &str| keys.iter().find(|key| key.path == path).unwrap_or_else(|| panic!("{name}: {path} missing"));
        // Check a tensor shape - Purpose: From the builder arguments
        assert_eq!(find("model.layer.weight").shape, Some(vec![3, 2]));
        // Check nested optimizer state and emptiness - Purpose: Rules depend on both
        assert!(!find("optimizer.state.0.exp_avg").empty && !find("optimizer.param_groups.0.lr").empty && find("scheduler").empty && !find("step").empty);
    }
}

// Define a test - Purpose: Common key names used by real training scripts count
#[test]
fn chicago_inspect_common_key_names_are_accepted() {
    // List two ordinary layouts - Purpose: Both were reported as missing parts that were saved
    let layouts: [&[&str]; 2] = [&["weights", "optimizer_state", "scheduler_state", "rng", "step", "epoch"], &["model_state", "optimizer_state", "lr_scheduler_state_dict", "rng", "step", "epoch"]];
    // Check each layout - Purpose: Every saved part must be found
    for (number, names) in layouts.iter().enumerate() {
        // Make the folder - Purpose: Hold the checkpoint
        let folder = scratch_folder(&format!("common_names_{number}"));
        // Fill every key - Purpose: Nothing is empty
        let keys: Vec<(&str, bool)> = names.iter().map(|name| (*name, true)).collect();
        // Write the checkpoint - Purpose: A single archive file
        std::fs::write(folder.join("last.pt"), pickle_archive(&dictionary_pickle(&keys))).unwrap();
        // Print the default rules - Purpose: Use the shipped rule set
        run_program(&folder, &["default_rules", "--framework", "pytorch_dictionary", "--output", "rules.json"]);
        // Inspect the file - Purpose: Run the real command
        let (code, report, _) = run_program(&folder, &["inspect", "--checkpoint", "last.pt", "--rules", "rules.json"]);
        // Check the outcome - Purpose: Nothing is missing
        assert_eq!((code, report["verdict"].as_str()), (0, Some("complete")), "{report}");
    }
}

// Define a test - Purpose: A file that is only the weights has its weights
#[test]
fn chicago_inspect_bare_weights_are_weights() {
    // Make the folder - Purpose: Hold the file
    let folder = scratch_folder("bare_weights");
    // Write layer names at the top level - Purpose: The layout of a saved state dictionary
    std::fs::write(folder.join("last.pt"), pickle_archive(&dictionary_pickle(&[("layer.weight", true), ("layer.bias", true)]))).unwrap();
    // Print the default rules - Purpose: Use the shipped rule set
    run_program(&folder, &["default_rules", "--framework", "pytorch_dictionary", "--output", "rules.json"]);
    // Inspect the file - Purpose: Run the real command
    let (_, report, _) = run_program(&folder, &["inspect", "--checkpoint", "last.pt", "--rules", "rules.json"]);
    // Collect the missing parts - Purpose: Weights must not be among them
    let missing: Vec<&str> = report["findings"].as_array().unwrap().iter().map(|finding| finding["part"].as_str().unwrap()).collect();
    // Check the rest is still reported - Purpose: Only the weights are present
    assert_eq!(missing, ["optimizer_state", "learning_rate_schedule", "random_generator_state", "step_counter", "data_position"]);
}

// Define a function that writes a short text item - Purpose: Match the key-writing convention common::pickle_text uses, kept private to this file
fn text_item(stream: &mut Vec<u8>, text: &str) {
    // Write the short unicode instruction - Purpose: This is how protocol two names a key
    stream.push(b'X');
    // Write the length - Purpose: The reader needs to know where the text ends
    stream.extend((text.len() as u32).to_le_bytes());
    // Write the text - Purpose: The key itself
    stream.extend(text.as_bytes());
}
// Define a function that writes a named global with no arguments and reduces it - Purpose: A custom object pickled with __reduce__ returning (Class, ())
fn reduced_with_no_arguments(stream: &mut Vec<u8>, name: &str) {
    // Note the class by name only - Purpose: Nothing is ever imported or called
    stream.push(b'c');
    // Write the module line - Purpose: GLOBAL takes two newline-terminated lines
    stream.extend(b"__main__\n");
    // Write the class name line - Purpose: The second line
    stream.extend(format!("{name}\n").as_bytes());
    // Push an empty tuple as the constructor arguments - Purpose: Zero captured state
    stream.push(b')');
    // Stand in for the call - Purpose: Becomes an opaque object with no shape and no pairs
    stream.push(b'R');
}
// Define a function that writes a named global with one argument and reduces it - Purpose: A custom object whose __reduce__ carries real, unmodeled state
fn reduced_with_one_argument(stream: &mut Vec<u8>, name: &str) {
    // Note the class by name only - Purpose: Nothing is ever imported or called
    stream.push(b'c');
    // Write the module line - Purpose: GLOBAL takes two newline-terminated lines
    stream.extend(b"__main__\n");
    // Write the class name line - Purpose: The second line
    stream.extend(format!("{name}\n").as_bytes());
    // Push a one byte number - Purpose: The one constructor argument
    stream.extend([b'K', 7]);
    // Build a one item tuple from it - Purpose: REDUCE takes exactly one tuple of arguments
    stream.push(0x85);
    // Stand in for the call - Purpose: Becomes an opaque object that carries real, unmodeled state
    stream.push(b'R');
}

// Define a test - Purpose: A custom object pickled with zero captured state counts as missing
#[test]
fn chicago_inspect_reduced_object_with_no_state_counts_as_missing() {
    // Make the folder - Purpose: Hold the checkpoint
    let folder = scratch_folder("reduced_empty");
    // Build the stream by hand - Purpose: No torch or Python needed
    let mut stream = vec![0x80, 2, b'}', b'('];
    // Write the sampler key - Purpose: The part under test
    text_item(&mut stream, "sampler");
    // Give it a custom object with no captured state at all - Purpose: The silent resume gap this test locks in
    reduced_with_no_arguments(&mut stream, "EmptySampler");
    // Set the pair and stop - Purpose: Close the single-entry dictionary
    stream.extend([b'u', b'.']);
    // Write the checkpoint file - Purpose: A single archive file
    std::fs::write(folder.join("last.pt"), pickle_archive(&stream)).unwrap();
    // Write a rule that only the sampler key can satisfy - Purpose: Isolate the one key under test
    std::fs::write(folder.join("rules.json"), r#"{"schema_version":1,"name":"reduced","required_parts":[{"part":"data_position","any_of":[{"file":"*","key":"sampler"}]}]}"#).unwrap();
    // Inspect the file - Purpose: Run the real command
    let (code, report, _) = run_program(&folder, &["inspect", "--checkpoint", "last.pt", "--rules", "rules.json"]);
    // Check the outcome - Purpose: A sampler with no state must count as missing, not present
    assert_eq!((code, report["findings"][0]["part"].as_str()), (1, Some("data_position")), "{report}");
}

// Define a test - Purpose: A custom object whose constructor carries real state the tool does not model is still present
#[test]
fn chicago_inspect_reduced_object_with_unmodeled_state_is_present() {
    // Make the folder - Purpose: Hold the checkpoint
    let folder = scratch_folder("reduced_argument");
    // Build the stream by hand - Purpose: No torch or Python needed
    let mut stream = vec![0x80, 2, b'}', b'('];
    // Write the sampler key - Purpose: The part under test
    text_item(&mut stream, "sampler");
    // Give it a custom object whose constructor received a real argument - Purpose: This tool never reads what it means, but it is not nothing
    reduced_with_one_argument(&mut stream, "PositionedSampler");
    // Set the pair and stop - Purpose: Close the single-entry dictionary
    stream.extend([b'u', b'.']);
    // Write the checkpoint file - Purpose: A single archive file
    std::fs::write(folder.join("last.pt"), pickle_archive(&stream)).unwrap();
    // Write the same rule as the companion test - Purpose: Isolate the one key under test
    std::fs::write(folder.join("rules.json"), r#"{"schema_version":1,"name":"reduced","required_parts":[{"part":"data_position","any_of":[{"file":"*","key":"sampler"}]}]}"#).unwrap();
    // Inspect the file - Purpose: Run the real command
    let (code, report, _) = run_program(&folder, &["inspect", "--checkpoint", "last.pt", "--rules", "rules.json"]);
    // Check the outcome - Purpose: A real, if unmodeled, constructor argument must not be mistaken for emptiness
    assert_eq!((code, report["verdict"].as_str()), (0, Some("complete")), "{report}");
}

// Define a function that writes a zero argument construction followed by a slots style BUILD state - Purpose: A real object with __slots__, as a real Python pickler writes it
fn constructed_then_given_one_slot(stream: &mut Vec<u8>, name: &str) {
    // Note the class by name only - Purpose: Nothing is ever imported or called
    stream.push(b'c');
    // Write the module line - Purpose: GLOBAL takes two newline-terminated lines
    stream.extend(b"__main__\n");
    // Write the class name line - Purpose: The second line
    stream.extend(format!("{name}\n").as_bytes());
    // Push an empty tuple as the constructor arguments - Purpose: NEWOBJ takes zero captured state here
    stream.push(b')');
    // Stand in for the construction - Purpose: Becomes an opaque object with no shape and no pairs yet
    stream.push(0x81);
    // Push the plain dictionary half of the state as none - Purpose: A slots only object has no __dict__ entries
    stream.push(b'N');
    // Open the slots half as a dictionary - Purpose: One real attribute
    stream.push(b'}');
    // Write the attribute name - Purpose: The one slot given a value
    text_item(stream, "x");
    // Push its number and set it - Purpose: A real, present value
    stream.extend([b'K', 5, b's']);
    // Join both halves into the two part state BUILD expects - Purpose: dict_state, slots_state
    stream.push(0x86);
    // Apply the state - Purpose: The real gap this test locks in
    stream.push(b'b');
}

// Define a test - Purpose: A slots only object given one real attribute through BUILD counts as present
#[test]
fn chicago_inspect_slots_object_with_one_attribute_is_present() {
    // Make the folder - Purpose: Hold the checkpoint
    let folder = scratch_folder("slots_present");
    // Build the stream by hand - Purpose: No torch or Python needed
    let mut stream = vec![0x80, 2, b'}', b'('];
    // Write the sampler key - Purpose: The part under test
    text_item(&mut stream, "sampler");
    // Give it a slots only object with one real attribute - Purpose: An independent review found this silently read as empty
    constructed_then_given_one_slot(&mut stream, "EmptySampler");
    // Set the pair and stop - Purpose: Close the single-entry dictionary
    stream.extend([b'u', b'.']);
    // Write the checkpoint file - Purpose: A single archive file
    std::fs::write(folder.join("last.pt"), pickle_archive(&stream)).unwrap();
    // Write the same rule as the companion tests - Purpose: Isolate the one key under test
    std::fs::write(folder.join("rules.json"), r#"{"schema_version":1,"name":"slots","required_parts":[{"part":"data_position","any_of":[{"file":"*","key":"sampler"}]}]}"#).unwrap();
    // Inspect the file - Purpose: Run the real command
    let (code, report, _) = run_program(&folder, &["inspect", "--checkpoint", "last.pt", "--rules", "rules.json"]);
    // Check the outcome - Purpose: A real slot value must not be mistaken for emptiness
    assert_eq!((code, report["verdict"].as_str()), (0, Some("complete")), "{report}");
}

// Define a test - Purpose: A slots only object given truly nothing by BUILD still counts as missing
#[test]
fn chicago_inspect_slots_object_with_no_attributes_counts_as_missing() {
    // Make the folder - Purpose: Hold the checkpoint
    let folder = scratch_folder("slots_empty");
    // Build the stream by hand - Purpose: No torch or Python needed
    let mut stream = vec![0x80, 2, b'}', b'('];
    // Write the sampler key - Purpose: The part under test
    text_item(&mut stream, "sampler");
    // Note the class by name only - Purpose: Nothing is ever imported or called
    stream.push(b'c');
    // Write the module and class name lines - Purpose: GLOBAL takes two newline-terminated lines
    stream.extend(b"__main__\nEmptySampler\n");
    // Push an empty tuple as the constructor arguments - Purpose: Zero captured state
    stream.push(b')');
    // Stand in for the construction - Purpose: Becomes an opaque object with no shape and no pairs yet
    stream.push(0x81);
    // Push both halves of the state as none and an empty dictionary - Purpose: A slots object with no attribute ever set
    stream.extend([b'N', b'}']);
    // Join both halves into the two part state BUILD expects - Purpose: dict_state, slots_state
    stream.push(0x86);
    // Apply the state - Purpose: Truly nothing this time
    stream.push(b'b');
    // Set the pair and stop - Purpose: Close the single-entry dictionary
    stream.extend([b'u', b'.']);
    // Write the checkpoint file - Purpose: A single archive file
    std::fs::write(folder.join("last.pt"), pickle_archive(&stream)).unwrap();
    // Write the same rule as the companion tests - Purpose: Isolate the one key under test
    std::fs::write(folder.join("rules.json"), r#"{"schema_version":1,"name":"slots","required_parts":[{"part":"data_position","any_of":[{"file":"*","key":"sampler"}]}]}"#).unwrap();
    // Inspect the file - Purpose: Run the real command
    let (code, report, _) = run_program(&folder, &["inspect", "--checkpoint", "last.pt", "--rules", "rules.json"]);
    // Check the outcome - Purpose: The two part shape must not, by itself, excuse real emptiness
    assert_eq!((code, report["findings"][0]["part"].as_str()), (1, Some("data_position")), "{report}");
}
