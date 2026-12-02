# Learning Rust through Advent of Code

This repository contains my solutions to the [Advent of Code](https://adventofcode.com/) 2026 problems, written in [Rust](https://www.rust-lang.org/).

I'm doing these puzzles to learn Rust, and AOC puzzles are my main foray into Rust. I've done several years before, so I'm not going into this blank, but I'm sure there are many ways to improve the code. I'm open to suggestions!

I'm also not striving to do all the puzzles, as I don't want to neglect my other responsibilities. I'm just going to do them as I have time and interest.

The toolchain is pinned to the latest stable Rust release in `rust-toolchain.toml`.

# Agent and LLM use

It's 2026, agents are everywhere. We need projects like these to prevent skill atrophy.

Of course, I'll solve all of these puzzles myself, but I will use agents and LLMs to improve the learning process, by having an LLM review my work after a succesful solve. I will apply their changes manually, ensuring I understand and agree with them before merging.

# Operating this environment

* Install [cargo-generate](https://cargo-generate.github.io/cargo-generate/) (`cargo install cargo-generate`).
* Run `cargo generate --path template`, and enter the day number (e.g. `day01`) to generate an environment for a new day.
* Put the puzzle input in `dayNN/inputs/input.txt` (it is not committed).
* In one of the day folders:
    * `cargo test` to run the tests (example-based tests only; the input-based ones are `#[ignore]`d).
    * `cargo run` to solve every file in `dayNN/inputs/`, printing both parts per file. A part whose
      solver returns `None` shows `<no solution>`; a file that fails to parse shows the parse error.
    * `cargo criterion` or `cargo bench` to run benchmarks.

Each day is laid out as:

* `src/puzzle.rs`: the `PuzzleInput` type, its `FromStr` parser, and validation of input assumptions.
* `src/solution.rs`: `part1` and `part2`. Each takes an owned `PuzzleInput` (so it may be consumed
  destructively) and returns `Option<String>`, where `None` means "not solved yet".
* `src/puzzle_io.rs`: reading files from `inputs/`. It's duplicated per day so a day can
  post-process its input.

From the workspace root, run `cargo bench -p dayNN --bench criterion`, replacing
`dayNN` with the crate name. For every parseable file in `dayNN/inputs/`, it reports
parsing, part 1, and part 2 separately. The input is cloned outside the measurement; unparseable
files are skipped with a message.

# Continuous integration

Every push to `main` and every pull request runs `.github/workflows/ci.yml`:

* **Lint**: `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
* **Test**: `cargo test --workspace`.

The lint and test jobs do not need the puzzle inputs, because the inputs are read at run time rather than embedded at compile time.
