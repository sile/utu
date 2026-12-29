# Plan: Implement the first-cut `utu edit`

## Goal

`utu edit <FILE> [-i NAME]` is built and working: it opens a document's
`sprite` in a TUI over `tuinix`, shows the cells as `⬛`/`⬜` on a canvas
centred over the legend, status line and message line, moves the cursor by
keys and by a left click, toggles a cell with `Space`, and saves the changed
document back through the same
pretty-printed `DisplayJson` write `fmt` does. The RFC is
[20261228-rfc-edit.md](../closed/20261228-rfc-edit.md); the details the RFC leaves
small are settled here, as the implementation goes.

The design is the RFC's. Saving needed to put a changed item back into a
`utul::Document`; utul answered the feedback item
`20261226-feedback-120642.md` with `Document::update_item` in 0.0.3, so the
save step is built on it.

## Steps

- [x] Add `edit_state.rs` to the library: `EditState` holds the root
      document (read with `Document::parse`, only the root), the `Library`
      built by `load.rs` for the check, the edited sprite's name and its
      grid (`SpritePixels` copied out of the document), the cursor position
      and the dirty flag. It moves the cursor within the grid, toggles the
      cell under it (which makes it dirty), refuses to move on a 0 by 0
      sprite, and gives the grid and the cursor out for rendering. Unit
      tests in `tests/edit_state.rs` cover moving, the edge clamping,
      toggling and the dirty flag.
- [x] Add `edit_render.rs`: `EditScreen<'state>` built from `&EditState`
      and a `tuinix::Size`, whose `frame()` gives the `tuinix::Frame` and
      whose `cursor()` gives the cursor position for `Frame::render`. The
      canvas draws the sprite centred (or clipped at the top-left when it
      is larger), each cell `⬛`/`⬜` two terminal columns wide. Tests
      compare the frame's characters at the centred position, the clipped
      case, the 0 by 0 sprite, and the cursor position centred and clipped.
- [x] Add `edit_action.rs`: `EditAction` (`MoveLeft`, `MoveRight`, `MoveUp`,
      `MoveDown`, `CursorTo`, `Toggle`, `Save`, `Quit`, `CtrlC`),
      `action_for_input(&tuinix::Input) -> Option<EditAction>` and
      `apply_action(&mut EditState, EditAction)`: the arrows and `p`/`n`/`b`/`f`
      move, `Space` toggles, `s` saves, `q` and `Ctrl-C` quit; a modifier
      other than Ctrl-C, other keys and mouse input give `None`. Tests
      resolve keys and check that other keys and mouse input give `None`,
      and that applying an action moves and toggles the state.
- [x] Add the status line and the message line to `edit_render.rs`: the
      canvas shrinks by the two lower rows; the status line is the second
      row from the bottom, reverse video across the width, holding
      `[path:col:line]`, the item's local name and `*` when dirty (row and
      column 1-based, cut at the right edge); the message line is the bottom
      row, blank for now (write failures come here).
      Tests cover the status line's contents, the cut at a narrow screen,
      the 1-based position and the dirty mark, and the empty message line.
- [x] Add the legend to `edit_render.rs`: in the `kk` format (`│` rows for
      the keys and a bottom `└` border with `Esc`) in the top-right corner,
      not drawn when the screen cannot hold it whole. Tests cover the legend
      fitting or not.
      Settled while implementing: the rows are `│p ↑`, `│n ↓`, `│b ←`,
      `│f →`, `│␣ toggle`, `│s save`, `│q quit` and the bottom border
      `└──── Esc ─────` (8 rows by 15 columns). The space key is shown as
      `␣` (U+2423 OPEN BOX). The
      legend is painted over the top of the screen, in a frame of its own
      pasted whole through `Frame::put_frame`, so the canvas is not shrunk
      for it and the gaps beside the rows are blank. Widths are measured
      with `unicode-width` (a new dependency), since tuinix trusts the
      width it is given; the legend needs the whole screen, not just the
      canvas, to hold it. `Esc` toggles it, as `kk`'s `LegendToggle` does:
      `EditState` holds `legend_visible` (starting `true`),
      `EditAction::ToggleLegend` flips it, and `paint_legend` skips the
      legend when it is hidden; the legend's own rows are not changed for
      it (`kk` marks `Esc` only in the bottom border).
