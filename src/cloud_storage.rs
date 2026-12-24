// Import the error types - Purpose: Say what went wrong
use crate::error_model::{Outcome, ResumeError};
// Import the storage interface - Purpose: The cloud is one more kind of storage
use crate::storage::{ReadSeek, STORAGE_FILE_LIMIT, Storage};
// Import the stream helper - Purpose: Listing arrives as a stream
use futures::StreamExt;
// Import the store types - Purpose: One open source interface for three clouds
use object_store::{ObjectStore, ObjectStoreExt, path::Path as ObjectPath};
// Import the reading traits - Purpose: Offer seeking over ranged requests
use std::io::{Read, Seek, SeekFrom};
// Import the shared pointers - Purpose: Readers share the store and the runtime
use std::sync::Arc;

// Name the request size - Purpose: Few requests without downloading whole weight files
const CLOUD_STORAGE_BLOCK: u64 = 1 << 20;

// Define a parsed address - Purpose: Keep its pieces apart
#[derive(Debug, PartialEq)]
pub struct CloudAddress {
    // Hold the scheme - Purpose: Choose the platform
    pub scheme: String,
    // Hold the bucket or container - Purpose: The top level holder
    pub container: String,
    // Hold the Azure account - Purpose: Empty for the other platforms
    pub account: String,
    // Hold the object path - Purpose: A file or a folder prefix
    pub path: String,
}

// Define a function that splits an address - Purpose: gs, s3, and abfss forms
pub fn cloud_storage_parse_address(location: &str) -> Outcome<CloudAddress> {
    // Split off the scheme - Purpose: Know the platform
    let (scheme, rest) = location.split_once("://").ok_or_else(|| ResumeError::Unreadable(format!("{location}: not a cloud address")))?;
    // Split the holder from the path - Purpose: The first slash separates them
    let (holder, path) = rest.split_once('/').unwrap_or((rest, ""));
    // Split the Azure form - Purpose: container at account
    let (container, account) = match holder.split_once('@') {
        // Take the account from the host name - Purpose: The first label names it
        Some((container, host)) => (container, host.split('.').next().unwrap_or("")),
        // Use the whole holder - Purpose: Google and Amazon buckets
        None => (holder, ""),
    };
    // Refuse unknown schemes and empty holders - Purpose: Fail early with a clear message
    if !["gs", "s3", "abfss"].contains(&scheme) || container.is_empty() {
        // Report it - Purpose: List the accepted forms
        return Err(ResumeError::Unreadable(format!("{location}: use a gs://, s3://, or abfss:// address")));
    }
    // Return the pieces - Purpose: Drop a trailing slash
    Ok(CloudAddress { scheme: scheme.to_string(), container: container.to_string(), account: account.to_string(), path: path.trim_end_matches('/').to_string() })
}

// Define a function that connects to a store - Purpose: Credentials come from the standard variables
fn cloud_storage_connect(address: &CloudAddress) -> Outcome<Arc<dyn ObjectStore>> {
    // Choose the platform - Purpose: One builder each
    let built: Result<Arc<dyn ObjectStore>, object_store::Error> = match address.scheme.as_str() {
        // Connect to Google Cloud - Purpose: Honour the standard emulator variable
        "gs" => {
            // Start from the environment - Purpose: Standard settings
            let mut builder = object_store::gcp::GoogleCloudStorageBuilder::from_env().with_bucket_name(&address.container);
            // Point at an emulator when one is named - Purpose: Local testing without an account
            if let Ok(host) = std::env::var("STORAGE_EMULATOR_HOST") && !host.trim().is_empty() {
                // Complete the address - Purpose: A bare host means plain HTTP
                let base = if host.contains("://") { host.clone() } else { format!("http://{host}") };
                // Prepare a placeholder credential - Purpose: Emulators ignore it
                let placeholder = Arc::new(object_store::StaticCredentialProvider::new(object_store::gcp::GcpCredential { bearer: "local-emulator-placeholder".to_string() }));
                // Apply the emulator settings - Purpose: No signing and no real service
                builder = builder.with_base_url(&base).with_skip_signature(true).with_credentials(placeholder).with_client_options(object_store::ClientOptions::new().with_allow_http(true));
            }
            // Finish the store - Purpose: Check the settings
            builder.build().map(|store| Arc::new(store) as Arc<dyn ObjectStore>)
        }
        // Connect to Amazon - Purpose: Standard Amazon variables
        "s3" => object_store::aws::AmazonS3Builder::from_env().with_bucket_name(&address.container).build().map(|store| Arc::new(store) as Arc<dyn ObjectStore>),
        // Connect to Azure - Purpose: Standard Azure variables
        _ => {
            // Start from the environment - Purpose: Standard settings
            let mut builder = object_store::azure::MicrosoftAzureBuilder::from_env().with_container_name(&address.container);
            // Name the account from the address when given - Purpose: The emulator keeps its own account
            if !address.account.is_empty() {
                // Set the account - Purpose: Use what the user wrote
                builder = builder.with_account(&address.account);
            }
            // Finish the store - Purpose: Check the settings
            builder.build().map(|store| Arc::new(store) as Arc<dyn ObjectStore>)
        }
    };
    // Report a setup failure - Purpose: Do not echo settings that may hold secrets
    built.map_err(|_| ResumeError::Unreadable(format!("the {} store could not be set up; check the standard credentials and settings", address.scheme)))
}

