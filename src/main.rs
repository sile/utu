//! The `utu` binary.

// The `edit` edge waits for readiness with `libc::poll`, which needs
// `unsafe`. That is the one call that cannot avoid it, so the binary relaxes
// the library's `forbid` to `deny` and marks that call with `#[expect]`.
#![deny(unsafe_code)]

mod app;

use std::fmt::Write as _;
use std::io::{IsTerminal, Write};

fn main() -> noargs::Result<()> {
    let mut args = noargs::raw_args();
    args.metadata_mut().app_name = env!("CARGO_PKG_NAME");
    args.metadata_mut().app_description = env!("CARGO_PKG_DESCRIPTION");

    if noargs::VERSION_FLAG.take(&mut args).is_present() {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    noargs::HELP_FLAG.take_help(&mut args);

    // Each handler takes `RawArgs` by value and calls `finish` itself, so
    // that `utu spec --help` prints that command's help rather than running it
    // (the same shape `nokori`'s `main` uses).
    if noargs::cmd("spec")
        .doc("Print the specification of the utul format")
        .take(&mut args)
        .is_present()
    {
        return run_spec(args);
    }
    if noargs::cmd("check")
        .doc("Check that a document and the documents it names are valid")
        .take(&mut args)
        .is_present()
    {
        return run_check(args);
    }
    if noargs::cmd("draw")
        .doc("Draw an item's frames in timescale order to stdout")
        .take(&mut args)
        .is_present()
    {
        return run_draw(args);
    }
    if noargs::cmd("fmt")
        .doc("Format documents in place")
        .take(&mut args)
        .is_present()
    {
        return run_fmt(args);
    }
    if noargs::cmd("export")
        .doc("Export an item as a PNG or an animated PNG")
        .take(&mut args)
        .is_present()
    {
        return run_export(args);
    }
    if noargs::cmd("edit")
        .doc("Edit a document's sprite in the terminal")
        .take(&mut args)
        .is_present()
    {
        return run_edit(args);
    }

    if let Some(help) = args.finish()? {
        print!("{help}");
    }
    Ok(())
}

fn run_spec(args: noargs::RawArgs) -> noargs::Result<()> {
    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    print!("{}", utul::SPEC);
    Ok(())
}

fn run_draw(mut args: noargs::RawArgs) -> noargs::Result<()> {
    // Options are taken before the positional argument: `noargs` `arg()`
    // claims the first remaining token, so taking `<FILE>` first would let it
    // swallow the value of `-i`.
    let item: String = noargs::opt("item")
        .short('i')
        .ty("NAME")
        .doc("Item to draw (default: main)")
        .default("main")
        .take(&mut args)
        .then(|o| o.value().parse())?;
    let full_block = noargs::flag("full-block")
        .short('f')
        .doc("Draw each pixel as two full blocks `█` instead of a lower half block `▄`")
        .take(&mut args)
        .is_present();
    let file: String = noargs::arg("<FILE>")
        .doc("Document to draw")
        .example("main.json")
        .take(&mut args)
        .then(|a| a.value().parse())?;

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let path = utul::DocumentPath::new(file)
        .ok_or("a path must be relative, and must not use `.` or `..`")?;
    let name = utul::ItemName::new(path, item).ok_or("an item name must not contain `@`")?;
    let drawable = utu::DrawableItem::new(&name)?;
    let style = if full_block {
        utu::TerminalCellStyle::FullBlock
    } else {
        utu::TerminalCellStyle::HalfBlock
    };
    let duration = drawable.duration().get();
    if duration == 0 {
        // A picture of length 0 has no tick inside it, so every tick is past
        // the end. It is the same error `Library::draw` gives for tick 0, and
        // it prints nothing.
        let error = drawable
            .draw(0)
            .expect_err("a picture of length 0 has no tick");
        return Err(error.into());
    }
    let wait = std::time::Duration::from_millis((1000 / drawable.timescale().get()) as u64);
    // The wait is for a person watching: a pipe, a redirect or a CI log has
    // nobody watching, so it does not sleep.
    let sleep_between = std::io::stdout().is_terminal();
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for tick in 0..duration {
        if tick > 0 {
            writeln!(out)?;
        }
        let frame = drawable.draw(tick)?;
        let cells = utu::to_terminal_frame(&frame, style);
        out.write_all(&cells_as_text(&cells))?;
        out.flush()?;
        if sleep_between && tick + 1 < duration {
            std::thread::sleep(wait);
        }
    }
    Ok(())
}

/// Writes `frame` as plain lines of text: every row of the frame becomes a
/// line of its characters with the styles switched as they change and a reset
/// at the end. No cursor movement and no cursor hiding, so the result can be
/// piped, saved, or paged.
///
/// This is the loop `tuinix::Frame::chars()` documents for turning a frame
/// into text, since `tuinix::Frame::render()` emits screen updates instead.
fn cells_as_text(frame: &tuinix::Frame) -> Vec<u8> {
    let mut out = String::new();
    let mut last_style = None;
    let mut next_col = 0;
    for (pos, c) in frame.chars() {
        if pos.col == 0 && !out.is_empty() {
            let _ = writeln!(out, "{}", tuinix::Style::RESET);
        }
        if pos.col > next_col {
            out.extend(std::iter::repeat_n(' ', pos.col - next_col));
        }
        if Some(c.style()) != last_style {
            let _ = write!(out, "{}", c.style());
            last_style = Some(c.style());
        }
        out.push(c.value());
        next_col = pos.col + c.width();
    }
    let _ = writeln!(out, "{}", tuinix::Style::RESET);
    out.into_bytes()
}

fn run_export(mut args: noargs::RawArgs) -> noargs::Result<()> {
    // Options are taken before the positional argument, as in `draw`: `arg()`
    // claims the first remaining token, so taking `<FILE>` first would let it
    // swallow the value of `-i` or `-o`.
    let item: String = noargs::opt("item")
        .short('i')
        .ty("NAME")
        .doc("Item to export (default: main)")
        .default("main")
        .take(&mut args)
        .then(|o| o.value().parse())?;
    let out: Option<String> = noargs::opt("out")
        .short('o')
        .ty("PATH")
        .doc("File to write (default: <NAME>@<FILE>.png)")
        .take(&mut args)
        .present_and_then(|o| o.value().parse())?;
    let scale: u32 = noargs::opt("scale")
        .short('s')
        .ty("N")
        .doc("Scale each pixel to an N by N block (default: 8)")
        .default("8")
        .take(&mut args)
        .then(|o| o.value().parse())?;
    let file: String = noargs::arg("<FILE>")
        .doc("Document to export")
        .example("main.json")
        .take(&mut args)
        .then(|a| a.value().parse())?;

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let path = utul::DocumentPath::new(file)
        .ok_or("a path must be relative, and must not use `.` or `..`")?;
    let name = utul::ItemName::new(path.clone(), item.clone())
        .ok_or("an item name must not contain `@`")?;
    let scale = std::num::NonZeroU32::new(scale).ok_or("`--scale` must be at least 1")?;
    let drawable = utu::DrawableItem::new(&name)?;
    let bytes = utu::encode_png(&drawable, scale)?;
    let out = out.unwrap_or_else(|| default_export_path(&item, path.as_str()));
    write_in_place(std::path::Path::new(&out), &bytes)
        .map_err(|source| format!("cannot write `{out}`: {source}"))?;
    Ok(())
}

/// The file `export` writes when `--out` is not given: `<item>@<file>.png`,
/// where `<file>` is the document's file name with a `.json` suffix dropped.
/// The directory stays in front, so a document in a subdirectory writes
/// beside itself: `doodles/cat.json` exports `main` to
/// `doodles/main@cat.png`.
fn default_export_path(item: &str, file: &str) -> String {
    let (dir, name) = match file.rfind('/') {
        Some(at) => (&file[..=at], &file[at + 1..]),
        None => ("", file),
    };
    let stem = name.strip_suffix(".json").unwrap_or(name);
    format!("{dir}{item}@{stem}.png")
}

fn run_fmt(mut args: noargs::RawArgs) -> noargs::Result<()> {
    // A positional array: one required `<FILE>` taken with `then`, followed
    // by an `[FILE]...` loop over `present_and_then`. The `<>` / `[]` / `...`
    // markers are cosmetic (help text only); `then` makes the first required
    // and the loop takes zero or more after it.
    let first: String = noargs::arg("<FILE>")
        .doc("Document to format")
        .example("main.json")
        .take(&mut args)
        .then(|a| a.value().parse())?;
    let rest = noargs::arg("[FILE]...").doc("More documents to format");
    let mut files = vec![first];
    while let Some(file) = rest
        .take(&mut args)
        .present_and_then(|a| a.value().parse())?
    {
        files.push(file);
    }

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let mut first_error = None;
    for file in files {
        if let Err(error) = format_file(&file) {
            eprintln!("error: {error}");
            if first_error.is_none() {
                first_error = Some(error);
            }
        }
    }
    if let Some(error) = first_error {
        return Err(error.into());
    }
    Ok(())
}

/// Formats the document at `file` in place: reads it, parses it, writes the
/// pretty form to a temporary file in the same directory, and renames that
/// over the target, so a failed write does not leave a half-written document.
fn format_file(file: &str) -> Result<(), String> {
    let path = utul::DocumentPath::new(file.to_owned()).ok_or_else(|| {
        format!("`{file}`: a path must be relative, and must not use `.` or `..`")
    })?;
    let target = std::path::Path::new(path.as_str());
    let text = std::fs::read_to_string(target)
        .map_err(|source| format!("cannot read `{}`: {source}", path.as_str()))?;
    let document = utul::Document::parse(path.clone(), &text)
        .map_err(|source| format!("`{}`: {source}", path.as_str()))?;
    let formatted = utu::format(&document);
    write_in_place(target, formatted.as_bytes())
        .map_err(|source| format!("cannot write `{}`: {source}", path.as_str()))?;
    Ok(())
}

/// Writes `bytes` to `target` through a temporary file beside it and a
/// rename, so that `target` is either the old file or the whole new one.
fn write_in_place(target: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let dir = target.parent().unwrap_or_else(|| std::path::Path::new("."));
    let name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("output");
    let temp = dir.join(format!(".{name}.utu-write.tmp"));
    if let Err(error) = std::fs::write(&temp, bytes) {
        let _ = std::fs::remove_file(&temp);
        return Err(error);
    }
    if let Err(error) = std::fs::rename(&temp, target) {
        let _ = std::fs::remove_file(&temp);
        return Err(error);
    }
    Ok(())
}

fn run_edit(mut args: noargs::RawArgs) -> noargs::Result<()> {
    // Options are taken before the positional argument, as in `draw`: `arg()`
    // claims the first remaining token, so taking `<FILE>` first would let it
    // swallow the value of `-i`.
    let item: Option<String> = noargs::opt("item")
        .short('i')
        .ty("NAME")
        .doc("Item to edit (default: the first sprite of the document)")
        .take(&mut args)
        .present_and_then(|o| o.value().parse())?;
    let file: String = noargs::arg("<FILE>")
        .doc("Document to edit")
        .example("main.json")
        .take(&mut args)
        .then(|a| a.value().parse())?;

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let path = utul::DocumentPath::new(file)
        .ok_or("a path must be relative, and must not use `.` or `..`")?;
    // The document is loaded and checked before the terminal is taken, so a
    // bad file or item is reported on stderr with a non-zero exit and the
    // terminal is left as it was.
    let state = utu::EditState::open(&path, item.as_deref())?;
    let app = app::App::new(state)?;
    app.run()?;
    Ok(())
}

fn run_check(mut args: noargs::RawArgs) -> noargs::Result<()> {
    let file: String = noargs::arg("<FILE>")
        .doc("Document to check")
        .example("main.json")
        .take(&mut args)
        .then(|a| a.value().parse())?;

    if let Some(help) = args.finish()? {
        print!("{help}");
        return Ok(());
    }

    let path = utul::DocumentPath::new(file)
        .ok_or("a path must be relative, and must not use `.` or `..`")?;
    utu::load(&path)?;
    Ok(())
}
