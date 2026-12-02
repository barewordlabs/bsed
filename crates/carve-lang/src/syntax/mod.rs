//! Parser, checked syntax tree, and canonical formatter for Carve.
//!
//! The parser is intentionally self contained.  It does not use token splitting:
//! whitespace is legal inside every delimited construct and alternation, groups,
//! assertions, and host expressions must retain their exact nesting.

#![allow(
    unused_imports,
    reason = "split implementation and test shards consume a shared private parent namespace"
)]

#[cfg(test)]
use crate::model::Sha256Digest;
use crate::model::{Diagnostic, DiagnosticCode};
use crate::relocation::{
    RelocationArchitecture, RelocationExpression, RelocationIntent, RelocationKind,
    RelocationStatement, RelocationTarget,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

pub mod generated;

#[cfg(test)]
mod tests;

pub use capture_analysis::Repetition;
pub use cursor::resolve_rule_assembly_with_parameters;
pub use cursor::{
    AssemblySyntaxError, Atom, ByteAtom, ByteClass, ByteMatcher, ByteRange, Emission,
    ErrorLocation, ErrorPosition, NamedArgument, Pattern, PatternReference, RewriteArm, Rule,
    RuleBody, ScalarKind, SourceRange, StringEncoding, SyntaxError, Term, resolve_rule_assembly,
    rule_assembly_atoms, rule_has_assembly,
};
use cursor::{pattern_has_assembly, resolve_emission_assembly, resolve_pattern_assembly};
use expression_format::{
    append_ordinary_comments, format_relocation_statement, line_comment_offset, normalize_fragment,
    normalize_library, normalize_line_endings, ordinary_comments, strip_comments,
    validate_delimiters,
};
pub use expression_format::{
    format_emission_source, format_library_source, format_pattern, format_pattern_source,
    format_predicate_source, format_relocation_statement_source, format_rule, format_rule_source,
    format_term_source,
};
pub(crate) use expression_format::{
    format_library_source_with_syntax_depth, format_pattern_source_with_syntax_depth,
    format_rule_source_with_syntax_depth, format_term,
};
pub use parser::{
    ImportDeclaration, Library, PatternDeclaration, PatternParameter, PatternParameterType,
    parse_fragment, parse_library, parse_pattern, parse_rule,
};
use parser::{RuleBodyParser, parse_rule_body};
pub(crate) use parser::{
    parse_library_with_syntax_depth, parse_pattern_with_syntax_depth, parse_rule_with_syntax_depth,
};
mod parser;
use parser::Parser;
mod cursor;
use capture_analysis::{
    atom_min_width, pattern_min_width, validate_capture_names, validate_pattern,
};
use cursor::Cursor;
use parser::{
    EmissionFollow, find_top_level, find_top_level_keyword, parse_class, parse_emission,
    parse_emission_cursor, split_where, top_level_offsets,
};
mod capture_analysis;
pub use capture_analysis::validate_expression;
use capture_analysis::{
    CaptureAnalysis, CaptureShape, analyze_capture_pattern, analyze_capture_sequence,
    expression_paths, validate_capture_expression, validate_capture_path,
    validate_capture_semantics,
};
mod expression_format;
use capture_analysis::{
    RESERVED_DECLARATION_NAMES, encoding_name, is_identifier, is_identifier_character,
    parse_scalar_kind, parse_string_encoding, scalar_name, validate_emission_reference,
    validate_name, validate_qualified_name,
};
pub(crate) use cursor::syntax_depth_requirement;
use cursor::{assembly_error, syntax_depth_error, token_error, validate_digit_separators};
use expression_format::{
    ExpressionTokenKind, escape_string, format_byte_atom, format_byte_atoms, format_class,
    format_emission, format_expression,
};
use parser::{parse_pattern_header, split_declarations};
