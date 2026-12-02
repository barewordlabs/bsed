//! Owned pointer data carries identity, never permission to access memory.
use crate::CarveError;
use serde::{Deserialize, Serialize};

/// Opaque, exact pointee identity supplied by the embedding type owner. Carve
/// compares this retained graph without interpreting or rebuilding its layout.
#[derive(
    Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize, schemars::JsonSchema,
)]
pub struct OwnedPointerShape {
    pub pointee: String,
    pub type_graph: Vec<u8>,
}
impl OwnedPointerShape {
    pub fn validate(&self) -> Result<(), CarveError> {
        if self.pointee.is_empty()
            || self.pointee.len() > 4096
            || self.pointee.contains('\0')
            || self.type_graph.is_empty()
            || self.type_graph.len() > 1 << 20
        {
            return Err(CarveError::Evaluation("invalid owned pointer shape".into()));
        }
        Ok(())
    }
}

/// An address returned by one exact admitted process generation. Its numeric
/// address is not an integer language value or a dereference capability.
#[derive(
    Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize, schemars::JsonSchema,
)]
pub struct OwnedPointer {
    pub address: u64,
    pub process_generation: String,
    pub shape: OwnedPointerShape,
}
impl OwnedPointer {
    pub fn validate(&self) -> Result<(), CarveError> {
        self.shape.validate()?;
        if self.process_generation.is_empty()
            || self.process_generation.len() > 4096
            || self.process_generation.contains('\0')
        {
            return Err(CarveError::Evaluation(
                "invalid owned pointer process generation".into(),
            ));
        }
        Ok(())
    }
}
