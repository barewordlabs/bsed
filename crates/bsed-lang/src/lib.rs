//! Bounded production matcher and immutable rewrite engine for Bsed v1.
//!
//! ```
//! use bsed_lang::{PatternLibrary, find_matches, syntax::parse_rule};
//!
//! let rule = parse_rule("opcode=<90> => opcode")?;
//! let matches = find_matches(&rule, &PatternLibrary::new(), &[0x90], 0, 1)?;
//! assert_eq!(matches.len(), 1);
//! # Ok::<(), bsed_lang::BsedError>(())
//! ```

#![allow(
    unused_imports,
    reason = "split implementation and test shards consume a shared private parent namespace"
)]

use crate::syntax::{
    Atom, ByteAtom, ByteMatcher, Emission, Pattern, PatternReference, Repetition, RewriteArm, Rule,
    RuleBody, ScalarKind, StringEncoding, SyntaxError, Term, parse_pattern,
};
pub mod model;
pub use model::{
    Action, DiagnosticComponent, DiagnosticSubject, DigestError, Edit as ModelEdit,
    EngineCapture as ModelCapture, MatchRecord as ModelMatchRecord, Plan as ModelPlan,
    PlanStatus as ModelPlanStatus, Severity, Sha256Digest, bytes_hex, option_bytes_hex,
    report_byte_preview, report_byte_summary, report_cardinality_value, report_int_value,
    report_region_value,
};
use model::{Diagnostic, DiagnosticCode, Edit, EngineCapture, MatchRecord, Plan, PlanStatus};
mod platform_io;
use serde::{Deserialize, Serialize};
#[cfg(feature = "test-instrumentation")]
use std::cell::Cell;
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};
use thiserror::Error;

pub mod syntax;
pub use syntax::PatternParameterType;

mod assembly;
mod capture_map;
pub use assembly::{
    ArchitectureInfo, AssemblyBackend, AssemblyHoleShape, AssemblyHoleType, BackendTemplateError,
    ClassInfo, ClassKind, CompiledTemplate, DescribedInstruction, EncodeOperand,
    InstructionDecodeOutcome, InstructionStreamReader, MatchedOperand, TemplateClassDomain,
    TemplateDomain, TemplateHoleSpec, TemplatePosition, active_backend, assemble_instructions,
    assemble_instructions_at, assembly_architectures, assembly_hole_shapes, check_assembly_atom,
    is_instruction_span, register_assembly_backend, try_register_assembly_backend,
};
pub(crate) use capture_map::{
    CaptureBytes, CaptureKeys, CaptureMap, CaptureView, CapturesRef, SmallStr, StateCapture,
};
mod facade;
pub(crate) use facade::file_rewrite;
mod host_bytes;
mod host_generics;
pub use host_bytes::{HOST_BYTE_LIMIT, HostBuiltin, HostBuiltinType, owned_byte_type};
mod owned_integer;
pub use owned_integer::{IntegerType, OwnedInteger};
mod owned_pointer;
pub use owned_pointer::{OwnedPointer, OwnedPointerShape};
pub mod relocation;
mod session;
pub use facade::*;
pub use session::*;

#[cfg(feature = "test-instrumentation")]
thread_local! {
    static EXPRESSION_PARSER_INVOCATIONS: Cell<u64> = const { Cell::new(0) };
}

#[cfg(test)]
mod tests;

