use std::{
    fmt::{Debug, Display, Write},
    str::FromStr,
};

use aoc_grid::Coordinate;
use nom::{
    self, IResult, Parser, branch,
    bytes::complete::{tag, take_while},
    character::complete::{self, multispace0},
    combinator::map,
    multi::separated_list1,
    sequence::{delimited, separated_pair},
};

// LEARNING: this was added to work around lifetime issues with &str references.
// Suitable for this puzzle, but not generalizable.
// There's probably a better way.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Identifier([char; 8]);

impl Identifier {
    pub fn new(s: &str) -> Self {
        let mut id = [' '; 8];
        for (i, c) in s.chars().take(8).enumerate() {
            id[i] = c;
        }
        Self(id)
    }
}

impl Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for c in self.0.iter().take_while(|c| !c.is_ascii_whitespace()) {
            f.write_char(*c)?;
        }
        Ok(())
    }
}

impl Debug for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Default for Identifier {
    fn default() -> Self {
        Self([' '; 8])
    }
}

impl From<&str> for Identifier {
    fn from(s: &str) -> Self {
        Identifier::new(s)
    }
}

#[derive(Clone, PartialEq, Eq)]
pub enum LocationRule {
    Exact { coord: Coordinate },
    Relative { coord: Coordinate, rel: Identifier },
    Between { rel: [Identifier; 2] },
}

impl Display for LocationRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LocationRule::Exact { coord } => write!(f, "is at {:?}", coord),
            LocationRule::Relative { coord, rel } => write!(f, "is {:?} from {}", coord, rel),
            LocationRule::Between { rel } => write!(f, "is between {} and {}", rel[0], rel[1]),
        }
    }
}

impl Debug for LocationRule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub rules: Vec<(Identifier, LocationRule)>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        // Add validation here
        Ok(())
    }
}

fn identifier(input: &str) -> IResult<&str, Identifier> {
    take_while(|c: char| c.is_ascii_uppercase())
        .map(|s: &str| Identifier::new(s))
        .parse(input)
}

fn coordinate(input: &str) -> IResult<&str, Coordinate> {
    separated_pair(complete::isize, tag(","), complete::isize)
        .map(|(x, y)| Coordinate::new(x, y))
        .parse(input)
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let puzzle_parser = map(
            separated_list1(
                multispace0,
                branch::alt((
                    (identifier, tag(" is at "), coordinate)
                        .map(|(name, _, coord)| (name, LocationRule::Exact { coord })),
                    (
                        identifier,
                        tag(" is between "),
                        identifier,
                        tag(" and "),
                        identifier,
                    )
                        .map(|(name, _, rel1, _, rel2)| {
                            (
                                name,
                                LocationRule::Between {
                                    rel: if rel1 < rel2 {
                                        [rel1, rel2]
                                    } else {
                                        [rel2, rel1]
                                    },
                                },
                            )
                        }),
                    (
                        identifier,
                        tag(" is "),
                        coordinate,
                        tag(" from "),
                        identifier,
                    )
                        .map(|(name, _, coord, _, rel)| {
                            (name, LocationRule::Relative { coord, rel })
                        }),
                )),
            ),
            |found_rules| PuzzleInput { rules: found_rules },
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
