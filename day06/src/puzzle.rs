use std::str::FromStr;

use nom::{
    self, IResult, Parser,
    bytes::complete::tag,
    character::complete::u32,
    character::complete::{multispace0, multispace1},
    combinator::map,
    multi::separated_list1,
    sequence::{delimited, separated_pair},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Light {
    pub id: u32,
    pub connections: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub lights: Vec<Light>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        // Validate all lights have unique ids
        let mut seen = std::collections::HashSet::with_capacity(self.lights.len());
        if let Some(bad_light) = self.lights.iter().find(|l| !seen.insert(l.id)) {
            return Err(format!("Duplicate id: {}", bad_light.id));
        }

        //lights are supposedly in a grid, so they can only have 4 connections
        if let Some(bad_light) = self.lights.iter().find(|l| l.connections.len() > 4) {
            return Err(format!("Too many connections: {}", bad_light.id));
        }

        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let puzzle_parser = map(
            separated_list1(
                multispace1,
                separated_pair(u32, tag("-"), separated_list1(tag(","), u32)).map(
                    |(id, connects_to)| Light {
                        id,
                        connections: connects_to,
                    },
                ),
            ),
            |lights| PuzzleInput { lights },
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
