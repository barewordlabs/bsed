fn main() -> std::process::ExitCode {
    #[cfg(feature = "builtin-isa")]
    carve_isa::register();
    carve_cli::main()
}
