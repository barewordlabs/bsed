//! Engine-owned standalone Bsed façade.

#![allow(
    unused_imports,
    reason = "split implementation and test shards consume a shared private parent namespace"
)]

use crate::model::{MatchRecord, Sha256Digest};
use crate::{
    BindingValue, BsedError, BsedLimits, BsedOuterFollow, BsedParseBudget, BsedStartRule,
    BsedSyntaxDiagnostic, BsedSyntaxErrorKind, BsedSyntaxSession, BsedWorkCharge, Cardinality,
    CompiledExpressionPlan, CompiledGuardedExpressionPlan, GuardedRewriteError, GuardedWorkCharge,
    MatchExecution, ParsedBsed, ParsedBsedLibrary, ParsedBsedPattern, ParsedBsedRule,
    PatternLibrary, WidthPolicy, match_rule_with_target_compiled, rewrite_guarded_rule_compiled,
    rewrite_rule_with_target_compiled, scan_match_page_with_target_compiled,
    scan_region_visit_with_target_compiled,
    syntax::{
        AssemblySyntaxError, ErrorLocation, ErrorPosition, Library, Pattern, PatternParameterType,
        Rule, RuleBody, SyntaxError, format_library_source_with_syntax_depth, format_pattern,
        format_pattern_source_with_syntax_depth, format_rule_source_with_syntax_depth,
        parse_library_with_syntax_depth, syntax_depth_requirement,
    },
    validate_rule_expressions,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

#[cfg(test)]
mod tests;

use construction::NEXT_ENGINE_ID;
mod source_errors;
pub use construction::{BsedEngine, NativeSourceLoader, SourceLoader};
use construction::{EngineInner, LibrarySourceCollection};
pub use source_errors::{PatternSource, RuleSource, SourceText};
use source_errors::{
    located_assembly_error_in_range, located_bounded_syntax_error, located_relocation_error,
    located_syntax_error, located_syntax_error_in_range, session_error, source_error,
    source_error_location,
};
use value_validation::{
    RESERVED_IDENTIFIERS, ensure_unique, validate_identifier, validate_name,
    validate_qualified_name, validate_text,
};

mod construction;

mod rule_compilation;

use construction::project_coordinate_range;
pub use construction::{
    CandidateCoordinates, CoordinateInterval, CoordinateMap, CoordinateMapDefinition,
    CoordinateRange,
};
pub use rewrite_request::{
    ByteRange, ByteSlice, ByteSnapshot, MatchRequest, ScanBudget, ScanRegion,
};
pub use rule_compilation::{
    BsedLibrary, CompiledPattern, CompiledRule, PatternParameterSchema, PatternSchema,
    RuleParameterSchema, RuleSchema,
};
use rule_compilation::{
    CompiledRulePlan, compile_declarations, qualify_library, qualify_pattern_references,
    validate_compile_environment,
};
pub use source_errors::SourceSpan;
use value_validation::{CORE_ARCHES, CORE_ENDIANS, CORE_FORMATS, validate_rule_binding};
pub use value_validation::{RuleBindingType, RuleBindingValue};
pub(crate) mod file_rewrite;
mod rewrite_request;
pub use file_rewrite::{FileRewrite, RewriteBatch, RewritePiece};
pub use rewrite_request::{
    Candidate, Capture, CaptureVisit, GuardedRewriteEdit, GuardedRewriteRequest,
    GuardedRewriteResult, MatchPage, MatchResult, MatchVisit, PartialMatch, RewriteEdit,
    RewriteRequest, RewriteResult,
};
use rewrite_request::{build_candidates, build_capture};
pub use target_schema_definition::{
    TargetArgumentSchema, TargetEnumSchema, TargetMemberSchema, TargetStructuralSchema,
};
pub use value_validation::{HostType, HostValue};

mod target_schema_definition;
use source_errors::{AdmissionCharge, AdmissionUsage};
pub use target_schema_definition::{
    TargetFactNode, TargetFactResult, TargetFactsDefinition, TargetLocatorFact, TargetPropertyFact,
    TargetSchema, TargetSchemaDefinition,
};
use target_schema_definition::{collect_referenced_types, validate_host_type_reference};

mod value_validation;
pub use target_schema_definition::TargetFacts;
use target_schema_definition::visit_fact_graph;
use value_validation::{host_value_has_exact_type, validate_fact_result, validate_host_value};
