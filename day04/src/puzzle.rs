use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red,
    Green,
    Blue,
    Yellow,
    Violet,
    Orange,
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' | 'R' => Ok(Color::Red),
            'g' | 'G' => Ok(Color::Green),
            'b' | 'B' => Ok(Color::Blue),
            'y' | 'Y' => Ok(Color::Yellow),
            'v' | 'V' => Ok(Color::Violet),
            'o' | 'O' => Ok(Color::Orange),
            _ => Err(format!("Invalid color: {}", value)),
        }
    }
}

impl From<Color> for char {
    fn from(color: Color) -> Self {
        match color {
            Color::Red => 'r',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Yellow => 'y',
            Color::Violet => 'v',
            Color::Orange => 'o',
        }
    }
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub codes: Vec<Vec<Option<Color>>>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        if self.codes.is_empty() {
            return Err("No rows".into());
        }

        if let Some((bad_idx, _)) = self
            .codes
            .iter()
            .enumerate()
            .find(|(_, row)| row.is_empty())
        {
            return Err(format!("Empty row: #{}", bad_idx));
        }
        // Add validation here
        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let result = PuzzleInput {
            codes: text
                .trim()
                .lines()
                .map(|line| {
                    line.chars()
                        .map(|char| match char {
                            '?' => Ok(None),
                            _ => Color::try_from(char).map(Some),
                        })
                        .collect::<Result<Vec<Option<Color>>, String>>()
                })
                .collect::<Result<Vec<Vec<Option<Color>>>, String>>()?,
        };
        result.validate_assumptions()?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_part1.txt"))]
    #[case::example_input(include_str!("../inputs/example_part2.txt"))]
    /// Verifies that the example input is valid.
    fn test_puzzle_input_from_example_input(#[case] input: &str) {
        let puzzle = input.parse::<PuzzleInput>().unwrap();
        puzzle.validate_assumptions().unwrap();
    }

    #[rstest]
    #[case::empty("Bad Input!")]
    #[case::empty("")]
    /// Verifies that invalid input is rejected.
    fn test_puzzle_input_from_str_bad(#[case] input: &str) {
        let input = input.parse::<PuzzleInput>();
        assert!(input.is_err());
    }
}
