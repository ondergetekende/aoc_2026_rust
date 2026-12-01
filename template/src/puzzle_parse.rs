use std::cmp::min;

use nom::{
    self, Finish, IResult, Parser, bytes::complete::tag, character::complete::multispace0,
    combinator::map, error::Error, sequence::delimited,
};

use crate::puzzle::PuzzleInput;

fn parse_puzzle(input: &str) -> IResult<&str, PuzzleInput> {
    // Main parser for the puzzle
    let puzzle_parser = map(tag("TODO"), |_| PuzzleInput {});

    // strip whitespace around the input (copy-pasting can be imprecise with respect to whitespace)
    delimited(multispace0, puzzle_parser, multispace0).parse(input)
}

impl TryFrom<&str> for PuzzleInput {
    type Error = String;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        match parse_puzzle(s).finish() {
            Ok((remaining, puzzle_input)) => {
                if !remaining.is_empty() {
                    return Err(format!("Unexpected remaining input: {remaining}"));
                }
                puzzle_input.validate_assumptions()?;
                Ok(puzzle_input)
            }
            Err(Error { input, code }) => Err(format!(
                "Parse Error {code:?} just before {}",
                &input[..min(30, input.len())]
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../example_input.txt"))]
    /// Verifies that the example input is valid.
    fn test_puzzle_input_from_example_input(#[case] input: &str) {
        let puzzle = PuzzleInput::try_from(input).unwrap();
        puzzle.validate_assumptions().unwrap();
    }

    #[rstest]
    #[case::not_valid("Not valid input")]
    #[case::trailing_input("TODO\nunexpected")]
    #[case::empty("")]
    /// Verifies that invalid input is rejected.
    fn test_puzzle_input_from_str_bad(#[case] input: &str) {
        let input = PuzzleInput::try_from(input);
        assert!(input.is_err());
    }
}
