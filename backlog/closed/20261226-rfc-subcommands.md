# RFC: The subcommands utu offers, and what each is for

## Summary

`utu` is a single binary taking one subcommand as its first argument, parsed
with `noargs`. This RFC lists the subcommands under consideration, what each
of them takes and does, and which `utul` API it leans on. The commands are
split into the four that are needed first and built in order — `spec`,
`check`, `draw`, `export` — and a set of candidates that are deferred
(`view`, `edit`, and the document-writing and inspection commands).

## Motivation

`utu` today accepts only `--version` and `--help`; nothing else exists. The
old canvas editor was thrown out, and what remains is a crate that compiles
with an `utul` dependency and nothing built on it.

An editor alone is not the whole of what an `utul` document needs. The
author needs to know whether a document is valid before opening it
(`check`), to normalise one whose whitespace drifted (`fmt`), to look at a
rendering without entering a full-screen editor (`draw`), to get a frame out
as a file for other tools (`export`), and to read the language's rules
(`spec`). None of those is a mode of the editor: they are small, one-shot
commands that should be usable from a script or a CI job as well as by hand,
which is why they belong to the same binary as subcommands rather than to
flags of a single program.

## Design

### One binary, subcommands from `noargs`

`utu` is one binary. The first positional argument names the subcommand.
`noargs` is the parser already in the crate and has `noargs::cmd(name)` for
this: it takes the named subcommand from the raw arguments and reports
whether it is present, so `main` asks for each candidate command in turn and
runs the one that matched. Every command shares `--version` and `--help`.

`src/main.rs` parses arguments and hands work to the library. A command that
needs the terminal (`edit`) keeps its terminal edge in the crate the same
way the old `main.rs` did: the Sans I/O core in the library, the `tuinix`
calls and the poll loop in the binary. `draw` is not one of them: it prints
to stdout and never touches the terminal state.

### The four commands built first, in order

These four are needed first and are implemented in the order shown.
`spec` comes first because it needs nothing but `utul::SPEC`; `check` next
because `draw` and `export` both need a document loaded and checked; `draw`
then gives a way to look at a rendering; `export` uses the same drawing as
`draw` and only changes where the frame goes.

1. `utu spec` — Prints `utul::SPEC`, the specification of the format the
   crate reads, word for word, and exits. No arguments.
