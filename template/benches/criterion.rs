use {{project-name}}::puzzle::PuzzleInput;
use {{project-name}}::solution::{part1, part2};

use criterion::Criterion;
use criterion::{criterion_group, criterion_main};

pub fn criterion_benchmark(c: &mut Criterion) {
    let input_files = PuzzleInput::iterate_raw_inputs();
    for (name, content) in input_files {
        let puzzle = match content.parse::<PuzzleInput>() {
            Ok(puzzle) => puzzle,
            Err(e) => {
                eprintln!("Skipping {name}: {e}");
                continue;
            }
        };

        let mut group = c.benchmark_group(format!("{}/{name}", env!("CARGO_PKG_NAME")));
        group.bench_function("parse", |b| b.iter(|| content.parse::<PuzzleInput>()));
        group.bench_function("part1", |b| {
            b.iter_batched(|| puzzle.clone(), part1, criterion::BatchSize::SmallInput)
        });
        group.bench_function("part2", |b| {
            b.iter_batched(|| puzzle.clone(), part2, criterion::BatchSize::SmallInput)
        });
        group.finish();
    }
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
