use std::io::ErrorKind;

use day01::puzzle::{PuzzleInput, read_input};
use day01::puzzle_part1::Part1;
use day01::puzzle_part2::Part2;

use criterion::Criterion;
use criterion::{criterion_group, criterion_main};

pub fn criterion_benchmark(c: &mut Criterion) {
    let text = match read_input("input.txt") {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => {
            eprintln!("Skipping day01 benchmarks: day01/input.txt not found");
            return;
        }
        Err(err) => panic!("Cannot read day01/input.txt: {err}"),
    };
    let puzzle = PuzzleInput::try_from(text.as_str()).expect("Cannot parse day01/input.txt");
    let mut group = c.benchmark_group("day01/input");
    group.bench_function("parse", |b| b.iter(|| PuzzleInput::try_from(text.as_str())));
    group.bench_function("part1", |b| b.iter(|| puzzle.part1()));
    group.bench_function("part2", |b| b.iter(|| puzzle.part2()));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
