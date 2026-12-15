//! Command-line interface definitions.
//!
//! This module owns argument parsing and help/version generation only. Command
//! execution belongs to the caller.

use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};

/// Inspect Linux system and process information.
#[derive(Debug, Parser)]
#[command(
    name = "orbit",
    version,
    about = "Inspect Linux system and process information",
    disable_help_subcommand = true,
    disable_help_flag = true,
    disable_version_flag = true,
    arg_required_else_help = false
)]
pub struct Cli {
    /// Print help.
    #[arg(long, action = ArgAction::Help, global = true)]
    help: Option<bool>,

    /// Print version.
    #[arg(long, action = ArgAction::Version)]
    version: Option<bool>,

    #[command(subcommand)]
    pub command: Command,
}

/// The documented command hierarchy.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Show a one-shot system overview.
    System,

    /// Show CPU utilization and logical CPU information.
    Cpu,

    /// Show RAM and swap information.
    Memory,

    /// List processes with sorting, filtering, and a display limit.
    Processes(ProcessesArgs),

    /// Inspect a single process.
    Process(ProcessArgs),
}

/// Options for `orbit processes`.
#[derive(Debug, Args)]
pub struct ProcessesArgs {
    /// Sort field: `memory` (RSS, descending) or `pid` (ascending).
    #[arg(long, value_enum, value_name = "FIELD", default_value = "memory")]
    pub sort: SortField,

    /// Maximum number of rows to display.
    #[arg(long, value_name = "N", default_value_t = 20)]
    pub limit: u32,

    /// Filter by process name (case-insensitive substring).
    #[arg(long, value_name = "TEXT")]
    pub name: Option<String>,
}

/// Supported `orbit processes --sort` fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SortField {
    /// Sort by resident memory (RSS), descending.
    Memory,

    /// Sort by PID, ascending.
    Pid,
}

/// Subcommands for `orbit process`.
#[derive(Debug, Args)]
#[command(arg_required_else_help = false)]
pub struct ProcessArgs {
    #[command(subcommand)]
    pub action: ProcessAction,
}

/// Actions available under `orbit process`.
#[derive(Debug, Subcommand)]
pub enum ProcessAction {
    /// Show detailed, read-only information about one process.
    Inspect {
        /// Process ID (PID).
        #[arg(value_name = "PID")]
        pid: u32,
    },
}

