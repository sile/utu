//! Tests for the `utu fmt` subcommand and the `document` module.

use std::path::PathBuf;
use std::process::Command;

fn utu() -> Command {
    Command::new(env!("CARGO_BIN_EXE_utu"))
}

fn scratch_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fmt");
    std::fs::create_dir_all(&dir).expect("create scratch directory");
    dir
}

fn write(name: &str, text: &str) -> PathBuf {
    let path = scratch_dir().join(name);
    std::fs::write(&path, text).expect("write scratch document");
    path
}

fn read(name: &str) -> String {
    std::fs::read_to_string(scratch_dir().join(name)).expect("read scratch document")
}

fn fmt(args: &[&str]) -> std::process::Output {
    utu()
        .current_dir(scratch_dir())
        .arg("fmt")
        .args(args)
        .output()
        .expect("run utu fmt")
}

/// A document written on one line, with no spaces after `,` and `:`.
const COMPACT: &str = r#"[{"utul":"0.1"},{"type":"sprite","name":"dot","pixels":["⬛"]}]"#;

/// How `COMPACT` is written by utul's `DisplayJson` with a two-space indent
/// and spacing, followed by a newline.
const PRETTY: &str = "[\n  { \"utul\": \"0.1\" },\n  {\n    \"type\": \"sprite\",\n    \"name\": \"dot\",\n    \"pixels\": [\n      \"⬛\"\n    ]\n  }\n]\n";

#[test]
fn a_compact_document_is_rewritten_pretty_in_place() {
    write("compact.json", COMPACT);

    let output = fmt(&["compact.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert!(output.stdout.is_empty(), "stdout: {output:?}");
    assert!(output.stderr.is_empty(), "stderr: {output:?}");
    assert_eq!(read("compact.json"), PRETTY);
}

#[test]
fn formatting_a_pretty_document_leaves_it_unchanged() {
    write("pretty.json", PRETTY);

    let output = fmt(&["pretty.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert_eq!(read("pretty.json"), PRETTY);
}

#[test]
fn several_files_are_formatted_in_one_invocation() {
    write("one.json", COMPACT);
    write("two.json", COMPACT);

    let output = fmt(&["one.json", "two.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert_eq!(read("one.json"), PRETTY);
    assert_eq!(read("two.json"), PRETTY);
}

#[test]
fn a_file_that_does_not_parse_fails_naming_the_file_and_is_left_alone() {
    write("broken.json", "not json");

    let output = fmt(&["broken.json"]);

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("broken.json"), "stderr: {stderr}");
    assert_eq!(read("broken.json"), "not json");
}

#[test]
fn a_missing_file_fails_naming_the_file() {
    let output = fmt(&["absent.json"]);

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("absent.json"), "stderr: {stderr}");
}

#[test]
fn one_failing_file_does_not_stop_the_others() {
    write("ok.json", COMPACT);
    write("bad.json", "not json");

    let output = fmt(&["bad.json", "ok.json"]);

    assert!(!output.status.success());
    assert_eq!(read("ok.json"), PRETTY);
}

#[test]
fn a_reference_to_an_absent_document_is_not_followed() {
    write(
        "ref.json",
        r#"[{"utul":"0.1"},{"type":"composition","name":"scene",
            "width":1,"height":1,"placements":[{"item":"dot@nowhere.json"}]}]"#,
    );

    let output = fmt(&["ref.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert!(read("ref.json").ends_with("\n"));
}

#[test]
fn fmt_help_prints_that_commands_help() {
    let output = utu()
        .args(["fmt", "--help"])
        .output()
        .expect("run utu fmt --help");

    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert!(help.contains("Usage: utu ... fmt"), "help was: {help}");
    assert!(help.contains("<FILE> [FILE]..."), "help was: {help}");
}

#[test]
fn fmt_without_a_file_fails() {
    let output = utu().arg("fmt").output().expect("run utu fmt");

    assert!(!output.status.success());
}
