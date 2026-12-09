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
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "UNSOLVED")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "UNSOLVED")]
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
