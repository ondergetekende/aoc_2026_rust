use crate::puzzle::PuzzleInput;

fn get_password_char(seed: &str, idx: usize) -> char {
    if idx < seed.len() {
        return seed.chars().nth(idx).unwrap();
    }

    // find the repetition offset
    let offset = idx - seed.len();

    // Find the dimensions of the projected repetition
    let triangle_number = -0.5 + (offset as f64 * 8.0 + 1.0).sqrt() / 2.0;

    let lower_bound = triangle_number.floor() as usize;
    let size = lower_bound + 1;
    let index_in_block = (triangle_number.fract() * size as f64).floor() as usize;
    let rev_idx = size - 1 - index_in_block;

    get_password_char(seed, lower_bound + rev_idx)
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    Some(
        (input.start..input.start + input.length)
            .map(|i| get_password_char(&input.puzzle, i - 1))
            .collect::<String>(),
    )
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    Some(
        (input.start..input.start + input.length)
            .map(|i| get_password_char(&input.puzzle, i - 1 + 100000000000000))
            .collect::<String>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::base("abcde", 0, 'a')]
    #[case::base("abcde", 4, 'e')]
    #[case::rep1("abcde", 5, 'a')]
    #[case::rep2("abcde", 6, 'c')]
    #[case::rep4("abcde", 13, 'e')]
    #[case::rep4("abcde", 14, 'd')]
    fn test_get_password_char(#[case] seed: &str, #[case] idx: usize, #[case] result: char) {
        assert_eq!(get_password_char(seed, idx), result);
    }

    #[test]
    fn test_sequence() {
        let seed = "abcde";
        let validated_answer =
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        for (idx, c) in validated_answer.chars().enumerate() {
            assert_eq!(get_password_char(seed, idx), c, "idx {}", idx);
        }
    }

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "dceacbed")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "wmdjrpqjtwmqrptw")]
    fn test_solve_part_1(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part1(input).unwrap_or("UNSOLVED".to_string()), solution);
    }

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "edebcaac")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "djrpttjqmdjrpmwm")]
    fn test_solve_part_2(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part2(input).unwrap_or("UNSOLVED".to_string()), solution);
    }
}
