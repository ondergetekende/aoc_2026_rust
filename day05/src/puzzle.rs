use std::str::FromStr;

use nom::{
    self, IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{self, multispace0},
    combinator::map,
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Button {
    Digit(i8),
    Multiply(i8),
    Divide(i8),
    Replace(i8, i8),
    Oct,
    Backspace,
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub buttons: Vec<Button>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        if self.buttons.is_empty() {
            return Err("No buttons".to_string());
        }
        // Add validation here
        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        // Main parser for the puzzle
        let puzzle_parser = map(
            separated_list0(
                multispace0,
                delimited(
                    tag("["),
                    alt((
                        preceded(tag("*"), complete::i8.map(Button::Multiply)),
                        preceded(tag("/"), complete::i8.map(Button::Divide)),
                        separated_pair(complete::i8, tag("->"), complete::i8)
                            .map(|(a, b)| Button::Replace(a, b)),
                        tag("oct").map(|_| Button::Oct),
                        tag("bksp").map(|_| Button::Backspace),
                        // Digit needs to be after Replace, as that starts with a digit
                        complete::i8.map(Button::Digit),
                    )),
                    tag("]"),
                ),
            ),
            |buttons| PuzzleInput { buttons },
        );

        // strip whitespace around the input (copy-pasting can be imprecise with respect to whitespace)
        let mut tolerant_parser = delimited(multispace0, puzzle_parser, multispace0);

        let parsed: IResult<&str, PuzzleInput> = tolerant_parser.parse_complete(text);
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
    #[case::real_input("[0->3] [/2] [9] [bksp] [oct] [*5] [1->9] [4] [*7]")]
    /// Verifies that the example input is valid.
    fn test_puzzle_input_from_example_input(#[case] input: &str) {
        let puzzle = input.parse::<PuzzleInput>().unwrap();
        puzzle.validate_assumptions().unwrap();
    }

    #[rstest]
    #[case::not_valid("Not valid input")]
    #[case::trailing_input("TODO\nunexpected")]
    #[case::empty("")]
    fn test_puzzle_input_from_str_bad(#[case] input: &str) {
        let input = input.parse::<PuzzleInput>();
        assert!(input.is_err());
    }
}
