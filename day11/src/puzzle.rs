use std::str::FromStr;

use nom::{
    self, IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{multispace0, newline},
    combinator::map,
    multi::separated_list1,
    sequence::{delimited, preceded, terminated},
};

#[derive(Debug, Clone, Copy)]
pub enum Condition {
    Greater(i64),
    Less(i64),
    Unconditional,
}

#[derive(Debug, Clone, Copy)]
pub struct Instruction {
    pub negate: bool,
    pub add: i64,
    pub condition: Condition,
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub instructions: Vec<Instruction>,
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
        // Main parser for the puzzle
        let puzzle_parser = map(
            separated_list1(
                newline,
                preceded(
                    tag("acc = "),
                    (
                        alt((
                            terminated(nom::character::complete::i64, tag(" - acc"))
                                .map(|n| (n, true)),
                            preceded(tag("acc + "), nom::character::complete::i64)
                                .map(|n| (n, false)),
                        )),
                        alt((
                            preceded(tag(" if acc > "), nom::character::complete::i64)
                                .map(Condition::Greater),
                            preceded(tag(" if acc < "), nom::character::complete::i64)
                                .map(Condition::Less),
                            tag("").map(|_| Condition::Unconditional),
                        )),
                    )
                        .map(|(n, cond)| Instruction {
                            negate: n.1,
                            add: n.0,
                            condition: cond,
                        }),
                ),
            ),
            |instructions| PuzzleInput { instructions },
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
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"))]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"))]
    fn test_solve_part_1(#[case] input: &str) {
        let input: Result<PuzzleInput, _> = input.parse();

        assert!(input.is_ok(), "parse failed: {:?}", input.err());
    }
}
