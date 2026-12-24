// Build these tests only with the cloud feature - Purpose: The default build has no cloud code
#![cfg(feature = "cloud_storage")]
// Load the shared helpers - Purpose: Build checkpoint files
mod common;
// Import the helpers - Purpose: Use them by name
use common::*;
// Import the address parser - Purpose: Test it without any server
use resume_equivalence_test::cloud_storage::cloud_storage_parse_address;
// Import the path type - Purpose: Name local files
use std::path::Path;

// Define a test - Purpose: The three address forms split correctly
#[test]
fn cloud_storage_addresses_are_split() {
    // Split an Azure address - Purpose: Container, account, and path
    let azure = cloud_storage_parse_address("abfss://box@acct.dfs.core.windows.net/a/b/").unwrap();
    // Check the pieces - Purpose: The trailing slash is dropped
    assert_eq!((azure.container.as_str(), azure.account.as_str(), azure.path.as_str()), ("box", "acct", "a/b"));
    // Check the other forms and a refusal - Purpose: Unknown schemes fail
    assert!(cloud_storage_parse_address("gs://b/p").is_ok() && cloud_storage_parse_address("s3://b").is_ok() && cloud_storage_parse_address("ftp://b/p").is_err());
}

// Define a function that runs a shell line - Purpose: Prepare emulators with standard tools
fn emulator_shell(line: &str) -> String {
    // Run it - Purpose: Capture the answer
    let output = std::process::Command::new("bash").arg("-c").arg(line).output().unwrap();
    // Return the printed text - Purpose: Status codes are printed
    String::from_utf8_lossy(&output.stdout).to_string()
}