#[cfg(test)]
mod tests {
    use clap::error::ErrorKind;

    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(args)
    }

    fn parse_error(args: &[&str]) -> clap::Error {
        match parse(args) {
            Ok(_) => panic!("expected parsing to fail for {args:?}"),
            Err(error) => error,
        }
    }

    fn help_text(args: &[&str]) -> String {
        let error = parse_error(args);
        assert_eq!(error.kind(), ErrorKind::DisplayHelp, "args: {args:?}");
        assert_eq!(error.exit_code(), 0, "args: {args:?}");
        assert!(!error.use_stderr(), "help must use stdout: {args:?}");
        error.to_string()
    }

    #[test]
    fn parses_every_documented_command() {
        assert!(matches!(
            parse(&["orbit", "system"]).map(|cli| cli.command),
            Ok(Command::System)
        ));
        assert!(matches!(
            parse(&["orbit", "cpu"]).map(|cli| cli.command),
            Ok(Command::Cpu)
        ));
        assert!(matches!(
            parse(&["orbit", "memory"]).map(|cli| cli.command),
            Ok(Command::Memory)
        ));
        assert!(matches!(
            parse(&["orbit", "processes"]).map(|cli| cli.command),
            Ok(Command::Processes(_))
        ));
    }

    #[test]
    fn processes_uses_documented_defaults() {
        let cli = parse(&["orbit", "processes"]).expect("processes should parse");

        match cli.command {
            Command::Processes(args) => {
                assert_eq!(args.sort, SortField::Memory);
                assert_eq!(args.limit, 20);
                assert_eq!(args.name, None);
            }
            other => panic!("expected processes command, got {other:?}"),
        }
    }

    #[test]
    fn processes_accepts_documented_options() {
        let cli = parse(&[
            "orbit",
            "processes",
            "--sort",
            "pid",
            "--limit",
            "5",
            "--name",
            "firefox",
        ])
        .expect("documented options should parse");

        match cli.command {
            Command::Processes(args) => {
                assert_eq!(args.sort, SortField::Pid);
                assert_eq!(args.limit, 5);
                assert_eq!(args.name.as_deref(), Some("firefox"));
            }
            other => panic!("expected processes command, got {other:?}"),
        }
    }

    #[test]
    fn parses_nested_process_inspect() {
        let cli =
            parse(&["orbit", "process", "inspect", "1234"]).expect("process inspect should parse");

        match cli.command {
            Command::Process(ProcessArgs {
                action: ProcessAction::Inspect { pid },
            }) => assert_eq!(pid, 1234),
            other => panic!("expected process inspect command, got {other:?}"),
        }
    }

    #[test]
    fn top_level_help_lists_only_documented_commands() {
        let text = help_text(&["orbit", "--help"]);

        for command in ["system", "cpu", "memory", "processes", "process"] {
            assert!(text.contains(command), "help is missing {command}: {text}");
        }
        for undocumented in [
            "watch",
            "disk",
            "network",
            "--json",
            "--filter",
            "--no-color",
            "--interval",
        ] {
            assert!(
                !text.contains(undocumented),
                "help advertises {undocumented}: {text}"
            );
        }
        assert!(text.contains("--help"));
        assert!(text.contains("--version"));
        assert!(
            !text
                .split_whitespace()
                .any(|token| token == "-h" || token == "-V"),
            "help advertises a short alias: {text}"
        );
    }

    #[test]
    fn per_command_help_is_available_on_stdout() {
        assert!(help_text(&["orbit", "system", "--help"]).contains("Usage: orbit system"));
        assert!(help_text(&["orbit", "cpu", "--help"]).contains("Usage: orbit cpu"));
        assert!(help_text(&["orbit", "memory", "--help"]).contains("Usage: orbit memory"));

        let processes_help = help_text(&["orbit", "processes", "--help"]);
        assert!(processes_help.contains("Usage: orbit processes [OPTIONS]"));
        for option in ["--sort", "--limit", "--name"] {
            assert!(
                processes_help.contains(option),
                "processes help is missing {option}: {processes_help}"
            );
        }

        let process_help = help_text(&["orbit", "process", "--help"]);
        assert!(process_help.contains("Usage: orbit process <COMMAND>"));
        assert!(process_help.contains("inspect"));

        let inspect_help = help_text(&["orbit", "process", "inspect", "--help"]);
        assert!(inspect_help.contains("Usage: orbit process inspect <PID>"));
    }

    #[test]
    fn version_writes_one_line_to_stdout() {
        let error = parse_error(&["orbit", "--version"]);

        assert_eq!(error.kind(), ErrorKind::DisplayVersion);
        assert_eq!(error.exit_code(), 0);
        assert!(!error.use_stderr());
        assert_eq!(
            error.to_string().trim(),
            format!("orbit {}", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn no_arguments_is_a_short_usage_error() {
        let error = parse_error(&["orbit"]);

        assert_eq!(error.kind(), ErrorKind::MissingSubcommand);
        assert_eq!(error.exit_code(), 2);
        assert!(error.use_stderr());

        let text = error.to_string();
        assert!(text.contains("Usage: orbit <COMMAND>"));
        assert!(
            !text.contains("Commands:"),
            "no arguments must not print full help: {text}"
        );
    }

    #[test]
    fn process_without_action_is_a_usage_error() {
        let error = parse_error(&["orbit", "process"]);

        assert_eq!(error.kind(), ErrorKind::MissingSubcommand);
        assert_eq!(error.exit_code(), 2);
        assert!(error.use_stderr());
        assert!(!error.to_string().contains("Commands:"));
    }

    #[test]
    fn rejects_undocumented_commands() {
        for command in ["watch", "disk", "network", "help"] {
            let error = parse_error(&["orbit", command]);
            assert_eq!(error.kind(), ErrorKind::InvalidSubcommand, "{command}");
            assert_eq!(error.exit_code(), 2, "{command}");
            assert!(error.use_stderr(), "{command}");
        }
    }

    #[test]
    fn rejects_undocumented_options_and_short_aliases() {
        for args in [
            vec!["orbit", "system", "--json"],
            vec!["orbit", "processes", "--filter", "firefox"],
            vec!["orbit", "-h"],
            vec!["orbit", "-V"],
            vec!["orbit", "system", "-h"],
            vec!["orbit", "system", "-V"],
            vec!["orbit", "system", "--version"],
        ] {
            let error = parse_error(&args);
            assert_eq!(error.kind(), ErrorKind::UnknownArgument, "{args:?}");
            assert_eq!(error.exit_code(), 2, "{args:?}");
            assert!(error.use_stderr(), "{args:?}");
        }
    }

    #[test]
    fn rejects_repeated_single_valued_options() {
        let error = parse_error(&["orbit", "processes", "--sort", "memory", "--sort", "pid"]);

        assert_eq!(error.kind(), ErrorKind::ArgumentConflict);
        assert_eq!(error.exit_code(), 2);
        assert!(error.use_stderr());
    }

    #[test]
    fn rejects_unknown_argument_after_process_inspect() {
        let error = parse_error(&["orbit", "process", "inspect", "1234", "extra"]);

        assert_eq!(error.exit_code(), 2);
        assert!(error.use_stderr());
    }
}
