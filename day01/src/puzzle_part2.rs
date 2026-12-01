use crate::puzzle::PuzzleInput;
use crate::puzzle_part1::get_frequencies;

pub trait Part2 {
    fn part2(&self) -> String;
}

impl Part2 for PuzzleInput {
    fn part2(&self) -> String {
        let frequencies = get_frequencies(&self.numbers);

        if frequencies.len() < 3 {
            return "incomplete".to_string();
        }
        if frequencies[2].1 == frequencies.get(3).map(|(_, count)| *count).unwrap_or(0) {
            return "ambiguous".to_string();
        }

        let bottom_3: i32 = frequencies.iter().take(3).map(|(n, _)| *n).product();

        bottom_3.to_string()
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../example_input.txt"), "193050")]
    fn test_solve(#[case] input: &str, #[case] expected: &str) {
        let input = PuzzleInput::try_from(input).unwrap();
        assert_eq!(input.part2(), expected);
    }

    #[test]
    fn test_solve_final_input() {
        let input = crate::puzzle::read_input("input.txt").expect("Need input.txt");
        let input = PuzzleInput::try_from(input.as_str()).expect("Failed to parse input");
        assert_eq!(input.part2(), "151461720");
    }
}
