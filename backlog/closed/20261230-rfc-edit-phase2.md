# RFC: The editing basics `utu edit` adds next — undo, cancel, mark, cut and paste

## Summary

After the first cut (one sprite, a cursor, a toggle, a save), `utu edit`
gains the four editing basics every grid editor needs: undo and redo of what
the user changed, a cancel that breaks off what the user is doing and returns
the editor to a neutral state, marking cells, and cutting and pasting them. They are designed together because a mark is what
cut and paste work on, and an undo has to know about all of them. The first
cut's toggle is replaced by two keys: `Space` writes ink and `Backspace`
writes a blank cell, so the drawing key says what pixel it writes. The first
cut's screen and saving stay as they are.

This answers the editor's first cut
[20261228-rfc-edit](../closed/20261228-rfc-edit.md), which left undo,
clipboard and marking out on purpose. It settles what phase 2 does, not how
it is driven: keys and legend are separate RFCs.

## Motivation

With the first cut the only way to change a cell is `Space`, and the only way
to take a change back is `Space` again on the same cell. That works for a
tyop but not for a painting session: a user who toggles fifty cells and
then notices the sprite is one cell off, or who wants to move a block of
ink three cells to the right, has no way to do it other than remember exactly
which cells were toggled and toggle them back by hand. A grid editor is
expected to have undo/redo, cancel, mark, cut and paste, and the shapes a
cut makes.

This RFC also splits the toggle in two: `Space` writes ink and `Backspace`
writes a blank cell. One key that flips a cell does not say what the next
press writes, and with marking the two keys act on the whole mark:
`Space` fills every marked cell with ink and clears the mark, and
`Backspace` fills every marked cell with blank and clears the mark too.

The first cut's RFC listed undo, clipboard and marking as left out; this
RFC adds undo, cancel, mark and cut and paste, without changing the rest of
the editor. There is no clipboard apart from the mark: a `utu` sprite is ink
and blank only, so a shape is a set of cells and the mark is where it lives.

## Design

### The one thing new: a pending mark

Each edit is either immediate (`Space` inks the cell under the cursor,
`Backspace` blanks it) or built out of two presses: the first chooses a set
of cells (a **mark**), the second applies something to all of them at once.
In the first cut `Space` is always immediate; with marking, `Space` and
`Backspace` apply to the marked cells when there is a mark and to the cell
under the cursor when there is not, and both `Ink` and `Blank` end the mark.

In `utu edit` a sprite has no drawing modes (write, line, box, bucket), so the
mark is built with the cursor alone in this cut: the mark action marks or
unmarks the cell under the cursor, the arrows move without touching the mark,
and marking a cell twice unmarks it. Marks can be anywhere in the sprite (a
scatter of cells, not only a rectangle), which is what a sprite edit wants:
the cells of a face are not a rectangle. How the user picks the cells of a
mark (a key on the cell under the cursor, a line, a rectangle) is means that
can be added one by one; the core of the mark is in
[20261230-rfc-mark](../closed/20261230-rfc-mark.md).

A mark is dropped when the session changes what is marked by cut/paste or by
cancel. It changes no cell, but undo does step back through it: what undo
takes back, and the length of the history, is settled in
[20261230-rfc-undo-scope-and-history-limit](../closed/20261230-rfc-undo-scope-and-history-limit.md).

A **pending state** is something the user started and has not yet been
finished: a mark is one, and a paste waiting for a key would be another if
one is ever added. Cancel returns the editor to a neutral state from any
pending state.

### The actions, not the keys

This RFC settles the actions phase 2 adds, not which key each one gets: the
keys and the legend are settled where each action is implemented. The
actions, with the keys this RFC suggests and the plan starts from:

```text
Ink                  fill every marked cell with ink and clear the mark, or write ink under the cursor
Blank                fill every marked cell with blank and clear the mark, or write a blank under the cursor
Mark                 a cell under the cursor: toggle it in the mark
Undo                 put back what the last edit changed (cells, mark)
Redo                 put the last undone edit back
Cut                  blank the marked cells, leaving the ink cells as the mark
Copy                 lift the ink cells into the mark, leaving the sprite as it is
Paste                write the mark's shape at the cursor, the written cells as the mark
Cancel               break off what is pending (the mark), return to a neutral state
```

