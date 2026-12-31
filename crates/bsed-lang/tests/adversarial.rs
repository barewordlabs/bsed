use bsed_lang::syntax::{
    format_library_source, format_pattern_source, format_rule_source, parse_library, parse_pattern,
    parse_rule,
};
use bsed_lang::{
    BsedEngine, BsedError, BsedLimits, FileRewrite, GuardedRewriteError, PatternLibrary,
    WidthPolicy, find_matches_with,
};
use proptest::prelude::*;
use std::collections::BTreeMap;

fn grammar_atom() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("<50 4b>".to_owned()),
        Just("<aa ?? 0b1010_????>".to_owned()),
        Just("??".to_owned()),
        Just("u8".to_owned()),
        Just("u16le".to_owned()),
        Just("\"RC\":ascii".to_owned()),
        Just("\"hi\":utf8z".to_owned()),
        Just("@align(2)".to_owned()),
    ]
}

fn grammar_pattern() -> impl Strategy<Value = String> {
    prop::collection::vec(grammar_atom(), 1..=4).prop_map(|atoms| {
        let mut out = Vec::new();
        for (idx, atom) in atoms.into_iter().enumerate() {
            if idx == 0 && !atom.starts_with('@') {
                out.push(format!("a={atom}"));
            } else {
                out.push(atom);
            }
        }
        out.join(" ")
    })
}

