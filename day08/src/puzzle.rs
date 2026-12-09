use std::str::FromStr;

use nom::{
    self, IResult, Parser,
    bytes::complete::tag,
    character::complete::{self, alpha1, multispace0, multispace1},
    combinator::map,
    sequence::{delimited, preceded},
};

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub puzzle: String,
    pub start: usize,
    pub length: usize,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        // Add validation here
        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // strip whitespace around the input (copy-pasting can be imprecise with respect to whitespace)
        let mut parser = delimited(
            multispace0,
            map(
                (
                    delimited(tag("Seed: "), alpha1::<&str, _>, multispace1),
                    delimited(tag("Password start: "), complete::usize, multispace1),
                    preceded(tag("Password length: "), complete::usize),
                ),
                |(seed, start, length)| PuzzleInput {
                    puzzle: seed.to_string(),
                    start,
                    length,
                },
            ),
            multispace0,
        );

        let parsed: IResult<&str, PuzzleInput> = parser.parse_complete(text);
        match parsed {
            Ok((remaining, result)) => {
                if !remaining.is_empty() {
                    return Err(format!("Unexpected remaining input: {remaining}"));
                }
                result.validate_assumptions()?;
                Ok(result)
            }
            Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
                Err(format!("Parse error: {:?}", e))
            }
            Err(nom::Err::Incomplete(_)) => Err("Parse error: Incomplete input".to_string()),
        }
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
    #[case::not_valid("Not valid input")]
    #[case::trailing_input("TODO\nunexpected")]
    /// Verifies that invalid input is rejected.
    fn test_puzzle_input_from_str_bad(#[case] input: &str) {
        let input = input.parse::<PuzzleInput>();
        assert!(input.is_err());
    }
}
