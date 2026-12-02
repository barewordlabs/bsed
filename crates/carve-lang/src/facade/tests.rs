use super::*;
use crate::model::DiagnosticCode;

#[test]
fn compiles_standalone_rule_file_through_the_engine() {
    let engine = CarveEngine::stock();
    let schema = engine
        .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
        .unwrap();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("byte-atoms.carve");
    std::fs::write(&path, "header=<48 0b0100_???? ?? [70..7F]> => header").unwrap();
    let compiled = engine
        .compile_rule_path(&path, &schema, None, None)
        .unwrap();
    assert_eq!(compiled.source().path(), path);
    assert!(!compiled.ast().pattern.alternatives.is_empty());
}

#[test]
fn engine_enforces_syntax_depth_during_parsing_and_formatting() {
    let engine = CarveEngine::with(
        CarveLimits {
            syntax_depth: 1,
            ..CarveLimits::default()
        },
        None,
        None,
    )
    .unwrap();
    let schema = engine.pattern_schema(Vec::new(), None).unwrap();
    engine
        .compile_pattern(
            SourceText::new("exact.carve", b"<AA>".to_vec()).unwrap(),
            &schema,
            None,
        )
        .unwrap();

    for error in [
        engine
            .compile_pattern(
                SourceText::new("too-deep.carve", b"(<AA>)".to_vec()).unwrap(),
                &schema,
                None,
            )
            .unwrap_err(),
        engine
            .format_pattern(SourceText::new("too-deep.carve", b"(<AA>)".to_vec()).unwrap())
            .unwrap_err(),
    ] {
        assert_eq!(
            error,
            CarveError::ResourceLimit {
                name: "syntax_depth",
                configured: 1,
                required: 2,
            }
        );
    }
}

#[test]
fn snapshots_reuse_the_supplied_window_allocation() {
    let bytes = vec![0xa5; 65536];
    let original = bytes.as_ptr();
    let snapshot = CarveEngine::stock().snapshot(bytes).unwrap();
    assert_eq!(snapshot.bytes().as_ptr(), original);
    assert_eq!(snapshot.clone().bytes().as_ptr(), original);
}

#[test]
fn facade_matches_and_rewrites_with_owned_values() {
    let engine = CarveEngine::stock();
    let snapshot = engine.snapshot(vec![0xaa, 0xbb]).unwrap();
    let region = engine.region(&snapshot, 0, snapshot.len(), None).unwrap();
    let cardinality = engine.cardinality(1, Some(1)).unwrap();
    let pattern_schema = engine.pattern_schema(Vec::new(), None).unwrap();
    let pattern = engine
        .compile_pattern(
            SourceText::new("pattern.carve", b"<AA BB>".to_vec()).unwrap(),
            &pattern_schema,
            None,
        )
        .unwrap();
    let matched = engine
        .r#match(&MatchRequest::new(pattern, region.clone(), cardinality, BTreeMap::new()).unwrap())
        .unwrap();
    assert_eq!(matched.candidates().len(), 1);

    let rule_schema = engine
        .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
        .unwrap();
    let rule = engine
        .compile_rule(
            SourceText::new("rule.carve", b"<AA BB> => <CC DD>".to_vec()).unwrap(),
            &rule_schema,
            None,
            None,
        )
        .unwrap();
    let rewritten = engine
        .rewrite(
            &RewriteRequest::new(
                rule,
                region,
                cardinality,
                WidthPolicy::Flexible,
                BTreeMap::new(),
                None,
            )
            .unwrap(),
        )
        .unwrap();
    assert_eq!(rewritten.output().bytes(), &[0xcc, 0xdd]);
    assert!(rewritten.changed());
}

