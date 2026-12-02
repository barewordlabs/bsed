//! Bounded, pure relocation-aware assembly emission for Carve.
//!
//! Local labels are resolved here. External symbols remain opaque and are
//! resolved only through a caller/cartridge-owned [`RelocationResolver`].

#![allow(
    unused_imports,
    reason = "split implementation and test shards consume a shared private parent namespace"
)]

use crate::assembly::{self, AssemblyProgram};
use crate::model::{Diagnostic, DiagnosticCode, DiagnosticSubject};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

// Note: real-ISA relocation tests live in host ISA integration crates (e.g. `carve-isa`).

pub use kinds::RelocationArchitecture;
mod kinds;
pub use kinds::{RelocationIntent, RelocationKind};
pub use program::{
    RelocationCharge, RelocationExpression, RelocationFieldRange, RelocationInstructionForm,
    RelocationLayoutDecision, RelocationLimits, RelocationObjectContainer, RelocationObjectRecord,
    RelocationOriginRule, RelocationRecord, RelocationRequest, RelocationResolver,
    RelocationResolverIdentity, RelocationStatement, RelocationTarget, ResolvedRelocation,
};

mod emission;
pub use emission::RelocationEmission;
use program::CompiledStatement;
mod program;
use emission::{
    checked_target, compile_relocation_form, emit_arm64_page_form, emit_data_form,
    emit_relocation_forms, emit_x86_rip_relative_form, relocation_field_range, require_limit,
};
pub use kinds::RelocationError;
pub use program::RelocationEmissionProgram;
use program::{
    CHAINED_ADDEND_LIMIT, CHAINED_ORDINAL_LIMIT, arm64_page_template_registers,
    chained_import_field, checked_add, emit_macho_chained_form, normalized_page_template,
    object_record_field, parse_arm64_x_register, relocation_emission_digest,
    validate_arm64_page_template, validate_chained_addend, validate_compiled_page_pairs,
    validate_data_template, validate_digest, validate_emitted_page_pairs, validate_identifier,
    validate_identity, validate_macho_chained_template, validate_object_record,
    validate_relocation_value, validate_target, validate_x86_rip_relative_template,
    x86_rip_relative_destination,
};
