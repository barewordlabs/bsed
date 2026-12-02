//! The assembly dialect is a property of the query. Input metadata is a tie-breaker.
use std::cell::OnceCell;

use anyhow::{Context, Result, bail, ensure};
use bsed_lang::{SourceText, assembly_architectures};

pub(crate) mod header;

pub struct InputArchitecture<'a> {
    bytes: &'a [u8],
    range: std::ops::Range<u64>,
    names: OnceCell<Vec<String>>,
}

impl<'a> InputArchitecture<'a> {
    pub fn new(bytes: &'a [u8], range: std::ops::Range<u64>) -> Self {
        Self {
            bytes,
            range,
            names: OnceCell::new(),
        }
    }

    fn names(&self) -> &[String] {
        self.names.get_or_init(|| {
            let size = self.bytes.len() as u64;
            header::probe(&mut std::io::Cursor::new(self.bytes), Some(size), true)
                .unwrap_or_default()
                .names(self.range.clone())
        })
    }
}

fn select_index<T>(options: &[(&str, T)], hints: &[String]) -> Result<usize> {
    let resolved_hints: Vec<&str> = hints
        .iter()
        .map(|hint| {
            bsed_lang::active_backend()
                .and_then(|backend| backend.parse_architecture(hint))
                .map_or(hint.as_str(), |info| info.key)
        })
        .collect();
    let mut matching = options
        .iter()
        .enumerate()
        .filter(|(_, (arch, _))| resolved_hints.contains(arch));
    if let Some((index, (first, _))) = matching.next()
        && matching.all(|(_, (arch, _))| dialect(arch) == dialect(first))
    {
        return Ok(index);
    }
    if hints.is_empty()
        && let Some(index) = default_x86_mode(options)
    {
        return Ok(index);
    }
    let possible = names(options);
    let identified = if hints.is_empty() {
        "no usable architecture header".to_owned()
    } else {
        hints.join(", ")
    };
    bail!(
        "ambiguous assembly ({possible}); input: {identified}. Select the instruction set with --arch ARCH"
    )
}