#[test]
fn compiled_facade_artifacts_retain_and_reuse_expression_plans() {
    let engine = CarveEngine::stock();
    let library = engine
            .compile_library(
                SourceText::new(
                    "library.carve",
                    b"pattern record = length=u8 payload=??#{length.value + 0} where { payload.len == length.value }\n"
                        .to_vec(),
                )
                .unwrap(),
            )
            .unwrap();
    let pattern_schema = engine.pattern_schema(Vec::new(), None).unwrap();
    let pattern = engine
        .compile_pattern(
            SourceText::new("pattern.carve", b"<AA> record".to_vec()).unwrap(),
            &pattern_schema,
            Some(&library),
        )
        .unwrap();
    assert_eq!(pattern.expression_count(), 2);
    let pattern_snapshot = engine.snapshot(vec![0xaa, 2, 1, 2]).unwrap();
    let pattern_region = engine
        .region(&pattern_snapshot, 0, pattern_snapshot.len(), None)
        .unwrap();
    for _ in 0..2 {
        let matched = engine
            .r#match(
                &MatchRequest::new(
                    pattern.clone(),
                    pattern_region.clone(),
                    engine.cardinality(1, Some(1)).unwrap(),
                    BTreeMap::new(),
                )
                .unwrap(),
            )
            .unwrap();
        assert_eq!(matched.candidates().len(), 1);
    }

    let rule_schema = engine
        .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
        .unwrap();
    let rule = engine
            .compile_rule(
                SourceText::new(
                    "rule.carve",
                    b"number=i16le next={number.value + 1}:i16le where { number.value < 0 && next.value == 0 } => {number.value}:i16be".to_vec(),
                )
                .unwrap(),
                &rule_schema,
                None,
                None,
            )
            .unwrap();
    assert_eq!(rule.expression_count(), 3);
    let rule_snapshot = engine.snapshot(vec![0xff, 0xff, 0, 0]).unwrap();
    let rule_region = engine
        .region(&rule_snapshot, 0, rule_snapshot.len(), None)
        .unwrap();
    for _ in 0..2 {
        let rewritten = engine
            .rewrite(
                &RewriteRequest::new(
                    rule.clone(),
                    rule_region.clone(),
                    engine.cardinality(1, Some(1)).unwrap(),
                    WidthPolicy::Flexible,
                    BTreeMap::new(),
                    None,
                )
                .unwrap(),
            )
            .unwrap();
        assert_eq!(rewritten.output().bytes(), &[0xff, 0xff]);
    }
}

#[test]
fn foreign_values_reject_before_matcher_work() {
    let first = CarveEngine::stock();
    let second = CarveEngine::stock();
    let snapshot = first.snapshot(vec![0xaa]).unwrap();
    assert_eq!(
        second.region(&snapshot, 0, 1, None).unwrap_err(),
        CarveError::ForeignEngine
    );
}

#[test]
fn assembly_atom_without_compile_time_architecture_is_source_invalid() {
    let engine = CarveEngine::stock();
    let schema = engine.pattern_schema(Vec::new(), None).unwrap();
    let error = engine
        .compile_pattern(
            SourceText::new("asm.carve", b"`nop`".to_vec()).unwrap(),
            &schema,
            None,
        )
        .unwrap_err();
    let diagnostic = error.diagnostic();
    assert_eq!(diagnostic.code, "source_invalid");
    assert_eq!(diagnostic.source.as_ref().unwrap()["path"], "asm.carve");
    assert_eq!(diagnostic.source.as_ref().unwrap()["start"]["byte"], 0);
    assert_eq!(diagnostic.source.as_ref().unwrap()["end"]["byte"], 5);
    assert_eq!(diagnostic.actions[0].kind, "source_change");
}

#[test]
fn guarded_rewrite_selects_one_typed_arm_per_candidate() {
    let engine = CarveEngine::stock();
    let source = b"value=u8 => { \
            case when { value.value == 1 } => <AA> \
            case else => <BB> }"
        .to_vec();
    let schema = engine
        .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
        .unwrap();
    let rule = engine
        .compile_rule(
            SourceText::new("guarded.carve", source).unwrap(),
            &schema,
            None,
            None,
        )
        .unwrap();
    let RuleBody::Guarded { arms } = &rule.ast().body else {
        panic!("guarded compilation did not retain a guarded body");
    };
    assert_eq!(arms.len(), 2);
    assert!(rule.expression_count() >= 1);
    let snapshot = engine.snapshot(vec![1, 2]).unwrap();
    let region = engine.region(&snapshot, 0, snapshot.len(), None).unwrap();
    let result = engine
        .rewrite_guarded(
            &GuardedRewriteRequest::new(
                rule,
                region,
                engine.cardinality(2, Some(2)).unwrap(),
                WidthPolicy::Preserve,
                BTreeMap::new(),
                None,
            )
            .unwrap(),
        )
        .unwrap();
    assert_eq!(result.selected_arms(), &[0, 1]);
    assert_eq!(result.output().bytes(), &[0xaa, 0xbb]);
    assert_eq!(result.edits()[0].arm_index(), 0);
    assert_eq!(result.edits()[1].arm_index(), 1);
    assert_eq!(result.charge().guarded_arms, 2);
    assert_eq!(result.charge().guard_evaluations, 2);
}

