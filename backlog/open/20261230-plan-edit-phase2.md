# Plan: Implement the second-cut `utu edit` — undo, cancel, mark, cut, copy and paste

## Goal

After the first cut (cursor, toggle, save), `utu edit` gains the editing
basics the phase 2 RFC settles: `Space` writes ink and `Backspace` writes a
blank cell (replacing the toggle), `Ink` and `Blank` fill the marked cells
and clear the mark, the cells can be marked with a scatter (the mark key is
not yet decided; the RFC's candidate is used for now),
`Cut`/`Copy`/`Paste` work on the mark (there is no clipboard apart from
it),
undo/redo record every edit, and `Cancel` (as Emacs's `C-g`) drops whatever
is pending and returns to a neutral state. The RFC is
[20261230-rfc-edit-phase2.md](../open/20261230-rfc-edit-phase2.md); the details
it leaves small — the key bindings, the legend rows, the history bound — are
settled here, as the implementation goes.

The design is the RFC's. The key bindings and legend notation are left to a
separate RFC by the RFC itself; until that arrives, the candidate keys the
RFC names (`;` mark — a candidate only, not a decision that the mark key is
`;` — `x` cut, `c` copy, `y` paste, `u` undo, `C-u` redo, `g` cancel) are
used for the new actions, so the first cut's legend rows
change to the new keys and the binding RFC decides whether to keep them.
Quitting is `Ctrl-C` alone: `q` is a plain letter one mistyped key away from
the letters the editor now uses, and a stray `q` would lose unsaved edits
with no prompt, so `q` stops resolving and leaves the legend. That is settled
here, not left to the binding RFC. The RFC has no `Delete`: blanking the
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
- [ ] Add the mark to `edit_state.rs`: a mark is a set of `(x, y)` cells,
      and `mark()` toggles the cell under the cursor in it. Add `cut()`,
      `copy()`, `paste()`, `cancel()`, and `EditState::cancel` drops what
      is pending (the mark for now, and whatever pending state a later RFC adds)
      in one place. `ink` and `blank` fill the marked
      cells and clear the mark, as the mark RFC settles. `cut` blanks the
      marked cells and makes the cells that were ink the mark, in one edit;
      `copy` makes the cells that were ink the mark without changing a cell;
      `paste` writes the shape of
      the mark at the cursor (its top-left corner on the cursor, the cursor
      not moving), makes the cells it wrote the mark, and drops what does not
      fit. There is no
      clipboard apart from the mark.
      Undo includes the mark: what each edit's record holds and what undo puts
      back (the cells, the mark) is settled here as the mark is built, as the
      undo RFC leaves it to the mark's implementation; `cancel` records the
      mark it dropped, so undo puts it back.
      Tests cover a scatter mark, marking the same cell twice unmarking it,
      cut/copy/cancel, paste at the cursor and at the bottom-right corner
      with the overflow dropped, paste making the written cells the mark so a
      second paste writes the same shape, and undo of a mark change and of
      cut/copy/paste putting the mark back.
- [ ] Add the remaining new actions to `edit_action.rs`: `Mark`, `Cut`,
      `Copy`, `Paste`, `Cancel`, and `apply_action` applying them (`Undo`
      and `Redo` are already bound).
      The candidate keys of the RFC (`;` for mark as a candidate only, `x`
      cut, `c` copy, `y` paste, `g` cancel) are
      resolved until the binding RFC, which settles the mark key; the plan
      does not decide that it is `;`;
      `cancel` with nothing pending does nothing. Tests resolve
      each key and check the state after each action.
- [ ] Paint the mark in `edit_render.rs`: a marked cell is drawn as a
      reversed cell, the cursor stays the terminal's cursor as the RFC says,
      and the legend's rows are updated to the new keys (`␣ ink` and
      `⌫ blank` are already in from the undo step; the mark, cut, copy, paste
      and cancel rows are added). How the new rows are spelled and
      ordered is settled here; the binding RFC is left to change it. Tests
      compare the reversed mark cell and the legend rows.
- [ ] Check the whole thing by hand against `doodles/cat.json` and
      `doodles/suicame.json` in a terminal: ink/blank, mark a scatter, cut and
      copy and paste, undo/redo through a save, cancel a mark, the legend,
      and
      that `q` does nothing and `Ctrl-C` quits. Run `cargo fmt --check`,
      `cargo clippy --all-targets`, `cargo test` and the rustdoc warnings
      check.

## Notes

- The RFC's key bindings are candidates only; the binding RFC, not this plan,
  settles them. If it arrives with other keys the bindings in
  `edit_action.rs` and the legend rows change then, not here.
- Paste is driven like `Ink` and `Blank`: the press puts the shape down at
  once at the cursor and does not end the mark. A paste that waits for a key
  at each cell, and a preview, are not part of this cut.
- The history bound is settled in
  [20261230-rfc-undo-scope-and-history-limit.md](../open/20261230-rfc-undo-scope-and-history-limit.md):
  1000 edits. Undo includes the mark as the same RFC says; the details of
  what each edit records and returns are settled in the step that adds the
  mark.
- Quitting is `Ctrl-C` alone, decided by this plan and not the binding RFC: a
  stray `q` loses unsaved edits with no prompt, and `q` is one mistyped key
  from the letters the editor now uses.
- Cut the paste step first if the plan turns out too big: undo, cancel and
  mark are useful without cut and paste.

## Outcome

