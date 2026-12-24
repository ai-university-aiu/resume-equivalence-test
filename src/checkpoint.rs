// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the archive reader - Purpose: PyTorch files are archives
use crate::pickle_listing::pickle_listing_read_archive;
// Import the storage interface - Purpose: Read from any platform
use crate::storage::{ReadSeek, Storage};
// Import the strict parser - Purpose: Refuse repeated keys
use crate::strict_json::{strict_json_parse, strict_json_parse_as};
// Import the reading trait - Purpose: Read file starts
use std::io::{Read, Seek, SeekFrom};

// Name the largest safetensors header - Purpose: Bound memory use
const CHECKPOINT_HEADER_LIMIT: u64 = 100 << 20;
// Name the largest JSON file whose keys are read - Purpose: Bound memory use
pub const CHECKPOINT_JSON_LIMIT: u64 = 64 << 20;

// Define one name found inside a file - Purpose: What rules match against
#[derive(Debug, Clone, PartialEq)]
pub struct ListedKey {
    // Hold the dotted path - Purpose: The name
    pub path: String,
    // Hold whether it holds nothing - Purpose: Empty parts count as missing
    pub empty: bool,
    // Hold the tensor shape when known - Purpose: Compare checkpoints
    pub shape: Option<Vec<u64>>,
}

// Define one file of a checkpoint - Purpose: Name, size, and inner names
#[derive(Debug, Clone)]
pub struct ListedFile {
    // Hold the relative name - Purpose: Rules match it
    pub name: String,
    // Hold the size - Purpose: An empty file counts for nothing
    pub size: u64,
    // Hold the inner names - Purpose: Rules match them
    pub keys: Vec<ListedKey>,
    // Hold whether the content was understood - Purpose: Say which files were not looked into
    pub keys_read: bool,
}

// Define the shape of a listing document - Purpose: A listing made by other means
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ListingDocument {
    // Hold the version - Purpose: Must be one
    schema_version: u32,
    // Hold the files - Purpose: The listing itself
    files: Vec<ListingEntry>,
}

// Define one entry of a listing document - Purpose: A file and its key paths
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ListingEntry {
    // Hold the name - Purpose: Rules match it
    name: String,
    // Hold the size - Purpose: Required so that empty files are known
    size: u64,
    // Hold the key paths - Purpose: Optional
    #[serde(default)]
    keys: Vec<String>,
}

// Define a function that reads a listing document - Purpose: Inspect without the checkpoint
pub fn checkpoint_parse_listing(bytes: &[u8], name: &str) -> Outcome<Vec<ListedFile>> {
    // Parse the document - Purpose: Strictly
    let document: ListingDocument = strict_json_parse_as(bytes, name)?;
    // Check the version - Purpose: Refuse unknown shapes
    if document.schema_version != 1 {
        // Report it - Purpose: A schema error
        return Err(ResumeError::Configuration(format!("{name}: schema_version must be 1")));
    }
    // Convert the entries - Purpose: Listed keys are taken as filled
    Ok(document.files.into_iter().map(|entry| ListedFile { name: entry.name, size: entry.size, keys: entry.keys.into_iter().map(|path| ListedKey { path, empty: false, shape: None }).collect(), keys_read: true }).collect())
}

// Define a function that reads safetensors names - Purpose: Only the header is read
fn checkpoint_read_safetensors(reader: &mut dyn ReadSeek, size: u64, name: &str) -> Outcome<Vec<ListedKey>> {
    // Prepare the failure - Purpose: One message for damage
    let broken = || ResumeError::Unreadable(format!("{name}: damaged or truncated safetensors file"));
    // Prepare the length buffer - Purpose: The first eight bytes
    let mut start = [0u8; 8];
    // Read the length - Purpose: Too short means damaged
    reader.read_exact(&mut start).map_err(|_| broken())?;
    // Decode it - Purpose: Little endian
    let length = u64::from_le_bytes(start);
    // Check it fits - Purpose: Bounded and inside the file
    if length > CHECKPOINT_HEADER_LIMIT || length > size.saturating_sub(8) {
        // Report it - Purpose: Damaged
        return Err(broken());
    }
    // Prepare the header buffer - Purpose: Exactly the header
    let mut header = vec![0u8; length as usize];
    // Read it - Purpose: It must be complete
    reader.read_exact(&mut header).map_err(|_| broken())?;
    // Parse it - Purpose: Strictly
    let document = strict_json_parse(&header, name)?;
    // Require an object - Purpose: Names map to tensors
    let tensors = document.as_object().ok_or_else(broken)?;
    // Start the list - Purpose: One record per tensor
    let mut keys = Vec::new();
    // Visit every entry - Purpose: Skip the free form notes
    for (tensor, facts) in tensors.iter().filter(|(tensor, _)| *tensor != "__metadata__") {
        // Read where the data ends - Purpose: Detect a file cut short
        let end = facts["data_offsets"][1].as_u64().ok_or_else(broken)?;
        // Check the data is present - Purpose: A stop during a save leaves a short file
        if end > size - 8 - length {
            // Report it - Purpose: Truncated
            return Err(broken());
        }
        // Read the shape - Purpose: Compare checkpoints
        let shape = facts["shape"].as_array().map(|sizes| sizes.iter().filter_map(serde_json::Value::as_u64).collect());
        // Store the record - Purpose: Part of the listing
        keys.push(ListedKey { path: tensor.clone(), empty: false, shape });
    }
    // Return the names - Purpose: Done
    Ok(keys)
}

