use crate::puzzle::PuzzleInput;

pub trait Part1 {
    fn part1(&self) -> String;
}

impl Part1 for PuzzleInput {
    fn part1(&self) -> String {
        "UNSOLVED".to_string()
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../example_input.txt"), "UNSOLVED")]
    fn test_solve(#[case] input: &str, #[case] expected: &str) {
        let input = PuzzleInput::try_from(input).unwrap();
        assert_eq!(input.part1(), expected);
    }

    #[test]
    #[ignore = "requires input.txt, which is not committed"]
    fn test_solve_final_input() {
        let input = crate::puzzle::read_input().unwrap();
        let input = PuzzleInput::try_from(input.as_str()).unwrap();
        assert_eq!(input.part1(), "UNSOLVED");
    }
}
