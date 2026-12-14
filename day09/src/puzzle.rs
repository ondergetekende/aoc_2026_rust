use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tile {
    Empty,
    Obstruction,
    TraceV,
    TraceH,
    TraceBR,
    TraceBL,
    TraceTL,
    TraceTR,
}

impl TryFrom<char> for Tile {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Tile::Empty),
            '#' => Ok(Tile::Obstruction),
            '|' => Ok(Tile::TraceV),
            '│' => Ok(Tile::TraceV),
            '-' => Ok(Tile::TraceH),
            '─' => Ok(Tile::TraceH),
            'F' => Ok(Tile::TraceBR),
            '┌' => Ok(Tile::TraceBR),
            'J' => Ok(Tile::TraceTL),
            '┘' => Ok(Tile::TraceTL),
            '7' => Ok(Tile::TraceBL),
            '┐' => Ok(Tile::TraceBL),
            'L' => Ok(Tile::TraceTR),
            '└' => Ok(Tile::TraceTR),
            _ => Err(format!("Unknown tile: {}", c)),
        }
    }
}

impl From<Tile> for char {
    fn from(c: Tile) -> Self {
        match c {
            Tile::Empty => '.',
            Tile::Obstruction => '#',
            Tile::TraceV => '│',
            Tile::TraceH => '─',
            Tile::TraceBR => '┌',
            Tile::TraceTL => '┘',
            Tile::TraceBL => '┐',
            Tile::TraceTR => '└',
        }
    }
}

#[derive(Debug, Clone)]
pub struct PuzzleInput {
    pub grid: aoc_grid::Grid<Tile>,
}

impl FromStr for PuzzleInput {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let grid = aoc_grid::Grid::from_str(text)
            .map_err(|e| format!("{:?}", e))?
            .map_into(|g: char| Tile::try_from(g));

        if let Some(Err(s)) = grid.iter().find(|r| r.is_err()) {
            return Err(s.clone());
        }

        Ok(PuzzleInput {
            grid: grid.map_into(|t| t.unwrap()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::example_input(include_str!("../inputs/trivial_input.txt"))]
    #[case::example_input(include_str!("../inputs/example_input.txt"))]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"))]
    fn test_solve_part_1(#[case] input: &str) {
        let input: Result<PuzzleInput, _> = input.parse();

        assert!(input.is_ok(), "parse failed: {:?}", input.err());
    }
}
