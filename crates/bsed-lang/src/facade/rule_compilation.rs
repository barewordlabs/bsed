//! Rule compilation.

use super::{
    BTreeMap, BTreeSet, BsedEngine, BsedError, BsedLimits, BsedOuterFollow, BsedStartRule,
    BsedSyntaxSession, CORE_ARCHES, CORE_FORMATS, CompiledExpressionPlan,
    CompiledGuardedExpressionPlan, Library, LibrarySourceCollection, ParsedBsed, ParsedBsedLibrary,
    ParsedBsedPattern, ParsedBsedRule, Path, Pattern, PatternLibrary, PatternParameterType,
    PatternSource, Rule, RuleBindingType, RuleBody, RuleSource, Sha256Digest, SourceSpan,
    SourceText, TargetEnumSchema, TargetSchema, TargetSchemaDefinition, ensure_unique,
    format_pattern, located_assembly_error_in_range, located_bounded_syntax_error,
    located_relocation_error, located_syntax_error_in_range, parse_library_with_syntax_depth,
    session_error, source_error, validate_identifier, validate_qualified_name,
    validate_rule_expressions, validate_text,
};

pub(super) fn compile_declarations(
    syntax: &Library,
    library: &mut PatternLibrary,
) -> Result<(), BsedError> {
    for declaration in &syntax.patterns {
        let names = declaration
            .parameters
            .iter()
            .map(|parameter| parameter.name.clone())
            .collect::<Vec<_>>();
        let assembly_types = declaration
            .parameters
            .iter()
            .filter_map(|parameter| match &parameter.kind {
                PatternParameterType::Assembly(kind) => {
                    Some((parameter.name.clone(), kind.clone()))
                }
                _ => None,
            })
            .collect();
        library.insert_parsed(
            declaration.name.clone(),
            names,
            assembly_types,
            declaration.pattern.clone(),
            declaration.predicate.clone(),
        )?;
    }
    Ok(())
}

impl BsedEngine {
    pub fn compile_library(&self, source: SourceText) -> Result<BsedLibrary, BsedError> {
        let mut collection = LibrarySourceCollection::default();
        self.collect_library_sources(&source, None, 0, &mut collection)?;
        let mut matcher_library = PatternLibrary::new();
        let mut patterns = BTreeMap::new();
        for (_, _, syntax) in &collection.graph {
            compile_declarations(syntax, &mut matcher_library)?;
        }
        for (_, source, syntax) in &collection.graph {
            for declaration in &syntax.patterns {
                let schema = self.pattern_schema(
                    declaration
                        .parameters
                        .iter()
                        .map(|parameter| PatternParameterSchema {
                            name: parameter.name.clone(),
                            kind: parameter.kind.clone(),
                        })
                        .collect(),
                    None,
                )?;
                let rule = Rule {
                    terms: declaration.pattern.alternatives[0].clone(),
                    pattern: declaration.pattern.clone(),
                    predicate: declaration.predicate.clone(),
                    body: RuleBody::Emission {
                        emission: Vec::new(),
                    },
                };
                let expressions = CompiledExpressionPlan::compile(&rule, &matcher_library)?;
                if patterns
                    .insert(
                        declaration.name.clone(),
                        CompiledPattern {
                            owner: self.id(),
                            limits: self.inner.limits,
                            source: SourceSpan::whole(source),
                            source_sha256: Sha256Digest::of(source.bytes()),
                            schema: schema.clone(),
                            rule,
                            library: matcher_library.clone(),
                            expressions,
                        },
                    )
                    .is_some()
                {
                    return Err(source_error(format!(
                        "duplicate qualified pattern `{}`",
                        declaration.name
                    )));
                }
            }
        }
        let root = collection
            .retained
            .remove(source.path())
            .ok_or_else(|| source_error("library root was not retained"))?;
        let mut sources = collection.retained.into_values().collect::<Vec<_>>();
        sources.sort_by(|left, right| left.path().as_os_str().cmp(right.path().as_os_str()));
        sources.insert(0, root);
        Ok(BsedLibrary {
            owner: self.id(),
            sources,
            patterns,
        })
    }

