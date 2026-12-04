use crate::puzzle::Color;
use crate::puzzle::PuzzleInput;

fn is_repeatable(input: &[Option<Color>], len: usize) -> bool {
    // Seed the comparisson buffer, the first repetition will always match anyway.
    let mut found_colors = input[..len].to_vec();

    // For each color after the initial buffer, attempt to check if it matches the buffer
    input.iter().enumerate().skip(len).all(|(i, &color)| {
        if let Some(color) = color {
            if found_colors[i % len].is_none() {
                // Color seen, but buffer is still a wildcard
                found_colors[i % len] = Some(color);
                true
            } else {
                // Buffer has a color, check match
                found_colors[i % len] == Some(color)
            }
        } else {
            // Wildcard, always matches
            true
        }
    })
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    Some(
        input
            .codes
            .iter()
            // Find the lowest repeatable length
            .map(|row| {
                // test all repeat length, except full row, as we can use the fallback for that.
                (1..=row.len() - 1)
                    // find the first repeatable length
                    .find(|len| is_repeatable(row, *len))
                    // fall back to string length
                    .unwrap_or(row.len())
            })
            .sum::<usize>()
            .to_string(),
    )
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    // Combine all rows into one sequence
    let combined_input = input.codes.concat();

    Some(
        // test all repeat length, except full row, as we can use the fallback for that.
        (1..=combined_input.len() - 1)
            // Find the first repeatable length
            .find(|len| is_repeatable(&combined_input, *len))
            // fallback to full length when no repeat found (not actually in any of the puzzles)
            .unwrap_or(combined_input.len())
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::solution;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_part1.txt"), "16")]
    #[case::example_a("rgbrgbrgbr", "3")]
    #[case::example_b("?rv", "2")]
    #[case::example_c("o??v???y", "5")]
    #[case::example_d("??bg?v??", "4")]
    #[case::example_e("??b?????", "1")]
    #[case::example_f("???", "1")]
    fn test_solve_part1(#[case] input: &str, #[case] solution_p1: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        let solution_part1 = solution::part1(input);

        assert_eq!(
            solution_part1.unwrap_or("UNSOLVED".to_string()),
            solution_p1.to_string()
        );
    }
    #[rstest]
    #[case::example_input(include_str!("../inputs/example_part2.txt"), "16")]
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
            assert_eq!(solution, "7893");
        }
        if let Some(solution) = solution_part2 {
            assert_eq!(solution, "1995");
        }
    }
}
