use std::collections::HashSet;

use crate::puzzle::{Button, PuzzleInput};

fn apply_button(input: i64, button: &Button) -> i64 {
    let result = match *button {
        Button::Digit(d) => input * 10 + d as i64,
        Button::Multiply(d) => input * d as i64,
        Button::Divide(d) => input / d as i64,
        Button::Replace(a, b) => {
            if input == a as i64 {
                return b as i64;
            }

            let mut input = input;
            let mut nums = Vec::new();
            while input > 0 {
                nums.push((input % 10) as i8);
                input /= 10;
            }
            nums.iter().rev().fold(0i64, |acc, &x| {
                acc * 10 + if x == a { b as i64 } else { x as i64 }
            })
        }
        Button::Oct => {
            let mut input = input;
            let mut nums = Vec::new();
            while input > 0 {
                nums.push((input % 8) as i8);
                input /= 8;
            }
            nums.iter().rev().fold(0i64, |acc, &x| acc * 10 + x as i64)
        }
        Button::Backspace => input.div_euclid(10),
    };

    // Apply the 'ignore if over 4 digits' rule
    if result >= 10000 { input } else { result }
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    let mut reachable = HashSet::new();
    reachable.insert(0);

    Some(
        (0..3)
            .fold(reachable, |mut reachable, _| {
                let new_reachable = input
                    .buttons
                    .iter()
                    .flat_map(|btn| reachable.iter().map(|&x| apply_button(x, btn)))
                    .collect::<HashSet<i64>>();
                reachable.extend(new_reachable);
                reachable
            })
            .iter()
            .sum::<i64>()
            .to_string(),
    )
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    let mut reachable = HashSet::new();
    reachable.insert(0);

    loop {
        let new_reachable = input
            .buttons
            .iter()
            .flat_map(|btn| reachable.iter().map(|&x| apply_button(x, btn)))
            .collect::<HashSet<i64>>();
        if new_reachable.iter().all(|x| reachable.contains(x)) {
            break Some(reachable.iter().sum::<i64>().to_string());
        }

        reachable.extend(new_reachable);
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::solution;

    use super::*;

    #[rstest]
    #[case::primitive_oct_1(7, &[Button::Oct], 7)]
    #[case::primitive_oct_1(8, &[Button::Oct], 10)]
    #[case::primitive_oct_1(9, &[Button::Oct], 11)]
    #[case::primitive_bksp_7(7, &[Button::Backspace], 0)]
    #[case::primitive_bksp_70(70, &[Button::Backspace], 7)]
    #[case::primitive_bksp_79(79, &[Button::Backspace], 7)]
    #[case::primitive_replace_0(10, &[Button::Replace(0, 3)], 13)]
    #[case::primitive_replace_0(0, &[Button::Replace(0, 3)], 3)]
    // 1: [9][oct][bksp]
    #[case::example_1(0, &[Button::Digit(9), Button::Oct, Button::Backspace], 1)]
    // 2: [9] [/2] [/2]
    #[case::example_2(0, &[Button::Digit(9), Button::Divide(2), Button::Divide(2)], 2)]
    // 4: [9][/2]
    #[case::example_4(0, &[Button::Digit(9), Button::Divide(2)], 4)]
    // 5: [9][oct][/2]
    #[case::example_5(0, &[Button::Digit(9), Button::Oct, Button::Divide(2)], 5)]
    // 8: [9][*9][bksp]
    #[case::example_8(0, &[Button::Digit(9), Button::Multiply(9), Button::Backspace], 8)]
    // 9: [9]
    #[case::example_9(0, &[Button::Digit(9)], 9)]
    // 11: [9][oct]
    #[case::example_11(0, &[Button::Digit(9), Button::Oct], 11)]
    // 13: [9][oct][oct]
    #[case::example_13(0, &[Button::Digit(9), Button::Oct, Button::Oct], 13)]
    // 36: [9][/2][*9]
    #[case::example_36(0, &[Button::Digit(9), Button::Divide(2), Button::Multiply(9)], 36)]
    // 40: [9][*9][/2]
    #[case::example_40(0, &[Button::Digit(9), Button::Multiply(9), Button::Divide(2)], 40)]
    // 49: [9][9][/2]
    #[case::example_49(0, &[Button::Digit(9), Button::Digit(9), Button::Divide(2)], 49)]
    // 81: [9][*9]
    #[case::example_81(0, &[Button::Digit(9), Button::Multiply(9)], 81)]
    // 89: [9][*9][1->9]
    #[case::example_89(0, &[Button::Digit(9), Button::Multiply(9), Button::Replace(1,9)], 89)]
    #[case::example_89a(0, &[Button::Digit(9)], 9)]
    #[case::example_89b(9, &[Button::Multiply(9)], 81)]
    #[case::example_89c(81, &[Button::Replace(1,9)], 89)]
    // 99: [9][9]
    #[case::example_99(0, &[Button::Digit(9), Button::Digit(9)], 99)]
    // 119: [9][oct][9]
    #[case::example_119(0, &[Button::Digit(9), Button::Oct, Button::Digit(9)], 119)]
    // 121: [9][*9][oct]
    #[case::example_121(0, &[Button::Digit(9), Button::Multiply(9), Button::Oct], 121)]
    // 143: [9][9][oct]
    #[case::example_143(0, &[Button::Digit(9), Button::Digit(9), Button::Oct], 143)]
    // 729: [9][*9][*9]
    #[case::example_729(0, &[Button::Digit(9), Button::Multiply(9), Button::Multiply(9)], 729)]
    // 819: [9][*9][9]
    #[case::example_819(0, &[Button::Digit(9), Button::Multiply(9), Button::Digit(9)], 819)]
    // 891: [9][9][*9]
    #[case::example_891(0, &[Button::Digit(9), Button::Digit(9), Button::Multiply(9)], 891)]
    // 999: [9][9][9]
    #[case::example_999(0, &[Button::Digit(9), Button::Digit(9), Button::Digit(9)], 999)]
    fn test_apply(#[case] start: i64, #[case] buttons: &[Button], #[case] result: i64) {
        let calculated = buttons.iter().fold(start, apply_button);
        assert_eq!(calculated, result);
    }

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "4268", "35332647")]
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
            // > 15279
            assert_eq!(solution, "18997");
        }
        if let Some(solution) = solution_part2 {
            assert_eq!(solution, "41593922");
        }
    }
}
