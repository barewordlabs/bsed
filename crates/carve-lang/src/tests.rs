use super::*;
use crate::syntax::parse_rule;

#[test]
fn matches_full_surface_and_region_relative_alignment() {
    let rule =
        parse_rule("@align(3) choice=(<AA> | <AA BB>) tail=[!00 FF] => choice tail").unwrap();
    let matches =
        find_matches(&rule, &PatternLibrary::new(), &[9, 9, 0xaa, 0xbb, 1], 2, 5).unwrap();
    assert_eq!((matches[0].file_offset, matches[0].length), (2, 3));
}

#[test]
fn deterministic_priority_is_longest_then_greedy_then_source_arm() {
    let longest = parse_rule("body=(<AA> | <AA AA>) => body").unwrap();
    assert_eq!(
        find_matches(&longest, &PatternLibrary::new(), &[0xaa, 0xaa], 0, 2).unwrap()[0].length,
        2
    );
    let greedy = parse_rule("left=??#0..2 right=??#0..2 <FF> => left right").unwrap();
    let found = find_matches(&greedy, &PatternLibrary::new(), &[1, 2, 0xff], 0, 3).unwrap();
    assert_eq!(found[0].captures["left"].count, Some(2));
}

#[test]
fn named_references_repeat_and_arguments_are_exact() {
    let mut library = PatternLibrary::new();
    library
        .define_with_parameters("word", &["expected"], "{expected}:u8 tail=<BB>")
        .unwrap();
    let rule = parse_rule("all=word(expected: 0xAA)#2 => all").unwrap();
    let matches = find_matches(&rule, &library, &[0xaa, 0xbb, 0xaa, 0xbb], 0, 4).unwrap();
    assert_eq!(matches[0].length, 4);
    assert_eq!(matches[0].captures["all"].count, Some(2));
}

#[test]
fn named_bytes_and_bool_parameters_preserve_nested_capture_hygiene() {
    let mut library = PatternLibrary::new();
    library
        .define_with_parameters(
            "record",
            &["enabled", "expected"],
            "length=u8 payload=??#{length.value} where { enabled && payload.bytes == expected }",
        )
        .unwrap();
    let rule =
        parse_rule("selected=record(enabled: true, expected: wanted) => selected.payload.bytes")
            .unwrap();
    let bindings = BTreeMap::from([("wanted".into(), BindingValue::Bytes(vec![1, 2]))]);
    let matches = find_matches_with(
        &rule,
        &library,
        &[2, 1, 2],
        0,
        3,
        &bindings,
        CarveLimits::default(),
    )
    .unwrap()
    .matches;
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].captures["selected.payload"].bytes, vec![1, 2]);
    assert!(!matches[0].captures.contains_key("payload"));
}

#[test]
fn complement_excludes_union_and_alignment_is_not_absolute() {
    let rule = parse_rule("@align(3) byte=[!00 FF] => byte").unwrap();
    let matches = find_matches(&rule, &PatternLibrary::new(), &[0, 7, 0, 0, 1], 1, 5).unwrap();
    assert_eq!(
        matches.iter().map(|m| m.file_offset).collect::<Vec<_>>(),
        vec![1, 4]
    );
}

#[test]
fn computed_signed_scalars_predicate_and_emission() {
    let rule = parse_rule("number=i16le next={number.value + 1}:i16le where { number.value < 0 && next.value == 0 } => {number.value}:i16be").unwrap();
    let rewrite = rewrite_rule(
        &rule,
        &PatternLibrary::new(),
        &[0xff, 0xff, 0, 0],
        0,
        4,
        Cardinality::new(1, Some(1)).unwrap(),
        WidthPolicy::Flexible,
        &BTreeMap::new(),
        CarveLimits::default(),
    )
    .unwrap();
    assert_eq!(rewrite.output, vec![0xff, 0xff]);
}

#[test]
fn limits_reject_before_truncation() {
    let rule = parse_rule("<AA> => <BB>").unwrap();
    let limits = CarveLimits {
        candidates: 1,
        ..CarveLimits::default()
    };
    assert!(matches!(
        find_matches_with(
            &rule,
            &PatternLibrary::new(),
            &[0xaa, 0xaa],
            0,
            2,
            &BTreeMap::new(),
            limits
        ),
        Err(CarveError::ResourceLimit {
            name: "candidates",
            ..
        })
    ));
}

#[test]
fn overlap_rejects_and_equal_emission_is_not_an_edit() {
    let overlap = parse_rule("<AA AA> => <BB>").unwrap();
    assert!(
        rewrite_rule(
            &overlap,
            &PatternLibrary::new(),
            &[0xaa, 0xaa, 0xaa],
            0,
            3,
            Cardinality::new(2, Some(2)).unwrap(),
            WidthPolicy::Flexible,
            &BTreeMap::new(),
            CarveLimits::default()
        )
        .is_err()
    );
    let equal = parse_rule("same=<AA> => same").unwrap();
    let result = rewrite_rule(
        &equal,
        &PatternLibrary::new(),
        &[0xaa],
        0,
        1,
        Cardinality::new(1, Some(1)).unwrap(),
        WidthPolicy::Flexible,
        &BTreeMap::new(),
        CarveLimits::default(),
    )
    .unwrap();
    assert!(result.edits.is_empty());
    assert_eq!(result.output, vec![0xaa]);
}

#[test]
fn compiled_expression_is_reused_without_source_reparse() {
    let expression = CompiledExpression::compile("enabled && count > 1").unwrap();
    let mut bindings = BTreeMap::from([
        ("enabled".into(), BindingValue::Bool(true)),
        ("count".into(), BindingValue::Int(2)),
    ]);
    assert_eq!(expression.source(), "enabled && count > 1");
    assert!(evaluate_compiled_bool_expression(&expression, &bindings).unwrap());
    bindings.insert("count".into(), BindingValue::Int(0));
    assert!(!evaluate_compiled_bool_expression(&expression, &bindings).unwrap());
    assert!(CompiledExpression::compile("enabled &&").is_err());
}

#[test]
fn host_program_assignments_to_inherited_locals_stay_in_their_frame() {
    use crate::{HostExpressionAst as Ast, ProgramStatement};

    let name = |name: &str| Ast::Name(name.into());
    let expression = Ast::Program {
        statements: vec![
            ProgramStatement::Bind {
                name: "outer".into(),
                value: Ast::Int(10),
            },
            ProgramStatement::Bind {
                name: "observed".into(),
                value: Ast::Program {
                    statements: vec![ProgramStatement::If {
                        condition: Ast::Bool(true),
                        then_body: vec![ProgramStatement::Assign {
                            name: "outer".into(),
                            value: Ast::Int(4),
                        }],
                        else_body: Vec::new(),
                    }],
                    result: Box::new(Ast::Let {
                        binding: "outer".into(),
                        value: Box::new(name("outer")),
                        body: Box::new(name("outer")),
                    }),
                },
            },
        ],
        result: Box::new(Ast::Binary {
            operator: "+".into(),
            left: Box::new(name("outer")),
            right: Box::new(name("observed")),
        }),
    };
    let compiled =
        crate::CompiledExpression::from_host_ast("scope inheritance".into(), expression).unwrap();
    let fuel = std::cell::Cell::new(100);
    let result = crate::evaluate_compiled_host_expression_with_functions(
        &compiled,
        &BTreeMap::new(),
        &crate::HostType::Int,
        &BTreeMap::new(),
        &fuel,
    )
    .unwrap();
    assert_eq!(result, crate::HostValue::Int(14));
}
