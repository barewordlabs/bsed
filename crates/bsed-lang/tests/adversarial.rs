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
