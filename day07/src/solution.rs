use z3::ast::Real;

use crate::puzzle::{LocationRule, PuzzleInput};

fn build_solver(input: PuzzleInput) -> z3::Solver {
    let solver = z3::Solver::new();
    for (id, rule) in input.rules.into_iter() {
        let tgt_x = Real::new_const(format!("{}_x", id));
        let tgt_y = Real::new_const(format!("{}_y", id));

        match rule {
            LocationRule::Exact { coord } => {
                solver.assert(tgt_x.eq(Real::from_rational(coord.x as i64, 1)));
                solver.assert(tgt_y.eq(Real::from_rational(coord.y as i64, 1)));
            }
            LocationRule::Relative { coord, rel } => {
                let rel_x = Real::new_const(format!("{}_x", rel));
                let rel_y = Real::new_const(format!("{}_y", rel));

                solver.assert(tgt_x.eq(Real::from_rational(coord.x as i64, 1) + &rel_x));
                solver.assert(tgt_y.eq(Real::from_rational(coord.y as i64, 1) + &rel_y));
            }
            LocationRule::Between { rel } => {
                let rel0_x = Real::new_const(format!("{}_x", rel[0]));
                let rel0_y = Real::new_const(format!("{}_y", rel[0]));

                let rel1_x = Real::new_const(format!("{}_x", rel[1]));
                let rel1_y = Real::new_const(format!("{}_y", rel[1]));

                let two = Real::from_rational(2, 1);

                solver.assert((tgt_x * &two).eq(&rel0_x + &rel1_x));
                solver.assert((tgt_y * &two).eq(&rel0_y + &rel1_y));
            }
        }
    }

    solver
}

pub fn part1(input: PuzzleInput) -> Option<String> {
    let solver = build_solver(input);
    if let z3::SatResult::Sat = solver.check() {
        let model = solver.get_model()?;
        let x = model.eval(&Real::new_const("SHOVEL_x"), true)?.approx_f64();
        let y = model.eval(&Real::new_const("SHOVEL_y"), true)?.approx_f64();

        return Some(format!("{},{}", x, y));
    }

    None
}

pub fn part2(input: PuzzleInput) -> Option<String> {
    let solver = build_solver(input);
    if let z3::SatResult::Sat = solver.check() {
        let model = solver.get_model()?;
        let x = model.eval(&Real::new_const("X_x"), true)?.approx_f64();
        let y = model.eval(&Real::new_const("X_y"), true)?.approx_f64();

        return Some(format!("{},{}", x, y));
    }

    None
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use crate::solution;

    use super::*;

    #[rstest]
    #[case::example_input(include_str!("../inputs/example_input.txt"), "10185,13797")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "17140,14715")]
    fn test_solve1(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        let actual_solution = solution::part1(input);

        assert_eq!(actual_solution.unwrap_or("UNSOLVED".to_string()), solution);
    }
    #[rstest]
    // #[case::example_input(include_str!("../inputs/example_input.txt"), "10185,13797")]
    #[ignore = "requires local inputs/input.txt"]
    #[case::final_input(include_str!("../inputs/input.txt"), "13744,12365")]
    fn test_solve2(#[case] input: &str, #[case] solution: &str) {
        let input: PuzzleInput = input.parse().expect("Unparseable puzzle");

        let actual_solution = solution::part2(input);

        assert_eq!(actual_solution.unwrap_or("UNSOLVED".to_string()), solution);
    }
}
