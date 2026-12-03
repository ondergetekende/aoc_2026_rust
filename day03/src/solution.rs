use crate::puzzle::{PuzzleInput, Tile::Tree};
use aoc_grid::Coordinate;
use itertools::Itertools;

pub fn part1(input: PuzzleInput) -> Option<String> {
    Some(
        input
            .floor
            // Iterate over all coordinates and filter out the ones that contain trees
            .iter_with_coordinates()
            .filter_map(|(coord, &cell)| if cell == Tree { Some(coord) } else { None })
            .array_combinations::<2>()
            // Only consider pairs where the first corner is left of the right corner.
            // We'd find the diagonal corners of potential squares here.
            .filter(|corners| corners[0].x < corners[1].x)
            // Only consider pairs that form a square
            .filter(|corners| {
                (corners[0].y - corners[1].y).abs() == (corners[0].x - corners[1].x).abs()
            })
            // Check that the other corners of the rectangle are also trees
            .filter(|corners| {
                input.floor[(corners[0].x, corners[1].y)] == Tree
                    && input.floor[(corners[1].x, corners[0].y)] == Tree
            })
            // .inspect(|coords| println!("{:#?}", coords))
            .count()
            .to_string(),
    )
}

fn rotate_cw(coord: Coordinate) -> Coordinate {
    Coordinate {
        x: coord.y,
        y: -coord.x,
    }
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    Some(
        input
            .floor
            // Iterate over all coordinates and filter out the ones that contain trees
            .iter_with_coordinates()
            .filter_map(|(coord, &cell)| if cell == Tree { Some(coord) } else { None })
            // Build pairs that will form the first edge of a potential square
            // because the underlying iterator is row-major, these pairs are guaranteed to point to
            // the right or downward direction.
            .array_combinations::<2>()
            .filter(|corners| {
                let dir = corners[1] - corners[0];
                // The pairs form the first edge of a square. Only look at the top edge to avoid duplicates.
                if dir.x > 0 && dir.y >= 0 {
                    return false;
                }
                // check if there are indeed trees on the other two corners of the square
                let corner3 = corners[1] + rotate_cw(dir);
                let corner4 = corner3 - dir;

                if input.floor.get(corner3) != Some(&Tree) {
                    return false;
                }
                if input.floor.get(corner4) != Some(&Tree) {
                    return false;
                }
                true
            })
            // .inspect(|coords| println!("{:#?}", coords))
            .count()
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::solution;

    use super::*;

    #[rstest]
    #[case::example_a(include_str!("../inputs/example-a-1.txt"), "1")]
    #[case::example_b(include_str!("../inputs/example-b-1.txt"), "1")]
    #[case::example_c(include_str!("../inputs/example-c-1.txt"), "1")]
    #[case::example_d(include_str!("../inputs/example-d-1.txt"), "1")]
    #[case::example_e(include_str!("../inputs/example-e-2.txt"), "2")]
    #[case::example_f(include_str!("../inputs/example-f-2.txt"), "2")]
    #[case::example_g(include_str!("../inputs/example-g-2.txt"), "2")]
    #[case::example_h(include_str!("../inputs/example-h-2.txt"), "2")]
    #[case::example_i(include_str!("../inputs/example-i-5.txt"), "5")]
    #[case::example_j(include_str!("../inputs/example-j-30.txt"), "30")]
    fn test_solve_part1(#[case] input: &str, #[case] solution_p1: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        let solution_part1 = solution::part1(input.clone());

        assert_eq!(
            solution_part1.unwrap_or("UNSOLVED".to_string()),
            solution_p1.to_string()
        );
    }

    #[rstest]
    #[case::example2_1a(include_str!("../inputs/example2-1a.txt"), "1")]
    #[case::example2_1b(include_str!("../inputs/example2-1b.txt"), "1")]
    #[case::example2_1c(include_str!("../inputs/example2-1c.txt"), "1")]
    #[case::example2_1d(include_str!("../inputs/example2-1d.txt"), "1")]
    #[case::example2_5(include_str!("../inputs/example2-5.txt"), "5")]
    #[case::example2_6a(include_str!("../inputs/example2-6.txt"), "6")]
    #[case::example2_6b(include_str!("../inputs/example2-6b.txt"), "6")]
    #[case::example2_196(include_str!("../inputs/example2-196.txt"), "196")]
    fn test_solve_part2(#[case] input: &str, #[case] solution_p2: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        let solution_part2 = solution::part2(input);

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
        let solution_part2 = solution::part2(input);

        if let Some(solution) = solution_part1 {
            assert_eq!(solution, "387");
        }
        if let Some(solution) = solution_part2 {
            assert_eq!(solution, "1916");
        }
    }
}
