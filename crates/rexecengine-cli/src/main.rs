//! `rexecenginectl` with no recompiled game in it: guest code runs through the interpreter.

fn main() -> std::process::ExitCode {
    rexecengine_cli::main_with(&[])
}
