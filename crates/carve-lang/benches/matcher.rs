use std::hint::black_box;

use carve_lang::{PatternLibrary, find_matches, plan_rule, syntax::parse_rule};
use criterion::{Criterion, criterion_group, criterion_main};

fn benchmark_matcher(criterion: &mut Criterion) {
    let rule = parse_rule("<AA BB CC DD> => <11 22 33 44>").expect("benchmark rule");
    let library = PatternLibrary::new();
    let mut input = vec![0u8; 1024 * 1024];
    for offset in (0..input.len() - 4).step_by(4096) {
        input[offset..offset + 4].copy_from_slice(&[0xaa, 0xbb, 0xcc, 0xdd]);
    }
    criterion.bench_function("scan_1_mib_sparse_matches", |bencher| {
        bencher.iter(|| {
            find_matches(
                black_box(&rule),
                black_box(&library),
                black_box(&input),
                0,
                input.len(),
            )
            .expect("benchmark match")
        });
    });
    criterion.bench_function("rewrite_codegen_1_mib", |bencher| {
        bencher.iter(|| {
            plan_rule(
                black_box(&rule),
                black_box(&library),
                black_box(&input),
                0,
                input.len(),
            )
            .expect("benchmark rewrite plan")
        });
    });
}

criterion_group!(benches, benchmark_matcher);
criterion_main!(benches);