#[test]
fn guarded_limits_are_dedicated_exact_and_max_plus_one() {
    let compile = |limits: CarveLimits, source: &[u8], input: Vec<u8>| {
        let engine = CarveEngine::with(limits, None, None).unwrap();
        let schema = engine
            .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
            .unwrap();
        let rule = engine.compile_rule(
            SourceText::new("guarded-limits.carve", source.to_vec()).unwrap(),
            &schema,
            None,
            None,
        )?;
        let snapshot = engine.snapshot(input)?;
        let region = engine.region(&snapshot, 0, snapshot.len(), None)?;
        engine
            .rewrite_guarded(&GuardedRewriteRequest::new(
                rule,
                region,
                engine.cardinality(2, Some(2))?,
                WidthPolicy::Preserve,
                BTreeMap::new(),
                None,
            )?)
            .map_err(|error| match error {
                GuardedRewriteError::Core(error) => error,
                other => CarveError::Evaluation(other.to_string()),
            })
    };
    let source = b"value=u8 => { case when { value.value == 1 } => <AA> case else => <BB> }";
    let exact = compile(
        CarveLimits {
            guarded_arms: 2,
            guard_evaluations: 2,
            matcher_steps: 1_000,
            ..CarveLimits::default()
        },
        source,
        vec![1, 2],
    )
    .unwrap();
    assert_eq!(exact.charge().guarded_arms, 2);
    assert_eq!(exact.charge().guard_evaluations, 2);

    let evaluation_error = compile(
        CarveLimits {
            guarded_arms: 2,
            guard_evaluations: 1,
            matcher_steps: 1_000,
            ..CarveLimits::default()
        },
        source,
        vec![1, 2],
    )
    .unwrap_err();
    assert!(matches!(
        evaluation_error,
        CarveError::ResourceLimit {
            name: "guard_evaluations",
            configured: 1,
            required: 2,
        }
    ));

    let engine = CarveEngine::with(
        CarveLimits {
            guarded_arms: 2,
            ..CarveLimits::default()
        },
        None,
        None,
    )
    .unwrap();
    let schema = engine
        .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
        .unwrap();
    let arm_error = engine
            .compile_rule(
                SourceText::new(
                    "guarded-arm-limit.carve",
                    b"<01> => { case when { true } => <AA> case when { false } => <BB> case else => <CC> }".to_vec(),
                )
                .unwrap(),
                &schema,
                None,
                None,
            )
            .unwrap_err();
    assert!(matches!(
        arm_error,
        CarveError::ResourceLimit {
            name: "guarded_arms",
            configured: 2,
            required: 3,
        }
    ));
}

#[test]
fn stock_guarded_rewrites_take_arms_past_the_old_bounds() {
    // 4,096 guarded arms and a fallback: past the old 4,096 guarded_arms default.
    let mut source = String::from("value=u8 => {");
    for index in 0..4_096 {
        source.push_str(&format!(
            " case when {{ value.value == {index} }} => <{:02X}>",
            (index + 0x10) % 256
        ));
    }
    source.push_str(" case else => <FF> }");
    let compile = |limits: CarveLimits| {
        let engine = CarveEngine::with(limits, None, None).unwrap();
        let schema = engine
            .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
            .unwrap();
        engine
            .compile_rule(
                SourceText::new("wide-guarded.carve", source.clone().into_bytes()).unwrap(),
                &schema,
                None,
                None,
            )
            .map(|rule| (engine, rule))
    };
    let (engine, rule) = compile(CarveLimits::default()).unwrap();
    let snapshot = engine.snapshot(vec![1, 2]).unwrap();
    let region = engine.region(&snapshot, 0, 2, None).unwrap();
    let result = engine
        .rewrite_guarded(
            &GuardedRewriteRequest::new(
                rule,
                region,
                engine.cardinality(2, Some(2)).unwrap(),
                WidthPolicy::Preserve,
                BTreeMap::new(),
                None,
            )
            .unwrap(),
        )
        .unwrap();
    assert_eq!(result.selected_arms(), &[1, 2]);
    assert_eq!(result.output().bytes(), &[0x11, 0x12]);
    assert_eq!(result.charge().guarded_arms, 4_097);
    assert_eq!(result.charge().guard_evaluations, 8_192);

    // An explicit caller bound is still honored, and values past the old hard
    // maxima are admitted.
    assert!(matches!(
        compile(CarveLimits {
            guarded_arms: 4_096,
            ..CarveLimits::default()
        })
        .map(|_| ())
        .unwrap_err(),
        CarveError::ResourceLimit {
            name: "guarded_arms",
            configured: 4_096,
            required: 4_097,
        }
    ));
    CarveLimits {
        guarded_arms: 65_537,
        source_bytes: 268_435_457,
        text_bytes: 65_537,
        ..CarveLimits::default()
    }
    .validate()
    .unwrap();
}

