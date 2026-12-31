//! Pinpoint rustc-style assembly diagnostics, "did you mean" fuzzy suggestions,
//! AT&T-vs-Intel dialect detection, and cross-ISA register/mnemonic hints.
use std::{
    error::Error as StdError,
    fmt,
    io::{self, Write},
};

use crate::{
    color::Palette,
    diagnostic::{levenshtein, line_window, write_help, write_note},
};

/// Rich error for mistyped assembly in `bsed asm` and `--asm` workflows.
/// Rendered by [`crate::diagnostic::render_error`] with source snippets,
/// pinpoint token carets, "did you mean" suggestions, and ISA hints.
#[derive(Debug)]
pub struct AssemblyDiagnostic {
    pub source_name: String,
    pub source_text: String,
    pub arch: Option<String>,
    pub failing_insn: String,
    pub insn_offset: usize,
    pub raw_error: String,
    pub headline_override: Option<String>,
    pub extra_notes: Vec<String>,
    pub extra_lines: Vec<String>,
    pub extra_helps: Vec<String>,
}

impl AssemblyDiagnostic {
    pub fn for_arch(
        source_name: impl Into<String>,
        source_text: impl Into<String>,
        arch: impl Into<String>,
        failing_insn: impl Into<String>,
        insn_offset: usize,
        raw_error: impl Into<String>,
    ) -> Self {
        Self {
            source_name: source_name.into(),
            source_text: source_text.into(),
            arch: Some(arch.into()),
            failing_insn: failing_insn.into(),
            insn_offset,
            raw_error: raw_error.into(),
            headline_override: None,
            extra_notes: Vec::new(),
            extra_lines: Vec::new(),
            extra_helps: Vec::new(),
        }
    }

    pub fn render_with_context(
        &self,
        outer_context: &[String],
        p: Palette,
        out: &mut dyn Write,
    ) -> io::Result<()> {
        let analysis =
            analyze_assembly_error(&self.failing_insn, &self.raw_error, self.arch.as_deref());
        let headline_msg = self.headline_override.clone().unwrap_or_else(|| {
            if let Some(arch) = &self.arch {
                format!("compile assembly for {arch}: {}", analysis.clean_summary)
            } else {
                analysis.clean_summary.clone()
            }
        });
        let headline = if outer_context.is_empty() {
            headline_msg
        } else {
            format!("{}: {headline_msg}", outer_context.join(": "))
        };
        writeln!(
            out,
            "{}error{}: {}{}{}",
            p.bold_red(),
            p.reset(),
            p.bold(),
            headline,
            p.reset()
        )?;

        if !self.source_text.is_empty() {
            let abs_start = (self.insn_offset + analysis.token_start).min(self.source_text.len());
            let abs_end =
                (self.insn_offset + analysis.token_end).clamp(abs_start, self.source_text.len());
            let (line_no, col_start, col_end, line_text) =
                line_window(&self.source_text, abs_start, abs_end);
            let gutter_width = line_no.to_string().len().max(2);

            writeln!(
                out,
                "{:>width$}{}-->{} {}:{line_no}:{col_start}",
                "",
                p.cyan(),
                p.reset(),
                self.source_name,
                width = gutter_width
            )?;
            writeln!(
                out,
                "{:>width$} {}|{}",
                "",
                p.cyan(),
                p.reset(),
                width = gutter_width
            )?;
            writeln!(
                out,
                "{}{line_no:>width$}{} {}|{} {line_text}",
                p.cyan(),
                p.reset(),
                p.cyan(),
                p.reset(),
                width = gutter_width
            )?;

            let pad = " ".repeat(col_start.saturating_sub(1));
            let caret_len = col_end.saturating_sub(col_start).max(1);
            let carets = "^".repeat(caret_len);
            writeln!(
                out,
                "{:>width$} {}|{} {pad}{}{carets} {}{}",
                "",
                p.cyan(),
                p.reset(),
                p.bold_red(),
                analysis.caret_label,
                p.reset(),
                width = gutter_width
            )?;
            writeln!(
                out,
                "{:>width$} {}|{}",
                "",
                p.cyan(),
                p.reset(),
                width = gutter_width
            )?;
        }

        for note in &self.extra_notes {
            write_note(out, p, note)?;
        }
        for note in &analysis.notes {
            write_note(out, p, note)?;
        }
        for line in &self.extra_lines {
            writeln!(out, "  {line}")?;
        }
        for help in &analysis.helps {
            write_help(out, p, help)?;
        }
        for help in &self.extra_helps {
            if !analysis.helps.contains(help) {
                write_help(out, p, help)?;
            }
        }
        Ok(())
    }
}

impl fmt::Display for AssemblyDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(headline) = &self.headline_override {
            write!(f, "{headline}")
        } else if let Some(arch) = &self.arch {
            write!(f, "compile assembly for {arch}: {}", self.raw_error)
        } else {
            write!(f, "{}", self.raw_error)
        }
    }
}

impl StdError for AssemblyDiagnostic {}

/// Structured analysis of a single failing assembly instruction, shared by
/// [`AssemblyDiagnostic`] (`bsed asm` / multi-arch `--asm`) and
/// [`crate::diagnostic::SourceDiagnostic`] (inline `` `...` `` atoms).
pub struct AsmErrorAnalysis {
    pub clean_summary: String,
    pub token_start: usize,
    pub token_end: usize,
    pub caret_label: String,
    pub notes: Vec<String>,
    pub helps: Vec<String>,
}

/// Analyze a failing assembly instruction + backend error message to pinpoint
/// the offending token inside `insn` and produce "did you mean", dialect, and
/// cross-ISA notes & hints.
pub fn analyze_assembly_error(insn: &str, raw_error: &str, arch: Option<&str>) -> AsmErrorAnalysis {
    analyze_assembly_error_with_classes(insn, raw_error, arch, &[])
}

