use std::collections::HashMap;

use crate::puzzle::PuzzleInput;

pub fn get_frequencies(numbers: &[i32]) -> Vec<(i32, i32)> {
    let mut frequencies = HashMap::new();
    for &number in numbers {
        *frequencies.entry(number).or_insert(0) += 1;
    }
    let mut freq_vec: Vec<_> = frequencies.into_iter().collect();
    freq_vec.sort_by_key(|c| c.1);

    freq_vec
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    let mut frequencies = get_frequencies(&input.numbers);
    frequencies.reverse();

    if frequencies.len() < 3 {
        return Some("incomplete".to_string());
    }
    if frequencies[2].1 == frequencies.get(3).map(|(_, count)| *count).unwrap_or(0) {
        return Some("ambiguous".to_string());
    }

    let top_3: i32 = frequencies.iter().take(3).map(|(n, _)| *n).product();

    Some(top_3.to_string())
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    let frequencies = get_frequencies(&input.numbers);

    if frequencies.len() < 3 {
        return Some("incomplete".to_string());
    }
    if frequencies[2].1 == frequencies.get(3).map(|(_, count)| *count).unwrap_or(0) {
        return Some("ambiguous".to_string());
    }

    let bottom_3: i32 = frequencies.iter().take(3).map(|(n, _)| *n).product();

    Some(bottom_3.to_string())
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "186276", "193050")]
    fn test_solve(#[case] input: &str, #[case] solution_p1: &str, #[case] solution_p2: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        let solution_part1 = part1(input.clone());
        let solution_part2 = part2(input);

        assert_eq!(
            solution_part1.unwrap_or("UNSOLVED".to_string()),
            solution_p1.to_string()
        );
        assert_eq!(
            solution_part2.unwrap_or("UNSOLVED".to_string()),
            solution_p2.to_string()
        );
    }

    #[rstest]
    #[case::empty_input("2 3", "incomplete")]
    #[case::not_enough_numbers("5 4 3 2 2", "ambiguous")]
    fn test_part1_edge_cases(#[case] input: &str, #[case] expected: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");
        assert_eq!(part1(input), Some(expected.to_string()));
    }

    #[test]
    #[ignore = "requires local inputs/input.txt"]
    fn test_solve_final_input() {
        let input = PuzzleInput::read_input("input.txt").expect("Need input.txt");

        assert_eq!(part1(input.clone()), Some("118738980".to_string()));
        assert_eq!(part2(input), Some("151461720".to_string()));
    }
}
