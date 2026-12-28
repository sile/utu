# Plan: Rewrite utu against the utul format

## Goal

The old plain-text canvas implementation is gone and the crate is built up
again around `utul` 0.1: `Cargo.toml` and `src/` hold only what the rewrite
needs, the subcommands and the module layout are decided in RFCs, the
`doodles.md` artwork is converted to the utul format, and the subcommands are
implemented one by one.

The file format is `../utul` (utul 0.1, `SPEC.md`) and is the single source of
truth for it; the old UI and `../baya` are only a loose reference for the UI
side. The coding conventions are `../skills/sile-rust/`.

## Steps

- [x] Add `utul = "0.0.1"` to `Cargo.toml` from crates.io, plus `nojson` if
      the error type of `Document::parse` needs it; the crate builds with
      both. utul is still under development: a change utul should make that
      the work here runs into is filed with `nokori feedback ../utul`, and the
      step waits on it rather than patching around it.
- [x] Clean out `Cargo.toml` and `src/`: drop the old canvas editor code
      (buffer, editor, app, widgets, keybindings, config, and the rest) so
      that `src/` is close to empty, and keep only what the rewrite starts
      from. `src/` keeps only `lib.rs` and `main.rs`; the `.github` CI
      workflows are brought to the sile-rust layout. The crate still builds
      at the end of the step.
- [ ] Write an RFC for the `utu` subcommand set — what commands exist, what
      each takes and does, and how they fit the utul format — and settle it
      with the user. The four commands built first are settled: `spec`,
      `check`, `view`, `export`, in that order; `edit` and the rest are
      deferred in the RFC. The RFC's open questions on `export` (its name
      and what a multi-tick picture becomes) are settled just before
      `export` is implemented.
- [x] Write an RFC for the `utu` module layout — which modules `src/` holds
      and what each owns — following the sile-rust flat layout, and settle it
      with the user. Settled in `backlog/closed/20261226-rfc-module-layout.md`
      after the five one-shot commands were built along it.
- [x] Implement `utu fmt <FILE>...`: read each document and rewrite it in
      place through `DisplayJson`, pretty-printed, normalising shape. Done
      before the doodles so the converted files can be normalised with it.
- [ ] Create `doodles/` and convert `doodles.md` (the old canvas artwork)
      into it: one utul document per doodle, named by number
      (`doodles/1.json`, `doodles/2.json`, ...) since a name that says what
      each picture is would be hard to choose, and converted from the simple
      ones to the complex, so each file can be checked with `utu check` and
      drawn with `utu draw` as it is written. The two pictures already in
      `../baya` are not brought over. Each doodle has its own `rendering`
      named `main`, with its own palette; `o`, `+` and `.` are three
      different colours per doodle, and the colour values are chosen here.
- [x] Implement `utu spec`: `noargs::cmd("spec")` and print `utul::SPEC`.
      The handler takes `RawArgs` by value and calls `finish` itself, so
      `utu spec --help` shows that command's help (the shape `nokori` uses).
- [x] Implement `utu check <FILE>`: load the document and its `@path`
      documents (`load.rs`), run `Document::check`, print the error and exit
      non-zero on failure, silent on success.
- [x] Implement `utu draw <FILE> [-i NAME] [-f|--full-block]`: draw the
      item's frames (`frame.rs`) in `timescale` order and show the
      `utul::Frame`s in the terminal (`terminal.rs`), sleeping between frames
      only when stdout is a terminal. Aliases are followed with
      `Library::resolve_item` and `Item::as_*`.
- [x] Settle `export`'s details (a picture of length > 1 is an animated
      PNG, otherwise a plain PNG; the command is `export`), in
      `backlog/closed/20261228-rfc-export-png.md`.
- [x] Implement `utu export <FILE> [-i NAME] [-o PATH]`: draw every
      tick of the item and write it as a PNG (`png.rs`); an animated PNG
      when the duration is greater than 1. The default output name is
      `<NAME>@<FILE>.png`, settled while implementing.

## Notes

- The steps above stop before the editor: the subcommand set and the module
  layout come first, as RFCs to agree on, then the artwork, then the
  implementations.
- utul is `#![no_std]`; that does not stop a std crate from using it.
- utul is taken from crates.io and is still under development, so the work
  is against the published version and not against `../utul`'s `main`. A gap
  found in utul is filed with `nokori feedback ../utul`, in utul's own
  backlog, and the step it blocks waits on it. One is already filed:
  `../utul/backlog/open/20261226-feedback-120642.md` (no way to put a changed
  item back into a `Document`), which the save side of the editor will need.
- `Library::draw` needs every `@path` document in the library first, or it
  returns `Missing`; load the referenced documents before drawing.
- Left over from the earlier draft, not agreed yet and subject to the two
  RFCs:
  - editing the pixels of a `sprite` (`⬛`/`⬜`) in a `Document`;
  - `Library::draw(rendering, tick)` → `Frame` shown as half-block `▄`;
  - `--export PATH` (`Frame` → `nopng`), `-i`, `--tick`;
  - saving with `DisplayJson` (comments and formatting are not kept).
- If the plan is too big, the last step is the one to cut: the rewrite is
  still the subcommand RFC, the module RFC, and the artwork conversion.

## Outcome

<!-- NOKORI_TODO: the one section written later, when `nokori close` moves
this file. It stays empty while the plan is open, this comment and all, and
the comment is deleted in the same edit that writes the section -- which is
the close, since `close` refuses a file whose outcome is still empty.

The sections above are written before the item moves: by the time `nokori
close` moves this file, they are written and their comments are gone.

Those sections may be rewritten as long as the item is open, as often as the
understanding changes. What they may not become is a description of work
already done.

Say which steps ran, which did not, and why the ones that did not were left
out. Name the change that carried the plan out, or the item that did, when
the work happened somewhere else.

To refer to another item, link it:
[20261114-bug-empty-input](../closed/20261114-bug-empty-input.md). Link only an item
that is already closed: never link one that is still open, not even as
background. The rule is about this section and not the file: a closed item
may not cite an open one, while an open item may cite either, so a section
above this one may link an open item. Run `nokori explain references` for the
paths and the rule.

An unchecked box in a closed plan means the step was decided against, not
forgotten: `close` does not refuse a plan with steps left, so this section is
where the decision is recorded. A plan that stops partway through and should
be picked up again is not closed -- it stays in `backlog/open/` with the
unchecked boxes showing where it stopped.

Once this section is written, treat the file as closed: do not
edit any part of it again, and append nothing later. If something turns up
later, leave the file as it is and open a new item that cites this one and
acts on it.

Delete this comment in the same edit that writes the section, and commit both
together with the move. -->