/// Same as [`analyze_assembly_error`], also considering structured operand class
/// names reported by `bsed-lang` (e.g. from `AssemblySyntaxError::classes`).
pub fn analyze_assembly_error_with_classes(
    insn: &str,
    raw_error: &str,
    arch: Option<&str>,
    known_classes: &[&str],
) -> AsmErrorAnalysis {
    let mut notes = Vec::new();
    let mut helps = Vec::new();
    let family = arch.map(arch_family);
    let clean_summary = clean_codec_message(raw_error);

    let (mnem_start, mnem_end) = first_token_span(insn);
    let mnem = &insn[mnem_start..mnem_end];
    let mnem_lower = mnem.to_ascii_lowercase();

    // 1. Check for AT&T syntax on x86/x86_64 (`%eax`, `$0x10`, `movl`, `movq`, `retq`).
    if family == Some("x86")
        && let Some((att_start, att_end, att_label, att_note, att_help)) =
            detect_x86_att_syntax(insn, &mnem_lower)
    {
        notes.push(att_note);
        helps.push(att_help);
        helps.push("run `bsed cheatsheet asm` for x86/x86_64 Intel syntax examples".to_owned());
        return AsmErrorAnalysis {
            clean_summary,
            token_start: att_start,
            token_end: att_end,
            caret_label: att_label,
            notes,
            helps,
        };
    }

    // 2. Check for ARM-style `#imm` on ISAs that do not prefix immediates with `#`.
    if matches!(family, Some("x86" | "riscv" | "mips" | "powerpc" | "ebpf"))
        && let Some(hash_pos) = insn.find('#')
    {
        let end = token_end_at(insn, hash_pos);
        let isa_label = match family {
            Some("x86") => "x86/x86_64 Intel syntax",
            Some("riscv") => "RISC-V assembly",
            Some("mips") => "MIPS assembly",
            Some("powerpc") => "PowerPC assembly",
            Some("ebpf") => "eBPF assembly",
            _ => "this ISA",
        };
        notes.push(format!(
            "{isa_label} writes immediates without a `#` prefix"
        ));
        let fixed = insn.replacen('#', "", 1);
        helps.push(format!("try `{fixed}`"));
        return AsmErrorAnalysis {
            clean_summary,
            token_start: hash_pos,
            token_end: end,
            caret_label: format!("unexpected `#` before immediate in {isa_label}"),
            notes,
            helps,
        };
    }

    // 3. Check for unknown operand class (`$r:gpr99`).
    if let Some((bad_class, mut class_suggestions)) = parse_unknown_class_error(raw_error) {
        if class_suggestions.is_empty() && !known_classes.is_empty() {
            let pool: Vec<String> = known_classes.iter().map(|s| (*s).to_owned()).collect();
            class_suggestions = rank_suggestions(&bad_class, &pool, None);
        } else if !known_classes.is_empty() {
            let mut pool = class_suggestions;
            for &c in known_classes {
                if !pool.iter().any(|p| p.eq_ignore_ascii_case(c)) {
                    pool.push(c.to_owned());
                }
            }
            class_suggestions = rank_suggestions(&bad_class, &pool, None);
        }
        let (ts, te) = find_subtoken(insn, &format!(":{bad_class}"))
            .map(|(s, e)| (s + 1, e))
            .or_else(|| find_subtoken(insn, &bad_class))
            .unwrap_or((0, insn.len()));
        if !class_suggestions.is_empty() {
            let top = &class_suggestions[0];
            let fixed = insn.replacen(&format!(":{bad_class}"), &format!(":{top}"), 1);
            helps.push(format_did_you_mean(&class_suggestions));
            if fixed != insn {
                helps.push(format!("try `{fixed}`"));
            }
        }
        helps.push(
            "omit `:class` to infer automatically (e.g. `$r`), or run `bsed cheatsheet asm`"
                .to_owned(),
        );
        let class_summary = match arch {
            Some(a) => format!("unknown `{a}` operand class `{bad_class}`"),
            None => format!("unknown operand class `{bad_class}`"),
        };
        return AsmErrorAnalysis {
            clean_summary: class_summary,
            token_start: ts,
            token_end: te,
            caret_label: format!("unknown operand class `{bad_class}`"),
            notes,
            helps,
        };
    }

    // 3b. Check for VLIW `{ ... }` instruction packets (e.g. Hexagon without `bsed-all-isas`)
    //     before cross-ISA register heuristics or single-token mnemonic fuzzy matching.
    if insn.trim_start().starts_with('{') && (insn.contains('\n') || insn.trim_end().ends_with('}'))
    {
        notes.push(
            "multiline `{ ... }` instruction packets belong to VLIW architectures such as Hexagon (install with `cargo install --git https://github.com/barewordlabs/bsed bsed-all-isas` for `bsed-all`)"
                .to_owned(),
        );
        helps.push("specify `--arch ARCH` for your target, or run `bsed asm --list`".to_owned());
        return AsmErrorAnalysis {
            clean_summary: "unsupported instruction packet".to_owned(),
            token_start: mnem_start,
            token_end: mnem_end,
            caret_label: match arch {
                Some(a) => format!("instruction packets are not valid for `{a}`"),
                None => "unsupported instruction packet".to_owned(),
            },
            notes,
            helps,
        };
    }

    // 4. Check for cross-ISA register or mnemonic mismatch (e.g. `mov eax, ebx` under `--arch arm32`).
    if let Some(fam) = family
        && let Some((tok_s, tok_e, tok, foreign_arch, foreign_desc)) =
            detect_cross_isa_token(insn, fam)
    {
        notes.push(format!(
            "`{tok}` looks like {foreign_desc}, not valid for `{}`",
            arch.unwrap_or(fam)
        ));
        if let Some(reg_note) = register_summary_for(fam) {
            notes.push(reg_note.to_owned());
        }
        helps.push(format!("did you mean `--arch {foreign_arch}`?"));
        helps.push("run `bsed cheatsheet asm` for per-ISA syntax and register names".to_owned());
        return AsmErrorAnalysis {
            clean_summary,
            token_start: tok_s,
            token_end: tok_e,
            caret_label: format!("`{tok}` is not a valid `{}` operand", arch.unwrap_or(fam)),
            notes,
            helps,
        };
    }

    // 5. Check for explicit unknown mnemonic (from x86/arm64/arm32) OR generic `Syntax` error
    //    from SLEIGH/LLVM codecs (`riscv64`, `mips`, `powerpc`, `wasm`, `bpf`).
    let codec_unknown_mnem = parse_unknown_mnemonic_error(raw_error);
    let generic_syntax = raw_error.contains("unsupported template: Syntax")
        || raw_error.contains("unknown mnemonic");

    if let Some((bad_mnem, codec_cands)) = codec_unknown_mnem {
        if let Some(special) = special_mnemonic_hint(&bad_mnem.to_ascii_lowercase(), family) {
            helps.push(special);
        } else {
            let mut pool: Vec<String> = codec_cands;
            if let Some(fam) = family {
                for &m in common_mnemonics_for(fam) {
                    if !pool.iter().any(|p| p.eq_ignore_ascii_case(m)) {
                        pool.push(m.to_owned());
                    }
                }
            }
            let ranked = rank_suggestions(&bad_mnem, &pool, family);
            if !ranked.is_empty() {
                helps.push(format_did_you_mean(&ranked));
                let fixed = replace_first_token(insn, &ranked[0]);
                if fixed != insn {
                    helps.push(format!("try `{fixed}`"));
                }
            }
        }
        helps.push("run `bsed cheatsheet asm` for supported mnemonics and examples".to_owned());
        return AsmErrorAnalysis {
            clean_summary: format!("unknown mnemonic `{bad_mnem}`"),
            token_start: mnem_start,
            token_end: mnem_end,
            caret_label: match arch {
                Some(a) => format!("unknown mnemonic for `{a}`"),
                None => "unknown mnemonic".to_owned(),
            },
            notes,
            helps,
        };
    }

    if generic_syntax && let Some(fam) = family {
        // Check out-of-range registers first (e.g. `addi a0, a9, 4` on riscv64).
        if let Some((rs, re, bad_reg, reg_note)) = detect_out_of_range_register(insn, fam) {
            notes.push(reg_note);
            helps.push("run `bsed cheatsheet asm` for valid register names".to_owned());
            return AsmErrorAnalysis {
                clean_summary: format!("invalid register `{bad_reg}`"),
                token_start: rs,
                token_end: re,
                caret_label: format!("invalid register for `{}`", arch.unwrap_or(fam)),
                notes,
                helps,
            };
        }
        if let Some(special) = special_mnemonic_hint(&mnem_lower, Some(fam)) {
            helps.push(special);
            helps.push(
                "run `bsed cheatsheet asm` for syntax examples across all targets".to_owned(),
            );
            return AsmErrorAnalysis {
                clean_summary: format!("unknown mnemonic `{mnem}`"),
                token_start: mnem_start,
                token_end: mnem_end,
                caret_label: format!("unknown mnemonic for `{}`", arch.unwrap_or(fam)),
                notes,
                helps,
            };
        }
        // Check mnemonic fuzzy match against our per-ISA table.
        let known = common_mnemonics_for(fam);
        if !known.is_empty() && !known.iter().any(|m| m.eq_ignore_ascii_case(&mnem_lower)) {
            let pool: Vec<String> = known.iter().map(|s| (*s).to_owned()).collect();
            let ranked = rank_suggestions(&mnem_lower, &pool, Some(fam));
            if !ranked.is_empty() {
                helps.push(format_did_you_mean(&ranked));
                let fixed = replace_first_token(insn, &ranked[0]);
                if fixed != insn {
                    helps.push(format!("try `{fixed}`"));
                }
                helps.push(
                    "run `bsed cheatsheet asm` for syntax examples across all targets".to_owned(),
                );
                return AsmErrorAnalysis {
                    clean_summary: format!("unknown mnemonic `{mnem}`"),
                    token_start: mnem_start,
                    token_end: mnem_end,
                    caret_label: format!("unknown mnemonic for `{}`", arch.unwrap_or(fam)),
                    notes,
                    helps,
                };
            }
        }
    }

    // 6. Check for out-of-range registers (`x99`, `w99`, `r99`, `a9`, `r15` on ebpf, etc.).
    if let Some(fam) = family
        && let Some((rs, re, bad_reg, reg_note)) = detect_out_of_range_register(insn, fam)
    {
        notes.push(reg_note);
        helps.push("run `bsed cheatsheet asm` for valid register names and syntax".to_owned());
        return AsmErrorAnalysis {
            clean_summary,
            token_start: rs,
            token_end: re,
            caret_label: format!("invalid register `{bad_reg}`"),
            notes,
            helps,
        };
    }

    // 7. Pinpoint byte offset (`at byte N`), `HoleClass` mismatch, or operand index inside `insn`.
    let (tok_start, tok_end, bad_tok) = locate_failing_operand(insn, raw_error);
    if raw_error.contains("(HoleClass)") {
        if let Some(op_desc) = extract_between(raw_error, "operand ", " at byte ") {
            notes.push(format!(
                "operand slot `{op_desc}` does not accept the requested `:class` restriction"
            ));
        }
        helps.push(
            "omit `:class` to infer the operand class automatically (e.g. `$r`), or run `bsed cheatsheet asm`"
                .to_owned(),
        );
        return AsmErrorAnalysis {
            clean_summary,
            token_start: tok_start,
            token_end: tok_end,
            caret_label: match &bad_tok {
                Some(tok) => format!("incompatible operand class on `{tok}`"),
                None => "incompatible operand class".to_owned(),
            },
            notes,
            helps,
        };
    }
    if let Some(fam) = family
        && let Some(bad) = &bad_tok
        && !is_non_register_token(bad, insn, tok_start)
    {
        let reg_pool: Vec<String> = common_registers_for(fam)
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let reg_cands = rank_suggestions(&bad.to_ascii_lowercase(), &reg_pool, None);
        if !reg_cands.is_empty() {
            helps.push(format_did_you_mean(&reg_cands));
            let fixed = format!("{}{}{}", &insn[..tok_start], reg_cands[0], &insn[tok_end..]);
            if fixed != insn {
                helps.push(format!("try `{fixed}`"));
            }
        } else if let Some(reg_note) = register_summary_for(fam) {
            notes.push(reg_note.to_owned());
        }
    }

    if let Some(special) = special_mnemonic_hint(&mnem_lower, family) {
        helps.push(special);
    }
    helps.push(
        "run `bsed cheatsheet asm` for assembly syntax and register-capture examples".to_owned(),
    );

    let caret_label = if let Some(bad) = bad_tok {
        match arch {
            Some(a) => format!("rejected operand `{bad}` in `{a}`"),
            None => format!("rejected operand `{bad}`"),
        }
    } else {
        match arch {
            Some(a) => format!("invalid `{a}` instruction"),
            None => "invalid instruction".to_owned(),
        }
    };

    AsmErrorAnalysis {
        clean_summary,
        token_start: tok_start,
        token_end: tok_end,
        caret_label,
        notes,
        helps,
    }
}

