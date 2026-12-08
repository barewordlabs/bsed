//! ANSI terminal color selection and SGR styling for human-readable CLI output.
//!
//! Colors are enabled automatically on interactive terminals (`--color auto`),
//! respect `NO_COLOR`, `CLICOLOR_FORCE`, and `TERM=dumb`, and can be forced or
//! disabled via `--color <auto|always|never>` or `--no-colors`.
use std::{
    env,
    io::{self, IsTerminal},
    path::Path,
};

use clap::ValueEnum;

use crate::files;

pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[2m";
pub const RED: &str = "\x1b[31m";
pub const BOLD_RED: &str = "\x1b[1;31m";
pub const GREEN: &str = "\x1b[32m";
pub const BOLD_GREEN: &str = "\x1b[1;32m";
pub const YELLOW: &str = "\x1b[33m";
pub const MAGENTA: &str = "\x1b[35m";
pub const CYAN: &str = "\x1b[36m";
pub const BRIGHT_BLACK: &str = "\x1b[90m";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum ColorChoice {
    /// Use ANSI colors when writing to an interactive terminal.
    #[default]
    Auto,
    /// Always emit ANSI colors on human-readable stdout/stderr output.
    Always,
    /// Never emit ANSI colors.
    Never,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ColorConfig {
    choice: ColorChoice,
    no_colors: bool,
    stdout_tty: Option<bool>,
    stderr_tty: Option<bool>,
}

impl ColorConfig {
    #[cfg_attr(not(test), allow(dead_code))]
    pub const fn new(choice: ColorChoice, no_colors: bool) -> Self {
        Self {
            choice,
            no_colors,
            stdout_tty: None,
            stderr_tty: None,
        }
    }

    pub const fn with_tty(
        choice: ColorChoice,
        no_colors: bool,
        stdout_tty: bool,
        stderr_tty: bool,
    ) -> Self {
        Self {
            choice,
            no_colors,
            stdout_tty: Some(stdout_tty),
            stderr_tty: Some(stderr_tty),
        }
    }

    pub fn stdout(self) -> Palette {
        let is_tty = self
            .stdout_tty
            .unwrap_or_else(|| io::stdout().is_terminal());
        Palette::new(self.resolve(is_tty))
    }

    /// Resolve colors for a command that supports `-o FILE`. Named files never
    /// receive ANSI escape codes, even under `--color always`.
    pub fn for_output(self, output: Option<&Path>) -> Palette {
        if output.is_some_and(|path| !files::stdin_path(path)) {
            return Palette::disabled();
        }
        self.stdout()
    }

    pub fn stderr(self) -> Palette {
        let is_tty = self
            .stderr_tty
            .unwrap_or_else(|| io::stderr().is_terminal());
        Palette::new(self.resolve(is_tty))
    }

    fn resolve(self, is_terminal: bool) -> bool {
        let no_color = env_non_empty("NO_COLOR");
        let term_dumb = env::var_os("TERM").is_some_and(|term| term == "dumb");
        let clicolor_force =
            env::var_os("CLICOLOR_FORCE").is_some_and(|force| !force.is_empty() && force != "0");
        self.resolve_with(is_terminal, no_color, term_dumb, clicolor_force)
    }

    const fn resolve_with(
        self,
        is_terminal: bool,
        no_color: bool,
        term_dumb: bool,
        clicolor_force: bool,
    ) -> bool {
        if self.no_colors {
            return false;
        }
        match self.choice {
            ColorChoice::Always => true,
            ColorChoice::Never => false,
            ColorChoice::Auto => {
                if no_color || term_dumb {
                    return false;
                }
                if clicolor_force {
                    return true;
                }
                is_terminal
            }
        }
    }
}

fn env_non_empty(name: &str) -> bool {
    env::var_os(name).is_some_and(|value| !value.is_empty())
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Palette {
    pub enabled: bool,
}

impl Palette {
    pub const fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    pub const fn disabled() -> Self {
        Self { enabled: false }
    }

    #[inline]
    pub const fn code(self, sgr: &'static str) -> &'static str {
        if self.enabled { sgr } else { "" }
    }

    #[inline]
    pub const fn reset(self) -> &'static str {
        self.code(RESET)
    }

    #[inline]
    pub const fn bold(self) -> &'static str {
        self.code(BOLD)
    }

    #[inline]
    pub const fn dim(self) -> &'static str {
        self.code(DIM)
    }

    #[inline]
    pub const fn red(self) -> &'static str {
        self.code(RED)
    }

    #[inline]
    pub const fn bold_red(self) -> &'static str {
        self.code(BOLD_RED)
    }

    #[inline]
    pub const fn green(self) -> &'static str {
        self.code(GREEN)
    }

    #[inline]
    pub const fn bold_green(self) -> &'static str {
        self.code(BOLD_GREEN)
    }

    #[inline]
    pub const fn yellow(self) -> &'static str {
        self.code(YELLOW)
    }

    #[inline]
    pub const fn magenta(self) -> &'static str {
        self.code(MAGENTA)
    }

    #[inline]
    pub const fn cyan(self) -> &'static str {
        self.code(CYAN)
    }

    #[inline]
    pub const fn gray(self) -> &'static str {
        self.code(BRIGHT_BLACK)
    }
}