`Ink` and `Blank` replace the first cut's toggle: `Space` writes ink and
`Backspace` writes a blank, so a drawing key says what pixel it writes. A
cell that already holds the pixel is left alone, and the press is not
recorded in the undo history. With a mark `Ink` and `Blank` fill every
marked cell and clear the mark in one edit (cancel clears it without the
fill; cut and paste move it). The mark is part of what undo
likewise takes back (and so would a later edit like a flip); the history's
length is 1000 edits. Both are settled in
[20261230-rfc-undo-scope-and-history-limit](../closed/20261230-rfc-undo-scope-and-history-limit.md).

`Cancel` is the editor's general cancel, as Emacs's `C-g`: a user who wants to
break off what they are doing gets a neutral state to start again from. What
is pending is dropped and recorded as a mark change, so it can be undone; a
finished edit is left to `Undo`.

The candidate keys are `Enter` (⏎) for mark, `x` cut, `c` copy, `y` paste,
`u` undo, `C-u` redo, `C-g` cancel. `C-g` for cancel and `Enter` for mark
are by the user's choice: a mistyped cancel is harmless where a mistyped
letter could act on a cell, and `Enter` is where a user reaches to confirm;
the rest are only a suggestion, and this RFC neither picks nor rejects any
of them. How they are spelled in the legend is settled with the keys, where
they are implemented.

### Undo and redo

Undo is a history of the edits the user made, newest last. Each record is
what the edit changed, not a copy of the grid, so a record is small however
large the sprite is. A cursor move is not an edit and is not recorded. The
mark is part of what undo takes back, and the details of what a record holds
are settled with the mark in [20261230-rfc-mark](../closed/20261230-rfc-mark.md).

A new edit clears the redo stack. Undo moves the newest record to redo and
puts what it changed back; redo moves it back and puts it in again. A press
that changes nothing records nothing. How long the history is kept and that
undo includes the mark are settled in
[20261230-rfc-undo-scope-and-history-limit](../closed/20261230-rfc-undo-scope-and-history-limit.md):
1000 edits, and the mark as well as the cells.

Undo after a save: the file holds what was saved, the grid holds what was
undone, and `*` comes back on the status line. `s` writes the undone state;
undoing past a save does not restore the file, it only moves the grid.

### Cut and paste

There is no clipboard apart from the mark: a `utu` sprite is ink and blank
only, so a shape is a set of cells, and the mark, itself a set of cells, is
where a cut shape lives. The mark's core is settled in
[20261230-rfc-mark](../closed/20261230-rfc-mark.md).

Cut leaves the marked cells blank and makes the cells that were ink the new
mark, in one edit; a mark whose cells are all blank lifts nothing and
becomes an empty mark. Copy leaves the same cells in the sprite and makes
them the mark: it is `Cut` without the blanking.
Paste writes the shape of the mark at the cursor, the shape taken at offsets
from the mark's top-left corner, and makes the cells it wrote the new mark,
so it can be pasted once more; a part of the shape that does not fit in the
sprite is dropped.

Paste is driven like `Ink` and `Blank` and not like a mode of its own: the
press puts the shape down at once with its top-left corner on the cell under
the cursor, and the cursor stays where it was. What it does not do is end
the mark: `Ink` and `Blank` clear the mark because the edit is done with it,
while a paste leaves the shape as the mark, where it wrote it, so that the
user can paste it again or change it like any other mark. A paste waiting
for a key at each cell, and a preview of the shape before it is put down,
are left to a separate RFC if they are wanted; this RFC only says what a
paste writes.

### Cancel

Cancel is the editor's general cancel, like Emacs's `C-g`. It breaks off
whatever the user is in the middle of and returns the editor to a neutral
state, so that a user can start over at any point without thinking about
what is still pending.

