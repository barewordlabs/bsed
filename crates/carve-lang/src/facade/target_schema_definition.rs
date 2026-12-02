//! Target schema definition.

use super::{
    AdmissionCharge, AdmissionUsage, BTreeMap, BTreeSet, CORE_ARCHES, CORE_FORMATS, CarveError,
    CarveLimits, HostType, HostValue, ensure_unique, host_value_has_exact_type, source_error,
    validate_fact_result, validate_host_value, validate_identifier, validate_qualified_name,
    validate_text,
};

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub struct TargetEnumSchema {
    pub name: String,
    pub values: Vec<String>,
}
impl TargetEnumSchema {
    pub(super) fn validate(&self, text_bytes: u64) -> Result<(), CarveError> {
        validate_qualified_name(&self.name, "target enum name")?;
        validate_text(&self.name, text_bytes, "target enum name", true)?;
        if self.values.is_empty() {
            return Err(source_error("target enum values must be nonempty"));
        }
        ensure_unique(self.values.iter().map(String::as_str), "target enum value")?;
        for value in &self.values {
            validate_qualified_name(value, "target enum value")?;
            validate_text(value, text_bytes, "target enum value", true)?;
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub struct TargetArgumentSchema {
    pub name: String,
    pub kind: HostType,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub enum TargetMemberSchema {
    Property {
        name: String,
        result: HostType,
    },
    Locator {
        name: String,
        arguments: Vec<TargetArgumentSchema>,
        result: HostType,
    },
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub struct TargetStructuralSchema {
    pub name: String,
    pub members: Vec<TargetMemberSchema>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub struct TargetSchemaDefinition {
    #[serde(default)]
    pub format_extensions: Vec<String>,
    #[serde(default)]
    pub arch_extensions: Vec<String>,
    #[serde(default)]
    pub enums: Vec<TargetEnumSchema>,
    pub structural: Vec<TargetStructuralSchema>,
    pub root: String,
}
impl TargetSchemaDefinition {
    pub(super) fn validate(&self, limits: CarveLimits) -> Result<(), CarveError> {
        let mut item_charge = 0_u64;
        let mut charge = |amount: usize| -> Result<(), CarveError> {
            if amount as u64 > limits.items {
                return Err(CarveError::ResourceLimit {
                    name: "items",
                    configured: limits.items,
                    required: amount as u64,
                });
            }
            item_charge =
                item_charge
                    .checked_add(amount as u64)
                    .ok_or(CarveError::ResourceLimit {
                        name: "items",
                        configured: limits.items,
                        required: u64::MAX,
                    })?;
            if item_charge > limits.items {
                return Err(CarveError::ResourceLimit {
                    name: "items",
                    configured: limits.items,
                    required: item_charge,
                });
            }
            Ok(())
        };
        charge(self.format_extensions.len())?;
        charge(self.arch_extensions.len())?;
        charge(self.enums.len())?;
        charge(self.structural.len())?;
        ensure_unique(
            self.format_extensions.iter().map(String::as_str),
            "format extension",
        )?;
        ensure_unique(
            self.arch_extensions.iter().map(String::as_str),
            "architecture extension",
        )?;
        ensure_unique(
            self.enums.iter().map(|item| item.name.as_str()),
            "target enum",
        )?;
        for extension in &self.format_extensions {
            validate_qualified_name(extension, "format extension")?;
            validate_text(extension, limits.text_bytes, "format extension", true)?;
            if CORE_FORMATS.contains(&extension.as_str()) {
                return Err(source_error("format extension duplicates a core format"));
            }
        }
        for extension in &self.arch_extensions {
            validate_qualified_name(extension, "architecture extension")?;
            validate_text(extension, limits.text_bytes, "architecture extension", true)?;
            if CORE_ARCHES.contains(&extension.as_str()) {
                return Err(source_error(
                    "architecture extension duplicates a core architecture",
                ));
            }
        }
        for item in &self.enums {
            charge(item.values.len())?;
            item.validate(limits.text_bytes)?;
        }
        if self.structural.is_empty() {
            return Err(source_error("target structural schema must be nonempty"));
        }
        ensure_unique(
            self.structural.iter().map(|item| item.name.as_str()),
            "structural type",
        )?;
        let enum_names = self
            .enums
            .iter()
            .map(|item| item.name.as_str())
            .collect::<BTreeSet<_>>();
        let structural_names = self
            .structural
            .iter()
            .map(|item| item.name.as_str())
            .collect::<BTreeSet<_>>();
        if enum_names
            .iter()
            .any(|name| structural_names.contains(name))
        {
            return Err(source_error(
                "enum and structural type names must be unique across the target schema",
            ));
        }
        validate_qualified_name(&self.root, "target schema root")?;
        validate_text(&self.root, limits.text_bytes, "target schema root", true)?;
        if !self.structural.iter().any(|item| item.name == self.root) {
            return Err(source_error("target schema root is not a structural type"));
        }
        for structural in &self.structural {
            validate_qualified_name(&structural.name, "structural type")?;
            validate_text(&structural.name, limits.text_bytes, "structural type", true)?;
            charge(structural.members.len())?;
            let mut properties = BTreeSet::new();
            let mut locators = BTreeSet::new();
            for member in &structural.members {
                match member {
                    TargetMemberSchema::Property { name, result } => {
                        validate_identifier(name, "property name")?;
                        validate_text(name, limits.text_bytes, "property name", true)?;
                        if !properties.insert(name) {
                            return Err(source_error("duplicate target property"));
                        }
                        validate_host_type_reference(result, &enum_names, &structural_names)?;
                        if matches!(result, HostType::Structural(_) | HostType::List(_)) {
                            return Err(source_error(
                                "target property result must be a closed scalar host type",
                            ));
                        }
                    }
                    TargetMemberSchema::Locator {
                        name,
                        arguments,
                        result,
                    } => {
                        validate_identifier(name, "locator name")?;
                        validate_text(name, limits.text_bytes, "locator name", true)?;
                        charge(arguments.len())?;
                        ensure_unique(
                            arguments.iter().map(|item| item.name.as_str()),
                            "locator argument",
                        )?;
                        let mut signature = BTreeMap::new();
                        for argument in arguments {
                            validate_identifier(&argument.name, "locator argument")?;
                            validate_text(
                                &argument.name,
                                limits.text_bytes,
                                "locator argument",
                                true,
                            )?;
                            validate_host_type_reference(
                                &argument.kind,
                                &enum_names,
                                &structural_names,
                            )?;
                            if matches!(argument.kind, HostType::Structural(_) | HostType::List(_))
                            {
                                return Err(source_error(
                                    "locator argument must be a closed scalar host type",
                                ));
                            }
                            signature.insert(argument.name.clone(), argument.kind.clone());
                        }
                        validate_host_type_reference(result, &enum_names, &structural_names)?;
                        if !matches!(result, HostType::Structural(_)) {
                            return Err(source_error(
                                "locator result must be a declared structural type",
                            ));
                        }
                        if !locators.insert((name.clone(), signature)) {
                            return Err(source_error("duplicate target locator overload"));
                        }
                    }
                }
            }
        }
        let definitions = self
            .structural
            .iter()
            .map(|item| (item.name.as_str(), item))
            .collect::<BTreeMap<_, _>>();
        let mut reachable_structural = BTreeSet::from([self.root.as_str()]);
        let mut reachable_enums = BTreeSet::new();
        let mut pending = vec![self.root.as_str()];
        while let Some(name) = pending.pop() {
            let structural = definitions
                .get(name)
                .ok_or_else(|| source_error("reachable structural type is absent"))?;
            for member in &structural.members {
                let mut types = Vec::new();
                match member {
                    TargetMemberSchema::Property { result, .. } => types.push(result),
                    TargetMemberSchema::Locator {
                        arguments, result, ..
                    } => {
                        types.extend(arguments.iter().map(|argument| &argument.kind));
                        types.push(result);
                    }
                }
                for kind in types {
                    collect_referenced_types(
                        kind,
                        &mut reachable_structural,
                        &mut reachable_enums,
                        &mut pending,
                    );
                }
            }
        }
        if reachable_structural.len() != structural_names.len()
            || reachable_enums.len() != enum_names.len()
        {
            return Err(source_error(
                "target schema contains an unreachable enum or structural declaration",
            ));
        }
        Ok(())
    }
}

pub(super) fn validate_host_type_reference<'a>(
    kind: &HostType,
    enums: &BTreeSet<&'a str>,
    structural: &BTreeSet<&'a str>,
) -> Result<(), CarveError> {
    match kind {
        HostType::Variant { .. } | HostType::TypeParameter(_) => {
            return Err(source_error(
                "owned variants are not target fact references",
            ));
        }
        HostType::Enum(name) => {
            validate_qualified_name(name, "enum host type")?;
            if !enums.contains(name.as_str()) {
                return Err(source_error("host type names an unknown enum"));
            }
        }
        HostType::Structural(name) => {
            validate_qualified_name(name, "structural host type")?;
            if !structural.contains(name.as_str()) {
                return Err(source_error("host type names an unknown structural type"));
            }
        }
        HostType::List(element) => {
            if matches!(element.as_ref(), HostType::List(_)) {
                return Err(source_error("a List element type cannot itself be List"));
            }
            validate_host_type_reference(element, enums, structural)?;
        }
        _ => {}
    }
    Ok(())
}
pub(super) fn collect_referenced_types<'a>(
    kind: &'a HostType,
    structural: &mut BTreeSet<&'a str>,
    enums: &mut BTreeSet<&'a str>,
    pending: &mut Vec<&'a str>,
) {
    match kind {
        HostType::Enum(name) => {
            enums.insert(name);
        }
        HostType::Structural(name) => {
            if structural.insert(name) {
                pending.push(name);
            }
        }
        HostType::List(element) => {
            collect_referenced_types(element, structural, enums, pending);
        }
        _ => {}
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetSchema {
    pub(super) owner: u64,
    pub(super) identity: u64,
    pub(super) definition: TargetSchemaDefinition,
}
impl TargetSchema {
    #[must_use]
    pub const fn definition(&self) -> &TargetSchemaDefinition {
        &self.definition
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub enum TargetFactResult {
    Value(HostValue),
    Unavailable { reason: String },
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub struct TargetPropertyFact {
    pub member: String,
    pub result: TargetFactResult,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub struct TargetLocatorFact {
    pub member: String,
    pub arguments: Vec<HostValue>,
    pub result: TargetFactResult,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub struct TargetFactNode {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub properties: Vec<TargetPropertyFact>,
    #[serde(default)]
    pub locators: Vec<TargetLocatorFact>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Deserialize)]
pub struct TargetFactsDefinition {
    pub root: String,
    pub nodes: Vec<TargetFactNode>,
}
impl TargetFactsDefinition {
    pub(super) fn validate(
        &self,
        schema: &TargetSchemaDefinition,
        limits: CarveLimits,
    ) -> Result<AdmissionUsage, CarveError> {
        if self.nodes.is_empty() {
            return Err(source_error("target fact nodes must be nonempty"));
        }
        let mut admission = AdmissionCharge::new(limits);
        admission.items(self.nodes.len())?;
        ensure_unique(
            self.nodes.iter().map(|node| node.id.as_str()),
            "target fact node id",
        )?;
        validate_text(&self.root, limits.text_bytes, "target facts root id", true)?;
        let root = self
            .nodes
            .iter()
            .find(|node| node.id == self.root)
            .ok_or_else(|| source_error("target facts root node is absent"))?;
        if root.kind != schema.root {
            return Err(source_error(
                "target facts root type does not match the schema",
            ));
        }
        let types = schema
            .structural
            .iter()
            .map(|value| (value.name.as_str(), value))
            .collect::<BTreeMap<_, _>>();
        let node_types = self
            .nodes
            .iter()
            .map(|node| (node.id.as_str(), node.kind.as_str()))
            .collect::<BTreeMap<_, _>>();
        let mut edges = BTreeMap::<String, BTreeSet<String>>::new();
        for node in &self.nodes {
            validate_text(&node.id, limits.text_bytes, "target fact node id", true)?;
            validate_qualified_name(&node.kind, "target fact node type")?;
            validate_text(&node.kind, limits.text_bytes, "target fact node type", true)?;
            let structural = types
                .get(node.kind.as_str())
                .ok_or_else(|| source_error("target fact node has an unknown structural type"))?;
            let properties = structural
                .members
                .iter()
                .filter_map(|member| match member {
                    TargetMemberSchema::Property { name, result } => Some((name, result)),
                    TargetMemberSchema::Locator { .. } => None,
                })
                .collect::<Vec<_>>();
            admission.items(node.properties.len())?;
            if node.properties.len() != properties.len() {
                return Err(source_error(
                    "target fact node does not contain exactly the declared properties",
                ));
            }
            for (fact, (name, expected)) in node.properties.iter().zip(properties) {
                if &fact.member != name {
                    return Err(source_error(
                        "target property facts are not in exact schema declaration order",
                    ));
                }
                validate_text(
                    &fact.member,
                    limits.text_bytes,
                    "target property fact member",
                    true,
                )?;
                validate_fact_result(
                    &fact.result,
                    expected,
                    schema,
                    &node_types,
                    &mut admission,
                    edges.entry(node.id.clone()).or_default(),
                )?;
            }
            admission.items(node.locators.len())?;
            let mut invocation_keys = BTreeSet::new();
            for fact in &node.locators {
                validate_text(
                    &fact.member,
                    limits.text_bytes,
                    "target locator fact member",
                    true,
                )?;
                admission.items(fact.arguments.len())?;
                let candidates = structural
                    .members
                    .iter()
                    .filter_map(|member| match member {
                        TargetMemberSchema::Locator {
                            name,
                            arguments,
                            result,
                        } if name == &fact.member
                            && arguments.len() == fact.arguments.len()
                            && arguments.iter().zip(&fact.arguments).all(
                                |(expected, actual)| {
                                    host_value_has_exact_type(&expected.kind, actual)
                                },
                            ) =>
                        {
                            Some((arguments, result))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                let [(arguments, result)] = candidates.as_slice() else {
                    return Err(source_error(
                        "target locator fact does not resolve to exactly one overload",
                    ));
                };
                for (actual, expected) in fact.arguments.iter().zip(arguments.iter()) {
                    let mut ignored_edges = BTreeSet::new();
                    validate_host_value(
                        actual,
                        &expected.kind,
                        schema,
                        &node_types,
                        &mut admission,
                        &mut ignored_edges,
                    )?;
                }
                if !invocation_keys.insert((fact.member.clone(), fact.arguments.clone())) {
                    return Err(source_error("duplicate target locator invocation fact"));
                }
                validate_fact_result(
                    &fact.result,
                    result,
                    schema,
                    &node_types,
                    &mut admission,
                    edges.entry(node.id.clone()).or_default(),
                )?;
            }
        }
        let mut reachable = BTreeSet::new();
        let mut active = BTreeSet::new();
        visit_fact_graph(
            &self.root,
            &edges,
            1,
            limits.value_depth,
            &mut active,
            &mut reachable,
        )?;
        if reachable.len() != self.nodes.len() {
            return Err(source_error(
                "target facts contain a node unreachable from the root",
            ));
        }
        Ok(AdmissionUsage {
            items: admission.items,
            input_bytes: admission.input_bytes,
        })
    }
}

pub(super) fn visit_fact_graph(
    node: &str,
    edges: &BTreeMap<String, BTreeSet<String>>,
    depth: u64,
    limit: u64,
    active: &mut BTreeSet<String>,
    reachable: &mut BTreeSet<String>,
) -> Result<(), CarveError> {
    if depth > limit {
        return Err(CarveError::ResourceLimit {
            name: "value_depth",
            configured: limit,
            required: depth,
        });
    }
    if !active.insert(node.to_owned()) {
        return Err(source_error(
            "target fact node-reference graph contains a cycle",
        ));
    }
    reachable.insert(node.to_owned());
    if let Some(children) = edges.get(node) {
        for child in children {
            visit_fact_graph(child, edges, depth + 1, limit, active, reachable)?;
        }
    }
    active.remove(node);
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TargetFacts {
    pub(super) owner: u64,
    pub(super) schema: TargetSchema,
    pub(super) definition: TargetFactsDefinition,
    pub(super) admitted_items: u64,
    pub(super) admitted_input_bytes: u64,
}
impl TargetFacts {
    #[must_use]
    pub const fn definition(&self) -> &TargetFactsDefinition {
        &self.definition
    }

    #[must_use]
    pub const fn schema(&self) -> &TargetSchema {
        &self.schema
    }
}