// Define a function that lists the names inside JSON - Purpose: Trainer state files hold counters
fn checkpoint_json_keys(value: &serde_json::Value, prefix: &str, depth: usize, keys: &mut Vec<ListedKey>) {
    // Visit objects only and not too deep - Purpose: Counters sit near the top
    let Some(object) = value.as_object().filter(|_| depth < 3 && keys.len() < 100_000) else { return };
    // Visit every pair - Purpose: Record its path
    for (name, child) in object {
        // Join the path - Purpose: Names separated by dots
        let path = if prefix.is_empty() { name.clone() } else { format!("{prefix}.{name}") };
        // Decide whether it holds nothing - Purpose: Null and empty containers
        let empty = child.is_null() || child.as_object().is_some_and(serde_json::Map::is_empty) || child.as_array().is_some_and(Vec::is_empty);
        // Store the record - Purpose: Part of the listing
        keys.push(ListedKey { path: path.clone(), empty, shape: None });
        // Go deeper - Purpose: Nested names
        checkpoint_json_keys(child, &path, depth + 1, keys);
    }
}

// Define a function that looks inside one file - Purpose: Choose the reader by name and first bytes
fn checkpoint_read_file(storage: &dyn Storage, name: &str, size: u64) -> Outcome<Option<Vec<ListedKey>>> {
    // Take the extension - Purpose: It names the usual format
    let extension = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    // Skip empty files and unknown kinds - Purpose: Nothing to read
    if size == 0 || !["safetensors", "pt", "pth", "bin", "ckpt", "json"].contains(&extension.as_str()) {
        // Answer not read - Purpose: File name rules still apply
        return Ok(None);
    }
    // Read a JSON file - Purpose: Its keys
    if extension == "json" {
        // Skip an oversized one - Purpose: Not a counter file
        if size > CHECKPOINT_JSON_LIMIT {
            // Answer not read - Purpose: Bound memory
            return Ok(None);
        }
        // Prepare the buffer - Purpose: Hold the text
        let mut bytes = Vec::new();
        // Read it - Purpose: With the limit
        storage.storage_open_file(name)?.take(CHECKPOINT_JSON_LIMIT).read_to_end(&mut bytes).map_err(|error| ResumeError::Unreadable(format!("{name}: {error}")))?;
        // Start the list - Purpose: Filled below
        let mut keys = Vec::new();
        // Parse and list - Purpose: A half written file is refused
        checkpoint_json_keys(&strict_json_parse(&bytes, name)?, "", 0, &mut keys);
        // Return the names - Purpose: Done
        return Ok(Some(keys));
    }
    // Open the binary file - Purpose: Look at its start
    let mut reader = storage.storage_open_file(name)?;
    // Read safetensors - Purpose: Header only
    if extension == "safetensors" {
        // Return its names - Purpose: Done
        return checkpoint_read_safetensors(reader.as_mut(), size, name).map(Some);
    }
    // Prepare the signature buffer - Purpose: Four bytes
    let mut signature = Vec::new();
    // Read the signature - Purpose: Recognise an archive
    reader.as_mut().take(4).read_to_end(&mut signature).map_err(|error| ResumeError::Unreadable(format!("{name}: {error}")))?;
    // Leave other layouts alone - Purpose: The old format and unrelated files are not read
    if signature != b"PK\x03\x04" {
        // Answer not read - Purpose: File name rules still apply
        return Ok(None);
    }
    // Return to the start - Purpose: The archive reader needs the whole file
    reader.seek(SeekFrom::Start(0)).map_err(|error| ResumeError::Unreadable(format!("{name}: {error}")))?;
    // Read the archive - Purpose: Name the file in any error
    pickle_listing_read_archive(reader).map(Some).map_err(|error| match error { ResumeError::Unreadable(message) => ResumeError::Unreadable(format!("{name}: {message}")), other => other })
}

// Define a function that lists a whole checkpoint - Purpose: Files and their inner names
pub fn checkpoint_read_listing(storage: &dyn Storage) -> Outcome<Vec<ListedFile>> {
    // Start the listing - Purpose: One entry per file
    let mut listing = Vec::new();
    // Visit every file - Purpose: In sorted order
    for (name, size) in storage.storage_list_files()? {
        // Look inside - Purpose: When the format is known
        let keys = checkpoint_read_file(storage, &name, size)?;
        // Store the entry - Purpose: Part of the listing
        listing.push(ListedFile { name, size, keys_read: keys.is_some(), keys: keys.unwrap_or_default() });
    }
    // Return the listing - Purpose: Done
    Ok(listing)
}
