# RFC: The subcommands utu offers, and what each is for

## Summary

`utu` is a single binary taking one subcommand as its first argument, parsed
with `noargs`. This RFC lists the subcommands under consideration, what each
of them takes and does, and which `utul` API it leans on. At this point the
list is deliberately wider than what will be built: each command is a
candidate, and deciding which of them survive, and in what order they are
built, is left to a later pass over this RFC.

## Motivation

`utu` today accepts only `--version` and `--help`; nothing else exists. The
old canvas editor was thrown out, and what remains is a crate that compiles
with an `utul` dependency and nothing built on it.

An editor alone is not the whole of what an `utul` document needs. The
author needs to know whether a document is valid before opening it
(`check`), to normalise one whose whitespace drifted (`fmt`), to look at a
rendering without entering a full-screen editor (`view`), to get a frame out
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
needs the terminal (`edit`, `view`) keeps its terminal edge in the crate
the same way the old `main.rs` did: the Sans I/O core in the library, the
`tuinix` calls and the poll loop in the binary.

### The candidates

Every entry is a candidate subject to being cut; the ones marked *core* are
what the format most directly needs, and the ones marked *speculative* are
the most likely to go.

**Document reading and checking**

- `utu check <FILE>` — *core*. Reads `<FILE>`, follows its `@path`
  references by reading the documents they name, and runs `Document::check`.
  Prints the error (`DocumentError`'s `Display`) and exits non-zero on
  failure, silent on success. Needs no terminal and no rendering.
- `utu list <FILE>` — Reads only `<FILE>` (no `@path` documents) and prints
  one item per line: its name and its `ItemKind`. `Document::items` and
  `Item::kind` give this directly.
- `utu show <FILE> [NAME]` — Prints the written JSON of one item, or of the
  whole document when `NAME` is omitted. Serialisation goes through
  `DisplayJson`, so the output is what utul writes.

**Drawing and output**

- `utu view <FILE> [--rendering NAME] [--tick N]` — *core*. Draws the
  rendering (`main` by default) with `Library::draw(rendering, tick)` and
  shows the resulting `Frame` in the terminal. `--rendering` picks a
  rendering other than `main`; `--tick` picks a tick (default 0); a tick
  past the picture's length is an error rather than wrapped. Candidates for
  how pixels are written: half-block `▄` (two rows per cell) is the default;
  a full-block style is a possible flag, as `baya_view` has.
- `utu draw <FILE> [--rendering NAME] [--tick N]` — *speculative*. The same
  drawing as `view` but prints one frame to stdout and exits, before
  anything interactive. May be the same code as `view` with a flag, or may
  not survive at all.
- `utu export <FILE> [--rendering NAME] [--tick N] [--out PATH]` — *core*.
  Draws one frame and writes it as a PNG through `nopng`. What happens with
  a multi-tick picture is still open: one frame per tick, an animated PNG,
  or one frame only. The option name (`export` vs `png`) is also open.

**Document writing**

- `utu new <FILE>` — Writes a minimal valid document: the header
  `{"utul": "<FORMAT_VERSION>"}` and nothing else. Refuses to overwrite an
  existing file.
- `utu fmt <FILE>` — *core*. Reads the document and writes it back through
  `DisplayJson`, normalising shape. Comments and formatting do not survive:
  utul is plain JSON, and `Document` holds no comments. Whether `fmt`
  rewrites in place or prints to stdout is open.
- `utu add <FILE> <ITEM>` — *speculative*. Appends one item. Its argument
  form is undecided: a full JSON object, or `--type` plus fields. Needs the
  `Document` mutation that `../utul/backlog/open/20261226-feedback-120642.md`
  asks for.
- `utu remove <FILE> <NAME>` — *speculative*. The reverse of `add`; also
  waits on the same `Document` mutation item.

**The language itself**

- `utu spec` — *core*. Prints `utul::SPEC`, the specification of the format
  the crate reads, word for word, and exits. No arguments.

### What each leans on

| Command | utul API |
|---|---|
| `check` | `Document::parse`, `Library::add`, `Library::update`, `Document::check` |
| `list` | `Document::items`, `Item::kind` |
| `show` | `Document`, `Item`, `nojson::DisplayJson` |
| `view` | `Library::draw`, `Frame`, `Ticks` |
| `draw` | same as `view` |
| `export` | `Library::draw`, `Frame` (`Rgba` channels), `nopng` |
| `new` | `utul::FORMAT_VERSION` |
| `fmt` | `Document::parse`, `nojson::DisplayJson` |
| `add`, `remove` | `Document` mutation (blocked on the utul feedback item) |
| `spec` | `utul::SPEC` |

### Loading a `@path` document

`check`, `view`, `export` all need a document's `@path` references loaded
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
it. The name is deferred to the open questions.

## Open questions

- Which of the speculative commands (`draw`, `add`, `remove`) survive at
  all? Deciding by use: `add` and `remove` are only worth it once the editor
  exists and the `Document` mutation is available; `draw` is worth it only
  if something cannot be done through `view`.
- What does `export` do with a multi-tick picture: one frame per tick into
  a directory, one animated PNG, or one frame at `--tick` (default 0) and
  nothing more? The answer depends on whether `nopng` is brought in as a
  dependency and which of its encoders are used.
- Does `fmt` rewrite `<FILE>` in place, or print to stdout? `fmt` in other
tools usually rewrites in place and has a `--check` mode; which of those
  applies here is undecided.
- How is `add` given its item: a full JSON object as one argument, or a
  `--type` plus a field per member on the command line? The JSON form needs
  no second parser in utu; the flag form is friendlier but duplicates the
  item's shape.
- Should `view` and `draw` be one command with a flag, or two?
- What is the name of the exporter: `export` or `png`?

## Outcome

