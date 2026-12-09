use aoc_grid::{Direction, Grid};

use crate::{
    puzzle::{PuzzleInput, Tile},
    solution::NeighborType::{Obstr, Trace},
};

#[derive(Debug, PartialEq, Eq)]
enum NeighborType {
    Obstr,
    Trace,
    Empty,
}

fn get_connected_neighbors(tile: Tile) -> &'static [Direction] {
    match tile {
        Tile::TraceV => &[Direction::Left, Direction::Right],
        Tile::TraceH => &[Direction::Up, Direction::Down],
        Tile::TraceBL => &[Direction::Down, Direction::Left],
        Tile::TraceBR => &[Direction::Down, Direction::Right],
        Tile::TraceTR => &[Direction::Up, Direction::Right],
        Tile::TraceTL => &[Direction::Up, Direction::Left],

        Tile::Empty => &[
            Direction::Down,
            Direction::Right,
            Direction::Up,
            Direction::Left,
        ],
        _ => &[],
    }
}

fn is_obstruction(tile: Tile, direction: Direction) -> NeighborType {
    if tile == Tile::Obstruction {
        return NeighborType::Obstr;
    }
    if tile == Tile::Empty {
        return NeighborType::Empty;
    }

    if get_connected_neighbors(tile).contains(&direction) {
        NeighborType::Obstr
    } else {
        NeighborType::Trace
    }
}

fn compute_printing_time(grid: &Grid<Tile>) -> i128 {
    grid.iter_with_coordinates()
        .map(|(coord, tile)| {
            (
                coord,
                match tile {
                    Tile::TraceV => 2,
                    Tile::TraceH => 3,
                    Tile::TraceBR => 5,
                    Tile::TraceBL => 7,
                    Tile::TraceTR => 11,
                    Tile::TraceTL => 13,
                    _ => 0,
                },
            )
        })
        .map(|(coord, time)| (1 + coord.y as i128 + coord.x as i128 * 1000) * time)
        .sum()
}

pub fn derive_blanks(grid: Grid<Tile>) -> Grid<Tile> {
    let mut grid = grid;

    loop {
        let changes = grid
            .iter_with_coordinates()
            .filter(|(_, tile)| **tile == Tile::Empty)
            .filter_map(|(coord, _tile)| {
                let neighbours = Direction::CARDINAL_4
                    .iter()
                    .map(|d| {
                        is_obstruction(*grid.get(coord + *d).unwrap_or(&Tile::Obstruction), *d)
                    })
                    .collect::<Vec<_>>();

                match neighbours.as_slice() {
                    // top, right, bott, left
                    [Obstr, Obstr, _, _] => Some((coord, Tile::TraceBL)),
                    [_, Obstr, Obstr, _] => Some((coord, Tile::TraceTL)),
                    [Obstr, _, _, Obstr] => Some((coord, Tile::TraceBR)),
                    [_, _, Obstr, Obstr] => Some((coord, Tile::TraceTR)),

                    [Obstr, _, Obstr, _] => Some((coord, Tile::TraceH)),
                    [_, Obstr, _, Obstr] => Some((coord, Tile::TraceV)),

                    [Trace, Trace, _, _] => Some((coord, Tile::TraceTR)),
                    [Trace, _, _, Trace] => Some((coord, Tile::TraceTL)),
                    [_, Trace, Trace, _] => Some((coord, Tile::TraceBR)),
                    [_, _, Trace, Trace] => Some((coord, Tile::TraceBL)),

                    [Trace, _, Trace, _] => Some((coord, Tile::TraceV)),
                    [_, Trace, _, Trace] => Some((coord, Tile::TraceH)),
                    _ => None,
                }
            })
            .collect::<Vec<_>>();

        if !changes.is_empty() {
            for (coord, tile) in changes.into_iter() {
                grid[coord] = tile;
            }
        } else {
            break;
        }
    }

    grid
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    let grid = derive_blanks(input.grid);

    Some(compute_printing_time(&grid).to_string())
}

pub fn part2(_input: PuzzleInput) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::trivial_input(include_str!("../inputs/trivial_input.txt"), "50104")]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "1853455")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "7972978718")]
    fn test_solve_part_1(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part1(input).unwrap_or("UNSOLVED".to_string()), solution);
    }

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "UNSOLVED")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "UNSOLVED")]
    fn test_solve_part_2(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part2(input).unwrap_or("UNSOLVED".to_string()), solution);
    }
}