What it drops is everything pending: the mark, and whatever pending state a
later RFC adds. It does not undo anything that is already an edit: an edit
made by `Ink`, `Blank`, `Cut`, `Copy`, `Paste` or a `Mark` is in the history,
and `Undo` is what takes it back; the cursor stays where it is; the history
is left alone. Dropping the mark is recorded like any other mark change, so
an `Undo` after a `Cancel` puts the mark back. With nothing pending the
editor is already neutral and cancel does nothing.

Each RFC that adds a pending state says so, so that cancel knows to drop it.

In the library, cancel is one method `EditState::cancel` that drops what is
pending in one place, so that a state a later RFC adds is dropped by the
same action.

### Structure

The library is Sans I/O, so the new state goes in the library:

- `edit_state.rs` gains the history (undo and redo stacks of `Edit`) and the
  mark (a set of `(x, y)` cells). The editing methods (`ink`, `blank`,
  `mark`, `cut`, `copy`, `paste`, `undo`, `redo`, `cancel`) stay there,
  and `toggle` is removed; `EditState` is still a plain value with no
  terminal.
- `edit_action.rs` maps the new keys to the new `EditAction`s and
  `apply_action` to the state.
- `edit_render.rs` paints the marked cells and the legend's new rows. A paste
  preview is not part of this cut. The cursor's cell and the mark need
  not look different: the mark is painted as a reversed cell, the cursor is
  the terminal's cursor as before.
- `app.rs` is unchanged: the keys go through the same resolver.

## Alternatives

**Cancel drops only the mark and says nothing about other pending states.**
A later RFC can add a pending state of its own, and each new state would need
its own key to leave it. A general cancel is the one way out of whatever is
half done; a state is canceled by saying it is a pending state, not by adding
a key for it.

**A `Delete` of its own, beside `Cut` and `Blank`.** A `Delete` that blanks
the marked cells and clears the mark is what `Blank` does on a mark, and a
`Cut` whose lifted cells are dropped is the same again; a separate key would
be a second way to the same result, and the user who wants to paste the
shape has `Cut` and the user who wants it gone has `Blank` and `Cancel` too.

**A mark is a rectangle, dragged between two corners.** A rectangle is
enough for moving a block. A sprite is a pixel grid, so a scatter (a mark
press per cell) is what the usual edit is: a clumsy rectangle (two ears, two eyes) is
not what a rectangular drag chooses.
Rectangular marks are left for later if they are wanted; a set of cells
covers both.

**A clipboard apart from the mark, or the terminal's clipboard (OSC 52).**
The mark is a `utu` sprite's own place for a shape, and the reasons are in
[20261230-rfc-mark](../closed/20261230-rfc-mark.md). A text string of `⬛`/`⬜` in the
terminal's clipboard would leave `utu` dependent on the terminal's
clipboard support and on the terminal's font, and a sprite shape is cells,
not text.

**Undo keeps a copy of the whole grid per edit, or a snapshot of the file.**
Copying the whole grid per keystroke is a copy of the file per press, and a
sprite session of hundreds of presses grows quickly. A record of the cells
the edit changed is small.

**Undo is in the binary's `app.rs` beside the terminal.** The history is a
pure value and a pure function over it can be tested from `tests/` without a
terminal; the module layout RFC puts the Sans I/O core in the library, and
the first cut follows it.

## Out of scope

This RFC settles what phase 2 does, not how it is driven. The keys of the
new actions, and how they are spelled in the legend (which keys mark, cut,
copy, paste, undo, redo and cancel; how redo is written; what `Space` and
`Backspace` read as in the legend; the order of the legend rows), are
settled where each action is implemented, not here. These are left to
separate RFCs:

- A paste preview at the cursor before the shape is put down, and a paste
  that waits for a key at each cell instead of putting the shape down at once.

## Outcome

Accepted. Undo, redo, cancel, mark, cut, copy and paste were built in the
library (`edit_state.rs`, `edit_action.rs`, `edit_render.rs`) with the
plan `20261230-plan-edit-phase2`.
The toggle was replaced by `Ink` and `Blank` (`Space` and `Backspace`), and
the mark's core, its modes and its tools were built after them. The keys
and the legend were settled where each action was implemented, as the RFC
left them.

