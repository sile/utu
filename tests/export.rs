//! Tests for the `utu export` subcommand.

use std::path::PathBuf;
use std::process::Command;

fn utu() -> Command {
    Command::new(env!("CARGO_BIN_EXE_utu"))
}

fn scratch_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("export");
    std::fs::create_dir_all(&dir).expect("create scratch directory");
    dir
}

fn write(name: &str, text: &str) -> PathBuf {
    let path = scratch_dir().join(name);
    std::fs::write(&path, text).expect("write scratch document");
    path
}

fn export(args: &[&str]) -> std::process::Output {
    utu()
        .current_dir(scratch_dir())
        .arg("export")
        .args(args)
        .output()
        .expect("run utu export")
}

/// A 2x2 sprite `dot` with a black top-left pixel and the rest transparent,
/// and a rendering `main` over it.
fn transparent_doc() -> &'static str {
    r#"[{"utul":"0.1"},
        {"type":"sprite","name":"dot","pixels":["⬛⬜","⬜⬜"]},
        {"type":"rendering","name":"main","item":"dot"}]"#
}

/// A one-pixel black sprite `a` and a white one `b`, with a rendering `main`
/// over a timeline of three ticks: `a`, `a`, `b`.
fn timeline_doc() -> &'static str {
    r#"[{"utul":"0.1"},
        {"type":"sprite","name":"a","pixels":["⬛"]},
        {"type":"sprite","name":"b","pixels":["⬜"]},
        {"type":"timeline","name":"anim","frames":[{"item":"a","duration":2},{"item":"b"}]},
        {"type":"rendering","name":"main","item":"anim","timescale":1000}]"#
}

