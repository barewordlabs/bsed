use std::hint::black_box;

use bsed_lang::{PatternLibrary, find_matches, plan_rule, syntax::parse_rule};
use criterion::{Criterion, criterion_group, criterion_main};

fn benchmark_matcher(criterion: &mut Criterion) {
    let library = PatternLibrary::new();
    let literal_rule = parse_rule("<AA BB CC DD> => <11 22 33 44>").expect("benchmark rule");
    let string_rule = parse_rule("\"MAGICK\":ascii => \"MAGICK\":ascii").expect("string rule");
    let repeat_rule = parse_rule("<90>#4..16 => <90 90 90 90>").expect("repeat rule");
    let structured_rule =
        parse_rule("(<52 43> | <50 4b>) n=u8 ??#4 where { n.value > 0 } => <00>").expect("struct");

    let mut input = vec![0u8; 1024 * 1024];
    for offset in (0..input.len() - 32).step_by(4096) {
        input[offset..offset + 4].copy_from_slice(&[0xaa, 0xbb, 0xcc, 0xdd]);
        input[offset + 8..offset + 14].copy_from_slice(b"MAGICK");
        input[offset + 16..offset + 24].fill(0x90);
        input[offset + 24..offset + 31].copy_from_slice(&[0x52, 0x43, 0x04, 1, 2, 3, 4]);
    }

    criterion.bench_function("scan_1_mib_sparse_matches", |bencher| {
        bencher.iter(|| {
            find_matches(
                black_box(&literal_rule),
                black_box(&library),
                black_box(&input),
                0,
                input.len(),
            )
            .expect("benchmark match")
        });
    });
    criterion.bench_function("scan_1_mib_encoded_string", |bencher| {
        bencher.iter(|| {
            find_matches(
                black_box(&string_rule),
                black_box(&library),
                black_box(&input),
                0,
                input.len(),
            )
            .expect("benchmark string match")
        });
    });
    criterion.bench_function("scan_1_mib_bounded_repeat", |bencher| {
        bencher.iter(|| {
            find_matches(
                black_box(&repeat_rule),
                black_box(&library),
                black_box(&input),
                0,
                input.len(),
            )
            .expect("benchmark repeat match")
        });
    });
    criterion.bench_function("scan_1_mib_alternation_and_predicate", |bencher| {
        bencher.iter(|| {
            find_matches(
                black_box(&structured_rule),
                black_box(&library),
                black_box(&input),
                0,
                input.len(),
            )
            .expect("benchmark structured match")
        });
    });
    criterion.bench_function("rewrite_codegen_1_mib", |bencher| {
        bencher.iter(|| {
            plan_rule(
                black_box(&literal_rule),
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
