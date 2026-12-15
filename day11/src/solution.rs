use std::collections::BTreeSet;

use crate::puzzle::PuzzleInput;

pub fn apply_rule(value: i64, instruction: &crate::puzzle::Instruction) -> i64 {
    let follow = match instruction.condition {
        crate::puzzle::Condition::Greater(n) => value > n,
        crate::puzzle::Condition::Less(n) => value < n,
        crate::puzzle::Condition::Unconditional => true,
    };

    let result = if !follow {
        value
    } else if instruction.negate {
        -value + instruction.add
    } else {
        value + instruction.add
    };

    // println!("apply_rule({value}, {instruction:?}) => {result} (follow: {follow})");
    result
}

pub fn inverse_rule(outcome: i64, instruction: &crate::puzzle::Instruction) -> Vec<i64> {
    let input = if instruction.negate {
        -(outcome - instruction.add)
    } else {
        outcome - instruction.add
    };

    let mut result = Vec::with_capacity(2);
    match instruction.condition {
        crate::puzzle::Condition::Unconditional => {
            result.push(input);
        }
        crate::puzzle::Condition::Greater(threshold) => {
            if input > threshold {
                result.push(input);
            }
            if outcome <= threshold {
                result.push(outcome);
            }
        }
        crate::puzzle::Condition::Less(threshold) => {
            if input < threshold {
                result.push(input);
            }
            if outcome >= threshold {
                result.push(outcome);
            }
        }
    }

    result
}
pub fn part1(input: PuzzleInput) -> Option<String> {
    Some(
        input
            .instructions
            .into_iter()
            .fold(2026, |acc, instr| apply_rule(acc, &instr))
            .to_string(),
    )
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    let result = input
        .instructions
        .into_iter()
        .rev()
        .fold(BTreeSet::from([2026]), |acc, instr| {
            println!("acc: {accl:?}, instr: {instr:?}", accl = acc.len());
            acc.into_iter()
                .flat_map(|v| inverse_rule(v, &instr))
                .collect::<BTreeSet<_>>()
        });

    println!("result: {result:?}");
    Some(result.len().to_string())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "3545")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "14666648")]
    fn test_solve_part_1(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part1(input).unwrap_or("UNSOLVED".to_string()), solution);
    }

    #[rstest]
    // #[case::a1("acc = 0 - acc", -1, &[1])]
    // #[case::a2("acc = acc + 2", -1, &[-3])]
    // #[case::a3("acc = acc + 5 if acc < 10", 10, &[5, 10])]
    // #[case::a4("acc = acc + 5 if acc < 11", 10, &[5])]

    // acc = 2026 # acc = acc + 48 if acc < 460
    // #[case::example_l01("acc = acc + 48 if acc < 460", 2026, &[2026])]
    // // acc = 2026 # acc = 1538 - acc
    // #[case::example_l02("acc = 1538 - acc", -488, &[2026])]
    // // acc = -488 # acc = 2109 - acc if acc > 1055
    #[case::example_l03("acc = 2109 - acc if acc > 1055", -488, &[-488])]
    // acc = -488 # acc = acc + 513
    #[case::example_l04("acc = acc + 513", 25, &[-488])]
    // acc = 25 # acc = acc + -8 if acc > 1554
    #[case::example_l05("acc = acc + -8 if acc > 1554", 25, &[25])]
    // acc = 25 # acc = 3937 - acc
    #[case::example_l06("acc = 3937 - acc", 3912, &[25])]
    // acc = 3912 # acc = 4773 - acc if acc > 2385
    #[case::example_l07("acc = 4773 - acc if acc > 2385", 861, &[3912])]
    // acc = 861 # acc = acc + 1 if acc > 2380
    #[case::example_l08("acc = acc + 1 if acc > 2380", 861, &[861])]
    // acc = 861 # acc = 4765 - acc if acc < 2382
    #[case::example_l09("acc = 4765 - acc if acc < 2382", 3904, &[861])]
    // acc = 3904 # acc = acc + -1 if acc < 2384
    #[case::example_l10("acc = acc + -1 if acc < 2384", 3904, &[3904])]
    // acc = 3904 # acc = 4769 - acc if acc < 2385
    #[case::example_l11("acc = 4769 - acc if acc < 2385", 3904, &[3904])]
    // acc = 3904 # acc = acc + -359
    #[case::example_l12("acc = acc + -359", 3545, &[3904])]
    // acc = 3545
    fn test_inverse(#[case] input: &str, #[case] target: i64, #[case] valid_inputs: &[i64]) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");
        let instruction = input.instructions[0];

        for val in valid_inputs {
            assert_eq!(apply_rule(*val, &instruction), target, "case not valid");
        }

        let found_inverses = inverse_rule(target, &instruction)
            .iter()
            .copied()
            .collect::<HashSet<_>>();

        for val in &found_inverses {
            assert_eq!(
                apply_rule(*val, &instruction),
                target,
                "discovered rule not valid"
            );
        }
        // let expected_lookup = valid_inputs.iter().copied().collect::<HashSet<_>>();

        // assert_eq!(found_inverses, expected_lookup);
    }

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "40")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "UNSOLVED")]
    fn test_solve_part_2(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        assert_eq!(part2(input).unwrap_or("UNSOLVED".to_string()), solution);
    }
}