    /// Compile one parsed, import-free Bsed library without reparsing source.
    ///
    /// Import-bearing libraries must be loaded through [`Self::compile_library`]
    /// so the configured loader can construct and snapshot the complete closure.
    pub fn compile_parsed_library(
        &self,
        parsed: ParsedBsedLibrary,
    ) -> Result<BsedLibrary, BsedError> {
        let (identity, syntax) = parsed.into_parts();
        self.validate_parsed_identity(&identity)?;
        if !syntax.imports.is_empty() {
            return Err(source_error(
                "parsed library compilation requires an import-free retained artifact",
            ));
        }
        let (source_start, source_end) = identity.retained_range();
        let source = SourceText::new(
            identity.logical_path(),
            identity.retained_source().as_bytes().to_vec(),
        )?;
        let mut matcher_library = PatternLibrary::new();
        compile_declarations(&syntax, &mut matcher_library)?;
        let mut patterns = BTreeMap::new();
        for declaration in &syntax.patterns {
            let schema = self.pattern_schema(
                declaration
                    .parameters
                    .iter()
                    .map(|parameter| PatternParameterSchema {
                        name: parameter.name.clone(),
                        kind: parameter.kind.clone(),
                    })
                    .collect(),
                None,
            )?;
            let rule = Rule {
                terms: declaration.pattern.alternatives[0].clone(),
                pattern: declaration.pattern.clone(),
                predicate: declaration.predicate.clone(),
                body: RuleBody::Emission {
                    emission: Vec::new(),
                },
            };
            let expressions = CompiledExpressionPlan::compile(&rule, &matcher_library)?;
            patterns.insert(
                declaration.name.clone(),
                CompiledPattern {
                    owner: self.id(),
                    limits: self.inner.limits,
                    source: SourceSpan::range(&source, source_start, source_end),
                    source_sha256: Sha256Digest::of(&source.bytes()[source_start..source_end]),
                    schema,
                    rule,
                    library: matcher_library.clone(),
                    expressions,
                },
            );
        }
        Ok(BsedLibrary {
            owner: self.id(),
            sources: vec![source],
            patterns,
        })
    }
}

impl BsedEngine {
    pub(super) fn collect_library_sources(
        &self,
        source: &SourceText,
        namespace: Option<&str>,
        depth: u64,
        collection: &mut LibrarySourceCollection,
    ) -> Result<(), BsedError> {
        if depth > self.inner.limits.import_depth {
            return Err(BsedError::ResourceLimit {
                name: "import_depth",
                configured: self.inner.limits.import_depth,
                required: depth,
            });
        }
        if !collection.active.insert(source.path.clone()) {
            return Err(source_error("Bsed import graph contains a cycle"));
        }
        self.admit_source(source)?;
        match collection.retained.get(source.path()) {
            Some(existing) if existing.bytes() != source.bytes() => {
                return Err(source_error(
                    "one logical Bsed source path resolved to different bytes",
                ));
            }
            Some(_) => {}
            None => {
                let required = collection
                    .source_bytes
                    .checked_add(source.bytes().len() as u64)
                    .ok_or(BsedError::ResourceLimit {
                        name: "source_bytes",
                        configured: self.inner.limits.source_bytes,
                        required: u64::MAX,
                    })?;
                if required > self.inner.limits.source_bytes {
                    return Err(BsedError::ResourceLimit {
                        name: "source_bytes",
                        configured: self.inner.limits.source_bytes,
                        required,
                    });
                }
                collection.source_bytes = required;
                collection
                    .retained
                    .insert(source.path.clone(), source.clone());
            }
        }
        if collection.graph.len() as u64 >= self.inner.limits.items.max(1024) {
            return Err(BsedError::ResourceLimit {
                name: "items",
                configured: self.inner.limits.items,
                required: collection.graph.len() as u64 + 1,
            });
        }
        let mut syntax =
            parse_library_with_syntax_depth(source.text()?, self.inner.limits.syntax_depth)
                .map_err(|error| located_bounded_syntax_error(source, error))?;
        qualify_library(&mut syntax, namespace);
        collection
            .graph
            .push((namespace.map(str::to_owned), source.clone(), syntax.clone()));
        for import in &syntax.imports {
            let loader = self
                .inner
                .loader
                .as_ref()
                .ok_or_else(|| source_error("Bsed library imports require a source loader"))?;
            let imported = loader.resolve_import(
                source.path(),
                Path::new(&import.path),
                self.inner.standard_library.as_deref(),
            )?;
            let child_namespace = match namespace {
                Some(namespace) => format!("{namespace}.{}", import.alias),
                None => import.alias.clone(),
            };
            self.collect_library_sources(&imported, Some(&child_namespace), depth + 1, collection)?;
        }
        collection.active.remove(source.path());
        Ok(())
    }
}