#[cfg(feature = "test-instrumentation")]
pub use expression_parser::expression_parser_invocation_count;
pub use guarded_rewriting::{
    BsedError, BsedLimits, BsedWorkCharge, GuardedRewriteError, PROPORTIONAL_LIMIT,
    canonical_nop_fill,
};
pub use value_model::BindingValue;
mod pattern_library;
mod scan_filter;
pub use expression_parser::{CompiledExpressionPlan, CompiledGuardedExpressionPlan};
mod match_diagnosis;
pub use guarded_rewriting::{
    Cardinality, GuardedEdit, GuardedRewriteExecution, GuardedWorkCharge, MatchExecution,
    RewriteExecution, WidthPolicy, rewrite_rule, rewrite_rule_compiled,
};
pub use match_diagnosis::{
    BYTE_DIFFERENCE_LIMIT, ByteComparison, ByteDifference, CARDINALITY_CANDIDATE_LIMIT,
    CLOSEST_PARTIAL_LIMIT, CandidateEvidence, CoordinateLookup, DIAGNOSTIC_MINIMUM_STEPS,
    DIAGNOSTIC_STEPS_PER_TERM, FoundInstruction, MatchNoneEvidence, NearestFixedRun,
    PARTIAL_ACTUAL_BYTES, PartialMatchRecord, candidate_report_value, describe_cardinality,
    diagnose_match_none, match_none_notes, partial_report_value, region_report_value,
    rule_instruction_alignment,
};
use pattern_library::{
    PatternEntry, Runtime, State, collect_references, find_matches_with_target,
    match_rule_with_target,
};
pub use pattern_library::{
    PatternLibrary, find_matches, find_matches_with, find_matches_with_compiled, match_rule,
    plan_rule,
};
pub(crate) use pattern_library::{
    find_matches_with_target_compiled, match_rule_with_target_compiled,
    scan_match_page_with_target_compiled, scan_region_visit_spans_compiled,
    scan_region_visit_with_target_compiled,
};

mod guarded_rewriting;
use expression_parser::expression_produces_bool;
pub(crate) use guarded_rewriting::rewrite_rule_with_target_compiled;
use guarded_rewriting::{emit, rewrite_rule_with_target};
pub use guarded_rewriting::{rewrite_guarded_rule, rewrite_guarded_rule_compiled};
use pattern_library::{
    compare_states, decode_scalar, encode_scalar, lex_greatest, lex_smallest, match_atom,
    match_bytes, match_named, match_pattern, match_scalar, match_term, repetition_counts,
    scalar_for_atom,
};
use value_model::add_external;
mod value_model;
pub use expression_parser::{
    CompiledExpression, CompiledHostFunction, HostExpressionAst, HostMatchPattern,
    evaluate_bool_expression, evaluate_compiled_binding_expression,
    evaluate_compiled_binding_expression_with_functions, evaluate_compiled_bool_expression,
    evaluate_compiled_host_expression, evaluate_compiled_host_expression_with_functions,
    evaluate_compiled_int_expression, evaluate_int_expression,
};
use expression_parser::{
    EvalContext, ExprToken, Expression, evaluate, evaluate_compiled, evaluate_compiled_guard,
    evaluate_where, guarded_arms, lex_expression, lex_literal_bytes, lex_string, ordinary_emission,
    parse_expression, parse_expression_with_syntax_depth, rule_emission_groups,
    source_expression_error, validate_expression_context, validate_pattern_expressions,
    validate_rule_expressions,
};
use value_model::{Value, ValueKind, host_operator};

mod expression_parser;
mod program;
use expression_parser::{
    ExpressionParser, evaluate_locator, evaluate_member, evaluate_property, parse_string_encoding,
    slice_value,
};
use guarded_rewriting::apply_non_overlapping;
pub use program::{ProgramItem, ProgramStatement};
use value_model::{
    apply_operator, arithmetic_failure, binding_value, capture_value, checked, fact_value,
    host_type_kind, host_value, materialize_value, precedence, resolve_declared_constant,
    resolve_name, target_unavailable, value_for_host_type, values_equal,
};

mod owned_float;
pub use owned_float::{
    evaluate_float_binary, float_literal_prefix_len, integer_literal_float,
    parse_host_float_literal,
};

#[cfg(feature = "isa-test-support")]
#[doc(hidden)]
pub fn measure_start_filter(
    source: &str,
    architecture: &str,
    input: &[u8],
    disabled: bool,
) -> (Vec<(u64, u64)>, u64, (u64, u64)) {
    let mut rule = crate::syntax::parse_rule(source).unwrap();
    crate::syntax::resolve_rule_assembly(&mut rule, architecture).unwrap();
    scan_filter::set_disabled(disabled);
    assembly::take_atom_work();
    let execution = match_rule(
        &rule,
        &PatternLibrary::new(),
        input,
        0,
        input.len(),
        Cardinality::new(0, None).unwrap(),
        &BTreeMap::<String, BindingValue>::new(),
        BsedLimits::default(),
    )
    .unwrap();
    scan_filter::set_disabled(false);
    let matches = execution
        .matches
        .iter()
        .map(|found| (found.file_offset, found.length))
        .collect();
    (
        matches,
        execution.charge.matcher_steps,
        assembly::take_atom_work(),
    )
}