2. `utu check <FILE>` — Reads `<FILE>`, follows its `@path` references by
   reading the documents they name, and runs `Document::check`. Prints the
   error (`DocumentError`'s `Display`) and exits non-zero on failure, silent
   on success. Needs no terminal and no rendering.
3. `utu draw <FILE> [-i NAME] [-f|--full-block]` — Draws the item's frames
   in `timescale` order and prints them to stdout; see *`draw`* below for
   its settled behaviour.
4. `utu export <FILE> [-i NAME] [-o PATH] [-s N]` — Draws the item and
   writes it as a PNG through `nopng`, each pixel an `N` by `N` block
   (default 8); see *`export`* below for its settled behaviour.

`fmt` is not one of the four: it is built just before the doodles are
converted (see *Deferred: the editor, and other candidates* below), so that
the converted files can be normalised with it. Its behaviour is settled in
[20261226-rfc-fmt](../closed/20261226-rfc-fmt.md).

### `draw`

Settled in its own RFC: [20261226-rfc-draw](../closed/20261226-rfc-draw.md). `draw` is
the command that draws a rendering or a picture and prints it to stdout, not
a full-screen viewer like `baya_view`. It resolves `-i` (default `main`) the
way `export` does, through `frame.rs`, then prints every frame from tick 0
to the end in `timescale` order, with a sleep between frames only when stdout
is a terminal. A picture of length 0 is an error. `-f/--full-block` switches
the output from the half block to the full block.

### `export`

Settled in its own RFC: [20261228-rfc-export-png](../closed/20261228-rfc-export-png.md).
`export` is the command that writes a frame as a file: it resolves `-i` the
same way `draw` does, draws every tick and writes it as a PNG through
`nopng` (`-o`/`--out`, default `<NAME>@<FILE>.png`): a picture of length 1 is a plain
PNG, one of length greater than 1 is an animated PNG with one frame per tick
at `1 / timescale` seconds, each pixel scaled to an `N` by `N` block
(`-s`/`--scale`, default 8). There is no `--tick` flag: the duration of the
picture decides the format.

### Deferred: the editor, and other candidates

These are not built now. They are kept here so the RFC stays a record of
what was considered. `edit` is deferred deliberately: the editor is the
one command that needs a terminal, a poll loop, and a state machine, so it
waits until the one-shot commands are done. The rest wait on it or on a
`Document` mutation that utul does not yet offer.

- `utu view <FILE> [-i NAME]` — *deferred*. The interactive viewer: a TUI
  (using `tuinix`) that shows a rendering, lets keys switch items and frames,
  and can show several items at once. The name `view` is kept for it, since
  `draw` is the one-shot, non-interactive command and the two are different
  kinds of thing. Waits on `tuinix` and the terminal edge like `edit`.
- `utu edit <FILE>` — *built (first cut)*. The interactive editor: a TUI
  that shows the sprite's cells and edits the document, saving through
  `DisplayJson`. The only command that needs terminal state and a key loop
  (`tuinix`, the binary's `app.rs`). The first cut (one `sprite` item's
  cells) is settled in [20261228-rfc-edit](../closed/20261228-rfc-edit.md)
  and built through
  [20261228-plan-edit-implementation](../closed/20261228-plan-edit-implementation.md);
  the save uses utul 0.0.3's `Document::update_item`.
- `utu fmt <FILE>...` — *built before the doodles*. Reads each document
  and writes it back through `DisplayJson`, normalising shape, rewriting
  the file in place. Comments and formatting do not survive: utul is plain
  JSON, and `Document` holds no comments. Its behaviour is settled in its
  own RFC: [20261226-rfc-fmt](../closed/20261226-rfc-fmt.md).
- `utu new <FILE>` — *deferred*. Writes a minimal valid document: the header
  `{"utul": "<FORMAT_VERSION>"}` and nothing else. Refuses to overwrite an
  existing file.
- `utu list <FILE>` — *deferred*. Reads only `<FILE>` (no `@path`
  documents) and prints one item per line: its name and its `ItemKind`.
  `Document::items` and `Item::kind` give this directly.
- `utu show <FILE> [NAME]` — *deferred*. Prints the written JSON of one item,
  or of the whole document when `NAME` is omitted. Serialisation goes through
  `DisplayJson`, so the output is what utul writes.
- `utu add <FILE> <ITEM>` — *deferred*. Appends one item. Its argument form
  is undecided: a full JSON object, or `--type` plus fields. Needs the
  `Document` mutation that `../utul/backlog/open/20261226-feedback-120642.md`
  asks for.
- `utu remove <FILE> <NAME>` — *deferred*. The reverse of `add`; also waits
  on the same `Document` mutation item.

### What each leans on

| Command | utul API |
|---|---|
| `spec` | `utul::SPEC` |
| `check` | `Document::parse`, `Library::add`, `Library::update`, `Document::check` |
| `draw` | `Library::resolve_item`, `Item::as_rendering`, `Item::as_*`, `Library::draw`, `Library::resolve_picture_info`, `Frame`, `Ticks`, `Timescale` |
| `export` | `Library::draw`, `Frame` (`Rgba` channels), `Ticks`, `Timescale`, `nopng` |
| `view` (deferred) | same as `draw`, plus `tuinix` |
| `edit` | `Library::resolve_item`, `Library::get_item`/`Document::update_item`, `DisplayJson`, `nojson::DisplayJson`, `tuinix`; see [20261228-rfc-edit](../closed/20261228-rfc-edit.md) |
| `list` | `Document::items`, `Item::kind` |
| `show` | `Document`, `Item`, `nojson::DisplayJson` |
| `new` | `utul::FORMAT_VERSION` |
| `fmt` | `Document::parse`, `nojson::DisplayJson` |
| `add`, `remove` | `Document` mutation (blocked on the utul feedback item) |

### Loading a `@path` document

`check`, `draw`, `export` all need a document's `@path` references loaded
before drawing or checking: `Library::add` refuses a document whose
referenced paths are not in the library yet, and `Library::draw` returns
`Missing` otherwise. A shared helper reads `<FILE>`, adds it, reads every
`missing_external_paths` document (recursively, as each one is added), and
repeats until the library is complete or an error is reported. The path of
an `@path` reference is relative to the document that writes it, so the
helper resolves it against that document's directory.

## Alternatives

**Split binaries, as `baya` does.** `baya_edit`, `baya_view`, `baya_export`
are three binaries, one per subject. That fits a small number of big
programs, but utu has many small commands (`check`, `fmt`, `spec`, `list`),
and a binary per command would be a lot of Cargo boilerplate for a hundred
lines of code each. A single binary with subcommands also lets one shared
load-and-check helper serve all of them.

**Flags on one program, `--export PATH` rather than `export`.** The old
draft had an editor that could also write a PNG when given `--export`. One
program with flags is simpler to start but makes the flags of the editor and
the flags of the exporter collide, and a script that only wants to check a
document should not have to know it is talking to an editor. A subcommand per
verb keeps each command's options to itself.

**Do not offer `spec`.** The specification lives in the `utul` repository,
and a link to it would do. But the crate that reads the format already
carries `SPEC` as a constant, so showing it is one line, and the version
shown is always the version this binary reads.

**Do not offer `fmt`.** A JSON writer could be pointed at the file from
outside. But only utul knows the shape of its items, and `DisplayJson` is
that shape; a second writer in another tool would drift from it.

**Name the exporter `png` rather than `export`.** `png` says exactly what it
writes and does not promise formats it does not handle. `export` leaves room
for other outputs later, but today it would be a promise with nothing behind
it. Settled as `export`: see [20261228-rfc-export-png](../closed/20261228-rfc-export-png.md).

## Open questions

- When does the deferred editor (`edit`) get built, and which of the other
  deferred commands (`view`, `fmt`, `new`, `list`, `show`, `add`, `remove`)
  survive at all? `add` and `remove` are only worth it once the editor exists
  and the `Document` mutation is available; `view` is worth it only once the
  terminal edge (`tuinix`) exists.
- How is `add` given its item: a full JSON object as one argument, or a
  `--type` plus a field per member on the command line? The JSON form needs
  no second parser in utu; the flag form is friendlier but duplicates the
  item's shape.

## Outcome

The binary has `spec`, `check`, `draw`, `fmt`, `export` and `edit`, in the
library-module layout the module layout RFC put in place: `load.rs`
(`load`), `frame.rs` (`DrawableItem`), `terminal.rs`
(`to_terminal_frame`), `png.rs` (`encode`), `document.rs` (`format`),
`edit_state.rs`, `edit_action.rs`, `edit_render.rs`, and the binary's
`app.rs` for the terminal edge. `edit` is the first cut of
[20261228-rfc-edit](../closed/20261228-rfc-edit.md); the deferred one-shot
commands (`new`, `list`, `show`, `add`, `remove`, `view`) are not built yet.
The open questions above (when `edit` is built, and how `add` is given its
item) were left to later items.

