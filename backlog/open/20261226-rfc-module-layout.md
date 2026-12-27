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

`src/` holds only `lib.rs` and `main.rs`, both stubs. The subcommand RFC
names the commands but not where their code lives, so the first command to
be implemented would decide the layout by accident: a `check.rs` that reads
files and parses them, then a `draw.rs` that needs the same loading code and
copies it, and an `export.rs` that copies the frame printing from `draw.rs`.
The loading helper is already shared by three commands in the subcommand RFC
(`check`, `draw`, `export`), and the half-block printing is shared by `draw`
and `export`; neither has a natural home unless one is chosen before the code
is written.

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
| `frame.rs` | Turning a `Library`, a rendering name and a tick into an `utul::Frame`. |
| `terminal.rs` | Writing an `utul::Frame` as terminal cells: half-block `▄` rows, two pixels per cell. |
| `png.rs` | Encoding an `utul::Frame` as a PNG through `nopng`. |
| `document.rs` | The document-writing operations: a minimal new document, and the normalising re-write through `DisplayJson`. |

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

`frame.rs` is the module that draws a picture: it turns an item name and a
tick into an `utul::Frame` (a grid of `utul::Rgba` pixels), the value that
`terminal.rs` and `png.rs` both take.

```rust
/// Draws the item `item` in the root document at `tick`; `None` means the
/// item named `main`.
pub fn draw(
    loaded: &Loaded,
    item: Option<&str>,
    tick: u32,
) -> Result<utul::Frame, RenderError>;
```

`RenderError` covers a name that is not in the root document, a name that
reaches something that is neither a rendering nor a picture, and the
`DocumentError` that `draw` returns, including `TickPastEnd`. The name is
looked up in the root document's `ItemName` and followed to its item with
`Library::resolve_item`, which follows every alias: a rendering (read with
`Item::as_rendering`) is handed to `Library::draw` as it is, and a picture
(read with the `Item::as_*` picture accessors) is handed a `Rendering` built
on the spot with the picture as `item` and `palettes` empty (the default
colours).
A tick past the end is passed through as an error and never clamped.
Resolving the name here, and not in each caller, is what makes `draw` and
`export` agree on the item and the frame.

`draw` is small — a resolve, a call, an error wrap — and `frame.rs` exists
for the `utul::Frame` subject rather than for its size: the commands that
draw all go through this one function, and the one place that knows how an
item name resolves is here.

### `terminal.rs`

```rust
/// Renders `frame` as lines for a terminal, two pixels per cell.
pub fn to_text(frame: &utul::Frame) -> String;
```

A pure function over an `utul::Frame`, not a `tuinix::Frame`: `draw` prints
the drawn pixels and never builds a tuinix frame, so its output does not
depend on a terminal's cell model. The full-block style, if
it survives in the subcommand RFC, is a second function or a parameter of
`to_text`, and the colour depth, if it is a parameter, is one too. The
one-cell two-pixel computation `to_text` is built from is a function here
as well, so the editor drawing a document's picture into a `tuinix::Frame`
calls the same cell function rather than computing the halves again.

### `fmt`

`fmt` is `document.rs`'s `format`: it parses the text and writes the
`utul::Document` back through `DisplayJson`, so the output is what utul
writes and nothing is added or dropped. `format` is a pure function over
a string; reading and rewriting `<FILE>` (and the temporary-file rename)
stay in `main.rs`, since the file system lives there.

### `png.rs`

```rust
/// Encodes `frame` as a PNG.
pub fn to_png(frame: &utul::Frame) -> Result<Vec<u8>, PngError>;
```

Returns bytes rather than writing a file, so a test can encode a frame and
read the bytes back without a temporary file. `png.rs` is a file of its own
because `nopng` is a dependency that `terminal.rs`, whose output needs no crate
at all, does not take. `nopng` is added to `Cargo.toml` when this module is
written, not before.

### `document.rs`

```rust
/// The text of a minimal valid document, using `utul::FORMAT_VERSION`.
pub fn new_document() -> String;

/// Re-serialises a parsed document through `DisplayJson`, pretty-printed
/// with a two-space indent and a trailing newline.
pub fn format(document: &utul::Document) -> String;
```

`new_document` does not touch the file system: whether to refuse an existing
file stays in `main.rs`. Reading `<FILE>` and writing the result back in
place also stay in `main.rs`. `add` and `remove` join this file and not a new
one, once the `Document` mutation in the utul feedback item exists.

### What stays in `main.rs`

Argument parsing with `noargs`, one function per command called after the
matching `noargs::cmd(name)`, and the printing of each command's output and
error. The `edit` subcommand's arm builds an `app::App` and hands the
terminal to it. `main.rs` is the only file that mentions a command name.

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

- Does `terminal.rs` need to know about terminal colour (24-bit, 256-colour,
  none)? Expected answer: the style is a parameter to `to_text`, so the
  module stays pure and `main.rs` decides from the environment; if it turns
  out the terminal only ever supports 24-bit, the question disappears.
- Does `load.rs` need the `Loaded` wrapper at all, or can it return a
  `utul::Library` plus the root `utul::Document`? Expected answer: the
  wrapper, since `check` needs the root document and the library together.
- Where does fitting an `utul::Frame` to the terminal size go? Expected answer:
  `main.rs`, because it needs the terminal size; if it grows it becomes a
  `terminal.rs` function taking the size as a parameter.
- Does `frame.rs` resolve the item name, or the caller? Expected answer:
  `frame.rs`, so every command resolves `-i` the same way.
- Is `tuinix` a dependency of the library or only of the binary? Expected
  answer: the library, because the editor's renderers paint a `tuinix::Frame`
  and live in the library; `tuinix` pulls in `libc` and `unicode-width`,
  which is acceptable for a crate that is mostly an editor.
- When does an editor UI component move from `app.rs` into the library?
  Expected answer: never: components are written in the library from the
  start, and `app.rs` holds only terminal-edge code.
- When the editor draws a document's picture into a `tuinix::Frame`, is the
  `utul::Frame` → half-block cell conversion shared with `frame_text.rs`,
  or done separately? Expected answer: shared; the per-cell two-pixel
  computation is one function that both the text output and the editor's
  cells call, so the two renderings of a picture cannot disagree.

## Outcome