/// Visual byte classification for addressed hexdumps (NUL, ASCII, whitespace, control, high).
#[inline]
pub const fn byte_style(byte: u8) -> &'static str {
    match byte {
        0x00 => BRIGHT_BLACK,
        b'\t' | b'\n' | b'\r' => CYAN,
        0x20..=0x7e => GREEN,
        0x01..=0x1f | 0x7f => MAGENTA,
        0x80..=0xff => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolution_precedence() {
        let always = ColorConfig::new(ColorChoice::Always, false);
        assert!(always.resolve_with(false, true, true, false));

        let no_colors_overrides_always = ColorConfig::new(ColorChoice::Always, true);
        assert!(!no_colors_overrides_always.resolve_with(true, false, false, true));

        let never = ColorConfig::new(ColorChoice::Never, false);
        assert!(!never.resolve_with(true, false, false, true));

        let auto = ColorConfig::new(ColorChoice::Auto, false);
        assert!(auto.resolve_with(true, false, false, false));
        assert!(!auto.resolve_with(false, false, false, false));
        assert!(!auto.resolve_with(true, true, false, true));
        assert!(!auto.resolve_with(true, false, true, true));
        assert!(auto.resolve_with(false, false, false, true));
    }

    #[test]
    fn named_output_file_disables_color() {
        let always = ColorConfig::new(ColorChoice::Always, false);
        assert!(always.for_output(None).enabled);
        assert!(always.for_output(Some(Path::new("-"))).enabled);
        assert!(!always.for_output(Some(Path::new("out.txt"))).enabled);
    }

    #[test]
    fn byte_styles_cover_categories() {
        assert_eq!(byte_style(0x00), BRIGHT_BLACK);
        assert_eq!(byte_style(b'\n'), CYAN);
        assert_eq!(byte_style(b'\t'), CYAN);
        assert_eq!(byte_style(b'A'), GREEN);
        assert_eq!(byte_style(b' '), GREEN);
        assert_eq!(byte_style(0x01), MAGENTA);
        assert_eq!(byte_style(0x7f), MAGENTA);
        assert_eq!(byte_style(0xff), "");
    }

    #[test]
    fn disabled_palette_emits_empty_codes() {
        let off = Palette::disabled();
        assert_eq!(off.reset(), "");
        assert_eq!(off.bold_red(), "");
        assert_eq!(off.cyan(), "");
        let on = Palette::new(true);
        assert_eq!(on.reset(), RESET);
        assert_eq!(on.bold_red(), BOLD_RED);
        assert_eq!(on.cyan(), CYAN);
    }
}
