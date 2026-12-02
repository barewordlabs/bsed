fn main() -> std::process::ExitCode {
    #[cfg(feature = "builtin-isa")]
    bsed_isa::register();
    bsed_cli::main()
}
