# Plan: Implement the second-cut `utu edit` — undo and redo, with the ink and blank keys

## Goal

After the first cut (cursor, toggle, save), `utu edit` gains the editing
basics the phase 2 RFC settles, starting from undo: `Space` writes ink and
`Backspace` writes a blank cell (replacing the toggle), and undo/redo
record every edit. The mark, `Ink` and `Blank` over a mark,
`Cut`/`Copy`/`Paste` and `Cancel` build on that undo and are in
[20261231-plan-mark.md](../closed/20261231-plan-mark.md); this plan ends before they
begin. The RFC is
[20261230-rfc-edit-phase2.md](../closed/20261230-rfc-edit-phase2.md); the details
it leaves small — the key bindings, the legend rows, the history bound — are
settled here, as the implementation goes.

The design is the RFC's. The RFC names keys only as suggestions and settles
no binding: the keys of the new actions and how they are spelled in the
legend are settled here, in the step that adds each one, starting from the
keys the RFC suggests (`Enter` mark, `x` cut, `c` copy, `y` paste, `u`
undo, `C-u` redo, `C-g` cancel). Quitting is `Ctrl-C` alone: `q` is a plain
letter one mistyped key away from the letters the editor now uses, and a
stray `q` would lose unsaved edits with no prompt, so `q` stops resolving
and leaves the legend. The RFC has no `Delete`: blanking the
marked cells and leaving no mark is `Blank`, and lifting the ink cells into
the mark is `Cut`, so the plan implements neither a `Delete` action nor a
key for it.

## Steps

- [x] Drop `q` as a quitting key in `edit_action.rs`: `action_for_input` no
      longer resolves `q` to `Quit`, and `Quit` is removed so that `Ctrl-C`
      alone quits (`CtrlC` is what `app.rs` exits on). The legend's `│q quit`
      row becomes `│^c quit` in its place: the lowercase `c` the key carries,
      not `^C`.
      Tests in `tests/edit_action.rs` check that `q` gives `None` and
      `Ctrl-C` still quits, and `tests/edit_render.rs` the legend. Settled
      while implementing: the row reads `│^c quit`, the legend is still 8 rows
      by 15 columns.
- [x] Split `EditState::toggle` into `ink` and `blank` in `edit_state.rs`, and
      `EditAction::Toggle` into `Ink` and `Blank` in `edit_action.rs`: `Space`
      resolves to `Ink` and `Backspace` to `Blank`. A press that finds the cell
      already holding the pixel it writes does nothing and leaves the state
      clean. Tests in `tests/edit_state.rs` and `tests/edit_action.rs` cover
      `Space`/`Backspace` resolving to the two actions, a press on a cell that
      already holds the pixel, and a press that changes it. The first cut's
      toggle tests in both files are rewritten for the two actions.
- [x] Add the history to `edit_state.rs`: an `Edit` record of the changed
      cells with their before and after pixels, an undo stack and a redo stack
      (the history bound is left to the implementation; a small bound is
      enough), `undo()` and `redo()` methods. Each edit records one `Edit` and
      clears the redo stack; undo moves the newest record to redo and puts the
      before pixels back; redo moves it back and puts the after pixels in
      again. `is_dirty` stays what the first cut has (set by an edit, cleared
      by `mark_saved`), so undo after a save brings the `*` back. Tests cover
      undo/redo of an edit, the redo stack cleared by a new edit, an edit that
      changes no cell recording nothing, and undo after `mark_saved` making the
      state dirty again. Settled while implementing: the history keeps 1000
      edits (`HISTORY_LIMIT`), and `undo`/`redo` mark the state dirty.
- [x] Bind undo and redo to the keys before the rest of the actions:
      `EditAction::Undo` and `Redo` in `edit_action.rs`, `u` resolving to
      `Undo` and `Ctrl-u` to `Redo`, and `apply_action` calling `undo()` and
      `redo()`. `EditState` gains `undo_len()`, `redo_len()` and `history()`
      as `(undoable, redoable)` counts, and `app.rs` puts a message for undo
      and redo on the message line with the counts, as `undo 2` or
      `undo 2 (1 redo)` (the redo count left out when it is 0). The legend
      row `│␣ toggle` becomes `│␣ ink`, and gains `│⌫ blank`, `│u undo` and
      `│^u redo`. Tests in `tests/edit_action.rs` resolve
      the keys and apply them, `tests/edit_state.rs` counts the history, and
      `tests/edit_render.rs` checks the legend rows. Settled while
      implementing: the message reads `undo 2 (1 redo)`, and the legend is 11
      rows by 15 columns.

## Notes

- The RFC's keys are suggestions only; this plan settles the bindings, in
  the step that adds each action, and changes them there if another key
  turns out better. There is no separate binding RFC.
- The history bound is settled in
  [20261230-rfc-undo-scope-and-history-limit.md](../closed/20261230-rfc-undo-scope-and-history-limit.md):
  1000 edits. Undo includes the mark as the same RFC says; the details of
  what each edit records and returns are settled in the step that adds the
  mark in [20261231-plan-mark.md](../closed/20261231-plan-mark.md).
- Quitting is `Ctrl-C` alone: a stray `q` loses unsaved edits with no
  prompt, and `q` is one mistyped key from the letters the editor now uses.
- The mark, cut, copy, paste, cancel and everything built on them are in
  [20261231-plan-mark.md](../closed/20261231-plan-mark.md): the steps 4 to 7 of this
  plan moved there when the mark's own RFCs arrived, and this plan ends with
  undo and redo.

## Outcome

The phase 2 plan is built: `q` no longer quits and `Ctrl-C` alone does,
`Space` and `Backspace` write ink and blank, the undo history and undo/redo
keys are in, and the legend shows the new rows. The rest of the mark's work
was moved to the mark plan and built there.
