use std::str::FromStr;

use aoc_grid::Grid;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Wall,
    Robot,
    Shelter,
}

impl TryFrom<char> for Cell {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Cell::Empty),
            '#' => Ok(Cell::Wall),
            '@' => Ok(Cell::Robot),
            'S' => Ok(Cell::Shelter),
            _ => Err(format!("Unknown cell: {}", value)),
        }
    }
}

impl From<Cell> for char {
    fn from(c: Cell) -> Self {
        match c {
            Cell::Empty => '.',
            Cell::Wall => '#',
            Cell::Robot => '@',
            Cell::Shelter => 'S',
        }
    }
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub grids: Vec<Grid<Cell>>,
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let grids = text
            .split("\n\n")
            .map(Grid::<Cell>::try_from)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|err| format!("{:?}", err))?;
        Ok(PuzzleInput { grids })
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