- [x] Add `app.rs` in the binary and the `edit` subcommand in `main.rs`:
      `main.rs` parses `<FILE>` and `-i` (with no `-i` the first sprite of
      the root is picked, as the RFC says), builds the state, and hands
      the terminal to `app.rs`; `app.rs` owns
      `TerminalDriver`, `InputDecoder`, raw mode, the poll loop, resize, and
      `frame.render(&prev, cursor)`, and quits on `q`/`Ctrl-C` at once,
      without asking to save. Errors opening the file or resolving `-i` are
      printed to stderr with a non-zero exit before the terminal is taken.
      Settled while implementing: `EditScreen::cell_at` turns a screen
      position into the sprite cell under it (for the mouse step);
      `app.rs` enables mouse reporting at start-up with a failure swallowed
      until the message line paints; `main.rs` sets `#![deny(unsafe_code)]`
      and `app.rs` marks its `libc::poll` call `#[expect(unsafe_code)]`, as
      the module layout RFC says; `libc` is a new dependency. The `s` key
      does nothing until the save step.
- [x] Add mouse support to `app.rs`: `enable_mouse_reporting` after taking
      the terminal (a failure goes on the message line), and a left press
      inside the canvas resolved to a cell of the sprite (halving the
      column after the canvas origin) turned into `EditAction::CursorTo`;
      other buttons, the wheel, clicks outside the canvas and drags are
      ignored. Done with the `app.rs` step: `handle_mouse` uses
      `EditScreen::cell_at`; the message line does not paint yet. `Esc`
      toggling the legend was added later, on the same path.
- [x] Add saving: build the changed document, write it through
      `document.rs`'s `format`, show a write failure on the message line
      and stay dirty. utul 0.0.3's
      `Document::update_item(&mut self, Item) -> bool` replaces the item of
      the same name in place; `EditState::save_text()` clones the root
      document, swaps the sprite (its name and classes kept, only the cells
      changed) and formats it, and `mark_saved()` clears the dirty flag.
      `app.rs`'s `save` does nothing when the state is clean, calls
      `std::fs::write` directly on the sprite's path (no temporary file: a
      crash mid-write can break the file, but the document is in git), marks
      saved on success, and puts `cannot write ...` on the message line on
      failure. `EditScreen` gains `with_message(Option<&str>)` so the message
      line paints the text (cut at the width) — also used for a
      mouse-reporting failure. Tests: `tests/edit_state.rs` checks
      `save_text` (cells, classes kept, palette kept, format, dirty stays,
      reparses), `tests/edit_render.rs` a message painted and cut.
- [x] Check the whole thing by hand against `doodles/cat.json` and
      `doodles/suicame.json` in a terminal: open, move with keys and click,
      toggle, save, reopen with `check` and `draw`, and quit with and
      without unsaved changes (no prompt either way); run
      `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` and
      the rustdoc warnings check.

## Notes

- The RFC leaves the small details to the implementation: the exact legend
  rows, the message text, the status line's order, and the cursor position
  function. Settle each as the step that needs it is written, and update
  the RFC only if a detail changes its shape.
- Quitting does not ask to save: `q` and `Ctrl-C` quit at once and unsaved
  changes are lost. There is no `edit_prompt.rs`.
- Saving writes the file directly with `std::fs::write` rather than
  through `fmt`/`export`'s temporary-file rename; `write_in_place` stays in
  `main.rs` and is private as before.
- `EditState` holds the sprite's cells as its own value (copied out of the
  `Sprite`), because utul gives no `&mut` to an item; the save step is the
  only one that needs utul to take the changed sprite back.
- The library is built by `load.rs` from the root path, so the editor
  checks the document the same way `check` does; only the root document is
  written back.
- Cut the mouse step first if the plan turns out too big: the first cut is
  usable from the keyboard alone.

## Outcome

The first-cut `utu edit` is built: `spec`, `check`, `draw`, `fmt`,
`export` and `edit` are the subcommands, and the library holds the editor
as tests cover it without a terminal. `EditState` (`edit_state.rs`) opens
one sprite of the root document and edits its cells as values;
`EditAction` (`edit_action.rs`) resolves keys and clicks to moves, toggle,
save, legend toggle and quit; `EditScreen` (`edit_render.rs`) paints the
canvas, the legend (`Esc` toggles it), the status line and the message
line; `app.rs` owns the terminal and saves the changed document with
`std::fs::write`. Implemented as the RFC's first cut, with the details
settled in the steps: the legend's rows, `␣` for Space, the status line's
`[path:row:col] name*`, `saved` and `cannot write ...` on the message
line, `Esc` toggling the legend, and no prompt on quit. The hand check
over `doodles/cat.json` and `doodles/suicame.json` and the
`fmt`/`clippy`/`test`/rustdoc checks passed.