// Define a function that explains a store failure - Purpose: Short reasons without secrets
fn cloud_storage_fail(what: &str, error: &object_store::Error) -> ResumeError {
    // Choose the reason - Purpose: The common causes
    let reason = match error {
        // Say it is absent - Purpose: A wrong address
        object_store::Error::NotFound { .. } => "the object was not found",
        // Say access failed - Purpose: Missing or wrong credentials
        object_store::Error::PermissionDenied { .. } | object_store::Error::Unauthenticated { .. } => "access was denied or credentials are missing",
        // Say the rest plainly - Purpose: Network and service faults
        _ => "the store could not be reached or refused the request",
    };
    // Build the error - Purpose: Unreadable input
    ResumeError::Unreadable(format!("{what}: {reason}"))
}

// Define cloud storage for one address - Purpose: Implements the storage interface
pub struct CloudStorage {
    // Hold the store - Purpose: The connection
    store: Arc<dyn ObjectStore>,
    // Hold the runtime - Purpose: Drive requests to completion
    runtime: Arc<tokio::runtime::Runtime>,
    // Hold the path - Purpose: File or folder prefix
    path: String,
}

// Define a function that opens an address - Purpose: Connect once
pub fn cloud_storage_open(location: &str) -> Outcome<CloudStorage> {
    // Split the address - Purpose: Know the platform and path
    let address = cloud_storage_parse_address(location)?;
    // Build the runtime - Purpose: The store works asynchronously
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|error| ResumeError::Internal(error.to_string()))?;
    // Return the storage - Purpose: Ready for use
    Ok(CloudStorage { store: cloud_storage_connect(&address)?, runtime: Arc::new(runtime), path: address.path })
}

// Define a function that writes one object - Purpose: Reports can go to the cloud
pub fn cloud_storage_write(location: &str, bytes: &[u8]) -> Outcome<()> {
    // Open the address - Purpose: Connect
    let storage = cloud_storage_open(location)?;
    // Upload the bytes - Purpose: One request
    storage.runtime.block_on(storage.store.put(&ObjectPath::from(storage.path.as_str()), bytes.to_vec().into())).map(|_| ()).map_err(|error| cloud_storage_fail(location, &error))
}

// Implement storage for the cloud - Purpose: Same answers as local storage
impl Storage for CloudStorage {
    // List the objects - Purpose: Under the prefix, or the one object
    fn storage_list_files(&self) -> Outcome<Vec<(String, u64)>> {
        // Prepare the prefix - Purpose: An empty path means the whole holder
        let prefix = (!self.path.is_empty()).then(|| ObjectPath::from(self.path.as_str()));
        // Collect the listing - Purpose: Stop at the file limit
        let listed: Vec<_> = self.runtime.block_on(async { self.store.list(prefix.as_ref()).take(STORAGE_FILE_LIMIT + 1).collect().await });
        // Refuse too many objects - Purpose: Same limit as local folders
        if listed.len() > STORAGE_FILE_LIMIT {
            // Report it - Purpose: The limit is documented
            return Err(ResumeError::Unreadable("the checkpoint holds too many files".to_string()));
        }
        // Start the list - Purpose: Names relative to the prefix
        let mut files = Vec::new();
        // Visit every object - Purpose: Keep name and size
        for item in listed {
            // Read the item - Purpose: A failure ends the listing
            let meta = item.map_err(|error| cloud_storage_fail("listing", &error))?;
            // Take the full name - Purpose: Trim the prefix from it
            let full = meta.location.to_string();
            // Make it relative - Purpose: Match local naming
            let name = full.strip_prefix(&self.path).map_or(full.as_str(), |rest| rest.trim_start_matches('/'));
            // Keep real names - Purpose: Skip the folder itself
            if !name.is_empty() {
                // Record the object - Purpose: Part of the listing
                files.push((name.to_string(), meta.size));
            }
        }
        // Fall back to a single object - Purpose: The address may name a file
        if files.is_empty() {
            // Ask for its size - Purpose: A missing object is an error
            let meta = self.runtime.block_on(self.store.head(&ObjectPath::from(self.path.as_str()))).map_err(|error| cloud_storage_fail(&self.path, &error))?;
            // Take the last name piece - Purpose: Match local single files
            files.push((self.path.rsplit('/').next().unwrap_or("").to_string(), meta.size));
        }
        // Sort the list - Purpose: Stable reports
        files.sort();
        // Return the list - Purpose: Done
        Ok(files)
    }

