use std::collections::HashMap;

use crate::puzzle::PuzzleInput;

pub trait Part1 {
    fn part1(&self) -> String;
}

pub fn get_frequencies(numbers: &[i32]) -> Vec<(i32, i32)> {
    let mut frequencies = HashMap::new();
    for &number in numbers {
        *frequencies.entry(number).or_insert(0) += 1;
    }
    let mut freq_vec: Vec<_> = frequencies.into_iter().collect();
    freq_vec.sort_by_key(|c| c.1);

    freq_vec
}

impl Part1 for PuzzleInput {
    fn part1(&self) -> String {
        let mut frequencies = get_frequencies(&self.numbers);
        frequencies.reverse();

        if frequencies.len() < 3 {
            return "incomplete".to_string();
        }
        if frequencies[2].1 == frequencies.get(3).map(|(_, count)| *count).unwrap_or(0) {
            return "ambiguous".to_string();
        }

        let top_3: i32 = frequencies.iter().take(3).map(|(n, _)| *n).product();

        top_3.to_string()
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../example_input.txt"), "186276")]
    #[case::empty_input("2 3", "incomplete")]
    #[case::not_enough_numbers("5 4 3 2 2", "ambiguous")]
    fn test_solve(#[case] input: &str, #[case] expected: &str) {
        let input = PuzzleInput::try_from(input).unwrap();
        assert_eq!(input.part1(), expected);
    }

    #[test]
    #[ignore = "requires local day01/input.txt"]
    fn test_solve_final_input() {
        let input = crate::puzzle::read_input("input.txt").expect("Need input.txt");
        let input = PuzzleInput::try_from(input.as_str()).expect("Failed to parse input");
        assert_eq!(input.part1(), "118738980");
    }
}