impl BsedEngine {
    pub fn compile_pattern(
        &self,
        source: PatternSource,
        schema: &PatternSchema,
        library: Option<&BsedLibrary>,
    ) -> Result<CompiledPattern, BsedError> {
        self.owns(schema.owner)?;
        if let Some(library) = library {
            self.owns(library.owner)?;
        }
        self.admit_source(&source)?;
        let text = source.text()?;
        let parsed = BsedSyntaxSession
            .parse_at_offset(
                text.as_bytes(),
                &source.path().to_string_lossy(),
                Sha256Digest::of(text.as_bytes()),
                0,
                BsedStartRule::Pattern,
                BsedOuterFollow::EndOfInput,
                self.parse_budget(0),
            )
            .map_err(|error| session_error(*error))?;
        let ParsedBsed::Pattern(parsed) = parsed else {
            return Err(source_error(
                "Bsed pattern session returned a different start rule",
            ));
        };
        self.compile_parsed_pattern(parsed, schema, library)
    }

    /// Compile one identity-bound parsed pattern without reparsing its source.
    pub fn compile_parsed_pattern(
        &self,
        parsed: ParsedBsedPattern,
        schema: &PatternSchema,
        library: Option<&BsedLibrary>,
    ) -> Result<CompiledPattern, BsedError> {
        self.owns(schema.owner)?;
        if let Some(library) = library {
            self.owns(library.owner)?;
        }
        let (identity, pattern, predicate) = parsed.into_parts();
        self.validate_parsed_identity(&identity)?;
        let (source_start, source_end) = identity.retained_range();
        let source = SourceText::new(
            identity.logical_path(),
            identity.retained_source().as_bytes().to_vec(),
        )?;
        let mut rule = Rule {
            terms: pattern.alternatives[0].clone(),
            pattern,
            predicate,
            body: RuleBody::Emission {
                emission: Vec::new(),
            },
        };
        if let Some(architecture) = &schema.assembly_arch {
            let parameter_types = schema
                .parameters
                .iter()
                .filter_map(|parameter| match &parameter.kind {
                    PatternParameterType::Assembly(kind) => {
                        Some((parameter.name.clone(), kind.clone()))
                    }
                    PatternParameterType::Int => Some((parameter.name.clone(), "int".into())),
                    _ => None,
                })
                .collect();
            crate::syntax::resolve_rule_assembly_with_parameters(
                &mut rule,
                architecture,
                &parameter_types,
            )
            .map_err(|error| {
                located_syntax_error_in_range(&source, error, source_start, source_end)
            })?;
        } else if crate::syntax::rule_has_assembly(&rule) {
            let atom = source.text()?[source_start..source_end]
                .split('`')
                .nth(1)
                .unwrap_or("<assembly atom>");
            return Err(located_assembly_error_in_range(
                &source,
                source_start,
                source_end,
                atom,
                None,
                None,
                None,
                "a compile-time architecture is required",
            ));
        }
        validate_rule_expressions(&rule, false)?;
        let mut matcher_library =
            library.map_or_else(PatternLibrary::new, BsedLibrary::matcher_library);
        matcher_library.validate_pattern_references(&rule.pattern)?;
        if let Some(architecture) = &schema.assembly_arch {
            matcher_library.resolve_assembly(architecture)?;
            matcher_library.check_arguments(&rule, architecture)?;
        }
        let expressions = CompiledExpressionPlan::compile(&rule, &matcher_library)?;
        Ok(CompiledPattern {
            owner: self.id(),
            limits: self.inner.limits,
            source: SourceSpan::range(&source, source_start, source_end),
            source_sha256: Sha256Digest::of(&source.bytes()[source_start..source_end]),
            schema: schema.clone(),
            rule,
            library: matcher_library,
            expressions,
        })
    }

