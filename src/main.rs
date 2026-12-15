mod cli;

use std::process::ExitCode;

use clap::Parser;

use cli::{Cli, Command};

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => error.exit(),
    };

    run(cli.command)
}

fn run(command: Command) -> ExitCode {
    match command {
        Command::System => not_implemented("system"),
        Command::Cpu => not_implemented("cpu"),
        Command::Memory => not_implemented("memory"),
        Command::Processes(_) => not_implemented("processes"),
        Command::Process(_) => not_implemented("process inspect"),
    }
}

/// Report that a recognized command has no handler yet.
///
/// Exits with failure because no report was produced. Command handlers are
/// implemented in later milestone issues.
fn not_implemented(command: &str) -> ExitCode {
    eprintln!("orbit: `{command}` is not implemented yet");
    ExitCode::FAILURE
}