/// Infer the most likely architecture for a failing assembly snippet when `--arch`
/// was omitted and no architecture accepted it.
pub fn infer_likely_arch(insn: &str, available: &[&str]) -> Option<&'static str> {
    let trimmed = insn.trim();
    // VLIW `{ ... }` packets (e.g. Hexagon) should not be misattributed to ARM32/etc. via `r0`.
    if trimmed.starts_with('{') && (trimmed.contains('\n') || trimmed.ends_with('}')) {
        return None;
    }
    let lower = insn.to_ascii_lowercase();
    let has = |k: &str| available.contains(&k);

    // Wasm dotted opcodes (`i32.add`, `local.get`, `f64.const`).
    if (lower.contains("i32.")
        || lower.contains("i64.")
        || lower.contains("f32.")
        || lower.contains("f64.")
        || lower.contains("local.")
        || lower.contains("global.")
        || lower.contains("memory."))
        && has("wasm32")
    {
        return Some("wasm32");
    }
    // MIPS `$t0`, `$v0`, `$a0`, `$zero`, `$ra` registers (only when not a Bsed `$hole`!).
    for tok in operand_tokens(insn) {
        let tl = tok.to_ascii_lowercase();
        if matches!(
            tl.as_str(),
            "$zero"
                | "$at"
                | "$v0"
                | "$v1"
                | "$a0"
                | "$a1"
                | "$a2"
                | "$a3"
                | "$t0"
                | "$t1"
                | "$t2"
                | "$t3"
                | "$s0"
                | "$s1"
                | "$sp"
                | "$fp"
                | "$ra"
        ) && has("mips32")
        {
            return Some("mips32");
        }
    }
    // x86/x86_64 registers (including AT&T `%eax`).
    for tok in operand_tokens(insn) {
        let tl = tok.trim_start_matches('%').to_ascii_lowercase();
        if is_x86_distinctive_reg(&tl) && has("x86_64") {
            return Some("x86_64");
        }
    }
    // ARM64 registers (`x0..x30`, `w0..w30`, `xzr`, `wzr`, or `x99`/`w99` typos).
    for tok in operand_tokens(insn) {
        let tl = tok.to_ascii_lowercase();
        if is_arm64_distinctive_reg(&tl) && has("arm64") {
            return Some("arm64");
        }
    }
    // eBPF C-like register assignments (`r0 = 1`, `r0 += r1`, `w0 = 1`).
    if (lower.starts_with("r0 ")
        || lower.starts_with("r1 ")
        || lower.starts_with("r2 ")
        || lower.starts_with("w0 "))
        && (lower.contains(" = ") || lower.contains(" += ") || lower.contains(" -= "))
        && has("bpfel")
    {
        return Some("bpfel");
    }
    // ARM32 registers (`r0..r15`, `{r4-r7, lr}`, `bx lr`).
    for tok in operand_tokens(insn) {
        let tl = tok.to_ascii_lowercase();
        if is_arm32_distinctive_reg(&tl) && has("arm32") {
            return Some("arm32");
        }
    }
    // RISC-V ABI registers (`a0..a7`, `t0..t6`, `s0..s11`, `ra`, `zero`).
    for tok in operand_tokens(insn) {
        let tl = tok.to_ascii_lowercase();
        if is_riscv_distinctive_reg(&tl) && has("riscv64") {
            return Some("riscv64");
        }
    }
    None
}