    pub fn pattern(&self, library: &BsedLibrary, name: &str) -> Result<CompiledPattern, BsedError> {
        self.owns(library.owner)?;
        library
            .patterns
            .get(name)
            .cloned()
            .ok_or_else(|| BsedError::UnknownPattern(name.to_owned()))
    }
}

impl BsedEngine {
    pub fn pattern_schema(
        &self,
        parameters: Vec<PatternParameterSchema>,
        architecture: Option<&str>,
    ) -> Result<PatternSchema, BsedError> {
        self.pattern_schema_with_arch(parameters, architecture)
    }

    pub fn pattern_schema_for_arch(
        &self,
        parameters: Vec<PatternParameterSchema>,
        architecture: &str,
    ) -> Result<PatternSchema, BsedError> {
        self.pattern_schema(parameters, Some(architecture))
    }

    pub(super) fn pattern_schema_with_arch(
        &self,
        parameters: Vec<PatternParameterSchema>,
        architecture: Option<&str>,
    ) -> Result<PatternSchema, BsedError> {
        if let Some(architecture_name) = architecture {
            let architecture = crate::assembly::Architecture::parse(architecture_name)
                .map_err(|error| BsedError::SourceExpression(error.to_string()))?;
            for parameter in &parameters {
                if let PatternParameterType::Assembly(kind) = &parameter.kind {
                    crate::assembly::validate_kind(architecture, kind)
                        .map_err(|error| BsedError::SourceExpression(error.to_string()))?;
                }
            }
        }
        if parameters.len() as u64 > self.inner.limits.items {
            return Err(BsedError::ResourceLimit {
                name: "items",
                configured: self.inner.limits.items,
                required: parameters.len() as u64,
            });
        }
        ensure_unique(
            parameters.iter().map(|parameter| parameter.name.as_str()),
            "pattern parameter",
        )?;
        for parameter in &parameters {
            validate_identifier(&parameter.name, "pattern parameter")?;
            validate_text(
                &parameter.name,
                self.inner.limits.text_bytes,
                "pattern parameter",
                true,
            )?;
        }
        Ok(PatternSchema {
            owner: self.id(),
            parameters,
            assembly_arch: architecture.map(str::to_owned),
        })
    }
}

impl BsedEngine {
    pub fn compile_rule(
        &self,
        source: RuleSource,
        schema: &RuleSchema,
        target_schema: Option<&TargetSchema>,
        library: Option<&BsedLibrary>,
    ) -> Result<CompiledRule, BsedError> {
        self.owns(schema.owner)?;
        if let Some(target_schema) = target_schema {
            self.owns(target_schema.owner)?;
            validate_compile_environment(schema, &target_schema.definition)?;
        }
        if let Some(library) = library {
            self.owns(library.owner)?;
        }
        self.admit_source(&source)?;
        let text = source.text()?;
        let parsed = BsedSyntaxSession
            .parse_at_offset(
                text.as_bytes(),
                &source.path().to_string_lossy(),
                Sha256Digest::of(text.as_bytes()),
                0,
                BsedStartRule::Rule,
                BsedOuterFollow::EndOfInput,
                self.parse_budget(0),
            )
            .map_err(|error| session_error(*error))?;
        let ParsedBsed::Rule(parsed) = parsed else {
            return Err(source_error(
                "Bsed rule session returned a different start rule",
            ));
        };
        self.compile_parsed_rule(parsed, schema, target_schema, library)
    }