#[test]
fn guarded_rewrite_rejects_absent_ambiguous_and_non_bool_arms() {
    let engine = CarveEngine::stock();
    let schema = engine
        .rule_schema(Vec::new(), Vec::new(), Vec::new(), Vec::new(), None)
        .unwrap();
    let execute = |source: &[u8]| {
        let rule = engine
            .compile_rule(
                SourceText::new("guarded.carve", source.to_vec()).unwrap(),
                &schema,
                None,
                None,
            )
            .unwrap();
        let snapshot = engine.snapshot(vec![1]).unwrap();
        let region = engine.region(&snapshot, 0, 1, None).unwrap();
        engine.rewrite_guarded(
            &GuardedRewriteRequest::new(
                rule,
                region,
                engine.cardinality(1, Some(1)).unwrap(),
                WidthPolicy::Preserve,
                BTreeMap::new(),
                None,
            )
            .unwrap(),
        )
    };
    let absent = execute(
            b"value=u8 => { case when { value.value == 2 } => <AA> case when { value.value == 3 } => <BB> }",
        )
        .unwrap_err();
    assert!(matches!(
        absent,
        GuardedRewriteError::ArmAbsent { start: 0 }
    ));
    let absent_diagnostic = absent.diagnostic();
    assert_eq!(absent_diagnostic.code, DiagnosticCode::RewriteArmAbsent);
    assert_eq!(
        absent_diagnostic.subject.unwrap().reference,
        Some(serde_json::json!({"start": 0}))
    );

    let ambiguous = execute(
            b"value=u8 => { case when { value.value > 0 } => <AA> case when { value.value < 2 } => <BB> }",
        )
        .unwrap_err();
    assert!(matches!(
        ambiguous,
        GuardedRewriteError::ArmAmbiguous { start: 0, .. }
    ));
    let ambiguous_diagnostic = ambiguous.diagnostic();
    assert_eq!(
        ambiguous_diagnostic.code,
        DiagnosticCode::RewriteArmAmbiguous
    );
    assert_eq!(
        ambiguous_diagnostic.subject.unwrap().reference,
        Some(serde_json::json!({"start": 0, "arm_indexes": [0, 1]}))
    );
    let error = engine
        .compile_rule(
            SourceText::new(
                "typed.carve",
                b"<01> => { case when { 1 } => <AA> case else => <BB> }".to_vec(),
            )
            .unwrap(),
            &schema,
            None,
            None,
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("guarded rewrite arm expression `1` is not statically Bool")
    );
    let error = engine
        .compile_rule(
            SourceText::new(
                "typed-operands.carve",
                b"<01> => { case when { true && 1 } => <AA> case else => <BB> }".to_vec(),
            )
            .unwrap(),
            &schema,
            None,
            None,
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("guarded rewrite arm expression `true && 1` is not statically Bool")
    );
}

#[test]
fn matcher_pages_advance_empty_boundaries_and_keep_global_candidate_ids() {
    let engine = CarveEngine::stock();
    let snapshot = engine.snapshot(vec![0xaa, 0xbb, 0x00, 0xaa, 0xbb]).unwrap();
    let region = engine.region(&snapshot, 0, snapshot.len(), None).unwrap();
    let pattern = engine
        .compile_pattern(
            SourceText::new("paged.carve", b"<AA BB>".to_vec()).unwrap(),
            &engine.pattern_schema(Vec::new(), None).unwrap(),
            None,
        )
        .unwrap();
    let request = MatchRequest::new(
        pattern,
        region,
        engine.cardinality(0, None).unwrap(),
        BTreeMap::new(),
    )
    .unwrap();
    let mut next = None;
    let mut ordinal = 0;
    let mut starts = Vec::new();
    let mut empty_pages = 0;
    for _ in 0..12 {
        let page = engine.match_page(&request, next, 1, 1, ordinal).unwrap();
        assert!(page.scanned_boundaries() <= 1);
        if page.candidates().is_empty() {
            empty_pages += 1;
        }
        for candidate in page.candidates() {
            assert_eq!(candidate.index(), ordinal);
            starts.push(candidate.range().start());
            ordinal += 1;
        }
        next = page.next_boundary();
        if next.is_none() {
            break;
        }
    }
    assert!(next.is_none());
    assert!(empty_pages > 0);
    assert_eq!(starts, [0, 3]);
}