// Define a function that creates an Azurite container - Purpose: The request must be signed
fn emulator_create_azure_container(name: &str) {
    // Sign and send the request with openssl and curl using the public Azurite development key - Purpose: A published dummy value and no extra test libraries
    let script = format!(r#"key=$(printf '%s' 'Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==' | base64 -d | od -An -tx1 | tr -d ' \n'); date=$(LC_ALL=C date -u '+%a, %d %b %Y %H:%M:%S GMT'); text=$(printf 'PUT\n\n\n\n\n\n\n\n\n\n\n\nx-ms-date:%s\nx-ms-version:2021-08-06\n/devstoreaccount1/devstoreaccount1/{name}\nrestype:container' "$date"); signature=$(printf '%s' "$text" | openssl dgst -sha256 -mac HMAC -macopt hexkey:$key -binary | base64); curl -s -m 30 -o /dev/null -w '%{{http_code}}' -X PUT -H "x-ms-date: $date" -H 'x-ms-version: 2021-08-06' -H 'Content-Type:' -H 'Content-Length: 0' -H "Authorization: SharedKey devstoreaccount1:$signature" 'http://127.0.0.1:10000/devstoreaccount1/{name}?restype=container'"#);
    // Require creation - Purpose: A silent failure would confuse the test
    assert_eq!(emulator_shell(&script), "201");
}

// Define a function that runs the program against one emulator - Purpose: Only dummy settings reach it
fn emulator_program(environment: &[(&str, &str)], arguments: &[&str]) -> (i32, serde_json::Value, String) {
    // Run with a cleared environment - Purpose: No real credentials can leak in
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_resume_equivalence_test")).env_clear().envs(environment.iter().copied()).args(arguments).output().unwrap();
    // Return code, report, and errors - Purpose: Tests check them
    (output.status.code().unwrap_or(-1), serde_json::from_slice(&output.stdout).unwrap_or(serde_json::Value::Null), String::from_utf8_lossy(&output.stderr).to_string())
}

// Define one emulator platform - Purpose: Address, settings, and how to prepare it
struct EmulatorPlatform {
    // Hold a label - Purpose: Name failures
    name: &'static str,
    // Hold the address start - Purpose: Before the bucket name
    address: fn(&str) -> String,
    // Hold the program settings - Purpose: Standard variables
    environment: &'static [(&'static str, &'static str)],
    // Hold the bucket maker - Purpose: Each run uses its own
    create: fn(&str),
    // Hold the upload - Purpose: Seed one object
    put: fn(&str, &str, &Path),
    // Hold whether writing reports works here - Purpose: Google writes are an emulator limit
    writes: bool,
}

// Define a function that seeds an object over plain HTTP - Purpose: Independent of the tool
fn emulator_put(environment: &[(&str, &str)], address: &str, file: &Path) {
    // Send the upload - Purpose: A plain request
    let output = std::process::Command::new("curl").args(["-s", "-m", "30", "-o", "/dev/null", "-w", "%{http_code}", "-H", "Content-Type: application/octet-stream", "-T"]).arg(file).args(environment.iter().flat_map(|(name, value)| ["-H".to_string(), format!("{name}: {value}")])).arg(address).output().unwrap();
    // Require success - Purpose: A missing seed would mislead
    assert!(String::from_utf8_lossy(&output.stdout).starts_with('2'), "{address}");
}

// Define the platforms - Purpose: Three local emulators, the Google storage testbench being unable to serve these requests
const EMULATOR_PLATFORMS: [EmulatorPlatform; 3] = [
    // Describe the Amazon emulator - Purpose: Moto
    EmulatorPlatform { name: "amazon", address: |bucket| format!("s3://{bucket}"), environment: &[("AWS_ENDPOINT", "http://127.0.0.1:5001"), ("AWS_ALLOW_HTTP", "true"), ("AWS_REGION", "us-east-1"), ("AWS_ACCESS_KEY_ID", "dummy"), ("AWS_SECRET_ACCESS_KEY", "dummy")], create: |bucket| { emulator_shell(&format!("curl -s -m 30 -X PUT http://127.0.0.1:5001/{bucket}")); }, put: |bucket, path, file| emulator_put(&[], &format!("http://127.0.0.1:5001/{bucket}/{path}"), file), writes: true },
    // Describe the Azure emulator - Purpose: Azurite, seeded through the output option
    EmulatorPlatform { name: "azure", address: |bucket| format!("abfss://{bucket}@devstoreaccount1.dfs.core.windows.net"), environment: &[("AZURE_STORAGE_USE_EMULATOR", "true")], create: emulator_create_azure_container, put: |_, _, _| {}, writes: true },
    // Describe the first Google emulator - Purpose: The fake server
    EmulatorPlatform { name: "google_fake_server", address: |bucket| format!("gs://{bucket}"), environment: &[("STORAGE_EMULATOR_HOST", "127.0.0.1:4443")], create: |bucket| { emulator_shell(&format!("curl -s -m 30 -X POST -H 'content-type: application/json' -d '{{\"name\":\"{bucket}\"}}' http://127.0.0.1:4443/storage/v1/b")); }, put: |bucket, path, file| { emulator_shell(&format!("curl -s -m 30 -X POST --data-binary @{} 'http://127.0.0.1:4443/upload/storage/v1/b/{bucket}/o?uploadType=media&name={}'", file.display(), path.replace('/', "%2F"))); }, writes: false },
];

// Define a test - Purpose: Checkpoints and logs are read from every emulator
#[test]
fn cloud_storage_emulators_read_checkpoints_and_logs() {
    // Skip unless asked - Purpose: Emulators may not be running
    if std::env::var("EMULATOR_TESTS").as_deref() != Ok("1") {
        // Say so - Purpose: A skip must be visible
        println!("SKIPPED: set EMULATOR_TESTS=1 to run against the local emulators");
        // Stop here - Purpose: Nothing tested
        return;
    }
    // Make a local folder - Purpose: Build the files to upload
    let folder = scratch_folder("cloud");
    // Build a checkpoint without its schedule - Purpose: One expected finding
    trainer_checkpoint(&folder, "scheduler.pt");
    // Write a large weight file - Purpose: Force several ranged reads
    std::fs::write(folder.join("big.pt"), pickle_archive(&dictionary_pickle(&[("model", true)]))).unwrap();
    // Write the rules - Purpose: Local file
    let rules = scratch_folder("cloud_rules").join("rules.json");
    // Print the shipped rules - Purpose: Use them
    run_program(&folder, &["default_rules", "--framework", "hugging_face_trainer", "--output", rules.to_str().unwrap()]);
    // Write a log - Purpose: For comparison
    let log = rules.with_file_name("run.log");
    // Fill it - Purpose: Two steps
    std::fs::write(&log, "step 1 loss 2\nstep 2 loss 1\n").unwrap();
    // Name a fresh bucket - Purpose: Unique to this tool and run
    let bucket = format!("resume-equivalence-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs());
    // Visit every platform - Purpose: Same checks everywhere
    for platform in EMULATOR_PLATFORMS {
        // Create the bucket - Purpose: Own space
        (platform.create)(&bucket);
        // Name the base address - Purpose: Inside the bucket
        let base = (platform.address)(&bucket);
        // List what to upload - Purpose: Checkpoint files and the log
        let mut uploads: Vec<(String, std::path::PathBuf)> = std::fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap()).map(|entry| (format!("checkpoint/{}", entry.file_name().to_string_lossy()), entry.path())).collect();
        // Add the log - Purpose: Read as a single object
        uploads.push(("run.log".to_string(), log.clone()));
        // Upload everything - Purpose: Seed the emulator
        for (path, file) in &uploads {
            // Seed Azure through the library - Purpose: Its signing is complex
            if platform.name == "azure" {
                // Set the emulator switch for this process - Purpose: The library reads it
                unsafe { std::env::set_var("AZURE_STORAGE_USE_EMULATOR", "true") };
                // Write the object - Purpose: The tool's own writer
                resume_equivalence_test::storage::storage_write_all(&format!("{base}/{path}"), &std::fs::read(file).unwrap()).unwrap();
            // Seed the others with curl - Purpose: Independent of the tool
            } else {
                // Upload one object - Purpose: Plain request
                (platform.put)(&bucket, path, file);
            }
        }
        // Inspect the cloud checkpoint - Purpose: List and ranged reads
        let (code, report, error) = emulator_program(platform.environment, &["inspect", "--checkpoint", &format!("{base}/checkpoint"), "--rules", rules.to_str().unwrap()]);
        // Check the one finding - Purpose: Same answer as on disk
        assert_eq!((code, report["findings"].as_array().map(Vec::len), report["findings"][0]["part"].as_str()), (1, Some(1), Some("learning_rate_schedule")), "{} {report} {error}", platform.name);
        // Compare a cloud log with itself - Purpose: Single object reads
        let address = format!("{base}/run.log");
        // Run the comparison - Purpose: Read twice
        let (code, _, error) = emulator_program(platform.environment, &["compare", "--reference_log", &address, "--resumed_log", &address, "--tolerance", "0"]);
        // Check success - Purpose: Equal logs
        assert_eq!(code, 0, "{} {error}", platform.name);
        // Check report writing where the emulator supports it - Purpose: Output to the cloud
        if platform.writes {
            // Write a rule set to the cloud - Purpose: The output option
            let target = format!("{base}/out/rules.json");
            // Run the command - Purpose: Write it
            assert_eq!(emulator_program(platform.environment, &["default_rules", "--framework", "pytorch_lightning", "--output", &target]).0, 0, "{}", platform.name);
            // Use it straight back - Purpose: Prove the bytes arrived
            assert_eq!(emulator_program(platform.environment, &["inspect", "--checkpoint", &format!("{base}/checkpoint"), "--rules", &target]).0, 1, "{}", platform.name);
        }
        // Say which platform passed - Purpose: Visible evidence
        println!("PASSED {}", platform.name);
    }
}
