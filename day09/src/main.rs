use day09::{puzzle::PuzzleInput, solution};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for (name, puzzle) in PuzzleInput::iterate_parsed_inputs() {
        match puzzle {
            Ok(puzzle) => {
                print!("{:<20}", name);
                let solution_part1 = solution::part1(puzzle.clone());
                std::io::Write::flush(&mut std::io::stdout())?;
                print!(
                    "{:<20}",
                    solution_part1.unwrap_or("<no solution>".to_string())
                );
                std::io::Write::flush(&mut std::io::stdout())?;
                let solution_part2 = solution::part2(puzzle);
                println!(
                    "{:<20}",
                    solution_part2.unwrap_or("<no solution>".to_string())
                );
            }
            Err(e) => {
                println!("{name:<20}<parse error> {e}");
            }
        }
    }

    Ok(())
}
