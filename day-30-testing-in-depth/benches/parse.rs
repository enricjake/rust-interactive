// Criterion benchmark: `cargo bench`. `cargo test` does not run it, but
// `cargo clippy --all-targets` compiles it, so it must stay warning-free.

use criterion::{Criterion, black_box, criterion_group, criterion_main};
use day_30_testing_in_depth::word_count;

fn bench_word_count(c: &mut Criterion) {
    let text = "lorem ipsum dolor sit amet ".repeat(1_000);
    c.bench_function("word_count 5000 words", |bencher| {
        bencher.iter(|| word_count(black_box(&text)));
    });
}

criterion_group!(benches, bench_word_count);
criterion_main!(benches);
