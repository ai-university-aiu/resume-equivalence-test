// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the reading traits - Purpose: Files are read at any position
use std::io::{Read, Seek};
// Import the path types - Purpose: Name local files
use std::path::{Path, PathBuf};

// Name the largest file count - Purpose: Refuse absurd checkpoints
pub const STORAGE_FILE_LIMIT: usize = 100_000;
// Name the deepest folder nesting - Purpose: Stop runaway walks
const STORAGE_DEPTH_LIMIT: usize = 32;

// Define a readable and seekable source - Purpose: Archive readers need both
pub trait ReadSeek: Read + Seek {}
// Give the name to every such source - Purpose: Files and cloud readers both qualify
impl<T: Read + Seek> ReadSeek for T {}

// Define what storage can do - Purpose: The checkpoint reader does not care where files live
pub trait Storage {
    // List names and sizes under the location - Purpose: Know what is there
    fn storage_list_files(&self) -> Outcome<Vec<(String, u64)>>;
    // Open one listed file - Purpose: Read its bytes
    fn storage_open_file(&self, name: &str) -> Outcome<Box<dyn ReadSeek>>;
}

// Define local storage - Purpose: A folder or one file on this machine
pub struct LocalStorage {
    // Hold the location - Purpose: All names are relative to it
    root: PathBuf,
}

// Define a function that walks a folder - Purpose: Sharded checkpoints nest files
fn storage_walk(folder: &Path, prefix: &str, depth: usize, files: &mut Vec<(String, u64)>) -> Outcome<()> {
    // Refuse deep nesting - Purpose: Stop loops
    if depth > STORAGE_DEPTH_LIMIT {
        // Report it - Purpose: The input is not a sane checkpoint
        return Err(ResumeError::Unreadable(format!("{}: folders are nested too deeply", folder.display())));
    }
    // Open the folder - Purpose: Read its entries
    let entries = std::fs::read_dir(folder).map_err(|error| ResumeError::Unreadable(format!("{}: {error}", folder.display())))?;
    // Visit every entry - Purpose: Collect files
    for entry in entries {
        // Read the entry - Purpose: A failure means the folder is unreadable
        let entry = entry.map_err(|error| ResumeError::Unreadable(format!("{}: {error}", folder.display())))?;
        // Build the relative name - Purpose: Always use forward slashes
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        // Learn the entry kind without following links - Purpose: Linked folders could loop
        let kind = entry.file_type().map_err(|error| ResumeError::Unreadable(format!("{name}: {error}")))?;
        // Walk into a real folder - Purpose: Collect nested files
        if kind.is_dir() {
            // Recurse - Purpose: One level deeper
            storage_walk(&entry.path(), &format!("{name}/"), depth + 1, files)?;
        // Otherwise record a file - Purpose: Links to files are followed for their size
        } else if let Ok(metadata) = std::fs::metadata(entry.path()) && metadata.is_file() {
            // Keep the name and size - Purpose: Part of the listing
            files.push((name, metadata.len()));
        }
        // Stop when there are too many - Purpose: Bound the work
        if files.len() > STORAGE_FILE_LIMIT {
            // Report it - Purpose: The limit is documented
            return Err(ResumeError::Unreadable("the checkpoint holds too many files".to_string()));
        }
    }
    // Finish the folder - Purpose: All entries were visited
    Ok(())
}

// Implement storage for the local machine - Purpose: The default path
impl Storage for LocalStorage {
    // List the files - Purpose: A single file lists itself
    fn storage_list_files(&self) -> Outcome<Vec<(String, u64)>> {
        // Look at the location - Purpose: It must exist
        let metadata = std::fs::metadata(&self.root).map_err(|error| ResumeError::Unreadable(format!("{}: {error}", self.root.display())))?;
        // Handle a single file - Purpose: Its name is its own file name
        if metadata.is_file() {
            // Take the file name - Purpose: Rules match on names
            let name = self.root.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
            // Return the one entry - Purpose: Done
            return Ok(vec![(name, metadata.len())]);
        }
        // Start the list - Purpose: Filled by the walk
        let mut files = Vec::new();
        // Walk the folder - Purpose: Collect everything
        storage_walk(&self.root, "", 0, &mut files)?;
        // Sort the list - Purpose: The same input gives the same report
        files.sort();
        // Return the list - Purpose: Done
        Ok(files)
    }

