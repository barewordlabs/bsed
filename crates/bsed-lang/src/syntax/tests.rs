use super::*;

#[test]
fn parses_and_round_trips_complete_core_surface() {
    let source = r#"head=(<48 [!00 FF]> | "é":utf8) gap=??#0..7 number=i32be computed={number.value + 1}:i16le ?!(<00> | <FF>) @align(3) => head "ok":asciiz {computed.value}:i16le"#;
    let rule = parse_rule(source).unwrap();
    assert_eq!(rule.pattern.alternatives.len(), 1);
    let formatted = format_rule(&rule);
    let reparsed = parse_rule(&formatted).unwrap();
    assert_eq!(format_rule(&reparsed), formatted);
}

#[test]
fn ordinary_guarded_and_relocation_rules_share_one_parser_artifact() {
    let sources = [
        "case=<AA> => case",
        r#"value=u8 => { case when { value.value == 1 } => "case":ascii case else => value }"#,
        r#"<90 90 90 90 90> => relocate x86_64 { label retry; relocate rel32 target `call $target` local(retry); }"#,
    ];
    for source in sources {
        let standalone = parse_rule(source).unwrap();
        let bytes = source.as_bytes();
        let embedded = crate::session::BsedSyntaxSession
            .parse_at_offset(
                bytes,
                "shared-rule.bsed",
                Sha256Digest::of(bytes),
                0,
                crate::session::BsedStartRule::Rule,
                crate::session::BsedOuterFollow::EndOfInput,
                crate::session::BsedParseBudget {
                    items: 1_000,
                    text_bytes: 1_000,
                    diagnostic_depth: 8,
                    syntax_depth: 32,
                    current_syntax_depth: 1,
                },
            )
            .unwrap();
        let crate::session::ParsedBsed::Rule(embedded) = embedded else {
            panic!("rule start selected a different parsed artifact");
        };
        assert_eq!(embedded.ast(), &standalone);
        let formatted = format_rule(embedded.ast());
        assert_eq!(format_rule(&parse_rule(&formatted).unwrap()), formatted);
    }
}

#[test]
fn rejects_standalone_library_terminators() {
    assert!(parse_library(";\n\n").is_err());
    assert!(parse_library(";;").is_err());
}

#[test]
fn alignment_accepts_every_positive_integer() {
    assert!(parse_rule("@align(3) <AA> => <BB>").is_ok());
    assert!(parse_rule("@align(0) <AA> => <BB>").is_err());
}

