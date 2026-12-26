# Plan: Rewrite utu against the utul format

## Goal

`utu` edits documents in the `utul` 0.1 format instead of its own plain-text
canvas: the crate depends on `utul`, reads a document with
`Document::parse`, shows a `rendering` drawn by `Library::draw(rendering,
tick)` as `Frame`, edits the `pixels` of a `sprite` as `⬛`/`⬜`, writes the
document back with `DisplayJson`, and exports a frame to PNG with `--export`.
The old plain-text canvas format, and the character-to-color palette it used,
are gone. `README.md` describes the utul format and no longer the old one.

The file format is `../utul` (utul 0.1, `SPEC.md`) and is the single source of
truth for it; the current UI and `../baya` are only a loose reference for the
UI side.

## Steps

- [x] Add `utul = "0.0.1"` to `Cargo.toml` from crates.io, plus `nojson` if
      the error type of `Document::parse` needs it; the crate builds with
      both. utul is still under development: a change utul should make that
      the work here runs into is filed with `nokori feedback ../utul`, and the
      step waits on it rather than patching around it.
- [ ] Replace the text buffer model in `src/editor.rs`/`src/buffer.rs` with a
      utul document: an open file is a `Document`, the editing target is a
      `sprite` of it, and the cells are that sprite's `pixels`
      (`⬛`/`⬜`). Editing moves the cursor and toggles or paints a cell.
- [ ] Load a file by `Document::parse` and resolve `@path` references into a
      `Library`; a parse or check failure is shown in the message line rather
      than ending the program.
- [ ] Wait for utul to let a `Document` be changed — a `replace_item` or a
      mutable item lookup, filed as
      `../utul/backlog/open/20261226-feedback-120642.md` — then save the edited
      `sprite` back into the document with `DisplayJson`; the saved file
      parses again to the same sprite. (Comments and formatting are not kept;
      recorded in Notes.) If utul declines, the step is decided against and
      the reason is recorded at the close.
- [ ] Draw the preview from `Library::draw(rendering, tick)` as `Frame`
      cells, with half-block `▄` (foreground below, background above) as
      `baya_view` does; the rendering and tick are selectable.
- [ ] Rebuild the widgets on the new model: the cell view (cursor, scroll,
      marker, clipboard kept as cell positions), the status line (file,
      sprite, cursor, rendering), the message line, the legend, and the
      keybindings for the two-value cells.
- [ ] Add `--export PATH` (`Frame` to `nopng`, with `--rendering` and `--tick`
      options) and `--rendering` for the preview.
- [ ] Rewrite the unit tests, `tests/e2e/mod.rs`-based e2e tests (start, show
      the canvas, edit a cell, save, quit) and `tests/keybinding.rs` for the
      new model.
- [ ] Rewrite `README.md` for the utul format and remove the old canvas-only
      material (`canvas-32.md`, `doodles.md` if no longer used).
- [ ] Record what is left for later as backlog items (keeping comments and
      formatting on save, choosing one `sprite` among several, how the
      `rendering` is chosen in the UI).

## Notes

- utul is `#![no_std]`; that does not stop a std crate from using it.
- utul is taken from crates.io and is still under development, so the work
  is against the published version and not against `../utul`'s `main`. A gap
  found in utul is filed with `nokori feedback ../utul`, in utul's own
  backlog, and the step it blocks waits on it. The first one is already
  filed: `../utul/backlog/open/20261226-feedback-120642.md` (no way to put a
  changed item back into a `Document`), which blocks the save step.
- `Library::draw` needs every `@path` document in the library first, or it
  returns `Missing`; load the referenced documents before drawing.
- `DisplayJson` rewrites the whole document, so the original formatting is
  lost; the save step accepts that for now.
- Which `sprite` is edited when a file has several is not decided: the first
  `sprite` is the default, and the choice in the UI is a later item.
- `config.palette` and the `bg_char`/`fg_chars` filters in the old text view
  are not needed: the cells are two-valued and the colours come from the
  utul palettes.
- If the plan is too big, the e2e test step and the export step are the ones
  to cut; the rest is what makes the file format the utul one.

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