    /// Compile one identity-bound parsed rule without reparsing its source.
    pub fn compile_parsed_rule(
        &self,
        parsed: ParsedBsedRule,
        schema: &RuleSchema,
        target_schema: Option<&TargetSchema>,
        library: Option<&BsedLibrary>,
    ) -> Result<CompiledRule, BsedError> {
        self.owns(schema.owner)?;
        if let Some(target_schema) = target_schema {
            self.owns(target_schema.owner)?;
            validate_compile_environment(schema, &target_schema.definition)?;
        }
        if let Some(library) = library {
            self.owns(library.owner)?;
        }
        let (identity, mut rule) = parsed.into_parts();
        self.validate_parsed_identity(&identity)?;
        let (source_start, source_end) = identity.retained_range();
        let source = SourceText::new(
            identity.logical_path(),
            identity.retained_source().as_bytes().to_vec(),
        )?;
        if let Some(architecture) = &schema.assembly_arch {
            // An Int parameter is bound everywhere in the rule, so emission
            // atoms may use it as `$name`.
            let parameters = schema
                .parameters
                .iter()
                .filter(|parameter| matches!(parameter.kind, RuleBindingType::Int))
                .map(|parameter| (parameter.name.clone(), "int".to_owned()))
                .collect();
            crate::syntax::resolve_rule_assembly_with_parameters(
                &mut rule,
                architecture,
                &parameters,
            )
            .map_err(|error| {
                located_syntax_error_in_range(&source, error, source_start, source_end)
            })?;
        } else if crate::syntax::rule_has_assembly(&rule) {
            let atom = source.text()?[source_start..source_end]
                .split('`')
                .nth(1)
                .unwrap_or("<assembly atom>");
            return Err(located_assembly_error_in_range(
                &source,
                source_start,
                source_end,
                atom,
                None,
                None,
                None,
                "a compile-time architecture is required",
            ));
        }
        validate_rule_expressions(&rule, target_schema.is_some())?;
        let mut matcher_library =
            library.map_or_else(PatternLibrary::new, BsedLibrary::matcher_library);
        matcher_library.validate_pattern_references(&rule.pattern)?;
        if let Some(architecture) = &schema.assembly_arch {
            matcher_library.resolve_assembly(architecture)?;
            matcher_library.check_arguments(&rule, architecture)?;
        }
        let expressions = match &rule.body {
            RuleBody::Emission { .. } => CompiledRulePlan::Emission(
                CompiledExpressionPlan::compile(&rule, &matcher_library)?,
            ),
            RuleBody::Guarded { arms } => {
                let required = u64::try_from(arms.len()).unwrap_or(u64::MAX);
                if required > self.inner.limits.guarded_arms {
                    return Err(BsedError::ResourceLimit {
                        name: "guarded_arms",
                        configured: self.inner.limits.guarded_arms,
                        required,
                    });
                }
                let bool_bindings = schema
                    .parameters
                    .iter()
                    .filter_map(|parameter| {
                        matches!(parameter.kind, RuleBindingType::Bool)
                            .then_some(parameter.name.clone())
                    })
                    .collect();
                CompiledRulePlan::Guarded(CompiledGuardedExpressionPlan::compile(
                    &rule,
                    &matcher_library,
                    &bool_bindings,
                    target_schema.is_some(),
                )?)
            }
            RuleBody::Relocation {
                architecture,
                statements,
            } => CompiledRulePlan::Relocation {
                expressions: CompiledExpressionPlan::compile(&rule, &matcher_library)?,
                program: crate::relocation::RelocationEmissionProgram::compile(
                    *architecture,
                    statements,
                    crate::relocation::RelocationLimits::default(),
                )
                .map_err(|error| {
                    located_relocation_error(&source, source_start, source_end, error)
                })?,
            },
        };
        Ok(CompiledRule {
            owner: self.id(),
            limits: self.inner.limits,
            source: SourceSpan::range(&source, source_start, source_end),
            schema: schema.clone(),
            target_schema: target_schema.cloned(),
            rule,
            library: matcher_library,
            expressions,
        })
    }
}

impl BsedEngine {
    pub fn rule_schema(
        &self,
        format_extensions: Vec<String>,
        arch_extensions: Vec<String>,
        enums: Vec<TargetEnumSchema>,
        parameters: Vec<RuleParameterSchema>,
        architecture: Option<&str>,
    ) -> Result<RuleSchema, BsedError> {
        self.rule_schema_with_arch(
            format_extensions,
            arch_extensions,
            enums,
            parameters,
            architecture,
        )
    }

    pub fn rule_schema_for_arch(
        &self,
        format_extensions: Vec<String>,
        arch_extensions: Vec<String>,
        enums: Vec<TargetEnumSchema>,
        parameters: Vec<RuleParameterSchema>,
        architecture: &str,
    ) -> Result<RuleSchema, BsedError> {
        self.rule_schema(
            format_extensions,
            arch_extensions,
            enums,
            parameters,
            Some(architecture),
        )
    }

