use carve_lang::syntax::{
    format_library_source, format_pattern_source, format_rule_source, parse_library, parse_pattern,
    parse_rule,
};
use carve_lang::{CarveLimits, PatternLibrary, find_matches_with};
use proptest::prelude::*;
use std::collections::BTreeMap;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn arbitrary_utf8_never_panics(source in any::<String>()) {
        let _ = parse_pattern(&source);
        let _ = parse_rule(&source);
        let _ = parse_library(&source);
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
        CarveLimits::default(),
    )
    .expect("bounded scan");
    assert_eq!(execution.charge.scan_bytes, input.len() as u64);
    assert!(
        execution.charge.matcher_steps <= input.len() as u64 * 8 + 16,
        "literal scan exceeded its linear work budget: {:?}",
        execution.charge
    );
}