/// Group registered architectures cleanly by processor family for display in
/// `bsed asm --list` and `bsed cheatsheet asm`. Every architecture in `available`
/// is guaranteed to appear in exactly one group.
pub fn grouped_architecture_summary(
    available: &[&'static str],
) -> Vec<(&'static str, Vec<&'static str>)> {
    fn push_group(
        groups: &mut Vec<(&'static str, Vec<&'static str>)>,
        family: &'static str,
        arch: &'static str,
    ) {
        if let Some((_, list)) = groups.iter_mut().find(|(f, _)| *f == family) {
            list.push(arch);
        } else {
            groups.push((family, vec![arch]));
        }
    }

    let mut groups: Vec<(&'static str, Vec<&'static str>)> = Vec::new();
    let push_if = |groups: &mut Vec<(&'static str, Vec<&'static str>)>,
                   family: &'static str,
                   keys: &[&'static str]| {
        for &k in keys {
            if available.contains(&k) {
                push_group(groups, family, k);
            }
        }
    };
    push_if(&mut groups, "x86", &["x86_64", "x86", "x86_16"]);
    push_if(&mut groups, "ARM64", &["arm64", "arm64e"]);
    push_if(
        &mut groups,
        "ARM32 / Thumb",
        &["arm32", "arm32eb", "thumb", "thumbeb"],
    );
    push_if(&mut groups, "RISC-V", &["riscv64", "riscv32"]);
    push_if(
        &mut groups,
        "MIPS",
        &[
            "mips32",
            "mips32el",
            "mips64",
            "mips64el",
            "micromips32",
            "micromips32el",
            "micromips64",
            "micromips64el",
            "mips16",
            "mips16el",
            "mips16-64",
            "mips16-64el",
            "mips32r6",
            "mips32r6el",
            "mips64r6",
            "mips64r6el",
        ],
    );
    push_if(
        &mut groups,
        "PowerPC",
        &["powerpc64", "powerpc64le", "powerpc32", "powerpc32le"],
    );
    push_if(&mut groups, "WebAssembly", &["wasm32", "wasm64"]);
    push_if(&mut groups, "eBPF", &["bpfel", "bpfeb"]);

    // Place every remaining registered profile into its matching family or Extended (opt-in).
    let already: Vec<&str> = groups.iter().flat_map(|(_, l)| l.iter().copied()).collect();
    for &arch in available {
        if !already.contains(&arch) {
            let bucket = match arch_family(arch) {
                "x86" => "x86",
                "arm64" => "ARM64",
                "arm32" => "ARM32 / Thumb",
                "riscv" => "RISC-V",
                "mips" => "MIPS",
                "powerpc" => "PowerPC",
                "wasm" => "WebAssembly",
                "ebpf" => "eBPF",
                _ => "Extended (opt-in)",
            };
            push_group(&mut groups, bucket, arch);
        }
    }
    groups
}

pub fn arch_family(arch: &str) -> &'static str {
    let lower = arch.to_ascii_lowercase();
    if lower.starts_with("x86") || lower == "i386" || lower == "amd64" {
        "x86"
    } else if lower.starts_with("arm64") || lower.starts_with("aarch64") {
        "arm64"
    } else if lower.starts_with("arm32") || lower.starts_with("thumb") || lower == "arm" {
        "arm32"
    } else if lower.starts_with("riscv") || lower.starts_with("rv") {
        "riscv"
    } else if lower.contains("mips") {
        "mips"
    } else if lower.starts_with("powerpc") || lower.starts_with("ppc") {
        "powerpc"
    } else if lower.starts_with("wasm") {
        "wasm"
    } else if lower.starts_with("bpf") || lower.starts_with("ebpf") {
        "ebpf"
    } else {
        "other"
    }
}

// ---------------------------------------------------------------------------
// Internal parsing, token localization & ranking helpers
// ---------------------------------------------------------------------------

fn clean_codec_message(raw: &str) -> String {
    // Strip the noisy inline `; the classes are gpr64, gpr32, ...` wall when
    // we already render structured notes & suggestions below.
    if let Some((head, _)) = raw.split_once("; the classes are ") {
        return head.to_owned();
    }
    if raw.trim() == "unsupported template: Syntax" {
        return "invalid instruction syntax".to_owned();
    }
    raw.to_owned()
}

fn first_token_span(s: &str) -> (usize, usize) {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    let start = i;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b',' {
        i += 1;
    }
    (start, i.max(start))
}

fn token_end_at(s: &str, start: usize) -> usize {
    let bytes = s.as_bytes();
    let mut i = start.min(bytes.len());
    while i < bytes.len()
        && !bytes[i].is_ascii_whitespace()
        && !matches!(bytes[i], b',' | b']' | b')' | b'}' | b';')
    {
        i += 1;
    }
    i.max((start + 1).min(bytes.len()))
}

fn find_subtoken(haystack: &str, needle: &str) -> Option<(usize, usize)> {
    if needle.is_empty() {
        return None;
    }
    haystack.find(needle).map(|s| (s, s + needle.len()))
}

fn replace_first_token(insn: &str, replacement: &str) -> String {
    let (s, e) = first_token_span(insn);
    format!("{}{replacement}{}", &insn[..s], &insn[e..])
}

fn operand_tokens(insn: &str) -> Vec<&str> {
    let (_, mnem_end) = first_token_span(insn);
    let rest = &insn[mnem_end..];
    rest.split(|c: char| {
        c.is_ascii_whitespace() || matches!(c, ',' | '[' | ']' | '{' | '}' | '(' | ')' | '+' | '!')
    })
    .filter(|t| !t.is_empty())
    .collect()
}

fn token_spans_from(insn: &str, start_at: usize) -> Vec<(usize, usize, &str)> {
    let bytes = insn.as_bytes();
    let mut out = Vec::new();
    let mut i = start_at;
    while i < bytes.len() {
        let is_sep = |b: u8| {
            b.is_ascii_whitespace()
                || matches!(
                    b,
                    b',' | b'['
                        | b']'
                        | b'{'
                        | b'}'
                        | b'('
                        | b')'
                        | b'+'
                        | b'-'
                        | b'*'
                        | b'/'
                        | b'='
                        | b'!'
                        | b'<'
                        | b'>'
                        | b'&'
                        | b'|'
                        | b'^'
                        | b';'
                )
        };
        while i < bytes.len() && is_sep(bytes[i]) {
            i += 1;
        }
        let start = i;
        while i < bytes.len() && !is_sep(bytes[i]) {
            i += 1;
        }
        if i > start {
            out.push((start, i, &insn[start..i]));
        }
    }
    out
}

fn operand_token_spans(insn: &str) -> Vec<(usize, usize, &str)> {
    let (_, mnem_end) = first_token_span(insn);
    token_spans_from(insn, mnem_end)
}

fn family_operand_spans<'a>(insn: &'a str, family: &str) -> Vec<(usize, usize, &'a str)> {
    // eBPF uses C-like assignment syntax (`r0 = 1`, `w99 = 1`) where token 0 is an operand.
    if family == "ebpf" {
        token_spans_from(insn, 0)
    } else {
        operand_token_spans(insn)
    }
}

fn is_non_register_token(tok: &str, insn: &str, tok_start: usize) -> bool {
    if tok.starts_with('$') || tok.starts_with('#') || tok.starts_with('.') {
        return true;
    }
    if tok_start > 0 && insn.as_bytes().get(tok_start - 1) == Some(&b'#') {
        return true;
    }
    let stripped = tok.strip_prefix(['+', '-']).unwrap_or(tok);
    stripped.bytes().next().is_some_and(|b| b.is_ascii_digit())
}