    pub(super) fn rule_schema_with_arch(
        &self,
        format_extensions: Vec<String>,
        arch_extensions: Vec<String>,
        enums: Vec<TargetEnumSchema>,
        parameters: Vec<RuleParameterSchema>,
        architecture: Option<&str>,
    ) -> Result<RuleSchema, BsedError> {
        if let Some(architecture) = architecture {
            crate::assembly::Architecture::parse(architecture)
                .map_err(|error| BsedError::SourceExpression(error.to_string()))?;
        }
        let item_count = format_extensions
            .len()
            .checked_add(arch_extensions.len())
            .and_then(|count| count.checked_add(enums.len()))
            .and_then(|count| count.checked_add(parameters.len()))
            .and_then(|count| {
                enums
                    .iter()
                    .try_fold(count, |count, item| count.checked_add(item.values.len()))
            })
            .ok_or(BsedError::ResourceLimit {
                name: "items",
                configured: self.inner.limits.items,
                required: u64::MAX,
            })?;
        if item_count as u64 > self.inner.limits.items {
            return Err(BsedError::ResourceLimit {
                name: "items",
                configured: self.inner.limits.items,
                required: item_count as u64,
            });
        }
        ensure_unique(
            format_extensions.iter().map(String::as_str),
            "format extension",
        )?;
        ensure_unique(
            arch_extensions.iter().map(String::as_str),
            "architecture extension",
        )?;
        ensure_unique(enums.iter().map(|item| item.name.as_str()), "target enum")?;
        ensure_unique(
            parameters.iter().map(|item| item.name.as_str()),
            "rule parameter",
        )?;
        for extension in &format_extensions {
            validate_qualified_name(extension, "format extension")?;
            validate_text(
                extension,
                self.inner.limits.text_bytes,
                "format extension",
                true,
            )?;
            if CORE_FORMATS.contains(&extension.as_str()) {
                return Err(source_error("format extension duplicates a core format"));
            }
        }
        for extension in &arch_extensions {
            validate_qualified_name(extension, "architecture extension")?;
            validate_text(
                extension,
                self.inner.limits.text_bytes,
                "architecture extension",
                true,
            )?;
            if CORE_ARCHES.contains(&extension.as_str()) {
                return Err(source_error(
                    "architecture extension duplicates a core architecture",
                ));
            }
        }
        for item in &enums {
            item.validate(self.inner.limits.text_bytes)?;
        }
        for parameter in &parameters {
            validate_identifier(&parameter.name, "rule parameter")?;
            validate_text(
                &parameter.name,
                self.inner.limits.text_bytes,
                "rule parameter",
                true,
            )?;
            if let RuleBindingType::Enum(name) = &parameter.kind
                && !enums.iter().any(|item| &item.name == name)
            {
                return Err(source_error(format!(
                    "rule parameter `{}` names unknown enum `{name}`",
                    parameter.name
                )));
            }
        }
        Ok(RuleSchema {
            owner: self.id(),
            format_extensions,
            arch_extensions,
            enums,
            parameters,
            assembly_arch: architecture.map(str::to_owned),
        })
    }
}

pub(super) fn validate_compile_environment(
    rule: &RuleSchema,
    target: &TargetSchemaDefinition,
) -> Result<(), BsedError> {
    let rule_formats = rule
        .format_extensions
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let rule_arches = rule
        .arch_extensions
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let target_formats = target
        .format_extensions
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let target_arches = target
        .arch_extensions
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    if rule_formats
        .iter()
        .any(|name| target_arches.contains(*name))
        || rule_arches
            .iter()
            .any(|name| target_formats.contains(*name))
    {
        return Err(source_error(
            "a compile-environment qualified name has conflicting Format and Arch kinds",
        ));
    }
    let target_enums = target
        .enums
        .iter()
        .map(|item| (item.name.as_str(), item))
        .collect::<BTreeMap<_, _>>();
    for declaration in &rule.enums {
        if rule_formats.contains(declaration.name.as_str())
            || rule_arches.contains(declaration.name.as_str())
            || target_formats.contains(declaration.name.as_str())
            || target_arches.contains(declaration.name.as_str())
        {
            return Err(source_error(
                "a compile-environment qualified name has conflicting enum and scalar kinds",
            ));
        }
        if let Some(target_declaration) = target_enums.get(declaration.name.as_str())
            && target_declaration.values != declaration.values
        {
            return Err(source_error(
                "duplicate compile-environment enum declarations have unequal values",
            ));
        }
    }
    for declaration in &target.enums {
        if rule_formats.contains(declaration.name.as_str())
            || rule_arches.contains(declaration.name.as_str())
        {
            return Err(source_error(
                "a compile-environment qualified name has conflicting enum and scalar kinds",
            ));
        }
    }
    Ok(())
}

