//! Thin executable for the shared server CLI and supervisor library.
fn main() -> std::process::ExitCode {
    nokor_platform::prepare_main_stack();
    nokor_server::main()
}
