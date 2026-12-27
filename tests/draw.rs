//! Tests for the `utu draw` subcommand and the `text` module.

use std::path::PathBuf;
use std::process::Command;

fn utu() -> Command {
    Command::new(env!("CARGO_BIN_EXE_utu"))
}

fn scratch_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("draw");
    std::fs::create_dir_all(&dir).expect("create scratch directory");
    dir
}

fn write(name: &str, text: &str) -> PathBuf {
    let path = scratch_dir().join(name);
    std::fs::write(&path, text).expect("write scratch document");
    path
}

fn draw(args: &[&str]) -> std::process::Output {
    utu()
        .current_dir(scratch_dir())
        .arg("draw")
        .args(args)
        .output()
        .expect("run utu draw")
}

/// A one-pixel black sprite named `a` and a white one named `b`, with a
/// rendering `main` over a timeline of three ticks: `a`, `a`, `b`.
fn timeline_doc() -> &'static str {
    r#"[{"utul":"0.1"},
        {"type":"sprite","name":"a","pixels":["⬛"]},
        {"type":"sprite","name":"b","pixels":["⬜"]},
        {"type":"timeline","name":"anim","frames":[{"item":"a","duration":2},{"item":"b"}]},
        {"type":"rendering","name":"main","item":"anim","timescale":1000}]"#
}

#[test]
fn a_still_picture_is_drawn_as_half_block_rows() {
    write(
        "still.json",
        r#"[{"utul":"0.1"},
            {"type":"sprite","name":"dot","pixels":["⬛⬜","⬜⬛"]},
            {"type":"rendering","name":"main","item":"dot"}]"#,
    );

    let output = draw(&["still.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    // One row of two cells: the first is black on top and blank below, the
    // second blank on top and black below. A blank half is written white so
    // that the lower half is not the terminal's default foreground.
    assert_eq!(
        stdout,
        "\x1b[0;38;2;255;255;255;48;2;0;0;0m▄\x1b[0;38;2;0;0;0;48;2;255;255;255m▄\x1b[0m\n"
    );
}

#[test]
fn every_tick_of_a_timeline_is_printed_with_a_blank_line_between() {
    write("tl.json", timeline_doc());

    let output = draw(&["tl.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    let frames: Vec<&str> = stdout.split("\n\n").collect();
    assert_eq!(frames.len(), 3, "stdout: {stdout:?}");
    // Ticks 0 and 1 are the black sprite; tick 2 is the blank one.
    assert!(frames[0].contains("48;2;0;0;0"), "frame: {:?}", frames[0]);
    assert!(frames[1].contains("48;2;0;0;0"), "frame: {:?}", frames[1]);
    assert!(!frames[2].contains("48;2;0;0;0"), "frame: {:?}", frames[2]);
    assert!(stdout.ends_with("\n"), "stdout: {stdout:?}");
}

#[test]
fn full_block_writes_each_pixel_as_two_blocks() {
    write(
        "full.json",
        r#"[{"utul":"0.1"},
            {"type":"sprite","name":"dot","pixels":["⬛⬜"]},
            {"type":"rendering","name":"main","item":"dot"}]"#,
    );

    let output = draw(&["-f", "full.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert_eq!(stdout, "\x1b[0;38;2;0;0;0m██\x1b[0m  \x1b[0m\n");
}

#[test]
fn the_default_item_is_main() {
    write("main_default.json", timeline_doc());

    let output = draw(&["main_default.json"]);

    assert!(output.status.success(), "output: {output:?}");
}

#[test]
fn the_item_option_names_the_drawn_item() {
    write("item.json", timeline_doc());

    let output = draw(&["-i", "anim", "item.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert_eq!(stdout.split("\n\n").count(), 3, "stdout: {stdout:?}");
}

#[test]
fn an_alias_is_followed_to_the_item_it_names() {
    write(
        "alias.json",
        r#"[{"utul":"0.1"},
            {"type":"sprite","name":"dot","pixels":["⬛"]},
            {"type":"alias","name":"al","item":"dot"}]"#,
    );

    let output = draw(&["-i", "al", "alias.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert!(stdout.contains("48;2;0;0;0"), "stdout: {stdout:?}");
}

#[test]
fn a_palette_is_refused_as_an_item() {
    write(
        "pal.json",
        r##"[{"utul":"0.1"},
            {"type":"sprite","name":"dot","pixels":["⬛"]},
            {"type":"palette","name":"p","colors":[{"ink":"#ff0000"}]},
            {"type":"rendering","name":"main","item":"dot","palettes":["p"]}]"##,
    );

    let output = draw(&["-i", "p", "pal.json"]);

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("palette"), "stderr: {stderr}");
}

#[test]
fn an_unknown_item_is_an_error() {
    write("unknown.json", timeline_doc());

    let output = draw(&["-i", "nope", "unknown.json"]);

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("nope"), "stderr: {stderr}");
}

#[test]
fn a_picture_of_length_zero_is_an_error_and_prints_nothing() {
    write(
        "empty.json",
        r#"[{"utul":"0.1"},
            {"type":"timeline","name":"t","frames":[]},
            {"type":"rendering","name":"main","item":"t"}]"#,
    );

    let output = draw(&["empty.json"]);

    assert!(!output.status.success());
    assert!(output.stdout.is_empty(), "stdout: {output:?}");
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("tick"), "stderr: {stderr}");
}

#[test]
fn draw_help_prints_that_commands_help() {
    let output = utu()
        .args(["draw", "--help"])
        .output()
        .expect("run utu draw --help");

    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert!(help.contains("Usage: utu ... draw"), "help was: {help}");
}

#[test]
fn draw_does_not_sleep_when_stdout_is_not_a_terminal() {
    // The timescale is one tick a second: sleeping would take seconds.
    write(
        "slow.json",
        r#"[{"utul":"0.1"},
            {"type":"timeline","name":"t","frames":[
                {"item":"dot"},{"item":"dot"},{"item":"dot"},{"item":"dot"}]},
            {"type":"sprite","name":"dot","pixels":["⬛"]},
            {"type":"rendering","name":"main","item":"t","timescale":1}]"#,
    );

    let started = std::time::Instant::now();
    let output = draw(&["slow.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert!(
        started.elapsed() < std::time::Duration::from_secs(1),
        "slept while stdout was not a terminal"
    );
}

#[test]
fn to_terminal_frame_of_a_two_by_two_frame() {
    let size = utul::Size::new(2, 2);
    let mut frame = utul::Frame::new(size);
    frame.pixels[0] = utul::Rgba::BLACK;
    frame.pixels[3] = utul::Rgba::BLACK;

    let cells = utu::to_terminal_frame(&frame, utu::TerminalCellStyle::HalfBlock);

    // The top-left pixel is black and the bottom-right black too: the first
    // cell has black above and nothing below, the second nothing above and
    // black below.
    let at = |row, col| {
        cells
            .chars()
            .find(|(pos, _)| pos.row == row && pos.col == col)
            .map(|(_, ch)| ch)
            .expect("the cell is in the frame")
    };
    let mut first = tuinix::Style::new();
    first.bg_color = Some(tuinix::Color::Rgb(0, 0, 0));
    first.fg_color = Some(tuinix::Color::Rgb(255, 255, 255));
    let mut second = tuinix::Style::new();
    second.fg_color = Some(tuinix::Color::Rgb(0, 0, 0));
    second.bg_color = Some(tuinix::Color::Rgb(255, 255, 255));
    assert_eq!(at(0, 0).style(), first);
    assert_eq!(at(0, 1).style(), second);
}
