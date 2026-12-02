use crate::puzzle::PuzzleInput;

pub fn part1(_input: PuzzleInput) -> Option<String> {
    // Implement the solution for part 1 here
    None // not yet solved
}

pub fn part2(_input: PuzzleInput) -> Option<String> {
    // Implement the solution for part 2 here
    None // not yet solved
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::solution;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "UNSOLVED", "UNSOLVED")]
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
        let solution_part2 = solution::part2(input);

        if let Some(solution) = solution_part1 {
            assert_eq!(solution, "UNSOLVED");
        }
        if let Some(solution) = solution_part2 {
            assert_eq!(solution, "UNSOLVED");
        }
    }
}
