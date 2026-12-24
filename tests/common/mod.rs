// Allow unused helpers - Purpose: Each test file uses only some of them
#![allow(dead_code)]
// Import the path types - Purpose: Name test folders
use std::path::{Path, PathBuf};
// Import the writing trait - Purpose: Fill archive entries
use std::io::Write;

// Define a function that makes an empty folder - Purpose: Every test works in its own place
pub fn scratch_folder(label: &str) -> PathBuf {
    // Read the clock - Purpose: Keep folder names from colliding
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    // Build the folder path under the build folder - Purpose: Leave no files elsewhere on the machine
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{label}_{}_{stamp}", std::process::id()));
    // Create the folder - Purpose: Tests write into it at once
    std::fs::create_dir_all(&folder).unwrap();
    // Return the folder - Purpose: Give it to the test
    folder
}

// Define a function that writes a short text item - Purpose: Build pickle streams by hand without any Python
fn pickle_text(stream: &mut Vec<u8>, text: &str) {
    // Write the short unicode instruction - Purpose: This is how protocol two names a key
    stream.push(b'X');
    // Write the length - Purpose: The reader needs to know where the text ends
    stream.extend((text.len() as u32).to_le_bytes());
    // Write the text - Purpose: The key itself
    stream.extend(text.as_bytes());
}

// Define a function that builds a dictionary pickle - Purpose: Make a checkpoint with chosen keys, each holding a small filled or empty dictionary
pub fn dictionary_pickle(keys: &[(&str, bool)]) -> Vec<u8> {
    // Start the stream with protocol two, an empty dictionary, and a mark - Purpose: The same opening a real save uses
    let mut stream = vec![0x80, 2, b'}', b'('];
    // Add every key - Purpose: One pair for each
    for (key, filled) in keys {
        // Write the key - Purpose: The name under test
        pickle_text(&mut stream, key);
        // Start the value dictionary - Purpose: Values are dictionaries here
        stream.push(b'}');
        // Fill the value when asked - Purpose: An empty value must count as missing
        if *filled {
            // Write one inner key - Purpose: Make the dictionary non-empty
            pickle_text(&mut stream, "inner");
            // Write the value one and set the pair - Purpose: Finish the inner dictionary
            stream.extend([b'K', 1, b's']);
        }
    }
    // Set all pairs and stop - Purpose: Close the outer dictionary
    stream.extend([b'u', b'.']);
    // Return the stream - Purpose: Give the bytes to the test
    stream
}

// Define a function that wraps a pickle in an archive - Purpose: Match the file layout of a saved PyTorch checkpoint
pub fn pickle_archive(stream: &[u8]) -> Vec<u8> {
    // Create a writer in memory - Purpose: Build the archive without a file
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    // Start the data entry - Purpose: This entry holds the object structure
    writer.start_file("archive/data.pkl", zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored)).unwrap();
    // Write the stream - Purpose: Fill the entry
    writer.write_all(stream).unwrap();
    // Finish and return the bytes - Purpose: Give the archive to the test
    writer.finish().unwrap().into_inner()
}

// Define a function that builds a safetensors file - Purpose: Test header reading with a real layout
pub fn safetensors_bytes(header: &str, data_bytes: usize) -> Vec<u8> {
    // Write the header length - Purpose: The format starts with eight bytes of length
    let mut bytes = (header.len() as u64).to_le_bytes().to_vec();
    // Write the header - Purpose: It names the tensors
    bytes.extend(header.as_bytes());
    // Write placeholder data - Purpose: Weights follow the header
    bytes.extend(vec![0u8; data_bytes]);
    // Return the file bytes - Purpose: Give them to the test
    bytes
}

// Define a function that writes a whole trainer style checkpoint folder - Purpose: Most inspect tests start from a complete one
pub fn trainer_checkpoint(folder: &Path, leave_out: &str) {
    // List the files and their contents - Purpose: One entry for each required part
    let files: [(&str, Vec<u8>); 5] = [
        // Add the weights - Purpose: A safetensors file with one tensor
        ("model.safetensors", safetensors_bytes(r#"{"layer.weight":{"dtype":"F32","shape":[2,2],"data_offsets":[0,16]}}"#, 16)),
        // Add the optimizer state - Purpose: An archive with its two usual keys
        ("optimizer.pt", pickle_archive(&dictionary_pickle(&[("state", true), ("param_groups", true)]))),
        // Add the schedule - Purpose: An archive with the position
        ("scheduler.pt", pickle_archive(&dictionary_pickle(&[("last_epoch", true)]))),
        // Add the random state - Purpose: An archive with one generator
        ("rng_state.pth", pickle_archive(&dictionary_pickle(&[("python", true)]))),
        // Add the counters - Purpose: Step and epoch live in this file
        ("trainer_state.json", br#"{"global_step":500,"epoch":1.5}"#.to_vec()),
    ];
    // Write every file that is not left out - Purpose: Tests remove one part at a time
    for (name, bytes) in files.iter().filter(|(name, _)| *name != leave_out) {
        // Write the file - Purpose: Put it in the checkpoint folder
        std::fs::write(folder.join(name), bytes).unwrap();
    }
}

// Define a function that runs the built program - Purpose: End to end tests use the real command line
pub fn run_program(folder: &Path, arguments: &[&str]) -> (i32, serde_json::Value, String) {
    // Start the program in the folder - Purpose: Relative names must resolve there
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_resume_equivalence_test")).current_dir(folder).args(arguments).output().unwrap();
    // Read the report - Purpose: Tests look at its fields
    let report = serde_json::from_slice(&output.stdout).unwrap_or(serde_json::Value::Null);
    // Return the code, the report, and the error text - Purpose: Tests check all three
    (output.status.code().unwrap_or(-1), report, String::from_utf8_lossy(&output.stderr).to_string())
}
