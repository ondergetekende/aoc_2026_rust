use std::path::PathBuf;

#[derive(Debug, PartialEq, Clone, Default)]
pub struct PuzzleInput {}

impl PuzzleInput {
    pub fn validate_assumptions(&self) -> Result<(), String> {
        // Add validation here
        Ok(())
    }
}

/// Reads the named input file relative to this day's crate root.
///
/// The input is read at run time, and not embedded with `include_str!`, so this
/// crate compiles and its example-based tests run before the unpublished puzzle
/// input exists.
pub fn read_input(file_name: &str) -> Result<String, std::io::Error> {
    std::fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(file_name))
}
