mod args;
mod asm;
mod asm_diag;
mod assembly;
mod bindings;
mod cheatsheet;
mod color;
mod container;
mod diagnostic;
mod dump;
mod files;
mod info;
mod input;
mod language;
#[doc(hidden)]
pub mod platform;
mod rewrite;
mod script;
mod search;
mod strings;
mod symbols;

use std::{
    ffi::OsString,
    io::{self, BufWriter, IsTerminal, Write},
    process::ExitCode,
};

use anyhow::Result;
use args::{Cli, Command};
use clap::{CommandFactory, FromArgMatches};
use color::{ColorChoice, ColorConfig};

pub fn main() -> ExitCode {
    let stdout_tty = io::stdout().is_terminal();
    let stderr_tty = io::stderr().is_terminal();
    let mut stdout = BufWriter::with_capacity(64 * 1024, io::stdout().lock());
    let mut stderr = io::stderr().lock();
    ExitCode::from(run_argv_with_tty(
        std::env::args_os().collect(),
        &mut stdout,
        &mut stderr,
        stdout_tty,
        stderr_tty,
    ))
}

fn early_color_config(argv: &[OsString], stdout_tty: bool, stderr_tty: bool) -> ColorConfig {
    let mut choice = ColorChoice::Auto;
    let mut no_colors = false;
    let mut idx = 1;
    while idx < argv.len() {
        let Some(arg) = argv[idx].to_str() else {
            idx += 1;
            continue;
        };
        if arg == "--" {
            break;
        }
        match arg {
            "--no-colors" | "--no-color" => no_colors = true,
            "--color=always" => choice = ColorChoice::Always,
            "--color=never" => choice = ColorChoice::Never,
            "--color=auto" => choice = ColorChoice::Auto,
            "--color" => {
                if let Some(val) = argv.get(idx + 1).and_then(|s| s.to_str()) {
                    match val {
                        "always" => choice = ColorChoice::Always,
                        "never" => choice = ColorChoice::Never,
                        "auto" => choice = ColorChoice::Auto,
                        _ => {}
                    }
                    idx += 1;
                }
            }
            _ => {}
        }
        idx += 1;
    }
    ColorConfig::with_tty(choice, no_colors, stdout_tty, stderr_tty)
}

pub fn run_argv(argv: Vec<OsString>, stdout: &mut dyn Write, stderr: &mut dyn Write) -> u8 {
    run_argv_with_tty(argv, stdout, stderr, false, false)
}

fn run_argv_with_tty(
    mut argv: Vec<OsString>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
    stdout_tty: bool,
    stderr_tty: bool,
) -> u8 {
    if argv.len() == 2 && matches!(argv[1].to_str(), Some("-V" | "--version")) {
        let _ = writeln!(stdout, "bsed {}", env!("CARGO_PKG_VERSION"));
        return 0;
    }
    platform::publish::init_umask();
    // The default invocation has the same parser and help as 'bsed search'.
    // Skip leading global color flags so `bsed --no-colors dump file` still
    // dispatches to `dump` rather than injecting `search`.
    let mut first_index = 1;
    while let Some(arg) = argv.get(first_index).and_then(|s| s.to_str()) {
        if matches!(arg, "--no-colors" | "--no-color") || arg.starts_with("--color=") {
            first_index += 1;
        } else if arg == "--color" {
            first_index += 2;
        } else {
            break;
        }
    }
    let early_color = early_color_config(&argv, stdout_tty, stderr_tty);
    let clap_color = if early_color.stdout().enabled {
        clap::ColorChoice::Always
    } else {
        clap::ColorChoice::Never
    };
    let cmd = Cli::command().color(clap_color);
    if let Some(first) = argv.get(first_index) {
        let known = first.to_str().is_some_and(|name| {
            matches!(name, "-h" | "--help" | "-V" | "--version" | "help")
                || cmd.find_subcommand(name).is_some()
        });
        if !known {
            argv.insert(first_index, "search".into());
        }
    }
    let matches = match cmd.try_get_matches_from(argv) {
        Ok(matches) => matches,
        Err(error) => {
            let code = error.exit_code() as u8;
            let text = if error.use_stderr() && early_color.stderr().enabled
                || !error.use_stderr() && early_color.stdout().enabled
            {
                error.render().ansi().to_string()
            } else {
                error.render().to_string()
            };
            if error.use_stderr() {
                let _ = write!(stderr, "{text}");
            } else {
                let _ = write!(stdout, "{text}");
            }
            let _ = stdout.flush();
            return code;
        }
    };
    let mut cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(error) => {
            let code = error.exit_code() as u8;
            let text = if error.use_stderr() && early_color.stderr().enabled
                || !error.use_stderr() && early_color.stdout().enabled
            {
                error.render().ansi().to_string()
            } else {
                error.render().to_string()
            };
            if error.use_stderr() {
                let _ = write!(stderr, "{text}");
            } else {
                let _ = write!(stdout, "{text}");
            }
            let _ = stdout.flush();
            return code;
        }
    };
    if let Some((_, sub)) = matches.subcommand() {
        match &mut cli.command {
            Command::Search(a) | Command::Extract(a) => a.order_inputs(sub),
            Command::Run(a) => a.order_inputs(sub),
            _ => {}
        }
    }
    let color = ColorConfig::with_tty(cli.color, cli.no_colors, stdout_tty, stderr_tty);
    let result = execute(cli.command, color, stdout, stderr).and_then(|code| {
        stdout.flush()?;
        Ok(code)
    });
    match result {
        Ok(code) => code,
        Err(error)
            if error
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) =>
        {
            0
        }
        Err(error) => {
            let _ = diagnostic::render_error(&error, color.stderr(), stderr);
            2
        }
    }
}

fn execute(
    command: Command,
    color: ColorConfig,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<u8> {
    match command {
        Command::Search(args) => return search::run(args, false, color, out, err),
        Command::Extract(args) => return search::run(args, true, color, out, err),
        Command::Asm(args) => asm::run_asm(args, color, out)?,
        Command::Disasm(args) => asm::run_disasm(args, color, out)?,
        Command::Info(args) => info::run(args, color, out)?,
        Command::Strings(args) => return strings::run(args, color, out, err),
        Command::Dump(args) => dump::run(args, color, out)?,
        Command::Undump(args) => dump::reverse(args, out)?,
        Command::Diff(args) => return rewrite::delta::diff(args, color, out),
        Command::Apply(args) => rewrite::delta::apply(args, color, out)?,
        Command::Patch(args) => rewrite::patch(args, color, out)?,
        Command::Run(args) => rewrite::run(args, color, out)?,
        Command::Check(args) => language::check(args)?,
        Command::Fmt(args) => language::format(args, out)?,
        Command::Cheatsheet(args) => cheatsheet::run(args.topic, color, out)?,
        Command::Completions(args) => {
            let mut cmd = Cli::command();
            clap_complete::generate(args.shell, &mut cmd, "bsed", out);
        }
    }
    Ok(0)
}