    // Open one object - Purpose: Read ranges on demand
    fn storage_open_file(&self, name: &str) -> Outcome<Box<dyn ReadSeek>> {
        // Join the folder form - Purpose: The usual case
        let joined = if self.path.is_empty() { name.to_string() } else { format!("{}/{name}", self.path) };
        // Try the joined path - Purpose: A file inside the folder
        let mut path = ObjectPath::from(joined.as_str());
        // Ask for its size - Purpose: Seeking needs it
        let mut head = self.runtime.block_on(self.store.head(&path));
        // Fall back to the address itself - Purpose: The address named a single file
        if head.is_err() && self.path.rsplit('/').next() == Some(name) {
            // Use the address - Purpose: It is the object
            path = ObjectPath::from(self.path.as_str());
            // Ask again - Purpose: Learn its size
            head = self.runtime.block_on(self.store.head(&path));
        }
        // Take the size - Purpose: A failure is unreadable input
        let size = head.map_err(|error| cloud_storage_fail(name, &error))?.size;
        // Return the reader - Purpose: Nothing is downloaded yet
        Ok(Box::new(RangeReader { store: self.store.clone(), runtime: self.runtime.clone(), path, size, position: 0, block_start: 0, block: Vec::new() }))
    }
}

// Define a reader over ranged requests - Purpose: Seek in an object without downloading it all
struct RangeReader {
    // Hold the store - Purpose: Send requests
    store: Arc<dyn ObjectStore>,
    // Hold the runtime - Purpose: Drive them
    runtime: Arc<tokio::runtime::Runtime>,
    // Hold the object name - Purpose: What to read
    path: ObjectPath,
    // Hold the object size - Purpose: Know the end
    size: u64,
    // Hold the read position - Purpose: Seeking moves it
    position: u64,
    // Hold where the cached block starts - Purpose: Reuse it
    block_start: u64,
    // Hold the cached bytes - Purpose: Avoid one request per small read
    block: Vec<u8>,
}

// Implement reading - Purpose: Serve from the cached block
impl Read for RangeReader {
    // Copy bytes at the position - Purpose: Fetch a block when needed
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        // Stop at the end - Purpose: Nothing left
        if self.position >= self.size || buffer.is_empty() {
            // Report the end - Purpose: Zero bytes
            return Ok(0);
        }
        // Fetch when the position is outside the block - Purpose: Keep one block
        if self.position < self.block_start || self.position >= self.block_start + self.block.len() as u64 {
            // Choose the end of the range - Purpose: Never past the object
            let end = self.size.min(self.position + CLOUD_STORAGE_BLOCK);
            // Request the range - Purpose: One request
            let bytes = self.runtime.block_on(self.store.get_range(&self.path, self.position..end)).map_err(|_| std::io::Error::other("the store refused a ranged read"))?;
            // Keep the block - Purpose: Serve later reads
            (self.block_start, self.block) = (self.position, bytes.to_vec());
        }
        // Find the offset inside the block - Purpose: Where to copy from
        let offset = (self.position - self.block_start) as usize;
        // Choose the count - Purpose: Limited by both buffers
        let count = buffer.len().min(self.block.len().saturating_sub(offset));
        // Copy the bytes - Purpose: Deliver them
        buffer[..count].copy_from_slice(&self.block[offset..offset + count]);
        // Advance - Purpose: The next read continues
        self.position += count as u64;
        // Report the count - Purpose: As the trait requires
        Ok(count)
    }
}

// Implement seeking - Purpose: Archive readers jump to the directory
impl Seek for RangeReader {
    // Move the position - Purpose: No request is needed
    fn seek(&mut self, target: SeekFrom) -> std::io::Result<u64> {
        // Compute the new position - Purpose: From start, end, or here
        let position = match target {
            // Count from the start - Purpose: Absolute
            SeekFrom::Start(offset) => Some(offset),
            // Count from the end - Purpose: Relative to the size
            SeekFrom::End(offset) => self.size.checked_add_signed(offset),
            // Count from here - Purpose: Relative to the position
            SeekFrom::Current(offset) => self.position.checked_add_signed(offset),
        };
        // Keep it or refuse - Purpose: A negative position is an error
        self.position = position.ok_or_else(|| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
        // Report the position - Purpose: As the trait requires
        Ok(self.position)
    }
}
