use std::process::{Command, Output};

fn orbit(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_orbit"))
        .args(args)
        .output()
        .expect("failed to run orbit")
}

#[test]
fn top_level_help_writes_to_stdout() {
    let output = orbit(&["--help"]);

    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage: orbit <COMMAND>"));
    assert!(stdout.contains("--help"));
    assert!(stdout.contains("--version"));
}

#[test]
fn version_writes_one_line_to_stdout() {
    let output = orbit(&["--version"]);

    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("orbit {}", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn per_command_help_writes_to_stdout() {
    for args in [
        &["system", "--help"][..],
        &["cpu", "--help"][..],
        &["memory", "--help"][..],
        &["processes", "--help"][..],
        &["process", "--help"][..],
        &["process", "inspect", "--help"][..],
    ] {
        let output = orbit(args);
        assert_eq!(output.status.code(), Some(0), "args: {args:?}");
        assert!(output.stderr.is_empty(), "args: {args:?}");
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("Usage: orbit"),
            "args: {args:?}"
        );
    }
}

#[test]
fn no_arguments_is_a_short_usage_error_on_stderr() {
    let output = orbit(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Usage: orbit <COMMAND>"));
    assert!(!stderr.contains("Commands:"));
}

#[test]
fn undocumented_commands_and_short_aliases_are_usage_errors() {
    for args in [
        &["watch"][..],
        &["disk"][..],
        &["network"][..],
        &["-h"][..],
        &["-V"][..],
    ] {
        let output = orbit(args);
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert!(output.stdout.is_empty(), "args: {args:?}");
        assert!(!output.stderr.is_empty(), "args: {args:?}");
    }
}
