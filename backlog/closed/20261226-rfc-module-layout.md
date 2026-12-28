# RFC: The module layout of `utu`'s library

## Summary

`src/` is a flat set of one-file modules, declared privately in `lib.rs` and
re-exported from it. The library is Sans I/O and holds every subject utu
needs, including the editor's state, key bindings and frame renderers: the
editor's screen is a pure function from state to a `tuinix::Frame`, the same
way `kk` keeps its renderers in its library. What touches the terminal -- the
`TerminalDriver`, the input decoder, the poll loop, and the file system --
lives in `main.rs` and the binary-only `app.rs` next to it, so the library
stays free of `libc` and of `unsafe`. Adopting this fixes which files the
subcommand RFC's commands are built in, keeps a new command from becoming a
new top-level module of its own, and keeps the editor's UI components
testable from `tests/` instead of hidden inside the binary.

## Motivation

The subcommand RFC names the commands but not where their code lives, so the
first command to be implemented would decide the layout by accident: a
`check.rs` that reads files and parses them, then a `draw.rs` that needs the
same loading code and copies it, and an `export.rs` that copies the frame
printing from `draw.rs`. The loading helper is shared by three commands in
the subcommand RFC (`check`, `draw`, `export`), and the half-block printing
is shared by `draw` and `export`; neither has a natural home unless one is
chosen before the code is written (the five one-shot commands have since
been built along this layout, so the RFC now describes what exists).

`edit` is the one command that is not a one-shot command: it takes over the
terminal and runs a poll loop. Every other command prints something and
exits. The layout has to say where the terminal edge sits, and where the
editor's growing set of UI components goes, so that `edit` does not drag
`tuinix` and `libc` into `check` and `fmt` or hide its renderers inside the
binary where no test can reach them.

The sile-rust layout puts every module in a file directly under `src/`,
private to the crate, with the public surface re-exported from `lib.rs`.
Following that here means the list below is the whole of `src/`, and a file
that is not on the list is not added without changing this RFC.

## Design

### The files

| File | Owns |
|---|---|
| `lib.rs` | Module declarations and `pub use` of the public surface; nothing else. |
| `load.rs` | Reading a document and the `@path` documents it references into a `Library`, and checking the result. |
| `frame.rs` | Resolving an item name and drawing its ticks into `utul::Frame`s (`DrawableItem`, `DrawError`). |
| `terminal.rs` | Writing an `utul::Frame` as `tuinix::Frame` cells: half-block `▄` and full-block `█` styles. |
| `png.rs` | Encoding a `DrawableItem`'s ticks as a PNG or an animated PNG through `nopng`. |
| `document.rs` | The document-writing operations: the normalising re-write through `DisplayJson`. |

Those are the modules the subcommand RFC's commands need before the editor.
The editor's UI components join this list, flat and one file per subject, as
they are written: an editor state module (`edit_state.rs`), an input-to-action
module (`edit_action.rs`), a renderer (`edit_render.rs`), and a prompt module
(`edit_prompt.rs`) when a prompt exists. Each is a pure function or a plain
data type over `tuinix::Frame` or `utul` types, with no I/O, so `tests/` can
call them directly.

`main.rs` declares none of these; it parses arguments and calls what
`lib.rs` exports. Each command's argument handling, its printing of output
and errors, and, for `edit`, the `tuinix` calls and the poll loop live in
`main.rs` and `app.rs`.

### Binary-only `app.rs`

The terminal edge of `edit` is a binary-only module, `src/app.rs`, declared
with `mod app;` in `main.rs` and not part of the library, as `kk` does. It
owns `tuinix::TerminalDriver`, `tuinix::InputDecoder`, the `libc::poll` loop,
raw-mode entry and restore, the `frame.render(&prev_frame, cursor)` diff,
resize handling, and reading and saving the files. It holds no editing logic
of its own: an input byte becomes a `tuinix::Input`, is handed to the
library's action resolver, and the library's renderer paints the next frame;
`app.rs` only carries values in and out.

`libc::poll` needs `unsafe`, and `#![forbid(unsafe_code)]` cannot be relaxed,
so `app.rs`'s crate root (the binary) sets `#![deny(unsafe_code)]` and marks
the one call with `#[expect(unsafe_code, reason = ...)]`. The library keeps
`#![forbid(unsafe_code)]`; `tuinix::Frame` is a plain cell value and needs no
`unsafe`.