fn extract_between<'a>(haystack: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let rest = haystack.split_once(start)?.1;
    Some(rest.split_once(end)?.0)
}

fn locate_failing_operand(insn: &str, raw_error: &str) -> (usize, usize, Option<String>) {
    // Pattern 0: `HoleClass` rejection — pinpoint the `$hole:class` token.
    if raw_error.contains("(HoleClass)") {
        for (s, e, tok) in operand_token_spans(insn) {
            if tok.starts_with('$') && tok.contains(':') {
                return (s, e, Some(tok.to_owned()));
            }
        }
    }

    // Pattern 1: `at byte N` (ARM64 & x86 syntax errors)
    if let Some(idx) = raw_error.find("at byte ") {
        let rest = &raw_error[idx + "at byte ".len()..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(pos) = digits.parse::<usize>()
            && pos < insn.len()
        {
            let mut s = pos;
            while s < insn.len() && insn.as_bytes()[s].is_ascii_whitespace() {
                s += 1;
            }
            if s > 0 && insn.as_bytes()[s - 1] == b'#' {
                s -= 1;
            }
            let e = token_end_at(insn, s);
            let tok = insn[s..e].trim().to_owned();
            return (s, e, (!tok.is_empty()).then_some(tok));
        }
    }

    // Pattern 2: `rejects operand K` (1-based, e.g. x86 `MOV_mvrv/0 rejects operand 2`)
    if let Some(idx) = raw_error.find("rejects operand ") {
        let rest = &raw_error[idx + "rejects operand ".len()..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if let Ok(op_num) = digits.parse::<usize>()
            && op_num >= 1
        {
            let (_, mnem_end) = first_token_span(insn);
            let operands_str = &insn[mnem_end..];
            let mut cur_op = 1usize;
            let mut op_start = mnem_end;
            for (rel_i, ch) in operands_str.char_indices() {
                if ch == ',' {
                    if cur_op == op_num {
                        let raw_slice = &insn[op_start..mnem_end + rel_i];
                        let lead = raw_slice.len() - raw_slice.trim_start().len();
                        let s = op_start + lead;
                        let trimmed = raw_slice.trim();
                        return (s, s + trimmed.len(), Some(trimmed.to_owned()));
                    }
                    cur_op += 1;
                    op_start = mnem_end + rel_i + 1;
                }
            }
            if cur_op == op_num && op_start < insn.len() {
                let raw_slice = &insn[op_start..];
                let lead = raw_slice.len() - raw_slice.trim_start().len();
                let s = op_start + lead;
                let trimmed = raw_slice.trim();
                return (s, s + trimmed.len(), Some(trimmed.to_owned()));
            }
        }
    }

    (0, insn.len(), None)
}

fn parse_unknown_mnemonic_error(raw: &str) -> Option<(String, Vec<String>)> {
    let rest = raw
        .split_once("unknown mnemonic `")
        .or_else(|| raw.split_once("unknown ARM32/Thumb mnemonic `"))?
        .1;
    let (mnem, after) = rest.split_once('`')?;
    let mut cands = Vec::new();
    for marker in ["(nearest: ", "(closest: "] {
        if let Some((_, list_rest)) = after.split_once(marker)
            && let Some((items, _)) = list_rest.split_once(')')
        {
            for item in items.split(',') {
                let t = item.trim();
                if !t.is_empty() {
                    cands.push(t.to_ascii_lowercase());
                }
            }
        }
    }
    Some((mnem.to_owned(), cands))
}

fn parse_unknown_class_error(raw: &str) -> Option<(String, Vec<String>)> {
    let (_, after) = raw.split_once("operand class `")?;
    let (bad, rest) = after.split_once('`')?;
    let mut cands = Vec::new();
    if let Some((_, list_rest)) = rest.split_once("(nearest: ")
        && let Some((items, _)) = list_rest.split_once(')')
    {
        for item in items.split(',') {
            let t = item.trim();
            if !t.is_empty() {
                cands.push(t.to_owned());
            }
        }
    }
    if cands.is_empty()
        && let Some((_, classes_str)) = rest.split_once("the classes are ")
    {
        let pool: Vec<String> = classes_str
            .split(',')
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect();
        cands = rank_suggestions(&bad.to_ascii_lowercase(), &pool, None);
    }
    Some((bad.to_owned(), cands))
}

fn rank_suggestions(query: &str, candidates: &[String], family: Option<&str>) -> Vec<String> {
    let q = query.to_ascii_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let max_dist = match q.len() {
        0..=2 => 1,
        3..=5 => 2,
        _ => 3,
    };
    let common = family.map(common_mnemonics_for).unwrap_or(&[]);
    let mut scored: Vec<(usize, bool, usize, bool, String)> = Vec::new();
    for c in candidates {
        let cl = c.to_ascii_lowercase();
        let d = levenshtein(&q, &cl);
        if d == 0 || d > max_dist {
            continue;
        }
        // Prefer candidates sharing the same first 2 chars (or 1 char for short tokens).
        let pref_len = q.len().min(cl.len()).min(2);
        let shares_prefix = q.as_bytes()[..pref_len] == cl.as_bytes()[..pref_len];
        let len_diff = q.len().abs_diff(cl.len());
        let is_common = common.iter().any(|m| m.eq_ignore_ascii_case(&cl));
        scored.push((d, !shares_prefix, !is_common as usize, len_diff > 1, cl));
    }
    scored.sort();
    scored.dedup_by(|a, b| a.4 == b.4);
    scored.into_iter().take(4).map(|x| x.4).collect()
}

fn format_did_you_mean(ranked: &[String]) -> String {
    match ranked {
        [] => String::new(),
        [only] => format!("did you mean `{only}`?"),
        [first, rest @ ..] => {
            let others: Vec<String> = rest.iter().take(3).map(|s| format!("`{s}`")).collect();
            format!(
                "did you mean `{first}`? (other close matches: {})",
                others.join(", ")
            )
        }
    }
}

fn detect_x86_att_syntax(
    insn: &str,
    mnem_lower: &str,
) -> Option<(usize, usize, String, String, String)> {
    // 1. `%reg` prefix anywhere in instruction.
    if let Some(pos) = insn.find('%') {
        let end = token_end_at(insn, pos);
        let tok = &insn[pos..end];
        let note = "bsed uses Intel syntax for x86/x86_64 (destination first, no `%` register prefixes or AT&T size suffixes)".to_owned();
        let intel_mnem = strip_att_suffix(mnem_lower).unwrap_or(mnem_lower);
        let help = format!(
            "rewrite in Intel syntax without `%`, e.g. `{intel_mnem} eax, ebx` (note: Intel puts destination first)"
        );
        return Some((
            pos,
            end,
            format!("AT&T register syntax `{tok}` is not valid in Intel syntax"),
            note,
            help,
        ));
    }
    // 2. AT&T size-suffixed mnemonic like `movl`, `movq`, `addl`, `subq`, `retq`, `pushq`, `popq`, `callq`.
    if let Some(intel_mnem) = strip_att_suffix(mnem_lower) {
        let (ms, me) = first_token_span(insn);
        let note = format!(
            "`{mnem_lower}` looks like an AT&T-suffixed x86 mnemonic; bsed uses Intel syntax"
        );
        let fixed = replace_first_token(insn, intel_mnem);
        let help = format!("did you mean `{intel_mnem}`? try `{fixed}`");
        return Some((
            ms,
            me,
            format!("AT&T mnemonic `{mnem_lower}` — Intel syntax uses `{intel_mnem}`"),
            note,
            help,
        ));
    }
    None
}

fn strip_att_suffix(mnem: &str) -> Option<&'static str> {
    match mnem {
        "movb" | "movw" | "movl" | "movq" => Some("mov"),
        "addb" | "addw" | "addl" | "addq" => Some("add"),
        "subb" | "subw" | "subl" | "subq" => Some("sub"),
        "cmpb" | "cmpw" | "cmpl" | "cmpq" => Some("cmp"),
        "andb" | "andw" | "andl" | "andq" => Some("and"),
        "orb" | "orw" | "orl" | "orq" => Some("or"),
        "xorb" | "xorw" | "xorl" | "xorq" => Some("xor"),
        "pushl" | "pushq" => Some("push"),
        "popl" | "popq" => Some("pop"),
        "leal" | "leaq" => Some("lea"),
        "callq" | "calll" => Some("call"),
        "jmpq" | "jmpl" => Some("jmp"),
        "retq" | "retl" => Some("ret"),
        "testb" | "testw" | "testl" | "testq" => Some("test"),
        "incl" | "incq" => Some("inc"),
        "decl" | "decq" => Some("dec"),
        _ => None,
    }
}

fn detect_cross_isa_token(
    insn: &str,
    family: &str,
) -> Option<(usize, usize, String, &'static str, &'static str)> {
    for (s, e, tok) in family_operand_spans(insn, family) {
        let tl = tok.trim_start_matches('%').to_ascii_lowercase();
        if family != "x86" && is_x86_distinctive_reg(&tl) {
            return Some((s, e, tok.to_owned(), "x86_64", "an x86/x86_64 register"));
        }
        if family != "arm64" && family != "riscv" && is_arm64_distinctive_reg(&tl) {
            let ebpf_subreg = family == "ebpf"
                && tl
                    .strip_prefix('w')
                    .and_then(|rest| rest.parse::<u32>().ok())
                    .is_some();
            if !ebpf_subreg {
                return Some((s, e, tok.to_owned(), "arm64", "an ARM64 register"));
            }
        }
        if family != "arm32"
            && family != "ebpf"
            && family != "x86"
            && family != "powerpc"
            && is_arm32_distinctive_reg(&tl)
        {
            return Some((s, e, tok.to_owned(), "arm32", "an ARM32/Thumb register"));
        }
        if family != "mips"
            && matches!(
                tl.as_str(),
                "$zero" | "$v0" | "$v1" | "$a0" | "$a1" | "$t0" | "$t1" | "$s0" | "$ra"
            )
        {
            return Some((s, e, tok.to_owned(), "mips32", "a MIPS register"));
        }
    }
    let (ms, me) = first_token_span(insn);
    let ml = insn[ms..me].to_ascii_lowercase();
    if family != "wasm"
        && (ml.starts_with("i32.")
            || ml.starts_with("i64.")
            || ml.starts_with("f32.")
            || ml.starts_with("f64.")
            || ml.starts_with("local.")
            || ml.starts_with("global."))
    {
        return Some((
            ms,
            me,
            insn[ms..me].to_owned(),
            "wasm32",
            "a WebAssembly instruction",
        ));
    }
    None
}

fn detect_out_of_range_register(
    insn: &str,
    family: &str,
) -> Option<(usize, usize, String, String)> {
    for (s, e, tok) in family_operand_spans(insn, family) {
        let tl = tok.to_ascii_lowercase();
        match family {
            "arm64" => {
                if let Some(num_s) = tl.strip_prefix('x').or_else(|| tl.strip_prefix('w'))
                    && let Ok(n) = num_s.parse::<u32>()
                    && n > 30
                {
                    return Some((
                        s,
                        e,
                        tok.to_owned(),
                        "ARM64 general-purpose registers are x0..x30 / w0..w30, sp/wsp, and xzr/wzr"
                            .to_owned(),
                    ));
                }
            }
            "arm32" => {
                if let Some(num_s) = tl.strip_prefix('r')
                    && let Ok(n) = num_s.parse::<u32>()
                    && n > 15
                {
                    return Some((
                        s,
                        e,
                        tok.to_owned(),
                        "ARM32/Thumb general-purpose registers are r0..r12, sp (r13), lr (r14), and pc (r15)"
                            .to_owned(),
                    ));
                }
            }
            "riscv" => {
                if let Some(num_s) = tl.strip_prefix('a')
                    && let Ok(n) = num_s.parse::<u32>()
                    && n > 7
                {
                    return Some((
                        s,
                        e,
                        tok.to_owned(),
                        "RISC-V argument registers are a0..a7 (full ABI: zero, ra, sp, gp, tp, t0..t6, s0..s11, a0..a7)"
                            .to_owned(),
                    ));
                }
                if let Some(num_s) = tl.strip_prefix('x')
                    && let Ok(n) = num_s.parse::<u32>()
                    && n > 31
                {
                    return Some((
                        s,
                        e,
                        tok.to_owned(),
                        "RISC-V integer registers are x0..x31".to_owned(),
                    ));
                }
            }
            "ebpf" => {
                if let Some(num_s) = tl.strip_prefix('r').or_else(|| tl.strip_prefix('w'))
                    && let Ok(n) = num_s.parse::<u32>()
                    && n > 10
                {
                    return Some((
                        s,
                        e,
                        tok.to_owned(),
                        "eBPF registers are r0..r10 (64-bit) and w0..w10 (32-bit); r10 is the read-only frame pointer"
                            .to_owned(),
                    ));
                }
            }
            _ => {}
        }
    }
    None
}

fn special_mnemonic_hint(mnem: &str, family: Option<&str>) -> Option<String> {
    match (family, mnem) {
        (Some("arm64"), "retq" | "retl" | "bx") => {
            Some("ARM64 return instruction is `ret` (optional register: `ret x30`)".to_owned())
        }
        (Some("arm32"), "ret" | "retq") => {
            Some("ARM32/Thumb return is typically `bx lr` or `pop {..., pc}`".to_owned())
        }
        (Some("x86"), "bl" | "blr") => {
            Some("x86/x86_64 uses `call` for function calls (`bl`/`blr` are ARM)".to_owned())
        }
        (Some("arm64"), "call") => {
            Some("ARM64 uses `bl <target>` / `blr xN` for function calls".to_owned())
        }
        (Some("riscv"), "mov") => {
            Some("RISC-V register copy is `mv rd, rs` (or `addi rd, rs, 0`)".to_owned())
        }
        (Some("powerpc"), "ret") => Some("PowerPC return is `blr`".to_owned()),
        (
            Some("ebpf"),
            "mov" | "mov32" | "mov64" | "add" | "add32" | "sub" | "sub32" | "and" | "or" | "xor",
        ) => {
            Some("eBPF uses C-like syntax (e.g. `r0 = 1`, `r0 += r1`, `w0 = 1`, `exit`)".to_owned())
        }
        _ => None,
    }
}

fn is_x86_distinctive_reg(tl: &str) -> bool {
    matches!(
        tl,
        "rax"
            | "rbx"
            | "rcx"
            | "rdx"
            | "rsi"
            | "rdi"
            | "rbp"
            | "rsp"
            | "rip"
            | "eax"
            | "ebx"
            | "ecx"
            | "edx"
            | "esi"
            | "edi"
            | "ebp"
            | "esp"
            | "eip"
            | "xmm0"
            | "xmm1"
            | "ymm0"
            | "zmm0"
    )
}

fn is_arm64_distinctive_reg(tl: &str) -> bool {
    if matches!(tl, "xzr" | "wzr" | "wsp") {
        return true;
    }
    if let Some(rest) = tl.strip_prefix('x').or_else(|| tl.strip_prefix('w'))
        && let Ok(n) = rest.parse::<u32>()
    {
        return n <= 30;
    }
    false
}

fn is_arm32_distinctive_reg(tl: &str) -> bool {
    if tl == "lr" {
        return true;
    }
    if let Some(rest) = tl.strip_prefix('r')
        && let Ok(n) = rest.parse::<u32>()
    {
        return n <= 12;
    }
    false
}

fn is_riscv_distinctive_reg(tl: &str) -> bool {
    matches!(
        tl,
        "a0" | "a1"
            | "a2"
            | "a3"
            | "a4"
            | "a5"
            | "a6"
            | "a7"
            | "t0"
            | "t1"
            | "t2"
            | "t3"
            | "t4"
            | "t5"
            | "t6"
            | "zero"
            | "ra"
            | "gp"
            | "tp"
    )
}

fn register_summary_for(family: &str) -> Option<&'static str> {
    match family {
        "x86" => {
            Some("x86/x86_64 Intel registers: rax..r15, eax..r15d, ax..r15w, al..r15b, xmm0..xmm15")
        }
        "arm64" => Some(
            "ARM64 registers: x0..x30, w0..w30, sp/wsp, xzr/wzr, v0..v31/q0..q31/d0..d31/s0..s31",
        ),
        "arm32" => {
            Some("ARM32/Thumb registers: r0..r12, sp (r13), lr (r14), pc (r15), s0..s31, d0..d31")
        }
        "riscv" => {
            Some("RISC-V registers: x0..x31 (ABI: zero, ra, sp, gp, tp, t0..t6, s0..s11, a0..a7)")
        }
        "mips" => {
            Some("MIPS registers: $zero, $v0..$v1, $a0..$a3, $t0..$t9, $s0..$s7, $sp, $fp, $ra")
        }
        "powerpc" => Some("PowerPC registers: r0..r31, f0..f31, cr0..cr7"),
        "ebpf" => Some("eBPF registers: r0..r10 (64-bit), w0..w10 (32-bit)"),
        _ => None,
    }
}

