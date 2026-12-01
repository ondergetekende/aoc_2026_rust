use puzzle_part1::Part1;
use puzzle_part2::Part2;

pub mod puzzle;
pub mod puzzle_parse;
pub mod puzzle_part1;
pub mod puzzle_part2;

fn main() {
    // The input is read at run time. A missing file is a user error, not a crash.
    let puzzle_input = match puzzle::read_input("input.txt") {
        Ok(input) => input,
        Err(err) => {
            eprintln!("Cannot read input.txt: {err}");
            std::process::exit(1);
        }
    };

    // Solve the puzzle for the given input
    match puzzle::PuzzleInput::try_from(puzzle_input.as_str()) {
        Err(e) => {
            println!("Error: {e:?}");
        }
        Ok(input) => {
            println!("{{project-name}} - part 1: {}", input.part1());
            println!("{{project-name}} - part 2: {}", input.part2());
        }
    };
}
