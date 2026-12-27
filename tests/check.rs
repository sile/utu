//! Tests for the `utu check` subcommand.

use std::path::PathBuf;
use std::process::Command;

fn utu() -> Command {
    Command::new(env!("CARGO_BIN_EXE_utu"))
}

/// Writes a scratch document under `target/` and returns its path, named
/// with the test's `name` so that two tests never share a file.
fn write(name: &str, text: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("check");
    std::fs::create_dir_all(&dir).expect("create scratch directory");
    let path = dir.join(name);
    std::fs::write(&path, text).expect("write scratch document");
    path
}

/// Runs `utu check <path>` with the working directory set to the scratch
/// directory, so that the path is the `DocumentPath` the library knows it
/// by.
fn check(name: &str) -> std::process::Output {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("check");
    utu()
        .current_dir(dir)
        .args(["check", name])
        .output()
        .expect("run utu check")
}

#[test]
fn a_valid_document_checks_silently() {
    write(
        "valid.json",
        r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛"]}]"#,
    );

    let output = check("valid.json");

    assert!(output.status.success(), "output: {output:?}");
    assert!(output.stdout.is_empty(), "stdout: {output:?}");
    assert!(output.stderr.is_empty(), "stderr: {output:?}");
}

#[test]
fn a_document_naming_a_missing_item_fails_with_utuls_message() {
    write(
        "dangling.json",
        r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛"]},
            {"type":"rendering","name":"main","item":"ghost"}]"#,
    );

    let output = check("dangling.json");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("which no document has"), "stderr: {stderr}");
}

#[test]
fn a_document_that_is_not_json_fails_naming_the_file() {
    write("broken.json", "not json");

    let output = check("broken.json");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("broken.json"), "stderr: {stderr}");
}

#[test]
fn a_missing_file_fails_naming_the_file() {
    let output = check("absent.json");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("absent.json"), "stderr: {stderr}");
}

#[test]
fn a_document_reaching_another_document_checks_it_too() {
    write(
        "shared.json",
        r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛"]}]"#,
    );
    write(
        "uses_shared.json",
        r#"[{"utul":"0.1"},{"type":"composition","name":"scene",
            "width":1,"height":1,"placements":[{"item":"dot@shared.json"}]}]"#,
    );

    let output = check("uses_shared.json");

    assert!(output.status.success(), "output: {output:?}");
}

#[test]
fn a_reference_to_an_absent_document_fails() {
    write(
        "uses_absent.json",
        r#"[{"utul":"0.1"},{"type":"composition","name":"scene",
            "width":1,"height":1,"placements":[{"item":"dot@nowhere.json"}]}]"#,
    );

    let output = check("uses_absent.json");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("nowhere.json"), "stderr: {stderr}");
}

#[test]
fn check_help_prints_that_commands_help() {
    let output = utu()
        .args(["check", "--help"])
        .output()
        .expect("run utu check --help");

    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert!(help.contains("Usage: utu ... check"), "help was: {help}");
}

#[test]
fn check_without_a_file_fails() {
    let output = utu().arg("check").output().expect("run utu check");

    assert!(!output.status.success());
}
