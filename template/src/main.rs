use {{project-name}}::{puzzle::PuzzleInput, solution};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for (name, puzzle) in PuzzleInput::iterate_parsed_inputs() {
        match puzzle {
            Ok(puzzle) => {
                let solution_part1 = solution::part1(puzzle.clone());
                let solution_part2 = solution::part2(puzzle);

                println!(
                    "{f:<20}{s1:<20}{s2:<20}",
                    f = name,
                    s1 = solution_part1.unwrap_or("<no solution>".to_string()),
                    s2 = solution_part2.unwrap_or("<no solution>".to_string()),
                );
            }
            Err(e) => {
                println!("{name:<20}<parse error> {e}");
            }
        }
    }

    Ok(())
}
