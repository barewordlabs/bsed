//! Construction.

use super::{
    Arc, AtomicU64, BTreeMap, BTreeSet, ByteRange, ByteSnapshot, Cardinality, CarveError,
    CarveLimits, Library, Ordering, Path, PathBuf, ScanRegion, SourceText, TargetFacts,
    TargetFactsDefinition, TargetSchema, TargetSchemaDefinition, source_error,
};

pub(super) static NEXT_ENGINE_ID: AtomicU64 = AtomicU64::new(1);

pub trait SourceLoader: Send + Sync {
    fn resolve_root(&self, path: &Path) -> Result<SourceText, CarveError>;

    fn resolve_import(
        &self,
        containing_source: &Path,
        import_path: &Path,
        standard_library: Option<&Path>,
    ) -> Result<SourceText, CarveError> {
        use std::path::Component;
        if import_path.as_os_str().is_empty()
            || import_path
                .components()
                .any(|part| matches!(part, Component::RootDir | Component::Prefix(_)))
        {
            return Err(source_error("Carve imports must be relative paths"));
        }
        let standard = import_path
            .strip_prefix("std")
            .ok()
            .filter(|rest| !rest.as_os_str().is_empty());
        let mut path = if standard.is_some() {
            PathBuf::new()
        } else {
            containing_source
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .to_owned()
        };
        for part in standard.unwrap_or(import_path).components() {
            match part {
                Component::Normal(name) => path.push(name),
                Component::ParentDir if path.file_name().is_some() => {
                    path.pop();
                }
                Component::ParentDir if standard.is_some() => {
                    return Err(source_error(
                        "Carve import escapes the standard library root",
                    ));
                }
                Component::ParentDir if !path.has_root() => path.push(".."),
                _ => {}
            }
        }
        if standard.is_some() {
            let root = standard_library
                .ok_or_else(|| source_error("std/ import requires a standard library root"))?;
            path = root.join(path);
        }
        self.resolve_root(&path)
    }
}
#[derive(Debug, Default)]
pub struct NativeSourceLoader;
impl SourceLoader for NativeSourceLoader {
    fn resolve_root(&self, path: &Path) -> Result<SourceText, CarveError> {
        let bytes = std::fs::read(path)
            .map_err(|error| source_error(format!("failed to read {}: {error}", path.display())))?;
        let logical = path
            .to_str()
            .ok_or_else(|| source_error("source path is not valid UTF-8"))?
            .replace('\\', "/");
        SourceText::from_loaded(logical, bytes)
    }
}

#[derive(Clone)]
pub struct CarveEngine {
    pub(super) inner: Arc<EngineInner>,
}
pub(super) struct EngineInner {
    pub(super) id: u64,
    pub(super) limits: CarveLimits,
    pub(super) loader: Option<Arc<dyn SourceLoader>>,
    pub(super) standard_library: Option<PathBuf>,
}
#[derive(Default)]
pub(super) struct LibrarySourceCollection {
    pub(super) active: BTreeSet<PathBuf>,
    pub(super) retained: BTreeMap<PathBuf, SourceText>,
    pub(super) source_bytes: u64,
    pub(super) graph: Vec<(Option<String>, SourceText, Library)>,
}
impl std::fmt::Debug for CarveEngine {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CarveEngine")
            .field("limits", &self.inner.limits)
            .finish_non_exhaustive()
    }
}
impl Default for CarveEngine {
    fn default() -> Self {
        Self::stock()
    }
}

impl CarveEngine {
    #[must_use]
    pub fn stock() -> Self {
        Self {
            inner: Arc::new(EngineInner {
                id: NEXT_ENGINE_ID.fetch_add(1, Ordering::Relaxed),
                limits: CarveLimits::default(),
                loader: Some(Arc::new(NativeSourceLoader)),
                standard_library: None,
            }),
        }
    }

    pub fn with(
        limits: CarveLimits,
        source_loader: Option<Arc<dyn SourceLoader>>,
        standard_library: Option<PathBuf>,
    ) -> Result<Self, CarveError> {
        let limits = limits.validate()?;
        Ok(Self {
            inner: Arc::new(EngineInner {
                id: NEXT_ENGINE_ID.fetch_add(1, Ordering::Relaxed),
                limits,
                loader: source_loader,
                standard_library,
            }),
        })
    }

    #[must_use]
    pub fn limits(&self) -> CarveLimits {
        self.inner.limits
    }

    pub(super) fn id(&self) -> u64 {
        self.inner.id
    }

    pub(super) fn owns(&self, owner: u64) -> Result<(), CarveError> {
        if owner != self.id() {
            return Err(CarveError::ForeignEngine);
        }
        Ok(())
    }

    pub fn snapshot(&self, bytes: impl Into<Vec<u8>>) -> Result<ByteSnapshot, CarveError> {
        let bytes = bytes.into();
        Ok(ByteSnapshot {
            owner: self.id(),
            identity: NEXT_ENGINE_ID.fetch_add(1, Ordering::Relaxed),
            bytes: Arc::new(bytes),
        })
    }

    pub fn coordinate_map(
        &self,
        snapshot: &ByteSnapshot,
        definition: CoordinateMapDefinition,
    ) -> Result<CoordinateMap, CarveError> {
        self.owns(snapshot.owner)?;
        definition.validate(snapshot.len(), self.inner.limits.items)?;
        Ok(CoordinateMap {
            owner: self.id(),
            snapshot: snapshot.clone(),
            definition,
        })
    }

