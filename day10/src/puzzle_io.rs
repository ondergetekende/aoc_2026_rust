use crate::puzzle::PuzzleInput;

impl PuzzleInput {
    pub fn read_input(file: &str) -> Result<PuzzleInput, std::io::Error> {
        let input_file = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("inputs")
            .join(file);
        std::fs::read_to_string(input_file)?
            .parse()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    pub fn iterate_raw_inputs() -> impl Iterator<Item = (String, String)> {
        let input_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("inputs");
        let mut entries = std::fs::read_dir(input_dir)
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let path = entry.ok()?.path();
                let file_name = path.file_name()?.to_string_lossy().to_string();
                let content = std::fs::read_to_string(&path).ok()?;
                Some((file_name, content))
            })
            .collect::<Vec<_>>();

        entries.sort_by_key(|(name, _)| name.clone());

        entries.into_iter()
    }

    pub fn iterate_parsed_inputs() -> impl Iterator<Item = (String, Result<PuzzleInput, String>)> {
        Self::iterate_raw_inputs()
            .map(|(file_name, content)| (file_name, content.parse::<PuzzleInput>()))
    }
}
