use std::str::FromStr;

use aoc_grid::Grid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Tree,
}

impl TryFrom<char> for Tile {
    type Error = String;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Tile::Empty),
            '#' => Ok(Tile::Tree),
            _ => Err(format!("Invalid tile character: {}", c)),
        }
    }
}

impl From<Tile> for char {
    fn from(tile: Tile) -> Self {
        match tile {
            Tile::Empty => '.',
            Tile::Tree => '#',
        }
    }
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub floor: Grid<Tile>,
}

impl PuzzleInput {
    fn validate_assumptions(&self) -> Result<(), String> {
        if self.floor.is_empty() {
            return Err("Grid must have non-zero dimensions".to_string());
        }
        // Add validation here
        Ok(())
    }
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let n = text
            .lines()
            .map(|line| {
                line.chars()
                    .map(Tile::try_from)
                    .collect::<Result<Vec<_>, _>>()
            })
            .collect::<Result<Vec<_>, _>>()?;

        let result = PuzzleInput {
            floor: Grid::try_from(n).map_err(|err| format!("{:#?}", err))?,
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
    #[case::example_a(include_str!("../inputs/example-a-1.txt"))]
    #[case::example_b(include_str!("../inputs/example-b-1.txt"))]
    #[case::example_c(include_str!("../inputs/example-c-1.txt"))]
    #[case::example_d(include_str!("../inputs/example-d-1.txt"))]
    #[case::example_e(include_str!("../inputs/example-e-2.txt"))]
    #[case::example_f(include_str!("../inputs/example-f-2.txt"))]
    #[case::example_g(include_str!("../inputs/example-g-2.txt"))]
    #[case::example_h(include_str!("../inputs/example-h-2.txt"))]
    #[case::example_i(include_str!("../inputs/example-i-5.txt"))]
    #[case::example_j(include_str!("../inputs/example-j-30.txt"))]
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
