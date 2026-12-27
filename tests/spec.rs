//! Tests for the `utu spec` subcommand.

use std::process::Command;

fn utu() -> Command {
    Command::new(env!("CARGO_BIN_EXE_utu"))
}

#[test]
fn spec_prints_the_utul_specification() {
    let output = utu().arg("spec").output().expect("run utu spec");

    assert!(
        output.status.success(),
        "utu spec exited with {:?}",
        output.status
    );
    assert_eq!(
        String::from_utf8(output.stdout).expect("stdout is UTF-8"),
        utul::SPEC
    );
}

#[test]
fn spec_help_prints_that_commands_help_not_the_spec() {
    let output = utu()
        .args(["spec", "--help"])
        .output()
        .expect("run utu spec --help");

    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert!(help.contains("Usage: utu ... spec"), "help was: {help}");
    assert!(!help.contains("# The utul language"), "help was: {help}");
}

#[test]
fn spec_takes_no_arguments() {
    let output = utu()
        .args(["spec", "unexpected"])
        .output()
        .expect("run utu spec");

    assert!(
        !output.status.success(),
        "utu spec with an extra argument must fail"
    );
}