fn grammar_rule() -> impl Strategy<Value = String> {
    (grammar_pattern(), prop::bool::ANY).prop_map(|(pat, with_where)| {
        if with_where {
            format!("{pat} where {{ a.len > 0 && a.len < 64 }} => a")
        } else {
            format!("{pat} => a")
        }
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn arbitrary_utf8_never_panics(source in any::<String>()) {
        let _ = parse_pattern(&source);
        let _ = parse_rule(&source);
        let _ = parse_library(&source);
    }

    #[test]
    fn grammar_patterns_and_rules_round_trip_idempotently(rule in grammar_rule()) {
        if parse_rule(&rule).is_ok() {
            let formatted = format_rule_source(&rule).expect("accepted rule formats");
            prop_assert!(parse_rule(&formatted).is_ok());
            prop_assert_eq!(
                format_rule_source(&formatted).expect("formatted rule formats"),
                formatted
            );
        }
    }

    #[test]
    fn accepted_patterns_format_idempotently(source in any::<String>()) {
        if parse_pattern(&source).is_ok() {
            let formatted = format_pattern_source(&source).expect("accepted pattern formats");
            prop_assert!(parse_pattern(&formatted).is_ok());
            prop_assert_eq!(
                format_pattern_source(&formatted).expect("formatted pattern formats"),
                formatted
            );
        }
    }

    #[test]
    fn accepted_rules_format_idempotently(source in any::<String>()) {
        if parse_rule(&source).is_ok() {
            let formatted = format_rule_source(&source).expect("accepted rule formats");
            prop_assert!(parse_rule(&formatted).is_ok());
            prop_assert_eq!(
                format_rule_source(&formatted).expect("formatted rule formats"),
                formatted
            );
        }
    }

    #[test]
    fn accepted_libraries_format_idempotently(source in any::<String>()) {
        if parse_library(&source).is_ok() {
            let formatted = format_library_source(&source).expect("accepted library formats");
            prop_assert!(parse_library(&formatted).is_ok());
            prop_assert_eq!(
                format_library_source(&formatted).expect("formatted library formats"),
                formatted
            );
        }
    }
}

#[test]
fn sparse_literal_scan_has_a_locked_linear_work_budget() {
    let rule = parse_rule("<AA BB CC DD> => <11 22 33 44>").expect("bounded rule");
    let input = vec![0_u8; 1024 * 1024];
    let execution = find_matches_with(
        &rule,
        &PatternLibrary::new(),
        &input,
        0,
        input.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .expect("bounded scan");
    assert_eq!(execution.charge.scan_bytes, input.len() as u64);
    assert!(
        execution.charge.matcher_steps <= input.len() as u64 * 8 + 16,
        "literal scan exceeded its linear work budget: {:?}",
        execution.charge
    );
}

#[test]
fn library_declarations_handle_comparisons_and_comments() {
    let source = r#"
// Leading comment with <unclosed bracket
pattern bounded = n=u8 where { n.value > 0 && n.value < 10 && n.value >= 1 }
pattern second = <aa bb>
"#;
    let lib = parse_library(source).expect("comparisons inside where must not break splitting");
    assert_eq!(lib.patterns.len(), 2);
}

#[test]
fn flat_expression_chains_respect_syntax_depth_without_stack_overflow() {
    let mut dot_chain = String::from("a");
    for _ in 0..4000 {
        dot_chain.push_str(".b");
    }
    let rule = format!("a=u8 where {{ {dot_chain} == 0 }} => a");
    assert!(parse_rule(&rule).is_err());

    let mut add_chain = String::from("1");
    for _ in 0..4000 {
        add_chain.push_str(" + 1");
    }
    let rule2 = format!("a=u8 where {{ {add_chain} == 0 }} => a");
    assert!(parse_rule(&rule2).is_err());
}

#[test]
fn duplicate_capture_inside_group_is_rejected_while_alternation_is_allowed() {
    assert!(parse_pattern("x=<aa> (x=<bb>)").is_err());
    assert!(parse_pattern("(x=<aa> | x=<bb>)").is_ok());
    assert!(parse_library("pattern null = <00>").is_err());
}

#[test]
fn integer_literals_support_i64_min_and_uppercase_hex() {
    let min_rule = parse_rule("a=i8 where { a.value > -9223372036854775808 } => a")
        .expect("i64::MIN literal should parse");
    let exec = find_matches_with(
        &min_rule,
        &PatternLibrary::new(),
        &[1],
        0,
        1,
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .expect("i64::MIN comparison should evaluate");
    assert_eq!(exec.matches.len(), 1);

    let hex_rule = parse_rule("a=u8 where { a.value == 0X10 } => a").expect("0X hex");
    let exec_hex = find_matches_with(
        &hex_rule,
        &PatternLibrary::new(),
        &[0x10],
        0,
        1,
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .expect("0X hex evaluation");
    assert_eq!(exec_hex.matches.len(), 1);
}

#[test]
fn start_filter_accelerates_encoded_strings_and_leading_align() {
    let input = vec![0u8; 512 * 1024];
    for rule_src in [
        "\"MAGICK\":ascii => \"MAGICK\":ascii",
        "@align(4) <AA BB CC DD> => <11 22 33 44>",
        "<AA BB>#2..4 => <11 22 33 44>",
    ] {
        let rule = parse_rule(rule_src).unwrap();
        let exec = find_matches_with(
            &rule,
            &PatternLibrary::new(),
            &input,
            0,
            input.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        )
        .unwrap();
        assert!(
            exec.charge.matcher_steps <= input.len() as u64 * 4 + 32,
            "rule `{rule_src}` missed StartFilter acceleration: {:?}",
            exec.charge
        );
    }
}

#[test]
fn file_rewrite_propagates_fatal_io_error_instead_of_cardinality_mismatch() {
    use std::io::Write;

    let engine = BsedEngine::stock();
    let schema = engine
        .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
        .unwrap();
    let rule = engine
        .compile_rule(
            bsed_lang::SourceText::new("<io>", b"<aa> => <bb>".to_vec()).unwrap(),
            &schema,
            None,
            None,
        )
        .unwrap();
    let mut tmp = tempfile::tempfile().unwrap();
    tmp.write_all(&[0xaa, 0x00, 0xaa]).unwrap();

    let params = BTreeMap::new();
    let req = FileRewrite {
        rule: &rule,
        expected: engine.cardinality(1, Some(1)).unwrap(),
        width: WidthPolicy::Preserve,
        parameters: &params,
        target: None,
        code_start: None,
        resolver: None,
    };
    let err = req
        .write_observed(
            tmp,
            0,
            3,
            0..3,
            0,
            |_| Err(std::io::Error::other("simulated disk full")),
            |_| Ok(()),
        )
        .unwrap_err();
    assert!(
        matches!(
            &err,
            GuardedRewriteError::Core(BsedError::Evaluation(msg)) if msg.contains("simulated disk full")
        ),
        "expected fatal I/O error, got {err:?}"
    );
}

#[test]
fn nested_repetition_and_chained_alternation_redos_fail_closed_fast() {
    let input = vec![0u8; 4096];
    let nested = parse_rule("((<00>#1..32)#1..32)#1..32 <FF> => <AA>").unwrap();
    let err = find_matches_with(
        &nested,
        &PatternLibrary::new(),
        &input,
        0,
        input.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .unwrap_err();
    assert!(
        matches!(
            err,
            BsedError::ResourceLimit {
                name: "matcher_steps",
                ..
            }
        ),
        "expected matcher_steps limit on nested repetition ReDoS, got {err:?}"
    );

    // Fixed-width chained alternation `(<00> | <00>)^22 <FF>` is accelerated by
    // multi-term fixed-offset `StartFilter` (0 matcher steps on zero buffer),
    // while variable-width chained alternations fail closed via `matcher_steps`.
    let fixed_chain = parse_rule(&format!("{} <FF> => <AA>", "(<00> | <00>) ".repeat(22))).unwrap();
    let fixed_exec = find_matches_with(
        &fixed_chain,
        &PatternLibrary::new(),
        &input,
        0,
        input.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .expect("fixed-width chained alternation should skip via StartFilter");
    assert_eq!(fixed_exec.charge.matcher_steps, 0);

    let var_chain =
        parse_rule(&format!("{} <FF> => <AA>", "(<00> | <00 00>) ".repeat(22))).unwrap();
    let err = find_matches_with(
        &var_chain,
        &PatternLibrary::new(),
        &input,
        0,
        input.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .unwrap_err();
    assert!(
        matches!(
            err,
            BsedError::ResourceLimit {
                name: "matcher_steps",
                ..
            }
        ),
        "expected matcher_steps limit on variable-width chained alternation ReDoS, got {err:?}"
    );

    // Sub-threshold AND sub-limit ambiguous patterns (and trailing-weight amplification)
    // must be stopped by the ambiguous-split cumulative budget across 64 KiB inputs.
    let big = vec![0u8; 65_536];
    for pat in [
        "(<00> | <00>)#1..12 <FF> => <AA>",
        "(<00> | <00>)#1..11 <FF> => <AA>",
        "(<00> | <00>)#1..12 <FF> <00>#1..256 => <AA>",
        "(<00> | <00>)#1..4 <FF> <00>#1..256 => <AA>",
        "(<00> | <00>)#1..3 <FF> => <AA>",
        "(<00> | <00>) (<00> | <00>) (<00> | <00>) (<00> | <00>) where { 1 == 2 } => <AA>",
        "(<00> | <00 00>) (<00> | <00 00>) (<00> | <00 00>) (<00> | <00 00>) <FF> => <AA>",
        "((<00>#1..3)#1..3) <FF> => <AA>",
        "??#0..50 ??#0..50 ??#0..50 <FF> => <AA>",
        // F-01: 2-chained deterministic & compound/grouped ranges must also fail closed.
        "??#0..100 ??#0..100 <FF> => <AA>",
        "??#0..500 ??#0..500 <FF> => <AA>",
        "<00>#0..100 <00>#0..100 <FF> => <AA>",
        "<00>#1..50 <00>#1..50 <FF> => <AA>",
        "[00 01]#0..100 [00 01]#0..100 <FF> => <AA>",
        "<00 00>#0..50 <00 00>#0..50 <FF> => <AA>",
        "??#0..100 <00> ??#0..100 <FF> => <AA>",
        "(??#0..100) (??#0..100) <FF> => <AA>",
        "(<00> | <01>)#0..100 ??#0..100 <FF> => <AA>",
        "(<00> | <01>)#0..100 (<00> | <01>)#0..100 <FF> => <AA>",
        "??#0..100 (<00> | <01>)#0..100 <FF> => <AA>",
    ] {
        let rule = parse_rule(pat).unwrap();
        // With no 0xFF present, a prefilter may solve it in O(N) with 0 matches,
        // or the matcher fails closed with `matcher_steps`.
        match find_matches_with(
            &rule,
            &PatternLibrary::new(),
            &big,
            0,
            big.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        ) {
            Ok(exec) => assert!(exec.matches.is_empty()),
            Err(BsedError::ResourceLimit {
                name: "matcher_steps",
                ..
            }) => {}
            Err(other) => panic!("unexpected error on `{pat}` (no FF): {other:?}"),
        }
        // Defeat the prefilter (`<FF>` -> `<00>` + `where { 1 == 2 }`) so every boundary
        // enters the backtracking engine and MUST fail closed with `matcher_steps`.
        let defeated = if pat.contains("where ") {
            pat.replace("<FF>", "<00>")
        } else {
            pat.replace("<FF>", "<00>")
                .replace(" => ", " where { 1 == 2 } => ")
        };
        let defeated_rule = parse_rule(&defeated).unwrap();
        let err = find_matches_with(
            &defeated_rule,
            &PatternLibrary::new(),
            &big,
            0,
            big.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        )
        .unwrap_err();
        assert!(
            matches!(
                err,
                BsedError::ResourceLimit {
                    name: "matcher_steps",
                    ..
                }
            ),
            "expected matcher_steps limit on prefilter-defeated `{defeated}`, got {err:?}"
        );
    }

    // Legitimate linear bounded-gap scans and single non-repeated overlapping alternations
    // (including 3+-arm variable-width alternations, F-02) must NOT falsely trip `matcher_steps`,
    // even on 64 KiB all-zero / dense buffers.
    let mut benign = vec![0x00_u8; 65_536];
    benign[65_500] = 0xff;
    for pat in [
        "<00> ??#0..100 <FF> => <CC>",
        "<00> ??#0..256 <FF> => <CC>",
        "<00>#1..64 <FF> => <CC>",
        "??#0..80 <FF> => <CC>",
        "(<00 00> | <00 ??>) <FF> => <CC>",
        "(<00> | <00 00> | <00 00 00>) <FF> => <CC>",
        "(<00> | <00 00> | <00 00 00> | <00 00 00 00>) <FF> => <CC>",
        "((<00> | <00 00>) | <00 00 00>) <FF> => <CC>",
        "(<00> | <00 00>) ??#0..100 <FF> => <CC>",
    ] {
        let rule = parse_rule(pat).unwrap();
        let ok = find_matches_with(
            &rule,
            &PatternLibrary::new(),
            &benign,
            0,
            benign.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        )
        .unwrap_or_else(|e| panic!("legitimate pattern `{pat}` falsely failed: {e:?}"));
        assert!(!ok.matches.is_empty(), "expected match for `{pat}`");
    }

    // F-03 + AUD-02: Masked patterns with leading `0x00`/`0xFF` (single or multi-byte)
    // must pick rare non-zero/non-0xFF bytes for StartFilter rather than scanning every
    // common byte in a 512 KiB uniform buffer.
    let zeros512 = vec![0u8; 512 * 1024];
    for pat in [
        "<00 AA ?? ??> => <11 22 33 44>",
        "<?? 00 AA ??> => <11 22 33 44>",
        "<00 00> ?? <AA> => <11 22 33 44>",
        "<00 00 00> ?? <AA> => <11 22 33 44>",
    ] {
        let rule = parse_rule(pat).unwrap();
        let exec = find_matches_with(
            &rule,
            &PatternLibrary::new(),
            &zeros512,
            0,
            zeros512.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        )
        .unwrap();
        assert_eq!(
            exec.charge.matcher_steps, 0,
            "masked zero-leading rule `{pat}` failed to pick rare non-zero offset filter: {:?}",
            exec.charge
        );
    }
    let ffs512 = vec![0xff_u8; 512 * 1024];
    let ff_rule = parse_rule("<FF FF> ?? <AA> => <11 22 33 44>").unwrap();
    let ff_exec = find_matches_with(
        &ff_rule,
        &PatternLibrary::new(),
        &ffs512,
        0,
        ffs512.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .unwrap();
    assert_eq!(
        ff_exec.charge.matcher_steps, 0,
        "masked 0xFF-leading rule failed to pick rare offset filter: {:?}",
        ff_exec.charge
    );

    // AUD-01: Single large-range deterministic repetitions must stay O(N) via monotonic
    // caching or fail closed via `matcher_steps`, never O(N*K) quadratic CPU burn.
    let t0 = std::time::Instant::now();
    for (pat, expect_matches) in [
        ("<00 00>#0..32768 <FF> => <AA>", Some(0usize)),
        ("<00 00>#1..32768 => <AA>", Some(65_535usize)),
        ("<00>#1..65536 => <AA>", Some(65_536usize)),
        ("[00 01]#0..65536 <FF> => <AA>", Some(0usize)),
        ("<00>#0..65536 <FF> => <AA>", Some(0usize)),
        ("??#0..65536 <FF> => <AA>", Some(0usize)),
    ] {
        let rule = parse_rule(pat).unwrap();
        let res = find_matches_with(
            &rule,
            &PatternLibrary::new(),
            &big,
            0,
            big.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        );
        match (res, expect_matches) {
            (Ok(exec), Some(want)) => assert_eq!(exec.matches.len(), want, "pattern `{pat}`"),
            (
                Err(BsedError::ResourceLimit {
                    name: "matcher_steps",
                    ..
                }),
                _,
            ) => {}
            (other, _) => panic!("unexpected result for `{pat}`: {other:?}"),
        }
    }
    // Dense terminator hits (`0xFF` everywhere):
    // - `where { 1 == 2 }` runs once on the longest candidate per boundary (strictly O(N)).
    // - `(?!<FF>)` forces inner backtracking across all 65,536 hits and must fail closed.
    let dense_ff = vec![0xff_u8; 65_536];
    let dense_where = parse_rule("??#0..65536 <FF> where { 1 == 2 } => <AA>").unwrap();
    let dense_exec = find_matches_with(
        &dense_where,
        &PatternLibrary::new(),
        &dense_ff,
        0,
        dense_ff.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .expect("longest-only dense where predicate stays strictly O(N)");
    assert!(dense_exec.matches.is_empty());
    assert!(
        dense_exec.charge.matcher_steps <= dense_ff.len() as u64 * 8,
        "dense longest-only scan exceeded linear budget: {:?}",
        dense_exec.charge
    );
    let dense_rule = parse_rule("??#0..32768 <FF> (?!<FF>) => <AA>").unwrap();
    let dense_err = find_matches_with(
        &dense_rule,
        &PatternLibrary::new(),
        &dense_ff,
        0,
        dense_ff.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .unwrap_err();
    assert!(
        matches!(
            dense_err,
            BsedError::ResourceLimit {
                name: "matcher_steps",
                ..
            }
        ),
        "dense terminator single-range ReDoS must fail closed: {dense_err:?}"
    );
    assert!(
        t0.elapsed() < std::time::Duration::from_secs(2),
        "single large-range deterministic tests exceeded linear wall budget: {:?}",
        t0.elapsed()
    );

    // AUD-SEC-01: `width >= 2` deterministic range repetitions with misaligned
    // suffix hits must stay O(N) or fail closed via `matcher_steps`, never quadratic.
    let mut odd_ff = vec![0u8; 65_536];
    odd_ff[32_767] = 0xff;
    let t1 = std::time::Instant::now();
    for pat in [
        "u16le#0..32768 <FF AA> => <11>",
        "u16le#0..32768 <FF> => <11>",
        "u32le#0..16384 <FF AA> => <11>",
    ] {
        let rule = parse_rule(pat).unwrap();
        let res = find_matches_with(
            &rule,
            &PatternLibrary::new(),
            &odd_ff,
            0,
            odd_ff.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        );
        match res {
            Ok(_)
            | Err(BsedError::ResourceLimit {
                name: "matcher_steps",
                ..
            }) => {}
            Err(other) => panic!("unexpected error for `{pat}`: {other:?}"),
        }
    }
    // AUD-SPD-01: `Atom::Class` follow terms must cache their `ByteSet`/`ByteSearch`
    // rather than rebuilding 256-entry tables on every boundary.
    let class_rule = parse_rule("??#0..65536 [01 02 03 04] => <11>").unwrap();
    let class_exec = find_matches_with(
        &class_rule,
        &PatternLibrary::new(),
        &big,
        0,
        big.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .unwrap();
    assert_eq!(class_exec.matches.len(), 0);
    assert!(
        t1.elapsed() < std::time::Duration::from_secs(2),
        "width>=2 ReDoS / class follow tests exceeded linear wall budget: {:?}",
        t1.elapsed()
    );

    // F-02: Paged `match_page` must persist cumulative backtrack budget across pages
    // so periodic-match inputs cannot reset ReDoS limits.
    let engine = BsedEngine::stock();
    let schema = engine.pattern_schema(Vec::new(), None).unwrap();
    let redos_pat = engine
        .compile_pattern(
            bsed_lang::SourceText::new("<redos>", b"(<00> | <00>)#1..4 <FF>".to_vec()).unwrap(),
            &schema,
            None,
        )
        .unwrap();
    let mut periodic = Vec::with_capacity(13 * 12_000);
    for _ in 0..12_000 {
        periodic.extend_from_slice(&[0u8; 12]);
        periodic.push(0xff);
    }
    let snap = engine.snapshot(periodic).unwrap();
    let region = engine.region(&snap, 0, snap.len(), None).unwrap();
    let req = bsed_lang::MatchRequest::new(
        redos_pat,
        region,
        engine.cardinality(0, None).unwrap(),
        BTreeMap::new(),
    )
    .unwrap();
    let mut boundary = None;
    let mut ordinal = 0;
    let mut hit_limit = false;
    for _ in 0..1000 {
        match engine.match_page(&req, boundary, u64::MAX, 256, ordinal) {
            Ok(page) => {
                ordinal += page.candidates().len() as u64;
                boundary = page.next_boundary();
                if boundary.is_none() {
                    break;
                }
            }
            Err(BsedError::ResourceLimit {
                name: "matcher_steps",
                ..
            }) => {
                hit_limit = true;
                break;
            }
            Err(other) => panic!("unexpected error on paged ReDoS: {other:?}"),
        }
    }
    assert!(
        hit_limit,
        "periodic-match paged scan must fail closed with matcher_steps"
    );

    // AUD-SEC-01 & AUD-EFF-01: Sub-threshold bounded ranges (K <= 340), lookaheads,
    // `where { 1 == 2 }`, and fixed/expression repetitions followed by ranges must
    // complete linearly or fail closed fast without quadratic backtracking.
    let ff_256k = vec![0xff_u8; 256 * 1024];
    let z_256k = vec![0x00_u8; 256 * 1024];
    let t2 = std::time::Instant::now();
    for (pat, buf) in [
        ("??#0..200 <FF AA> => <CC>", &ff_256k),
        ("??#0..120 <FF AA> => <CC>", &ff_256k),
        ("<00>#0..200 <00 AA> => <CC>", &z_256k),
        ("?=(??#0..200 <FF AA>) <FF> => <CC>", &ff_256k),
        ("??#0..10 <00 AA> => <CC>", &z_256k),
        ("n=u8 ??#{n.value} <AA> => <CC>", &z_256k),
    ] {
        let rule = parse_rule(pat).unwrap();
        let exec = find_matches_with(
            &rule,
            &PatternLibrary::new(),
            buf,
            0,
            buf.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        )
        .unwrap_or_else(|e| panic!("linear pattern `{pat}` unexpectedly failed: {e:?}"));
        assert!(exec.matches.is_empty());
    }
    // `n=u8 ??#{n.value} ??#0..200 <FF>` preserves `only_longest` across fixed/expression
    // repetition so it stops on the first hit at each boundary in linear time.
    let ff_64k = vec![0xff_u8; 65_536];
    let expr_range = parse_rule("n=u8 ??#{n.value} ??#0..200 <FF> => <CC>").unwrap();
    let expr_exec = find_matches_with(
        &expr_range,
        &PatternLibrary::new(),
        &ff_64k,
        0,
        ff_64k.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .unwrap();
    assert!(!expr_exec.matches.is_empty());
    // `??#0..200 <FF FF> where { 1 == 2 }` stops on first hit per boundary (strictly O(N));
    // hostile sub-threshold ranges that backtrack inside the range (`(?!<FF>)` or variable-width
    // `??#{n.value}` tail) must fail closed via `matcher_steps` in milliseconds.
    let linear_where = parse_rule("??#0..200 <FF FF> where { 1 == 2 } => <CC>").unwrap();
    let linear_where_exec = find_matches_with(
        &linear_where,
        &PatternLibrary::new(),
        &ff_64k,
        0,
        ff_64k.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .unwrap();
    assert!(linear_where_exec.matches.is_empty());
    for pat in [
        "??#0..200 <FF FF> (?!<FF>) => <CC>",
        "n=u8 ??#0..200 ??#{n.value} <FF> where { 1 == 2 } => <CC>",
    ] {
        let rule = parse_rule(pat).unwrap();
        let err = find_matches_with(
            &rule,
            &PatternLibrary::new(),
            &ff_64k,
            0,
            ff_64k.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        )
        .unwrap_err();
        assert!(
            matches!(
                err,
                BsedError::ResourceLimit {
                    name: "matcher_steps",
                    ..
                }
            ),
            "expected matcher_steps limit on `{pat}`, got {err:?}"
        );
    }
    assert!(
        t2.elapsed() < std::time::Duration::from_secs(2),
        "sub-threshold range / expression-range tests exceeded linear wall budget: {:?}",
        t2.elapsed()
    );

    // AUD-SEC-01: Smooth sub-256 scan-budget accumulation + non-thrashing
    // `follow_cache`/`search_cache`/`run_cache` (for both slice and file modes)
    // and cross-phase no-hit sharing prevent 0..254 vs 0..255 cliffs, >4-term
    // lookahead cache thrashing, and >4-phase width thrashing.
    let z_16k = vec![0x00_u8; 16 * 1024];
    let z_64k = vec![0x00_u8; 64 * 1024];
    let t3 = std::time::Instant::now();
    let five_254 = format!(
        "{} <00> => <01>",
        "(?!(??#0..254 [02 03 04 05])) ".repeat(5)
    );
    let five_255 = format!(
        "{} <00> => <01>",
        "(?!(??#0..255 [02 03 04 05])) ".repeat(5)
    );
    let forty_15 = format!(
        "{} <00> => <01>",
        "(?!(??#0..15 [02 03 04 05])) ".repeat(40)
    );
    let five_phase = "?=(<00 00 00 00 00>#0..50 [02 03 04 05]) <00> => <01>".to_owned();
    let mut five_254_steps = 0u64;
    let mut five_255_steps = 0u64;
    for (label, pat, buf, max_steps_per_byte) in [
        ("5x 0..254 on 64 KiB", &five_254, &z_64k, 40u64),
        ("5x 0..255 on 64 KiB", &five_255, &z_64k, 40u64),
        ("40x 0..15 on 16 KiB", &forty_15, &z_16k, 300u64),
        ("5-phase on 256 KiB", &five_phase, &z_256k, 16u64),
    ] {
        let rule = parse_rule(pat).unwrap();
        let res = find_matches_with(
            &rule,
            &PatternLibrary::new(),
            buf,
            0,
            buf.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        );
        match res {
            Ok(exec) => {
                assert!(
                    exec.charge.matcher_steps <= buf.len() as u64 * max_steps_per_byte + 1024,
                    "{label} exceeded linear step budget: {:?}",
                    exec.charge
                );
                if label.starts_with("5x 0..254") {
                    five_254_steps = exec.charge.matcher_steps;
                } else if label.starts_with("5x 0..255") {
                    five_255_steps = exec.charge.matcher_steps;
                }
            }
            Err(BsedError::ResourceLimit {
                name: "matcher_steps",
                ..
            }) => {}
            Err(other) => panic!("unexpected error on {label}: {other:?}"),
        }
    }
    assert_eq!(
        five_254_steps, five_255_steps,
        "0..254 and 0..255 must incur identical linear step work with no sub-256 cliff"
    );
    // File-backed `FileRewrite` must also cache `search_cache` on 0..254 vs 0..255
    // without quadratic rescanning or a 254/255 budget cliff.
    {
        use std::io::Write;
        let schema = engine
            .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
            .unwrap();
        let rule_254 = engine
            .compile_rule(
                bsed_lang::SourceText::new(
                    "<file-254>",
                    b"(?!(??#0..254 [02 03 04 05])) <00> => <00>".to_vec(),
                )
                .unwrap(),
                &schema,
                None,
                None,
            )
            .unwrap();
        let mut tmp = tempfile::tempfile().unwrap();
        tmp.write_all(&z_64k).unwrap();
        let params = BTreeMap::new();
        let req = FileRewrite {
            rule: &rule_254,
            expected: engine.cardinality(0, None).unwrap(),
            width: WidthPolicy::Preserve,
            parameters: &params,
            target: None,
            code_start: None,
            resolver: None,
        };
        let mut out_bytes = 0u64;
        let len = z_64k.len() as u64;
        let matched = req
            .write_observed(
                tmp,
                0,
                len,
                0..len,
                0,
                |piece| {
                    match piece {
                        bsed_lang::RewritePiece::Input(r) => out_bytes += r.end - r.start,
                        bsed_lang::RewritePiece::Bytes(b) => out_bytes += b.len() as u64,
                        bsed_lang::RewritePiece::Repeat(b, n) => out_bytes += b.len() as u64 * n,
                    }
                    Ok(())
                },
                |_| Ok(()),
            )
            .expect("cached 1x 0..254 file rewrite completes linearly");
        assert_eq!(out_bytes, len);
        assert_eq!(matched, len);
    }
    assert!(
        t3.elapsed() < std::time::Duration::from_secs(10),
        "multi-lookahead / multi-phase / file-mode 0..254 scans exceeded linear budget: {:?}",
        t3.elapsed()
    );

    // AUD-F01: Benign short-range `Atom::Bytes` lookaheads (both fast-path exact
    // byte literals and multi-term fallback existence assertions) must succeed on
    // large dense buffers without tripping `matcher_steps` on redundant hits.
    for (pat, want) in [
        ("(?=(??#0..4 <00>)) <00> => <01>", z_64k.len()),
        ("(?!(??#0..8 <00 00>)) <00> => <01>", 1),
        ("(?=(??#0..8 <00 00> <00>)) <00> => <01>", z_64k.len() - 2),
    ] {
        let rule = parse_rule(pat).unwrap();
        let exec = find_matches_with(
            &rule,
            &PatternLibrary::new(),
            &z_64k,
            0,
            z_64k.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        )
        .unwrap_or_else(|e| panic!("benign lookahead `{pat}` failed: {e:?}"));
        assert_eq!(exec.matches.len(), want, "match count for `{pat}`");
    }
}

#[test]
fn scan_region_with_region_origin_preserves_logical_pos_end_and_rejects_past_window() {
    let engine = bsed_lang::BsedEngine::stock();
    // Simulate a logical region starting at file offset 0x1000, streamed via a
    // chunk whose file origin is 0x80_0000 containing a hit at snapshot offset 0x20
    // (file offset 0x80_0020, logical region offset 0x7f_f020).
    let mut chunk = vec![0u8; 0x100];
    let hit_snap = 0x20usize;
    let logical_pos: u32 = 0x80_0020 - 0x1000;
    chunk[hit_snap..hit_snap + 4].copy_from_slice(&[0xde, 0xad, 0xbe, 0xef]);
    chunk[hit_snap + 4..hit_snap + 8].copy_from_slice(&logical_pos.to_le_bytes());

    let snap = engine.snapshot(chunk).unwrap();
    let region = engine
        .file_region(&snap, 0, snap.len(), 0x80_0000)
        .unwrap()
        .with_region_origin(0x1000)
        .unwrap();

    // Out-of-order region_origin past the snapshot's start must fail closed.
    let bad = engine
        .file_region(&snap, 0, snap.len(), 0x80_0000)
        .unwrap()
        .with_region_origin(0x80_0001);
    assert!(matches!(bad, Err(bsed_lang::BsedError::Range)));

    let schema = engine.pattern_schema(Vec::new(), None).unwrap();
    let pat = engine
        .compile_pattern(
            bsed_lang::SourceText::new(
                "inline",
                "a=<de ad be ef> {a.pos}:u32le where { a.pos == 0x7ff020 && a.end == 0x7ff024 }",
            )
            .unwrap(),
            &schema,
            None,
        )
        .unwrap();
    let req = bsed_lang::MatchRequest::new(
        pat,
        region,
        engine.cardinality(1, Some(1)).unwrap(),
        BTreeMap::new(),
    )
    .unwrap();
    let res = engine.r#match(&req).unwrap();
    assert_eq!(res.candidates().len(), 1);
    assert_eq!(res.candidates()[0].range().start(), hit_snap as u64);
}

#[test]
fn deep_nested_groups_and_named_patterns_scale_without_quadratic_blowup() {
    // F-02: Deeply nested groups (D=80, both single and repeated) on 64 KiB must
    // not perform O(D^2 * N) minimum_atom_width walks or per-byte heap allocations.
    let buf = vec![0x00u8; 64 * 1024];
    let nested_80 = format!("{}<00>{} => <01>", "(".repeat(80), ")".repeat(80));
    let rule = parse_rule(&nested_80).unwrap();
    let t0 = std::time::Instant::now();
    let exec = find_matches_with(
        &rule,
        &PatternLibrary::new(),
        &buf,
        0,
        buf.len(),
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .expect("depth-80 nested group completes cleanly");
    assert_eq!(exec.matches.len(), buf.len());
    assert!(
        t0.elapsed() < std::time::Duration::from_secs(2),
        "depth-80 nested group took {:?}",
        t0.elapsed()
    );

    // Also verify repeated nested groups stay bounded (no O(D^2) minimum_atom_width blowup).
    let repeated_nested = format!("{}<00>{}#1..2 => <01>", "(".repeat(60), ")".repeat(60));
    let rule_rep = parse_rule(&repeated_nested).unwrap();
    let t1 = std::time::Instant::now();
    let exec_rep = find_matches_with(
        &rule_rep,
        &PatternLibrary::new(),
        &buf[..4096],
        0,
        4096,
        &BTreeMap::new(),
        BsedLimits::default(),
    )
    .expect("repeated depth-60 nested group completes cleanly");
    assert_eq!(exec_rep.matches.len(), 4096);
    assert!(
        t1.elapsed() < std::time::Duration::from_secs(2),
        "repeated depth-60 nested group took {:?}",
        t1.elapsed()
    );
}

#[test]
fn named_pattern_diamond_dag_scan_filter_and_weight_stay_linear() {
    // AUD-01: Acyclic diamond DAGs of named patterns (both alternation and
    // concatenation) at depth N=40 (2^40 unmemoized paths) must memoize cleanly
    // inside StartFilter / pattern_weight without CPU DoS.
    let buf = vec![b'B'; 64];
    let forms: [(&str, fn(&str) -> String); 2] = [
        ("alt", |prev| format!("({prev} | {prev})")),
        ("cat", |prev| format!("{prev} {prev}")),
    ];
    for (label, rhs) in forms {
        let mut lib = PatternLibrary::new();
        lib.define("p0", "<41>").unwrap();
        for i in 1..=40 {
            let prev = format!("p{}", i - 1);
            lib.define(format!("p{i}"), &rhs(&prev)).unwrap();
        }
        let rule = parse_rule("p40 => <42>").unwrap();
        let t0 = std::time::Instant::now();
        let res = find_matches_with(
            &rule,
            &lib,
            &buf,
            0,
            buf.len(),
            &BTreeMap::new(),
            BsedLimits::default(),
        );
        let elapsed = t0.elapsed();
        assert!(
            elapsed < std::time::Duration::from_millis(200),
            "diamond DAG ({label}, N=40) took {elapsed:?} (result: {res:?})"
        );
        match res {
            Ok(exec) => assert!(exec.matches.is_empty()),
            Err(bsed_lang::BsedError::ResourceLimit { .. }) => {}
            Err(other) => panic!("unexpected error on diamond DAG ({label}): {other:?}"),
        }
    }
}
