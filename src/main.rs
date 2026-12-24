// Start the program - Purpose: Hand the arguments to the library and exit with its code
fn main() {
    // Collect the arguments - Purpose: The library works on plain text values
    let arguments: Vec<String> = std::env::args().collect();
    // Run the command and catch any panic - Purpose: An unexpected fault must exit with the internal error code
    let code = std::panic::catch_unwind(|| resume_equivalence_test::command_line::command_line_execute(&arguments, &mut std::io::stdout(), &mut std::io::stderr()));
    // Leave the program - Purpose: A caught panic means code four
    std::process::exit(code.unwrap_or(4));
}