pub enum Programs<T> {
    One(T),
    Ambiguous(Vec<(&'static str, T)>),
}

impl<T> Programs<T> {
    /// Compile the query, trying container header hints first when `--arch` is omitted
    /// so recognized ELF/Mach-O/PE/Wasm inputs avoid probing all other ISA codecs.
    pub fn compile_with_hints(
        explicit: Option<&str>,
        syntax_only: bool,
        preferred_hints: &[String],
        keep_ambiguous: bool,
        equivalent_wasm: impl Fn(&T, &T) -> bool,
        mut compile: impl FnMut(&str) -> Result<T>,
    ) -> Result<Self> {
        let supported = assembly_architectures();
        if supported.is_empty() {
            bail!(
                "no assembly backend is registered in this build.\n\
                 hint: install prebuilt bsed (https://github.com/barewordlabs/bsed) or compile with the default `builtin-isa` feature"
            );
        }
        if let Some(arch) = explicit {
            if bsed_lang::active_backend().is_some_and(|b| b.parse_architecture(arch).is_none()) {
                let extra = crate::diagnostic::unknown_arch_hint(arch, supported)
                    .map(|hint| format!("\n{hint}"))
                    .unwrap_or_default();
                bail!(
                    "unsupported architecture `{arch}` (available: {}){extra}",
                    supported.join(", ")
                );
            }
            return Ok(Self::One(
                compile(arch).with_context(|| format!("compile assembly for {arch}"))?,
            ));
        }

        let mut tried = Vec::new();
        let mut diagnostics = Vec::new();
        if !syntax_only && !preferred_hints.is_empty() {
            let mut hint_variants = Vec::new();
            for hint in preferred_hints {
                let resolved = bsed_lang::active_backend()
                    .and_then(|backend| backend.parse_architecture(hint))
                    .map_or(hint.as_str(), |info| info.key);
                let Some(&arch) = supported.iter().find(|&&candidate| candidate == resolved) else {
                    continue;
                };
                if tried.contains(&arch) {
                    continue;
                }
                tried.push(arch);
                match compile(arch) {
                    Ok(value) => hint_variants.push((arch, value)),
                    Err(error) => diagnostics.push(format!("{arch}: {}", error.root_cause())),
                }
            }
            if let Some(&(first, _)) = hint_variants.first() {
                if !keep_ambiguous
                    && hint_variants
                        .iter()
                        .all(|(arch, _)| dialect(arch) == dialect(first))
                {
                    return Ok(Self::One(hint_variants.swap_remove(0).1));
                }
                return Ok(Self::Ambiguous(hint_variants));
            }
        }

        let mut variants = Vec::new();
        for &arch in supported {
            if tried.contains(&arch) {
                continue;
            }
            match compile(arch) {
                Ok(value) => variants.push((arch, value)),
                Err(error) if variants.is_empty() => {
                    diagnostics.push(format!("{arch}: {}", error.root_cause()))
                }
                Err(_) => {}
            }
        }
        let Some(&(first, _)) = variants.first() else {
            bail!("{}", format_no_arch_error(&diagnostics));
        };
        let portable_wasm = match variants.as_slice() {
            [("wasm32", small), ("wasm64", large)] => equivalent_wasm(small, large),
            _ => false,
        };
        if portable_wasm
            || variants
                .iter()
                .all(|(arch, _)| dialect(arch) == dialect(first))
        {
            return Ok(Self::One(variants.swap_remove(0).1));
        }
        if syntax_only && let Some(index) = default_x86_mode(&variants) {
            return Ok(Self::One(variants.swap_remove(index).1));
        }
        ensure!(
            !syntax_only,
            "ambiguous assembly from syntax alone ({}). Select the instruction set with --arch ARCH",
            names(&variants)
        );
        Ok(Self::Ambiguous(variants))
    }

    pub fn first(&self) -> &T {
        match self {
            Self::One(program) => program,
            Self::Ambiguous(options) => &options[0].1,
        }
    }

    pub fn select(&self, hints: &[String]) -> Result<&T> {
        match self {
            Self::One(program) => Ok(program),
            Self::Ambiguous(options) => Ok(&options[select_index(options, hints)?].1),
        }
    }

    pub fn into_selected(self, input: &InputArchitecture<'_>) -> Result<T> {
        match self {
            Self::One(program) => Ok(program),
            Self::Ambiguous(mut options) => {
                let index = select_index(&options, input.names())?;
                Ok(options.swap_remove(index).1)
            }
        }
    }
}

impl Programs<bsed_lang::CompiledPattern> {
    /// A shared Wasm encoding can use the preamble alone; an operand or a boundary
    /// decoder that depends on address width needs the declarations.
    pub fn needs_wasm_width(&self, boundaries: bool) -> bool {
        let Self::Ambiguous(variants) = self else {
            return false;
        };
        let mut widths = 0;
        for (arch, pattern) in variants {
            if matches!(*arch, "wasm32" | "wasm64") {
                if boundaries || !pattern.wasm_address_width_independent() {
                    return true;
                }
                widths += 1;
            }
        }
        widths == 1
    }
}

// Both ARM64 profiles use the same A64 instruction-template codec.
fn dialect(arch: &str) -> &str {
    if arch == "arm64e" { "arm64" } else { arch }
}

// Keep x86-64 as the default for source shared by the two x86 modes. A
// regular search with a container hint still selects its actual mode.
fn default_x86_mode<T>(options: &[(&str, T)]) -> Option<usize> {
    if !options
        .iter()
        .all(|(arch, _)| matches!(*arch, "x86" | "x86_64"))
    {
        return None;
    }
    options.iter().position(|(arch, _)| *arch == "x86_64")
}

const MAX_LISTED_ARCHS: usize = 8;

fn names<T>(options: &[(&str, T)]) -> String {
    if options.len() <= MAX_LISTED_ARCHS {
        return options
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>()
            .join(", ");
    }
    let shown = options[..MAX_LISTED_ARCHS]
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>()
        .join(", ");
    format!("{shown}, ... ({} total)", options.len())
}

fn format_no_arch_error(diagnostics: &[String]) -> String {
    if diagnostics.len() <= MAX_LISTED_ARCHS {
        return format!(
            "no supported architecture accepts this assembly:\n  {}",
            diagnostics.join("\n  ")
        );
    }
    let shown = diagnostics[..MAX_LISTED_ARCHS].join("\n  ");
    format!(
        "no supported architecture accepts this assembly ({} architectures checked; pass --arch ARCH for a specific diagnostic):\n  {}\n  ... ({} more)",
        diagnostics.len(),
        shown,
        diagnostics.len() - MAX_LISTED_ARCHS
    )
}

/// One unquoted instruction per line or semicolon. Keep semicolons inside ISA packet braces.
pub struct Sequence(Vec<String>);

#[derive(Default)]
pub struct Assembled {
    pub arch: Option<String>,
    pub bytes: Vec<u8>,
}

impl Programs<Assembled> {
    pub fn max_width(&self) -> u64 {
        match self {
            Self::One(a) => a.bytes.len() as u64,
            Self::Ambiguous(choices) => choices
                .iter()
                .map(|(_, a)| a.bytes.len() as u64)
                .max()
                .unwrap(),
        }
    }

    pub fn probe_offset(
        &self,
        input: &mut (impl std::io::Read + std::io::Seek),
        size: Option<u64>,
        boundaries: bool,
        selected_offset: Option<u64>,
    ) -> Result<header::Hints> {
        let Self::Ambiguous(choices) = self else {
            return Ok(header::Hints::Unknown);
        };
        let wasm = |name| {
            choices
                .iter()
                .find(|(arch, _)| *arch == name)
                .map(|(_, a)| &a.bytes)
        };
        let need_width = match (wasm("wasm32"), wasm("wasm64")) {
            (Some(a), Some(b)) => boundaries || a != b,
            (None, None) => false,
            _ => true,
        };
        Ok(header::probe_for_offset(
            input,
            size,
            need_width,
            selected_offset,
        )?)
    }

    pub fn at_offset(
        &self,
        hints: &header::Hints,
        offset: u64,
        remove: Option<u64>,
        size: u64,
    ) -> Result<&Assembled> {
        let choices = match self {
            Self::One(a) => return Ok(a),
            Self::Ambiguous(choices) => choices,
        };
        let member = if let header::Hints::Universal(slices) = hints {
            ensure!(
                slices.iter().all(|(r, _)| r.end <= size),
                "ambiguous assembly: universal member exceeds input size. Select the instruction set with --arch ARCH"
            );
            // At an exclusive end only a zero-width insertion can fit. Prefer
            // the following member when two slices meet at the same byte.
            Some(slices.iter().find(|(r, _)| r.contains(&offset))
                .or_else(|| slices.iter().find(|(r, _)| r.end == offset))
                .with_context(|| format!("ambiguous assembly: {offset:#x} is outside every universal slice. Select the instruction set with --arch ARCH"))?)
        } else {
            None
        };
        let names = member.map_or_else(
            || hints.names(offset..offset.saturating_add(1)),
            |(_, arch)| vec![(*arch).to_owned()],
        );
        let encoding = &choices[select_index(choices, &names)?].1;
        if let Some((member, arch)) = member {
            let width = remove.unwrap_or(encoding.bytes.len() as u64);
            ensure!(
                width <= member.end - offset,
                "ambiguous assembly: the edit at {offset:#x} extends past the {arch} slice ending at {:#x}. Select the instruction set with --arch ARCH",
                member.end
            );
        }
        Ok(encoding)
    }
}

impl Sequence {
    pub fn parse(text: &str) -> Result<Self> {
        let mut instructions = Vec::new();
        let mut instruction = String::new();
        let mut braces = 0usize;
        for line in text.lines() {
            let code = line.split_once("//").map_or(line, |(code, _)| code);
            for ch in code.chars().chain(std::iter::once('\n')) {
                match ch {
                    '`' | '\0' => bail!("--asm takes plain instructions without backticks or NUL"),
                    '{' => braces += 1,
                    '}' => {
                        braces = braces
                            .checked_sub(1)
                            .context("unmatched closing brace in assembly sequence")?
                    }
                    ';' | '\n' if braces == 0 => {
                        if !instruction.trim().is_empty() {
                            instructions.push(instruction.trim().to_owned());
                        }
                        instruction.clear();
                        continue;
                    }
                    _ => {}
                }
                instruction.push(ch);
            }
        }
        ensure!(braces == 0, "unclosed brace in assembly sequence");
        Ok(Self(instructions))
    }

    fn atoms(&self) -> String {
        self.0
            .iter()
            .map(|instruction| format!("`{instruction}`"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn formatted(&self) -> String {
        self.0.join("\n")
    }

    pub fn pattern(&self) -> Result<String> {
        ensure!(!self.0.is_empty(), "empty assembly search sequence");
        Ok(self.atoms())
    }

    pub fn emission(&self) -> String {
        if self.0.is_empty() {
            "<>".into()
        } else {
            self.atoms()
        }
    }

    pub fn bytes_with_hints(
        &self,
        explicit: Option<&str>,
        syntax_only: bool,
        require_arch: bool,
        preferred_hints: &[String],
        keep_ambiguous: bool,
    ) -> Result<Programs<Assembled>> {
        if self.0.is_empty() && explicit.is_none() && !require_arch {
            return Ok(Programs::One(Assembled::default()));
        }
        Programs::compile_with_hints(
            explicit,
            syntax_only,
            preferred_hints,
            keep_ambiguous,
            |a: &Assembled, b| !require_arch && a.bytes == b.bytes,
            |arch| {
                bsed_lang::assemble_instructions(arch, self.0.iter().map(String::as_str))
                    .map(|bytes| Assembled {
                        arch: Some(arch.to_owned()),
                        bytes,
                    })
                    .map_err(anyhow::Error::msg)
            },
        )
    }
}

pub fn pattern_source(source: SourceText) -> Result<SourceText> {
    let pattern = Sequence::parse(source.text()?)?.pattern()?;
    Ok(SourceText::new(source.path(), pattern.into_bytes())?)
}

fn rule_sequences(source: &SourceText) -> Result<(Sequence, Sequence)> {
    let text = source
        .text()?
        .lines()
        .map(|line| line.split_once("//").map_or(line, |(code, _)| code))
        .collect::<Vec<_>>()
        .join("\n");
    let (find, emit) = text
        .split_once("=>")
        .context("an --asm rule needs FIND => REPLACEMENT")?;
    ensure!(
        !emit.contains("=>"),
        "multiple => separators in one assembly stage"
    );
    Ok((Sequence::parse(find)?, Sequence::parse(emit)?))
}

pub fn script_rule(source: SourceText) -> Result<SourceText> {
    let (find, emit) = rule_sequences(&source)?;
    let text = format!("{}\n=>\n{}", find.pattern()?, emit.emission());
    Ok(SourceText::new(source.path(), text.into_bytes())?)
}

pub fn format_rule(source: SourceText) -> Result<SourceText> {
    let (find, emit) = rule_sequences(&source)?;
    let mut text = format!("{}\n=>\n", find.formatted());
    text.push_str(&emit.formatted());
    Ok(SourceText::new(source.path(), text.into_bytes())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_diagnostics_summarize_long_lists() {
        let short = [("x86", ()), ("arm64", ())];
        assert_eq!(names(&short), "x86, arm64");

        let long: Vec<(&str, ())> = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "a10"]
            .into_iter()
            .map(|n| (n, ()))
            .collect();
        assert_eq!(
            names(&long),
            "a1, a2, a3, a4, a5, a6, a7, a8, ... (10 total)"
        );

        let short_diag = vec!["x86: bad".to_owned(), "arm64: bad".to_owned()];
        assert_eq!(
            format_no_arch_error(&short_diag),
            "no supported architecture accepts this assembly:\n  x86: bad\n  arm64: bad"
        );

        let long_diag: Vec<String> = (1..=10).map(|i| format!("a{i}: bad")).collect();
        let summary = format_no_arch_error(&long_diag);
        assert!(summary.contains("10 architectures checked; pass --arch ARCH"));
        assert!(summary.contains("... (2 more)"));
        assert!(!summary.contains("a9: bad"));
    }

    #[cfg(feature = "builtin-isa")]
    #[test]
    fn compile_with_hints_short_circuits_on_matching_header_and_falls_back_on_mismatch() {
        bsed_isa::register();

        // Matching header hint compiles ONLY the hinted architecture.
        let mut tried = Vec::new();
        let selected = Programs::compile_with_hints(
            None,
            false,
            &["arm64".to_owned()],
            false,
            |_, _| false,
            |arch| {
                tried.push(arch.to_owned());
                Ok(arch.to_owned())
            },
        )
        .unwrap();
        assert_eq!(tried, vec!["arm64"]);
        assert!(matches!(selected, Programs::One(ref a) if a == "arm64"));

        // Non-matching header hint falls back without trying the failed hint twice.
        let mut fallback_tried = Vec::new();
        let fallback = Programs::compile_with_hints(
            None,
            false,
            &["x86_64".to_owned()],
            false,
            |_, _| false,
            |arch| {
                fallback_tried.push(arch.to_owned());
                if arch == "arm64" {
                    Ok(arch.to_owned())
                } else {
                    bail!("not {arch}")
                }
            },
        )
        .unwrap();
        assert_eq!(fallback_tried.first().map(String::as_str), Some("x86_64"));
        assert_eq!(
            fallback_tried
                .iter()
                .filter(|a| a.as_str() == "x86_64")
                .count(),
            1
        );
        assert!(matches!(fallback, Programs::One(ref a) if a == "arm64"));

        // Universal keep_ambiguous preserves Programs::Ambiguous for slice-bound checks.
        let mut universal_tried = Vec::new();
        let universal = Programs::compile_with_hints(
            None,
            false,
            &["arm64".to_owned()],
            true,
            |_, _| false,
            |arch| {
                universal_tried.push(arch.to_owned());
                Ok(arch.to_owned())
            },
        )
        .unwrap();
        assert_eq!(universal_tried, vec!["arm64"]);
        assert!(matches!(universal, Programs::Ambiguous(ref v) if v.len() == 1));
    }
}
