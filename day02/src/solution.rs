use crate::puzzle::{PuzzleInput, WaypointColor};

pub fn part1(input: PuzzleInput) -> Option<String> {
    let (step_count, _) =
        input
            .waypoints
            .into_iter()
            .fold((0i32, WaypointColor::Red), |(count, last), waypoint| {
                let mut n = (6 + (waypoint as u8) - (last as u8)) % 6;

                // Moving to the same color, we need to take a full cycle of 6 steps.
                if n == 0 {
                    n = 6;
                }

                (count + n as i32, waypoint)
            });

    Some(step_count.to_string())
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    // Count the number of moves for each waypoint color
    let move_count: [i32; 6] =
        input
            .waypoints
            .into_iter()
            .fold([0, 0, 0, 0, 0, 0], |mut acc, waypoint| {
                acc[waypoint as usize] += 1;
                acc
            });

    let mut current = WaypointColor::Red as u8;
    let mut total = 0;

    if move_count[current as usize] > 0 {
        // Adjust for the first move
        total += 6;
    };

    for target in [0, 5, 4, 3, 2, 1] {
        if move_count[target] > 0 {
            // Move to the target color
            total += (6 + (target as i32) - (current as i32)) % 6;

            // Perform the remaining moves for this color after the first move
            total += (move_count[target] - 1) * 6;
            current = target as u8;
        }
    }

    Some(total.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::solution;

    use super::*;

    #[rstest]
    #[case::obbvb("obbvb", "16")]
    #[case::roygbv("roygbv", "11")]
    #[case::vbgyor("vbgyor", "30")]
    #[case::vvvvvv("vvvvvv", "35")]
    fn test_solve1(#[case] input: &str, #[case] solution_p1: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        let solution_part1 = solution::part1(input);

        assert_eq!(
            solution_part1.unwrap_or("UNSOLVED".to_string()),
            solution_p1.to_string()
        );
    }

    #[rstest]
    #[case::rybryb("rybryb", "32")]
    #[case::vrvbvg("vrvbvg", "33")]
    #[case::groovyyoyo("groovyyoyo", "55")]
    #[case::roygbvroygbvroygbv("roygbvroygbvroygbv", "103")]
    fn test_solve2(#[case] input: &str, #[case] solution_p2: &str) {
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
            assert_eq!(solution, "3769");
        }
        if let Some(solution) = solution_part2 {
            assert_eq!(solution, "UNSOLVED");
        }
    }
}
