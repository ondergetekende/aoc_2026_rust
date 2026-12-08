use aoc_grid::{Coordinate, Grid};
use std::collections::HashSet;

use crate::puzzle::PuzzleInput;

fn build_connection_graph(input: PuzzleInput) -> Vec<HashSet<usize>> {
    // Build a 2-way connection graph
    let max_id = input.lights.iter().map(|l| l.id).max().unwrap_or(0);
    let mut connections = Vec::from_fn(max_id as usize + 1, |_| HashSet::<usize>::with_capacity(4));

    for light in &input.lights {
        for connection in &light.connections {
            connections[light.id as usize].insert(*connection as usize);
            connections[*connection as usize].insert(light.id as usize);
        }
    }

    connections
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    let connections = build_connection_graph(input);

    // find the 4 corners. They are distinct in that they only have 2 connections
    let mut frontier: Vec<_> = connections
        .iter()
        .enumerate()
        .filter_map(|(the_id, neighbours)| {
            if neighbours.len() == 2 {
                Some(the_id)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(frontier.len(), 4);

    let max_id = connections.len() - 1;

    let mut distances = Vec::<Option<usize>>::from_fn(max_id + 1, |_| None);

    for distance in 0..((max_id as f64).sqrt() as usize + 1) {
        let next_frontier = frontier
            .iter()
            .flat_map(|&id| connections[id].iter().copied())
            .filter(|&id| distances[id].is_none())
            .collect::<HashSet<_>>();

        frontier
            .iter()
            .for_each(|&id| distances[id] = Some(distance));

        if next_frontier.len() == 1 {
            return Some(next_frontier.iter().next().unwrap().to_string());
        }
        assert!(!next_frontier.is_empty());

        frontier = next_frontier.into_iter().collect();
    }
    None
}

fn reconstruct_grid(input: PuzzleInput) -> Grid<usize> {
    let connections = build_connection_graph(input);

    let corner_count = connections.iter().filter(|c| c.len() == 2).count();
    assert!(corner_count == 4, "Should have 4 corners");

    let edge_count = connections.iter().filter(|c| c.len() == 3).count();
    assert!(edge_count % 4 == 0, "Should have 4 equal edges");
    let edge_length = edge_count / 4 + 2;

    let mut remaining = connections
        .iter()
        .enumerate()
        .filter_map(|(id, c)| if !c.is_empty() { Some(id) } else { None })
        .collect::<HashSet<_>>();

    assert!(
        edge_length * edge_length == remaining.len(),
        "Grid size mismatch"
    );

    let mut grid = Grid::<Option<usize>>::new(edge_length, edge_length);

    // Reconstruct the grid, by matching neighbours
    // This reconstruction is not quite deterministic: there are 4 corners to start with,
    // and for the first neigbour, there are two candidates.
    for row in 0..edge_length as isize {
        for col in 0..edge_length as isize {
            let neighbours = [grid.get((row - 1, col)), grid.get((row, col - 1))]
                .iter()
                .filter_map(|&neighbour| *neighbour.unwrap_or(&None))
                .collect::<Vec<_>>();

            let chosen = remaining
                .iter()
                .copied()
                .find(|&id| {
                    connections[id].len() <= 2 + neighbours.len()
                        && neighbours.iter().all(|n| connections[id].contains(n))
                })
                .expect("No next neighbour found, is grid fully connected?");

            remaining.remove(&chosen);

            grid[(row, col)] = Some(chosen);
        }
    }
    grid.map(|cell| cell.expect("Grid not fully reconstructed"))
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    let grid = reconstruct_grid(input);

    // Define puzzle-specific data (detected from grid width)
    // This data is provided by the puzzle, and as such, this solver is only valid for these cases.
    let (target_coords, target_light) = if grid.width() == 3 {
        (
            [
                Coordinate::new(11, 20),
                Coordinate::new(10, 22),
                Coordinate::new(12, 20),
            ],
            7,
        )
    } else {
        (
            [
                Coordinate::new(47, 30),
                Coordinate::new(29, 59),
                Coordinate::new(56, 35),
            ],
            2026,
        )
    };

    // Find the lights that the puzzle explicitly mentions
    let coords = [1, 2, 3, target_light]
        .iter()
        .map(|&light_id| {
            grid.iter_with_coordinates()
                .find_map(
                    |(coord, &id)| {
                        if id == light_id { Some(coord) } else { None }
                    },
                )
                .expect("Missing light")
        })
        .collect::<Vec<_>>();

    let actual_diffs = coords.windows(2).map(|c| c[1] - c[0]).collect::<Vec<_>>();
    let target_diffs = target_coords
        .windows(2)
        .map(|c| c[1] - c[0])
        .collect::<Vec<_>>();

    // Find the right rotation, by trying all flips and rotates
    let (rotation, flip) = (0isize..4)
        .flat_map(|rotate| [(rotate, true), (rotate, false)])
        .find(|&(rotate, flip)| {
            let transformed = if flip {
                actual_diffs[0].flip_x()
            } else {
                actual_diffs[0]
            }
            .rotate(rotate);
            transformed == target_diffs[0]
        })
        .expect("Could not find a valid rotation");

    let transform = |coordinate: Coordinate| -> Coordinate {
        if flip {
            coordinate.flip_x()
        } else {
            coordinate
        }
        .rotate(rotation)
    };

    // Verify the rotation is consistent with the other diffs.
    for i in 0..target_diffs.len() {
        assert_eq!(transform(actual_diffs[i]), target_diffs[i]);
    }
    // Verify the rotation is correct for all known coordinatesd
    for i in 0..target_coords.len() {
        assert_eq!(
            transform(coords[i] - coords[0]) + target_coords[0],
            target_coords[i]
        );
    }

    let result = transform(coords[3] - coords[0]) + target_coords[0];
    Some(format!("{},{}", result.x, result.y))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::solution;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "6", "12,22")]
    fn test_solve(#[case] input: &str, #[case] solution_p1: &str, #[case] solution_p2: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        let solution_part1 = solution::part1(input.clone());
        let solution_part2 = solution::part2(input);

        assert_eq!(
            solution_part1.unwrap_or("UNSOLVED".to_string()),
            solution_p1.to_string()
        );
        assert_eq!(
            solution_part2.unwrap_or("UNSOLVED".to_string()),
            solution_p2.to_string()
        );
    }

    #[test]
    #[ignore = "requires local inputs/input.txt"]
    fn test_solve_final_input() {
        let input = PuzzleInput::read_input("input.txt").expect("Need input.txt");

        let solution_part1 = solution::part1(input.clone());
        assert_eq!(solution_part1.as_deref(), Some("1582"));

        let solution_part2 = solution::part2(input);
        assert_eq!(solution_part2.as_deref(), Some("45,38"));
    }
}
