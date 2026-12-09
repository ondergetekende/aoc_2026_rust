use std::hash::{DefaultHasher, Hash, Hasher};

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

fn is_obstruction(tile: Tile, direction: Direction) -> NeighborType {
    if tile == Tile::Obstruction {
        return NeighborType::Obstr;
    }
    if tile == Tile::Empty {
        return NeighborType::Empty;
    }

    let is_obstruction = match tile {
        Tile::Obstruction => unreachable!(),
        Tile::Empty => unreachable!(),

        Tile::TraceBL => direction == Direction::Down || direction == Direction::Left,
        Tile::TraceBR => direction == Direction::Down || direction == Direction::Right,
        Tile::TraceTL => direction == Direction::Up || direction == Direction::Left,
        Tile::TraceTR => direction == Direction::Up || direction == Direction::Right,

        Tile::TraceH => direction == Direction::Up || direction == Direction::Down,
        Tile::TraceV => direction == Direction::Left || direction == Direction::Right,
    };

    if is_obstruction {
        NeighborType::Obstr
    } else {
        NeighborType::Trace
    }
}

fn derive_blanks(grid: aoc_grid::Grid<Tile>) -> aoc_grid::Grid<Tile> {
    let iter = grid.iter_with_coordinates().map(|(coord, val)| {
        if *val != Tile::Empty {
            return *val;
        }
        let obstructions = Direction::CARDINAL_4
            .iter()
            .map(|d| is_obstruction(*grid.get(coord + *d).unwrap_or(&Tile::Obstruction), *d))
            .collect::<Vec<_>>();

        match obstructions.as_slice() {
            // top, right, bott, left
            [Obstr, Obstr, _, _] => Tile::TraceBL,
            [_, Obstr, Obstr, _] => Tile::TraceTL,
            [Obstr, _, _, Obstr] => Tile::TraceBR,
            [_, _, Obstr, Obstr] => Tile::TraceTR,

            [Obstr, _, Obstr, _] => Tile::TraceH,
            [_, Obstr, _, Obstr] => Tile::TraceV,

            [Trace, Trace, _, _] => Tile::TraceTR,
            [Trace, _, _, Trace] => Tile::TraceTL,
            [_, Trace, Trace, _] => Tile::TraceBR,
            [_, _, Trace, Trace] => Tile::TraceBL,

            [Trace, _, Trace, _] => Tile::TraceV,
            [_, Trace, _, Trace] => Tile::TraceH,
            _ => *val,
        }
    });

    Grid::try_from_iter(grid.width(), grid.height(), iter).expect("Same size grid")
}

fn get_hash<T: Hash>(t: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    t.hash(&mut hasher);
    hasher.finish()
}

fn compute_printing_time(grid: &Grid<Tile>) -> i128 {
    //     | takes 2 microseconds to print.
    // - takes 3 microseconds to print.
    // F takes 5 microseconds to print.
    // 7 takes 7 microseconds to print.
    // L takes 11 microseconds to print.
    // J takes 13 microseconds to print.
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

pub fn part1(input: PuzzleInput) -> Option<String> {
    let mut grid = input.grid;

    let mut hash = get_hash(&grid);

    loop {
        let hash_pre = hash;
        grid = derive_blanks(grid);

        hash = get_hash(&grid);

        if hash_pre == hash {
            break;
        }
    }

    // println!("{:?}", grid);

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