#[test]
fn a_still_is_written_as_a_plain_png_with_the_default_name() {
    write("still.json", transparent_doc());
    let path = scratch_dir().join("main@still.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["still.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let bytes = std::fs::read(&path).expect("the PNG is written");
    assert_eq!(
        &bytes[..8],
        &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
        "a PNG signature"
    );
    let image = nopng::decode_image(&bytes).expect("the PNG decodes");
    // Each pixel is an 8 by 8 block by default, so 2 by 2 becomes 16 by 16.
    assert_eq!(image.width.get(), 16);
    assert_eq!(image.height.get(), 16);
    assert_eq!(image.pixel_format, nopng::PixelFormat::Rgba8);
    // The top-left pixel is black and the rest transparent, kept as drawn:
    // a blank cell is fully transparent, and the alpha is written as it is.
    let pixel = &image.pixels[0..4];
    assert_eq!(pixel, &[0, 0, 0, 255]);
    let right_top = &image.pixels[(8 * 4)..(8 * 4 + 4)];
    assert_eq!(right_top, &[0, 0, 0, 0]);
    let below = &image.pixels[(16 * 8) * 4..(16 * 8) * 4 + 4];
    assert_eq!(below, &[0, 0, 0, 0]);
}

#[test]
fn transparent_pixels_are_written_with_alpha_zero() {
    write("alpha.json", transparent_doc());

    let output = export(&["--out", "alpha_out.png", "alpha.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let bytes = std::fs::read(scratch_dir().join("alpha_out.png")).expect("read the PNG");
    let image = nopng::decode_image(&bytes).expect("the PNG decodes");
    let rgba = nopng::reformat_pixels(
        &image.pixel_format,
        &image.pixels,
        &nopng::PixelFormat::Rgba8,
    )
    .expect("reformat to RGBA8");
    let alphas: Vec<u8> = rgba.chunks(4).map(|p| p[3]).collect();
    // 2 by 2 pixels at 8 by 8 each: the top-left block opaque, the rest not.
    assert_eq!(alphas[0], 255);
    assert_eq!(alphas[7], 255);
    assert_eq!(alphas[8], 0);
    assert_eq!(alphas[16 * 8], 0);
    assert_eq!(alphas.len(), 16 * 16);
}

#[test]
fn a_multi_tick_picture_is_written_as_an_animated_png() {
    write("anim.json", timeline_doc());
    let path = scratch_dir().join("main@anim.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["anim.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let bytes = std::fs::read(&path).expect("read the APNG");
    let animation = nopng::decode_animation(&bytes).expect("the APNG decodes");
    assert_eq!(animation.frames.len(), 3);
    assert_eq!(animation.play_count, nopng::PlayCount::Infinite);
    let expected_delay = nopng::Delay {
        num: 1,
        den: std::num::NonZeroU16::new(1000).expect("1000 is non-zero"),
    };
    for frame in &animation.frames {
        assert_eq!(frame.delay, expected_delay);
    }
}

#[test]
fn the_scale_option_sets_the_block_size() {
    write("scaled.json", transparent_doc());
    let path = scratch_dir().join("scaled_out.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["--scale", "3", "--out", "scaled_out.png", "scaled.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let bytes = std::fs::read(&path).expect("read the PNG");
    let image = nopng::decode_image(&bytes).expect("the PNG decodes");
    assert_eq!(image.width.get(), 6);
    assert_eq!(image.height.get(), 6);
    // Pixel (2, 0) is in the top-left pixel's 3 by 3 block and is opaque;
    // pixel (3, 0) is the next pixel's block and is transparent.
    assert_eq!(&image.pixels[(2 * 4)..(2 * 4 + 4)], &[0, 0, 0, 255]);
    assert_eq!(&image.pixels[(3 * 4)..(3 * 4 + 4)], &[0, 0, 0, 0]);
}

#[test]
fn the_short_s_option_is_the_same_as_scale() {
    write("shortscale.json", transparent_doc());
    let path = scratch_dir().join("short_scale.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["-s", "2", "-o", "short_scale.png", "shortscale.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let bytes = std::fs::read(&path).expect("read the PNG");
    let image = nopng::decode_image(&bytes).expect("the PNG decodes");
    assert_eq!(image.width.get(), 4);
    assert_eq!(image.height.get(), 4);
}

#[test]
fn a_scale_of_zero_is_an_error_and_writes_nothing() {
    write("zeroscale.json", transparent_doc());
    let path = scratch_dir().join("zero_scale.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["-s", "0", "-o", "zero_scale.png", "zeroscale.json"]);

    assert!(!output.status.success());
    assert!(!path.exists(), "no file is written");
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("scale"), "stderr: {stderr}");
}

#[test]
fn the_out_option_names_the_written_file() {
    write("outname.json", transparent_doc());
    let path = scratch_dir().join("custom-name.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["--out", "custom-name.png", "outname.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert!(path.exists(), "the --out file is written");
}

#[test]
fn the_short_o_option_is_the_same_as_out() {
    write("shortout.json", transparent_doc());
    let path = scratch_dir().join("short-name.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["-o", "short-name.png", "shortout.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert!(path.exists(), "the -o file is written");
}

#[test]
fn the_default_name_uses_the_item_name() {
    write("named.json", transparent_doc());
    let path = scratch_dir().join("dot@named.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["-i", "dot", "named.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert!(path.exists(), "the item name is in the default file name");
}

#[test]
fn the_default_name_keeps_the_documents_directory() {
    let dir = scratch_dir().join("sub");
    std::fs::create_dir_all(&dir).expect("create subdirectory");
    std::fs::write(dir.join("cat.json"), transparent_doc()).expect("write subdirectory document");
    let path = dir.join("main@cat.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["sub/cat.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert!(path.exists(), "the file is written beside the document");
}

#[test]
fn the_item_option_names_the_exported_item() {
    write("item_export.json", timeline_doc());

    let output = export(&["-i", "anim", "--out", "item.png", "item_export.json"]);

    assert!(output.status.success(), "output: {output:?}");
    let bytes = std::fs::read(scratch_dir().join("item.png")).expect("read the APNG");
    let animation = nopng::decode_animation(&bytes).expect("the APNG decodes");
    assert_eq!(animation.frames.len(), 3);
}

#[test]
fn a_second_option_after_the_positional_is_not_the_out_value() {
    // `-i` before `<FILE>` takes its value, so `-i` does not swallow the
    // file when it comes first.
    write("order.json", timeline_doc());

    let output = export(&["-i", "anim", "order.json"]);

    assert!(output.status.success(), "output: {output:?}");
    assert!(scratch_dir().join("anim@order.png").exists());
}

#[test]
fn a_picture_of_length_zero_is_an_error_and_writes_nothing() {
    write(
        "empty.json",
        r#"[{"utul":"0.1"},
            {"type":"timeline","name":"t","frames":[]},
            {"type":"rendering","name":"main","item":"t"}]"#,
    );
    let path = scratch_dir().join("main@empty.png");
    let _ = std::fs::remove_file(&path);

    let output = export(&["empty.json"]);

    assert!(!output.status.success());
    assert!(!path.exists(), "no file is written");
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("tick"), "stderr: {stderr}");
}

#[test]
fn an_unknown_item_is_an_error() {
    write("unknown_export.json", timeline_doc());

    let output = export(&["-i", "nope", "unknown_export.json"]);

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr is UTF-8");
    assert!(stderr.contains("nope"), "stderr: {stderr}");
}

#[test]
fn export_help_prints_that_commands_help() {
    let output = utu()
        .args(["export", "--help"])
        .output()
        .expect("run utu export --help");

    assert!(output.status.success());
    let help = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert!(help.contains("Usage: utu ... export"), "help was: {help}");
}
