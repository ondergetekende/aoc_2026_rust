use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaypointColor {
    Red = 0,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for WaypointColor {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' | 'R' => Ok(WaypointColor::Red),
            'o' | 'O' => Ok(WaypointColor::Orange),
            'y' | 'Y' => Ok(WaypointColor::Yellow),
            'g' | 'G' => Ok(WaypointColor::Green),
            'b' | 'B' => Ok(WaypointColor::Blue),
            'v' | 'V' => Ok(WaypointColor::Violet),
            _ => Err(format!("Invalid waypoint color: {}", value)),
        }
    }
}
impl From<WaypointColor> for char {
    fn from(value: WaypointColor) -> char {
        match value {
            WaypointColor::Red => 'r',
            WaypointColor::Orange => 'o',
            WaypointColor::Yellow => 'y',
            WaypointColor::Green => 'g',
            WaypointColor::Blue => 'b',
            WaypointColor::Violet => 'v',
        }
    }
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub waypoints: Vec<WaypointColor>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        if self.waypoints.is_empty() {
            return Err("No waypoints provided".to_string());
        }
        // Add validation here
        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // Main parser for the puzzle
        let waypoints: Vec<WaypointColor> = text
            .chars()
            .filter_map(|char| WaypointColor::try_from(char).ok())
            .collect();
        let result = PuzzleInput { waypoints };
        result.validate_assumptions()?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"))]
    /// Verifies that the example input is valid.
    fn test_puzzle_input_from_example_input(#[case] input: &str) {
        let puzzle = input.parse::<PuzzleInput>().unwrap();
        puzzle.validate_assumptions().unwrap();
    }

    #[rstest]
    #[case::not_valid("XXX")]
    #[case::empty("")]
    /// Verifies that invalid input is rejected.
    fn test_puzzle_input_from_str_bad(#[case] input: &str) {
        let input = input.parse::<PuzzleInput>();
        assert!(input.is_err());
    }
}
