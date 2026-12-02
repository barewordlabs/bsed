use std::process::ExitCode;

fn main() -> ExitCode {
    bsed_all_isas::register();
    bsed_cli::main()
}