    // Open one file - Purpose: Read it at any position
    fn storage_open_file(&self, name: &str) -> Outcome<Box<dyn ReadSeek>> {
        // Choose the path - Purpose: A single file location is the file itself
        let path = if self.root.is_file() { self.root.clone() } else { self.root.join(name) };
        // Open the file - Purpose: A failure is unreadable input
        let file = std::fs::File::open(&path).map_err(|error| ResumeError::Unreadable(format!("{}: {error}", path.display())))?;
        // Return it - Purpose: As a general source
        Ok(Box::new(file))
    }
}

// Define a function that opens a location - Purpose: Choose local or cloud by the address form
pub fn storage_open_location(location: &str) -> Outcome<Box<dyn Storage>> {
    // Treat an address with a scheme as cloud - Purpose: gs, s3, and abfss addresses
    if location.contains("://") {
        // Hand over to the cloud adapter - Purpose: It exists only with the feature
        return storage_open_cloud(location);
    }
    // Use the local machine - Purpose: Everything else is a path
    Ok(Box::new(LocalStorage { root: PathBuf::from(location) }))
}

// Define the cloud opener with the feature - Purpose: Real adapters
#[cfg(feature = "cloud_storage")]
fn storage_open_cloud(location: &str) -> Outcome<Box<dyn Storage>> {
    // Build the cloud storage - Purpose: Parse the address and connect
    Ok(Box::new(crate::cloud_storage::cloud_storage_open(location)?))
}

// Define the cloud opener without the feature - Purpose: Say plainly what is missing
#[cfg(not(feature = "cloud_storage"))]
fn storage_open_cloud(location: &str) -> Outcome<Box<dyn Storage>> {
    // Refuse the address - Purpose: The default build reads local files only
    Err(ResumeError::Unreadable(format!("{location}: cloud locations need a build with the cloud_storage feature")))
}

// Define a function that reads a whole small file - Purpose: Rules, policies, listings, and logs
pub fn storage_read_all(location: &str, limit: u64) -> Outcome<Vec<u8>> {
    // Open the location - Purpose: Local or cloud
    let storage = storage_open_location(location)?;
    // List it - Purpose: Learn its size
    let files = storage.storage_list_files()?;
    // Require exactly one file named like the location - Purpose: A folder is not a document
    let (name, size) = match files.as_slice() {
        // Accept the single file - Purpose: Its name ends the location
        [(name, size)] if location.ends_with(name.as_str()) => (name.clone(), *size),
        // Refuse anything else - Purpose: Say why
        _ => return Err(ResumeError::Unreadable(format!("{location}: not a single file"))),
    };
    // Refuse an oversized file - Purpose: Bound memory use
    if size > limit {
        // Report the limit - Purpose: The user can split the file
        return Err(ResumeError::Unreadable(format!("{location}: larger than the limit of {limit} bytes")));
    }
    // Prepare the buffer - Purpose: Hold the content
    let mut bytes = Vec::new();
    // Read at most the limit - Purpose: The file may have grown
    storage.storage_open_file(&name)?.take(limit).read_to_end(&mut bytes).map_err(|error| ResumeError::Unreadable(format!("{location}: {error}")))?;
    // Return the content - Purpose: Done
    Ok(bytes)
}

// Define a function that writes a report - Purpose: The output option accepts any location
pub fn storage_write_all(location: &str, bytes: &[u8]) -> Outcome<()> {
    // Send cloud addresses to the cloud adapter - Purpose: It exists only with the feature
    #[cfg(feature = "cloud_storage")]
    if location.contains("://") {
        // Write the object - Purpose: One whole upload
        return crate::cloud_storage::cloud_storage_write(location, bytes);
    }
    // Refuse cloud addresses without the feature - Purpose: Never treat them as local paths
    if location.contains("://") {
        // Report it - Purpose: Say what build is needed
        return Err(ResumeError::Unreadable(format!("{location}: cloud locations need a build with the cloud_storage feature")));
    }
    // Write the local file - Purpose: A failure is unreadable input
    std::fs::write(location, bytes).map_err(|error| ResumeError::Unreadable(format!("{location}: {error}")))
}