#[test]
fn assembly_text_round_trips_without_normalizing_its_contents() {
    let source = "`XOR  eax,  eax` => `NOP`";
    let rule = parse_rule(source).unwrap();
    assert_eq!(format_rule(&rule), source);
    assert_eq!(parse_rule(&format_rule(&rule)).unwrap(), rule);
    assert!(parse_rule(r#""nop":asm => <90>"#).is_err());
}

#[test]
fn multiline_packet_assembly_round_trips_as_one_atom() {
    let source = "`{\n  r0 = #3\n  r1 = r0\n}` => <60 40 00 78 01 C0 60 70>";
    let rule = parse_rule(source).unwrap();
    assert_eq!(rule.pattern.alternatives[0].len(), 1);
    assert_eq!(format_rule(&rule), source);
    assert_eq!(parse_rule(&format_rule(&rule)).unwrap(), rule);
    assert!(parse_rule("\"raw\nstring\":ascii => <00>").is_err());
}

#[test]
fn adjacent_backticks_are_distinct_instruction_atoms() {
    let rule = parse_rule("`push rbp` `mov rbp, rsp` => `pop rbp` `ret`").unwrap();
    assert_eq!(rule.pattern.alternatives[0].len(), 2);
    let RuleBody::Emission { emission } = &rule.body else {
        panic!("ordinary rule retained a non-emission body");
    };
    assert_eq!(emission.len(), 2);
    assert!(parse_rule("`svc #1` => `brk #$imm:u16`").is_err());
}

#[test]
fn class_complements_the_whole_set() {
    let class = parse_class("[!00 FF]").unwrap();
    assert!(!class.matches(0));
    assert!(!class.matches(0xff));
    assert!(class.matches(1));
}

#[test]
fn escaped_strings_are_lossless() {
    let rule = parse_rule(r#"text="a\n\"\\é":utf8 => text"#).unwrap();
    let formatted = format_rule(&rule);
    assert_eq!(parse_rule(&formatted).unwrap(), rule);
}

#[test]
fn expression_validation_requires_one_complete_expression() {
    assert!(validate_expression("1 + 2").is_ok());
    assert!(validate_expression("1 2").is_err());
    assert!(validate_expression("true false").is_err());
}

#[test]
fn library_documentation_survives_parsing_and_formatting() {
    let source = "/// first\n/// second\npattern documented = <AA>\n";
    let library = parse_library(source).unwrap();
    assert_eq!(
        library.patterns[0].documentation.as_deref(),
        Some("first\nsecond")
    );
    let formatted = format_library_source(source).unwrap();
    let reparsed = parse_library(&formatted).unwrap();
    assert_eq!(reparsed, library);
}

#[test]
fn formatted_multiline_library_reparses() {
    let formatted = format_library_source("pattern p = (<AA> | <BB>)").unwrap();
    assert!(formatted.contains(" =\n    "));
    assert_eq!(format_library_source(&formatted).unwrap(), formatted);
}

#[test]
fn leading_and_trailing_comments_stay_in_order_and_idempotent() {
    let rule_src = "// header comment\n// second header\n<01> => <02>\n// footer comment\n";
    let formatted = format_rule_source(rule_src).unwrap();
    assert_eq!(
        formatted,
        "// header comment\n// second header\n<01> => <02>\n// footer comment\n"
    );
    assert_eq!(format_rule_source(&formatted).unwrap(), formatted);

    let pat_src = "// keep at top\n<aa bb>\n";
    let pat_fmt = format_pattern_source(pat_src).unwrap();
    assert_eq!(pat_fmt, "// keep at top\n<AA BB>");
    assert_eq!(format_pattern_source(&pat_fmt).unwrap(), pat_fmt);

    let lib_src = "// file header\n/// doc line\npattern p = <AA>\n// trailing note\n";
    let lib_fmt = format_library_source(lib_src).unwrap();
    assert!(lib_fmt.starts_with("// file header\n/// doc line\npattern p ="));
    assert!(lib_fmt.ends_with("// trailing note\n"));
    assert_eq!(format_library_source(&lib_fmt).unwrap(), lib_fmt);
}

#[test]
fn syntax_depth_is_charged_before_nested_pattern_edges() {
    assert!(parse_pattern_with_syntax_depth("<AA>", 1).is_ok());
    let error = parse_pattern_with_syntax_depth("(<AA>)", 1).unwrap_err();
    assert_eq!(syntax_depth_requirement(&error), Some((1, 2)));
    assert!(parse_pattern_with_syntax_depth("(<AA>)", 2).is_ok());
}

#[test]
fn requested_start_rule_is_enforced() {
    assert!(parse_fragment("<AA> => <BB>", "rule_source").is_ok());
    assert!(parse_fragment("<AA> => <BB>", "pattern_source").is_err());
    assert!(parse_fragment("[!00 FF]", "byte_class").is_ok());
    assert!(parse_fragment("<AA> <BB>", "bsed_primary").is_err());
    assert!(parse_fragment("anything", "unknown").is_err());
}

#[test]
fn canonical_capture_names_count_and_value_are_accepted() {
    // Both spellings are used by the canonical example corpus.  Metadata
    // access remains unambiguous because it follows another dot.
    assert!(parse_rule("count=u8 padding=??#{count.value} => padding").is_ok());
    assert!(parse_rule("items=(value=u16le)#2 => items").is_ok());
    assert!(parse_rule("bytes=?? => bytes").is_err());
}

#[test]
fn canonical_parameterized_record_predicate_is_parsed_as_expression() {
    let source = r#"@align(4)
            {tag}:u16le
            length=u8
            payload=??#{length.value}
            where { enabled && payload.bytes == expected }"#;
    let (pattern, predicate) = parse_pattern(source).unwrap();
    assert_eq!(pattern.alternatives[0].len(), 4);
    assert_eq!(
        predicate.as_deref(),
        Some("enabled && payload.bytes == expected")
    );
}

#[test]
fn canonical_nested_bytes_replay_is_valid_emission() {
    let source = r#"record=(length=u8 payload=??#{length.value})
            => {record.payload.len}:u8 record.payload.bytes"#;
    let rule = parse_rule(source).unwrap();
    assert_eq!(
        rule.body,
        RuleBody::Emission {
            emission: vec![
                Emission::Scalar {
                    expression: "record.payload.len".into(),
                    kind: ScalarKind::U8,
                },
                Emission::Capture("record.payload.bytes".into()),
            ],
        }
    );
}

#[test]
fn mid_line_triple_slash_remains_a_bsed_line_comment() {
    parse_pattern("f///I==upattern*")
        .expect("mid-line triple slash must remain a Bsed line comment");
}

#[test]
fn triple_slash_comments_survive_rule_and_pattern_formatting_idempotently() {
    let rule = "/// leading triple\n<01> => <02>\n/// trailing triple\n";
    let formatted = format_rule_source(rule).unwrap();
    assert_eq!(
        formatted,
        "/// leading triple\n<01> => <02>\n/// trailing triple\n"
    );
    assert_eq!(format_rule_source(&formatted).unwrap(), formatted);

    let pattern = "/// pattern header\n<aa bb>\n/// pattern tail\n";
    let pat_fmt = format_pattern_source(pattern).unwrap();
    assert_eq!(pat_fmt, "/// pattern header\n<AA BB>\n/// pattern tail\n");
    assert_eq!(format_pattern_source(&pat_fmt).unwrap(), pat_fmt);

    let library = "/// doc\npattern p = <aa>\n";
    let lib_fmt = format_library_source(library).unwrap();
    assert_eq!(lib_fmt, "/// doc\npattern p =\n    <AA>\n");
    assert_eq!(format_library_source(&lib_fmt).unwrap(), lib_fmt);

    let lib_mid = "/// doc\npattern p = <aa> /// mid-line triple\n";
    let lib_mid_fmt = format_library_source(lib_mid).unwrap();
    assert_eq!(
        lib_mid_fmt,
        "/// doc\npattern p =\n    <AA>\n// / mid-line triple\n"
    );
    assert_eq!(format_library_source(&lib_mid_fmt).unwrap(), lib_mid_fmt);
}

#[test]
fn capture_static_semantics_reject_unavailable_metadata() {
    assert!(parse_pattern("byte=?? where { byte.value == 1 }").is_err());
    assert!(parse_pattern("byte=?? where { byte.count == 1 }").is_err());
    assert!(parse_pattern("body=??#{length.value} length=u8").is_err());
    assert!(parse_rule("(left=<AA> | <BB>) => left").is_err());
}
