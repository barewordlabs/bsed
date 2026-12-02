mod args;
mod assembly;
mod bindings;
mod dump;
mod files;
mod input;
mod language;
pub mod platform;
mod rewrite;
mod script;
mod search;
mod symbols;

use std::{
    ffi::OsString,
    io::{self, BufWriter, Write},
    process::ExitCode,
};

use anyhow::Result;
use args::{Cli, Command};
use clap::{CommandFactory, FromArgMatches};

pub fn main() -> ExitCode {
    let mut stdout = BufWriter::new(io::stdout().lock());
    let mut stderr = io::stderr().lock();
    ExitCode::from(run_argv(
        std::env::args_os().collect(),
        &mut stdout,
        &mut stderr,
    ))
}

pub fn run_argv(mut argv: Vec<OsString>, stdout: &mut dyn Write, stderr: &mut dyn Write) -> u8 {
    // The default invocation has the same parser and help as 'carve search'.
    if let Some(first) = argv.get(1) {
        let known = first.to_str().is_some_and(|name| {
            matches!(name, "-h" | "--help" | "-V" | "--version" | "help")
                || Cli::command().find_subcommand(name).is_some()
        });
        if !known {
            argv.insert(1, "search".into());
        }
    }
    let matches = match Cli::command().try_get_matches_from(argv) {
        Ok(matches) => matches,
        Err(error) => {
            let code = error.exit_code() as u8;
            let text = error.render();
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
            let text = error.render();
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
    let result = execute(cli.command, stdout, stderr).and_then(|code| {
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
            let _ = writeln!(stderr, "carve: {error:#}");
            2
        }
    }
}

fn execute(command: Command, out: &mut dyn Write, err: &mut dyn Write) -> Result<u8> {
    match command {
        Command::Search(args) => return search::run(args, false, out, err),
        Command::Extract(args) => return search::run(args, true, out, err),
        Command::Dump(args) => dump::run(args, out)?,
        Command::Undump(args) => dump::reverse(args, out)?,
        Command::Diff(args) => return rewrite::delta::diff(args, out),
        Command::Apply(args) => rewrite::delta::apply(args, out)?,
        Command::Patch(args) => rewrite::patch(args, out)?,
        Command::Run(args) => rewrite::run(args, out)?,
        Command::Check(args) => language::check(args)?,
        Command::Fmt(args) => language::format(args, out)?,
        Command::Completions(args) => {
            let mut cmd = Cli::command();
            clap_complete::generate(args.shell, &mut cmd, "carve", out);
        }
    }
    Ok(0)
}
