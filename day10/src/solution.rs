use aoc_grid::Direction;
use pathfinding::directed::astar::astar;

use crate::puzzle::{Cell, PuzzleInput};

pub fn part1(input: PuzzleInput) -> Option<String> {
    let result = input
        .grids
        .iter()
        .map(|g| {
            g.iter_with_coordinates()
                .filter(|(_, c)| **c == crate::puzzle::Cell::Robot)
                .map(|(start, _)| {
                    let r = astar(
                        &start,
                        |&loc| {
                            Direction::CARDINAL_4
                                .iter()
                                .map(move |d| (loc + *d, 1))
                                .filter(|(l, _)| g.get(l).unwrap_or(&Cell::Wall) != &Cell::Wall)
                                .map(|(coord, _)| (coord, 1))
                        },
                        |l| l.y,
                        |l| g.get(l) == Some(&Cell::Shelter),
                    )
                    .expect("Maze should be solvable");
                    r.1 as usize
                })
                .sum::<usize>()
        })
        .product::<usize>();
    Some(result.to_string())
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    let result = input
        .grids
        .iter()
        .map(|g| {
            let r = astar(
                &g.iter_with_coordinates()
                    .filter(|(_, c)| **c == crate::puzzle::Cell::Robot)
                    .map(|(start, _)| start)
                    .collect::<Vec<_>>(),
                |locs| {
                    Direction::CARDINAL_4
                        .iter()
                        .map(move |d| {
                            (
                                locs.iter()
                                    .copied()
                                    .map(|l| {
                                        let new_loc = l + *d;
                                        if g.get(new_loc) != Some(&Cell::Wall) {
                                            new_loc
                                        } else {
                                            l
                                        }
                                    })
                                    .collect::<Vec<_>>(),
                                1,
                            )
                        })
                        .collect::<Vec<_>>()
                },
                |locs| {
                    locs.iter()
                        .map(|l| g.height() - l.y as usize)
                        .max()
                        .unwrap()
                },
                |locs| locs.iter().all(|l| g.get(l) == Some(&Cell::Shelter)),
            )
            .expect("Maze should be solvable");
            r.1
        })
        .product::<usize>();

    Some(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "48384")]
    #[case::example_input(include_str!("../inputs/example_input_s1.txt"), "28")]
    #[case::example_input(include_str!("../inputs/example_input_s2.txt"), "36")]
    #[case::example_input(include_str!("../inputs/example_input_s3.txt"), "48")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "41733120000")]
    fn test_solve_part_1(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part1(input).unwrap_or("UNSOLVED".to_string()), solution);
    }

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "11424")]
    #[case::example_input(include_str!("../inputs/example_input_s1.txt"), "21")]
    #[case::example_input(include_str!("../inputs/example_input_s2.txt"), "16")]
    #[case::example_input(include_str!("../inputs/example_input_s3.txt"), "34")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "UNSOLVED")]
    fn test_solve_part_2(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part2(input).unwrap_or("UNSOLVED".to_string()), solution);
    }
}