fn common_registers_for(family: &str) -> &'static [&'static str] {
    match family {
        "x86" => &[
            "rax", "rbx", "rcx", "rdx", "rsi", "rdi", "rbp", "rsp", "r8", "r9", "r10", "r11",
            "r12", "r13", "r14", "r15", "eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp",
            "ax", "bx", "cx", "dx", "al", "bl", "cl", "dl", "xmm0", "xmm1", "xmm2", "xmm3",
        ],
        "arm64" => &[
            "x0", "x1", "x2", "x3", "x4", "x5", "x6", "x7", "x8", "x9", "x10", "x11", "x12", "x13",
            "x14", "x15", "x16", "x17", "x18", "x19", "x20", "x21", "x22", "x23", "x24", "x25",
            "x26", "x27", "x28", "x29", "x30", "w0", "w1", "w2", "w3", "w4", "w5", "w6", "w7",
            "sp", "wsp", "xzr", "wzr",
        ],
        "arm32" => &[
            "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "r11", "r12", "sp",
            "lr", "pc", "s0", "s1", "s2", "d0", "d1", "d2", "apsr", "cpsr", "spsr",
        ],
        "riscv" => &[
            "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "t3", "t4", "t5", "t6", "s0", "s1",
            "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "s10", "s11", "a0", "a1", "a2", "a3",
            "a4", "a5", "a6", "a7",
        ],
        "mips" => &[
            "$zero", "$v0", "$v1", "$a0", "$a1", "$a2", "$a3", "$t0", "$t1", "$t2", "$t3", "$t4",
            "$t5", "$t6", "$t7", "$s0", "$s1", "$s2", "$s3", "$sp", "$fp", "$ra",
        ],
        "ebpf" => &[
            "r0", "r1", "r2", "r3", "r4", "r5", "r6", "r7", "r8", "r9", "r10", "w0", "w1", "w2",
            "w3", "w4", "w5", "w6", "w7", "w8", "w9", "w10",
        ],
        _ => &[],
    }
}