Two frame types meet here and are kept apart: `utul::Frame` is the drawn
picture (a grid of `utul::Rgba` pixels, what `frame.rs`, `terminal.rs`
and `png.rs` take), and `tuinix::Frame` is the screen (a grid of
cells, what the editor's renderers paint into and `app.rs` writes out). The
editor's renderers convert an `utul::Frame` into `tuinix::Frame` cells when
they draw a document's picture; the one-shot commands never build a
tuinix frame.

### `load.rs`

The one place that knows a document's `@path` references are relative to
the document that writes them, and that `Library::add` wants its references
in the library first.

```rust
/// Reads `path`, adds it to a library, then follows `external_paths`
/// until the library is complete or a read fails.
pub fn load(path: &utul::DocumentPath) -> Result<utul::Library, LoadError>;
```

`LoadError` is utu's own enum over its two failures — a file that cannot be
read and a document that does not parse or does not add to the library —
because the two come from different error types and the caller prints one
line either way (`LoadError::{Read, Parse, Document}`). There is no
`Loaded` wrapper and no separate `check`: `Library::add` runs
`Document::check` on every document as it adds it, so a library returned by
`load` has already been checked.

`check`, `draw` and `export` all call `load`. `list` and `show` read only
the root document and call `Document::parse` directly, since the subcommand
RFC says they do not follow references.

### `frame.rs`

`frame.rs` is the module that draws a picture: it resolves an item name once
and draws any tick of that item into an `utul::Frame` (a grid of `utul::Rgba`
pixels), the value that `terminal.rs` and `png.rs` both take.

```rust
/// An item of a document ready to draw any tick of.
pub struct DrawableItem { /* library, rendering, duration, timescale */ }

impl DrawableItem {
    /// Resolves the item named `name` in the document it names.
    pub fn new(name: &utul::ItemName) -> Result<Self, DrawError>;
    /// How many ticks one turn of the picture takes.
    pub fn duration(&self) -> utul::Ticks;
    /// How many ticks make one second.
    pub fn timescale(&self) -> utul::Timescale;
    /// Draws the item at `tick`, or `TickPastEnd` past the end.
    pub fn draw(&self, tick: u32) -> Result<utul::Frame, DrawError>;
}
```

`DrawError` covers a document that cannot be loaded (`LoadError`), a name
that is not in the root document, a name that reaches something that is
neither a rendering nor a picture (`WrongKind`), and the `DocumentError`
that `Library::draw` returns, including `TickPastEnd`. The name is followed
to its item with `Library::resolve_item`, which follows every alias: a
rendering (read with `Item::as_rendering`) is kept as it is, and a picture
(read with the `Item::as_*` picture accessors, `tint` included) is wrapped
in a `Rendering` built on the spot with the picture as `item` and `palettes`
empty (the default colours). The picture's length is read once from
`Library::resolve_picture_info`, so a picture of length 0 is a `duration` of
0 rather than an error until a tick is asked for. A tick past the end is
passed through as an error and never clamped.

`DrawableItem` holds the loaded library and the resolved rendering, so `draw`
and `export` cannot disagree about which item a name means. The default name
`main` is not here: `-i`'s default is in `main.rs`'s `noargs::opt`.

### `terminal.rs`

```rust
/// How a pixel is written as terminal cells.
pub enum TerminalCellStyle { HalfBlock, FullBlock }

/// Converts `frame` into a `tuinix::Frame` of terminal cells.
pub fn to_terminal_frame(frame: &utul::Frame, style: TerminalCellStyle) -> tuinix::Frame;
```

A pure function over an `utul::Frame` that produces a `tuinix::Frame`, the
same cell frame the editor's renderers paint into. Turning that frame into
plain text for stdout (`draw`) is `main.rs`'s `cells_as_text`, walking
`tuinix::Frame::chars()`: the conversion to cells is shared with the editor,
and only the printing is the binary's. The full-block style is a parameter
of the function, not a second one. In the half-block style a transparent half
of a `▄` cell is written white, so the terminal's default foreground does not
show through below a top-only pixel; a fully transparent cell is left blank.
Colour is 24-bit RGB as the frame has it; there is no depth parameter.

### `fmt`

`fmt` is `document.rs`'s `format`: it takes the parsed `utul::Document` and
writes it back through `DisplayJson`, so the output is what utul writes and
nothing is added or dropped. `format` is a pure function; reading `<FILE>`,
parsing it, rewriting it and the temporary-file rename stay in `main.rs`,
since the file system lives there.

### `png.rs`

```rust
/// Encodes every tick of `item` as PNG bytes, each pixel a `scale` by
/// `scale` block.
pub fn encode(item: &DrawableItem, scale: std::num::NonZeroU32) -> Result<Vec<u8>, PngError>;
```

Returns bytes rather than writing a file, so a test can encode an item and
read the bytes back without a temporary file. It takes a `DrawableItem` and
calls `draw` for every tick, so `export` and `draw` share the item
resolution and the frames; a still is `nopng::encode_image`, a picture of
length > 1 is `nopng::encode_animation`. `png.rs` is a file of its own
because `nopng` is a dependency that `terminal.rs` does not take.

### `document.rs`

```rust
/// Re-serialises a parsed document through `DisplayJson`, pretty-printed
/// with a two-space indent and a trailing newline.
pub fn format(document: &utul::Document) -> String;
```

`new_document` is not written yet; when `utu new` is built it joins this
file, and does not touch the file system: whether to refuse an existing
file stays in `main.rs`. Reading `<FILE>` and writing the result back in
place also stay in `main.rs`. `add` and `remove` join this file and not a
new one, once the `Document` mutation in the utul feedback item exists.

### What stays in `main.rs`

Argument parsing with `noargs`, one function per command called after the
matching `noargs::cmd(name)`, the printing of each command's output and
error, and the file system: reading and writing the document files, the
temporary-file rename `write_in_place`, and the default export name. The
`draw` command's `cells_as_text` (a `tuinix::Frame` to escape sequences) is
here too, since only the binary prints. The `edit` subcommand's arm builds
an `app::App` and hands the terminal to it. `main.rs` is the only file that
mentions a command name.

## Alternatives

**One module per command (`check.rs`, `draw.rs`, `export.rs`, …).** The
first outline would have written this, one file per subcommand named after
it. It puts the loading code in whichever command is written first and
makes the others depend on that command rather than on a shared module, so
the dependency graph follows the command table instead of what the code
does. It also duplicates the half-block printing between `draw` and `export`.
A module per subject lets `check` and `draw` share `load.rs` without either
owning it.

**A `commands/` directory module with one file per command.** This is the
familiar shape from other tools and buys a directory boundary between
commands and library code. But the sile-rust convention is a flat `src/`
until a hierarchy is clearly needed, and utu has six small subjects, not
enough sibling files to make navigation hard. The boundary is also already
there without a directory: `main.rs` names commands, the library does not.

**One file per frame conversion (`render.rs`, `terminal.rs`, `png.rs`).**
Each of `draw`, `to_text` and `to_png` is small — a name lookup, a
half-block loop, an encoder call — and a module of its own holds one
function. The three share one subject (`utul::Frame`) and one data flow
(a frame is drawn, then written out), and grouping them in `frame.rs`
keeps that flow readable in one file. `terminal.rs` and `png.rs` stay separate
only because `nopng` is a dependency that `terminal.rs` does not need.

**Keep the editor's UI components in the binary too.** Renderers, state and
key bindings would live beside `app.rs` and be named with `crate::app::…`
by nothing but `app.rs`. No test can call a renderer without a PTY, so the
screen drawing — the part of the editor most worth testing, and the easiest
to test as a pure function over `tuinix::Frame` — is only reachable through
an end-to-end run. `kk` keeps its renderers in the library for the same
reason; putting them in the binary would also make the binary's `unsafe`
require `deny` across every module it holds.

**Put the whole `edit` module, terminal edge included, in the library, as
`mamediff` does.** One crate then holds the poll loop and the renderers
together and needs no `app.rs`. But the library's `forbid(unsafe_code)`
would have to be weakened to `deny` for the one `libc::poll` call, and
`check`, `fmt` and `spec` would link `tuinix` for an editor they never open.
The sile-rust TUI rule keeps the terminal edge in `main`; `kk` follows it by
moving the edge into the binary's `app.rs`.

## Open questions

- Where does fitting an `utul::Frame` to the terminal size go? Expected answer:
  `main.rs`, because it needs the terminal size; if it grows it becomes a
  `terminal.rs` function taking the size as a parameter.
- When does an editor UI component move from `app.rs` into the library?
  Expected answer: never: components are written in the library from the
  start, and `app.rs` holds only terminal-edge code.
- Does `edit` keep the loaded library across a save, or reload after
  writing? Expected answer: under `app.rs`, not the library, and it waits on
  the `Document` mutation feedback item in `../utul`.

## Outcome

The layout is the one the crate was built along: `lib.rs`, `load.rs`,
`frame.rs`, `terminal.rs`, `png.rs` and `document.rs` under `src/`, plus
`main.rs` with the commands. The one-shot commands (`spec`, `check`, `draw`,
`fmt`, `export`) all follow it. Where the draft's names drifted, the code won:
`frame.rs` is `DrawableItem`/`DrawError` rather than a `draw` function,
`terminal.rs` is `to_terminal_frame` returning a `tuinix::Frame` (with
`main.rs`'s `cells_as_text` for stdout) rather than `to_text`, `png.rs` is
`encode(item, scale)` rather than `to_png(frame)`, and `load.rs` returns a
`utul::Library` with no `Loaded` wrapper. `document.rs` has `format` only;
`new_document` joins it with `utu new`. The editor's files (`edit_state.rs`,
`edit_action.rs`, `edit_render.rs`, `edit_prompt.rs`) and `app.rs` are
still to be written; the open questions on terminal fitting and the editor's
save/reload stay as written.