pub(super) fn qualify_library(library: &mut Library, namespace: Option<&str>) {
    let Some(namespace) = namespace else {
        return;
    };
    for declaration in &mut library.patterns {
        declaration.name = format!("{namespace}.{}", declaration.name);
        qualify_pattern_references(&mut declaration.pattern, namespace);
    }
}
pub(super) fn qualify_pattern_references(pattern: &mut crate::syntax::Pattern, namespace: &str) {
    for sequence in &mut pattern.alternatives {
        for term in sequence {
            match &mut term.atom {
                crate::syntax::Atom::Named(reference) => {
                    reference.name = format!("{namespace}.{}", reference.name);
                }
                crate::syntax::Atom::Group(pattern)
                | crate::syntax::Atom::Assertion { pattern, .. } => {
                    qualify_pattern_references(pattern, namespace);
                }
                _ => {}
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatternParameterSchema {
    pub name: String,
    pub kind: PatternParameterType,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatternSchema {
    pub(super) owner: u64,
    pub(super) parameters: Vec<PatternParameterSchema>,
    pub(super) assembly_arch: Option<String>,
}
impl PatternSchema {
    #[must_use]
    pub fn parameters(&self) -> &[PatternParameterSchema] {
        &self.parameters
    }

    #[must_use]
    pub fn assembly_arch(&self) -> Option<&str> {
        self.assembly_arch.as_deref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleParameterSchema {
    pub name: String,
    pub kind: RuleBindingType,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleSchema {
    pub(super) owner: u64,
    pub(super) format_extensions: Vec<String>,
    pub(super) arch_extensions: Vec<String>,
    pub(super) enums: Vec<TargetEnumSchema>,
    pub(super) parameters: Vec<RuleParameterSchema>,
    pub(super) assembly_arch: Option<String>,
}
impl RuleSchema {
    #[must_use]
    pub fn parameters(&self) -> &[RuleParameterSchema] {
        &self.parameters
    }

    #[must_use]
    pub fn assembly_arch(&self) -> Option<&str> {
        self.assembly_arch.as_deref()
    }

    #[must_use]
    pub fn format_extensions(&self) -> &[String] {
        &self.format_extensions
    }

    #[must_use]
    pub fn arch_extensions(&self) -> &[String] {
        &self.arch_extensions
    }

    #[must_use]
    pub fn enums(&self) -> &[TargetEnumSchema] {
        &self.enums
    }
}

#[derive(Clone, Debug)]
pub struct BsedLibrary {
    pub(super) owner: u64,
    pub(super) sources: Vec<SourceText>,
    pub(super) patterns: BTreeMap<String, CompiledPattern>,
}
impl BsedLibrary {
    #[must_use]
    pub fn sources(&self) -> &[SourceText] {
        &self.sources
    }

    #[must_use]
    pub fn pattern_names(&self) -> Vec<&str> {
        self.patterns.keys().map(String::as_str).collect()
    }

    pub(super) fn matcher_library(&self) -> PatternLibrary {
        self.patterns
            .values()
            .next()
            .map_or_else(PatternLibrary::new, |pattern| pattern.library.clone())
    }
}

#[derive(Clone, Debug)]
pub struct CompiledPattern {
    pub(super) owner: u64,
    pub(super) limits: BsedLimits,
    pub(super) source: SourceSpan,
    pub(super) source_sha256: Sha256Digest,
    pub(super) schema: PatternSchema,
    pub(super) rule: Rule,
    pub(super) library: PatternLibrary,
    pub(super) expressions: CompiledExpressionPlan,
}
fn portable_wasm_pattern(pattern: &Pattern) -> bool {
    use crate::syntax::Atom;
    pattern
        .alternatives
        .iter()
        .flatten()
        .all(|term| match &term.atom {
            Atom::Assembly { program, .. } => program
                .as_ref()
                .is_some_and(|p| p.wasm_address_width_independent()),
            Atom::Group(nested)
            | Atom::Assertion {
                pattern: nested, ..
            } => portable_wasm_pattern(nested),
            Atom::Named(_) => false,
            _ => true,
        })
}
impl CompiledPattern {
    /// All instruction atoms use identical Wasm32 and Wasm64 immediate codecs.
    pub fn wasm_address_width_independent(&self) -> bool {
        portable_wasm_pattern(self.ast())
    }

    #[must_use]
    pub const fn source(&self) -> &SourceSpan {
        &self.source
    }

    /// Digest of the exact source range compiled into this pattern.
    #[must_use]
    pub const fn source_sha256(&self) -> Sha256Digest {
        self.source_sha256
    }

    #[must_use]
    pub const fn schema(&self) -> &PatternSchema {
        &self.schema
    }

    /// Return the parsed pattern AST owned by this compiled artifact.
    #[must_use]
    pub const fn ast(&self) -> &Pattern {
        &self.rule.pattern
    }

    /// Return the number of distinct expressions parsed into this artifact.
    #[must_use]
    pub fn expression_count(&self) -> usize {
        self.expressions.len()
    }
}

#[derive(Clone, Debug)]
pub struct CompiledRule {
    pub(super) owner: u64,
    pub(super) limits: BsedLimits,
    pub(super) source: SourceSpan,
    pub(super) schema: RuleSchema,
    pub(super) target_schema: Option<TargetSchema>,
    pub(super) rule: Rule,
    pub(super) library: PatternLibrary,
    pub(super) expressions: CompiledRulePlan,
}
#[derive(Clone, Debug)]
pub(super) enum CompiledRulePlan {
    Emission(CompiledExpressionPlan),
    Guarded(CompiledGuardedExpressionPlan),
    Relocation {
        expressions: CompiledExpressionPlan,
        program: crate::relocation::RelocationEmissionProgram,
    },
}
impl CompiledRule {
    /// Both matching and emission are independent of the Wasm address width.
    pub fn wasm_address_width_independent(&self) -> bool {
        let portable = |items: &[crate::syntax::Emission]| {
            items.iter().all(|item| match item {
                crate::syntax::Emission::Assembly { program, .. } => program
                    .as_ref()
                    .is_some_and(|p| p.wasm_address_width_independent()),
                _ => true,
            })
        };
        portable_wasm_pattern(&self.rule.pattern)
            && match &self.rule.body {
                RuleBody::Emission { emission } => portable(emission),
                RuleBody::Guarded { arms } => arms.iter().all(|arm| portable(&arm.emission)),
                RuleBody::Relocation { .. } => false,
            }
    }

    #[must_use]
    pub const fn source(&self) -> &SourceSpan {
        &self.source
    }

    #[must_use]
    pub const fn schema(&self) -> &RuleSchema {
        &self.schema
    }

    #[must_use]
    pub const fn target_schema(&self) -> Option<&TargetSchema> {
        self.target_schema.as_ref()
    }

    /// Return the parsed rule AST owned by this compiled artifact.
    #[must_use]
    pub const fn ast(&self) -> &Rule {
        &self.rule
    }

    /// Return the number of distinct expressions parsed into this artifact.
    #[must_use]
    pub fn expression_count(&self) -> usize {
        match &self.expressions {
            CompiledRulePlan::Emission(expressions)
            | CompiledRulePlan::Relocation { expressions, .. } => expressions.len(),
            CompiledRulePlan::Guarded(expressions) => expressions.expression_count(),
        }
    }

    /// Return the precompiled relocation program retained by a relocation rule.
    #[must_use]
    pub fn relocation_program(&self) -> Option<&crate::relocation::RelocationEmissionProgram> {
        match &self.expressions {
            CompiledRulePlan::Relocation { program, .. } => Some(program),
            _ => None,
        }
    }
}
