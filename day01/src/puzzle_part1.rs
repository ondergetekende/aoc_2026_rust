use std::collections::HashMap;

use crate::puzzle::PuzzleInput;

pub trait Part1 {
    fn part1(&self) -> String;
}

impl Part1 for PuzzleInput {
    fn part1(&self) -> String {
        let mut frequencies = HashMap::new();

        for number in self.numbers.iter() {
            *frequencies.entry(number).or_insert(0) += 1;
        }

        // Find 3 most common numbers
        let mut freq_vec: Vec<_> = frequencies.iter().collect();
        freq_vec.sort_by(|a, b| b.1.cmp(a.1));
        let top_3: i32 = freq_vec.iter().take(3).map(|(n, _)| **n).product();

        top_3.to_string()
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../example_input.txt"), "186276")]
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