fn common_mnemonics_for(family: &str) -> &'static [&'static str] {
    match family {
        "x86" => &[
            "nop", "ret", "mov", "movzx", "movsx", "movsxd", "lea", "push", "pop", "add", "sub",
            "adc", "sbb", "inc", "dec", "neg", "imul", "mul", "idiv", "div", "and", "or", "xor",
            "not", "shl", "shr", "sar", "rol", "ror", "cmp", "test", "jmp", "je", "jne", "jz",
            "jnz", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe", "call", "syscall", "int",
            "int3", "ud2", "cmove", "cmovne", "sete", "setne", "xchg", "bswap", "cdq", "cqo",
            "movaps", "movups", "movdqa", "movdqu", "pxor", "xorps", "addss", "addsd",
        ],
        "arm64" => &[
            "nop", "ret", "mov", "movz", "movk", "movn", "mvn", "add", "adds", "sub", "subs",
            "mul", "madd", "msub", "sdiv", "udiv", "and", "ands", "orr", "eor", "bic", "lsl",
            "lsr", "asr", "ror", "cmp", "cmn", "tst", "ldr", "ldrb", "ldrh", "ldrsb", "ldrsh",
            "ldrsw", "ldp", "str", "strb", "strh", "stp", "adr", "adrp", "b", "bl", "br", "blr",
            "cbz", "cbnz", "tbz", "tbnz", "b.eq", "b.ne", "b.lt", "b.le", "b.gt", "b.ge", "b.hi",
            "b.lo", "b.hs", "b.ls", "csel", "cset", "ubfx", "sbfx", "bfi", "svc", "brk", "dmb",
            "dsb", "isb", "mrs", "msr",
        ],
        "arm32" => &[
            "nop", "bx", "blx", "mov", "movs", "mvn", "movw", "movt", "add", "adds", "addw", "sub",
            "subs", "subw", "rsb", "mul", "mla", "and", "orr", "eor", "bic", "lsl", "lsr", "asr",
            "ror", "cmp", "cmn", "tst", "teq", "ldr", "ldrb", "ldrh", "ldrd", "str", "strb",
            "strh", "strd", "push", "pop", "ldm", "ldmia", "stm", "stmia", "stmdb", "b", "bl",
            "beq", "bne", "blt", "bge", "cbz", "cbnz", "it", "ite", "itt", "itte", "adr", "ubfx",
            "sbfx", "bfi", "bfc", "clz", "rev", "dmb", "dsb", "isb", "mrs", "msr", "svc", "bkpt",
            "vadd.f32", "vldr", "vstr", "vpush", "vpop", "vmov",
        ],
        "riscv" => &[
            "nop", "ret", "add", "addi", "addw", "addiw", "sub", "subw", "and", "andi", "or",
            "ori", "xor", "xori", "sll", "slli", "srl", "srli", "sra", "srai", "slt", "slti",
            "sltu", "sltiu", "lui", "auipc", "jal", "jalr", "beq", "bne", "blt", "bge", "bltu",
            "bgeu", "lb", "lh", "lw", "ld", "lbu", "lhu", "lwu", "sb", "sh", "sw", "sd", "mul",
            "mulh", "div", "divu", "rem", "remu", "li", "mv", "not", "neg", "j", "jr", "call",
            "tail", "ecall", "ebreak", "fence", "csrr", "csrw", "csrrw", "csrrs", "csrrc", "flw",
            "fld", "fsw", "fsd", "fadd.s", "fadd.d", "fsub.s", "fsub.d", "fmul.s", "fmul.d",
        ],
        "mips" => &[
            "nop", "add", "addu", "addi", "addiu", "sub", "subu", "and", "andi", "or", "ori",
            "xor", "xori", "nor", "slt", "slti", "sltu", "sltiu", "sll", "srl", "sra", "sllv",
            "srlv", "srav", "lui", "lw", "lh", "lb", "lbu", "lhu", "ld", "sw", "sh", "sb", "sd",
            "beq", "bne", "bgez", "bgtz", "blez", "bltz", "j", "jal", "jr", "jalr", "move", "li",
            "la", "mul", "mult", "div", "mfhi", "mflo", "syscall", "break",
        ],
        "powerpc" => &[
            "nop", "add", "addi", "addis", "subf", "subi", "and", "andi.", "or", "ori", "xor",
            "xori", "mr", "li", "lis", "lwz", "ld", "lbz", "lhz", "stw", "std", "stb", "sth", "b",
            "bl", "blr", "bctr", "bctrl", "beq", "bne", "blt", "bgt", "ble", "bge", "cmpw",
            "cmpwi", "cmpd", "cmpdi", "cmplw", "mflr", "mtlr", "mtctr", "sc", "trap",
        ],
        "wasm" => &[
            "nop",
            "unreachable",
            "drop",
            "select",
            "return",
            "call",
            "call_indirect",
            "br",
            "br_if",
            "local.get",
            "local.set",
            "local.tee",
            "global.get",
            "global.set",
            "i32.const",
            "i64.const",
            "f32.const",
            "f64.const",
            "i32.load",
            "i64.load",
            "f32.load",
            "f64.load",
            "i32.store",
            "i64.store",
            "f32.store",
            "f64.store",
            "i32.add",
            "i32.sub",
            "i32.mul",
            "i32.div_s",
            "i32.div_u",
            "i32.rem_s",
            "i32.rem_u",
            "i32.and",
            "i32.or",
            "i32.xor",
            "i32.shl",
            "i32.shr_s",
            "i32.shr_u",
            "i32.eq",
            "i32.eqz",
            "i32.ne",
            "i32.lt_s",
            "i32.lt_u",
            "i32.gt_s",
            "i32.gt_u",
            "i64.add",
            "i64.sub",
            "i64.mul",
            "i64.and",
            "i64.or",
            "i64.xor",
            "i64.eq",
            "i64.eqz",
            "f32.add",
            "f32.sub",
            "f32.mul",
            "f64.add",
            "f64.sub",
            "f64.mul",
            "memory.size",
            "memory.grow",
        ],
        "ebpf" => &["exit", "call", "goto", "if", "lock"],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_sub_above_ssbb_for_subb_and_suggests_fixed_insn() {
        let a = analyze_assembly_error(
            "subb x0, x1, #4",
            "unknown mnemonic `subb` (nearest: ssbb, sub, subg, subp, subr)",
            Some("arm64"),
        );
        assert_eq!(&"subb x0, x1, #4"[a.token_start..a.token_end], "subb");
        assert!(
            a.helps.iter().any(|h| h.contains("did you mean `sub`?")),
            "{:?}",
            a.helps
        );
        assert!(
            a.helps.iter().any(|h| h.contains("try `sub x0, x1, #4`")),
            "{:?}",
            a.helps
        );
    }

    #[test]
    fn detects_att_syntax_and_cross_isa_registers() {
        let att = analyze_assembly_error(
            "movl %eax, %ebx",
            "syntax error at byte 5: unexpected character `%`",
            Some("x86_64"),
        );
        assert_eq!(&"movl %eax, %ebx"[att.token_start..att.token_end], "%eax");
        assert!(
            att.notes.iter().any(|n| n.contains("Intel syntax")),
            "{:?}",
            att.notes
        );

        let cross = analyze_assembly_error(
            "mov eax, ebx",
            "no ARM32 encoding matches `mov eax, ebx`",
            Some("arm32"),
        );
        assert_eq!(&"mov eax, ebx"[cross.token_start..cross.token_end], "eax");
        assert!(
            cross.helps.iter().any(|h| h.contains("--arch x86_64")),
            "{:?}",
            cross.helps
        );
    }

    #[test]
    fn suggests_riscv_mnemonic_on_generic_syntax_error() {
        let rv = analyze_assembly_error(
            "addii a0, a1, 4",
            "unsupported template: Syntax",
            Some("riscv64"),
        );
        assert_eq!(&"addii a0, a1, 4"[rv.token_start..rv.token_end], "addii");
        assert!(
            rv.helps.iter().any(|h| h.contains("did you mean `addi`?")),
            "{:?}",
            rv.helps
        );
        assert!(
            rv.helps.iter().any(|h| h.contains("try `addi a0, a1, 4`")),
            "{:?}",
            rv.helps
        );
    }

    #[test]
    fn pinpoints_out_of_range_register() {
        let arm64 = analyze_assembly_error(
            "sub x0, x99, #4",
            "sub: no form accepts these operands: closest is SUB_64_addsub_ext, operand <Xn|SP> at byte 8 (InvalidRegister)",
            Some("arm64"),
        );
        assert_eq!(
            &"sub x0, x99, #4"[arm64.token_start..arm64.token_end],
            "x99"
        );
        assert!(
            arm64.notes.iter().any(|n| n.contains("x0..x30")),
            "{:?}",
            arm64.notes
        );

        for (insn, want_tok) in [("w99 = 1", "w99"), ("r99 = 1", "r99")] {
            let ebpf = analyze_assembly_error(insn, "unsupported template: Syntax", Some("bpfel"));
            assert_eq!(&insn[ebpf.token_start..ebpf.token_end], want_tok);
            assert!(
                ebpf.notes
                    .iter()
                    .any(|n| n.contains("r0..r10") && n.contains("w0..w10")),
                "expected eBPF register range note for `{insn}`, got: {:?}",
                ebpf.notes
            );
        }
    }

    #[test]
    fn never_suggests_register_for_numeric_immediate() {
        let a = analyze_assembly_error(
            "add $r:simdq, $r, #1",
            "add: no form accepts these operands: closest is ADD_64_addsub_imm, operand <imm> at byte 19 (InvalidOperand)",
            Some("arm64"),
        );
        assert!(
            !a.helps
                .iter()
                .any(|h| h.contains("#w1") || h.contains("`w1`")),
            "must not suggest register w1 for immediate #1: {:?}",
            a.helps
        );

        let hole_cls = analyze_assembly_error(
            "add $r:simdq, $r, #1",
            "add: no form accepts these operands: closest is ADD_64_addsub_imm, operand <Xd|SP> at byte 4 (HoleClass)",
            Some("arm64"),
        );
        assert_eq!(
            &"add $r:simdq, $r, #1"[hole_cls.token_start..hole_cls.token_end],
            "$r:simdq"
        );
        assert!(
            !hole_cls.helps.iter().any(|h| h.contains("#w1")),
            "{:?}",
            hole_cls.helps
        );
    }
}