    pub fn region(
        &self,
        snapshot: &ByteSnapshot,
        start: u64,
        end: u64,
        coordinates: Option<&CoordinateMap>,
    ) -> Result<ScanRegion, CarveError> {
        self.owns(snapshot.owner)?;
        if start > end || end > snapshot.len() {
            return Err(CarveError::Range);
        }
        if let Some(coordinates) = coordinates {
            self.owns(coordinates.owner)?;
            if coordinates.snapshot.identity != snapshot.identity {
                return Err(source_error("coordinate map belongs to another snapshot"));
            }
        }
        Ok(ScanRegion {
            owner: self.id(),
            snapshot: snapshot.clone(),
            range: ByteRange { start, end },
            coordinates: coordinates.cloned(),
            layout: Default::default(),
        })
    }

    /// Scan a snapshot read from a bounded file range. Addresses of assembly atoms
    /// are relative to the original file, while region and byte-slice indices remain local.
    pub fn file_region(
        &self,
        snapshot: &ByteSnapshot,
        start: u64,
        end: u64,
        file_origin: u64,
    ) -> Result<ScanRegion, CarveError> {
        file_origin
            .checked_add(snapshot.len())
            .ok_or(CarveError::Range)?;
        let mut region = self.region(snapshot, start, end, None)?;
        region.layout.origin = file_origin;
        Ok(region)
    }

    pub fn cardinality(&self, lower: i128, upper: Option<i128>) -> Result<Cardinality, CarveError> {
        Cardinality::for_owner(self.id(), lower, upper)
    }
}

impl CarveEngine {
    pub fn target_schema(
        &self,
        definition: TargetSchemaDefinition,
    ) -> Result<TargetSchema, CarveError> {
        definition.validate(self.inner.limits)?;
        Ok(TargetSchema {
            owner: self.id(),
            identity: NEXT_ENGINE_ID.fetch_add(1, Ordering::Relaxed),
            definition,
        })
    }

    pub fn target_facts(
        &self,
        schema: &TargetSchema,
        definition: TargetFactsDefinition,
    ) -> Result<TargetFacts, CarveError> {
        self.owns(schema.owner)?;
        let admission = definition.validate(&schema.definition, self.inner.limits)?;
        Ok(TargetFacts {
            owner: self.id(),
            schema: schema.clone(),
            definition,
            admitted_items: admission.items,
            admitted_input_bytes: admission.input_bytes,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoordinateInterval {
    pub source: ByteRange,
    pub coordinate_start: u64,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoordinateMapDefinition {
    pub file: Vec<CoordinateInterval>,
    pub va: Vec<CoordinateInterval>,
    pub rva: Vec<CoordinateInterval>,
}
impl CoordinateMapDefinition {
    pub(super) fn validate(&self, snapshot_len: u64, items: u64) -> Result<(), CarveError> {
        let item_count = self
            .file
            .len()
            .checked_add(self.va.len())
            .and_then(|count| count.checked_add(self.rva.len()))
            .ok_or(CarveError::ResourceLimit {
                name: "items",
                configured: items,
                required: u64::MAX,
            })?;
        if item_count as u64 > items
            || self.file.len() as u64 > items
            || self.va.len() as u64 > items
            || self.rva.len() as u64 > items
        {
            return Err(CarveError::ResourceLimit {
                name: "items",
                configured: items,
                required: item_count as u64,
            });
        }
        for intervals in [&self.file, &self.va, &self.rva] {
            Self::validate_domain(intervals, snapshot_len)?;
        }
        Ok(())
    }

    pub(super) fn validate_domain(
        intervals: &[CoordinateInterval],
        snapshot_len: u64,
    ) -> Result<(), CarveError> {
        let mut prior_end = 0;
        for (index, interval) in intervals.iter().enumerate() {
            if interval.source.start >= interval.source.end
                || interval.source.end > snapshot_len
                || (index > 0 && interval.source.start < prior_end)
            {
                return Err(source_error("coordinate intervals are invalid or overlap"));
            }
            interval
                .coordinate_start
                .checked_add(interval.source.end - interval.source.start)
                .ok_or_else(|| source_error("coordinate interval overflows"))?;
            prior_end = interval.source.end;
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoordinateRange {
    pub(super) start: u64,
    pub(super) end: u64,
}
impl CoordinateRange {
    #[must_use]
    pub const fn start(self) -> u64 {
        self.start
    }

    #[must_use]
    pub const fn end(self) -> u64 {
        self.end
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CandidateCoordinates {
    pub file: Option<CoordinateRange>,
    pub va: Option<CoordinateRange>,
    pub rva: Option<CoordinateRange>,
}

#[derive(Clone, Debug)]
pub struct CoordinateMap {
    pub(super) owner: u64,
    pub(super) snapshot: ByteSnapshot,
    pub(super) definition: CoordinateMapDefinition,
}
impl CoordinateMap {
    #[must_use]
    pub const fn snapshot(&self) -> &ByteSnapshot {
        &self.snapshot
    }

    #[must_use]
    pub const fn definition(&self) -> &CoordinateMapDefinition {
        &self.definition
    }

    pub(super) fn project(&self, range: ByteRange) -> CandidateCoordinates {
        CandidateCoordinates {
            file: project_coordinate_range(&self.definition.file, range),
            va: project_coordinate_range(&self.definition.va, range),
            rva: project_coordinate_range(&self.definition.rva, range),
        }
    }
}
pub(super) fn project_coordinate_range(
    intervals: &[CoordinateInterval],
    range: ByteRange,
) -> Option<CoordinateRange> {
    let interval = intervals.iter().find(|interval| {
        interval.source.start <= range.start && range.end <= interval.source.end
    })?;
    let start = interval
        .coordinate_start
        .checked_add(range.start - interval.source.start)?;
    let end = interval
        .coordinate_start
        .checked_add(range.end - interval.source.start)?;
    Some(CoordinateRange { start, end })
}
