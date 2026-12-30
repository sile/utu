# RFC: The editing basics `utu edit` adds next — undo, cancel, mark, cut and paste

## Summary

After the first cut (one sprite, a cursor, a toggle, a save), `utu edit`
gains the four editing basics every grid editor needs: undo and redo of what
the user changed, a cancel that drops what is pending, marking cells, and
cutting and pasting them. They are designed together because a mark is what
cut and paste work on, and an undo has to know about all of them. The first
cut's screen, keys and saving stay as they are.

This answers the editor's first cut
[20261228-rfc-edit](../closed/20261228-rfc-edit.md), which left undo,
clipboard and marking out on purpose.

## Motivation

With the first cut the only way to change a cell is `Space`, and the only way
to take a change back is `Space` again on the same cell. That works for a
tyop but not for a painting session: a user who toggles fifty cells and
then notices the sprite is one cell off, or who wants to move a block of
ink three cells to the right, has no way to do it other than remember exactly
which cells were toggled and toggle them back by hand. `../baya/baya_edit`
already has all of these (undo/redo, cancel, mark, cut, delete, paste, and
the shapes a cut makes), and a user coming from it expects them.

The first cut's RFC listed undo, clipboard and marking as left out; this
RFC adds them without changing the rest of the editor.

## Design

### The one thing new: a pending mark

Each edit is either immediate (`Space` toggles the cell under the cursor) or
built out of two presses: the first chooses a set of cells (a **mark**), the
second applies something to all of them at once. In the first cut `Space` is
always immediate; with marking, `Space` applies what the mode says to the
marked cells and nothing when none are marked. That is the shape
`baya_edit` has: one mode's press chooses a range and paints it when it
reaches the end of the marking.

In `utu edit` a sprite has no drawing modes (write, line, box, bucket), so the
mark is built with the cursor alone: `;` marks or unmarks the cell under the
cursor, the arrows move without touching the mark, and marking a cell twice
unmarks it. Marks can be anywhere in the sprite (a scatter of cells, not
only a rectangle), which is what a sprite edit wants: the cells of a face
are not a rectangle.

A mark is not an edit: it changes no cell, so undo does not step back through
it. It is state of the session like the cursor, and is dropped when the
session changes what is marked by cut/paste or by `g` (cancel).

### `EditAction` additions

```text
Mark                 ; a cell under the cursor: toggle it in the mark
Undo                 u
Redo                 C-u
Cut                  x: lift the marked cells into the clipboard, leave blank
Delete               d: blank the marked cells, keep nothing
Paste                y: write the clipboard's shape at the cursor, keep it
PasteOnce            Space when the clipboard holds a shape: write it and clear
Cancel               g: drop the pending mark (and a pending paste if any)
```

`Space` stays as it is with no mark: it toggles the cell under the cursor.
With a mark it applies the clipboard's shape over the mark when there is one,
otherwise it does nothing (a mark without a mode has no press to apply).
`Cancel` (`g`) drops the mark and does nothing else, so a user who marked the
wrong cells can start again without undoing.

Keys follow `../baya/baya_edit` where it has a binding: `;` mark, `x` cut,
`d` delete, `y` paste, `u` undo, `C-u` redo, `g` cancel. The legend gains a
row for each of them (the legend is already 15 columns wide; the rows grow
tall rather than wide).

### Undo and redo

Undo is a history of the edits the user made, newest last (as `baya_edit`'s
`history.rs` does): the edits that changed a cell, not the cursor moves and
not the marks. Each record is the cells it changed and what they held before
and after, not a copy of the grid: a `SpritePixels` of 64 by 64 is 4096
cells, but one edit is the cells it touched.

```text
CellChange { x: u32, y: u32, before: SpritePixel, after: SpritePixel }
Edit = Toggle { change: CellChange }
     | Paint { changes: Vec<CellChange> }   // a cut, a paste, a delete
```

A new edit clears the redo stack. Undo moves the newest record to redo and
puts the cells back; redo moves it back and puts the cells in again.
`baya_edit` keeps a bounded history (1024 edits) and drops the oldest, and so
does this: a sprite session cannot plausibly need more, and the stack stays
small.

Undo after a save: the file holds what was saved, the grid holds what was
undone, and `*` comes back on the status line. `s` writes the undone state;
undoing past a save does not restore the file, it only moves the grid.

### Cut, delete and paste

The clipboard is one shape in memory for the life of the process, the way
`baya_edit`'s `clipboard.rs` has it: a set of cells at offsets from the
shape's top-left corner, each with a pixel, no persistence to disk.

Cut (`x`) lifts the marked cells into the clipboard and leaves them blank in
one edit. Delete (`d`) leaves the same blank cells and puts nothing in the
clipboard. Paste (`y`) writes the clipboard's shape at the cursor, keeping
the clipboard, and one more paste can write it again; if the shape runs past
the right or bottom edge, the part that does not fit is dropped.

Paste does not change the cursor: it stays where it was and the shape is put
down with its top-left corner on it. `Space` after a paste is a toggle again
(a plain `Space`), so no extra key is needed to end a paste.

After a cut the clipboard holds the pixels that were lifted; a delete leaves
what the clipboard held alone, as in `baya_edit`.

### Cancel

Cancel (`g`) drops the mark. It does not undo anything: an edit already made
by `Space` is in the history, and `u` is what takes it back. With nothing
marked there is nothing to cancel, and `g` does nothing.

### Structure

The library is Sans I/O, so the new state goes in the library:

- `edit_state.rs` gains the history (undo and redo stacks of `Edit`), the
  mark (a set of `(x, y)` cells), and the clipboard (a `Clip` of offsets and
  pixels). The editing methods (`toggle`, `mark`, `cut`, `delete`, `paste`,
  `undo`, `redo`, `cancel`) stay there; `EditState` is still a plain value
  with no terminal.
- `edit_action.rs` maps the new keys to the new `EditAction`s and
  `apply_action` to the state.
- `edit_render.rs` paints the marked cells and the clipboard's shape where it
  would go (if a hover preview is wanted), and the legend's new rows. The
  cursor's cell and the mark need not look different: the mark is painted as
  a reversed cell, the cursor is the terminal's cursor as before.
- `app.rs` is unchanged: the keys go through the same resolver.

## Alternatives

**A mark is a rectangle, dragged between two corners.** A rectangle is what
`baya_edit`'s box modes mark, and it is enough for moving a block. A sprite
is a pixel grid, so a scatter (`;` per cell) is what the usual edit is: a
clumsy rectangle (two ears, two eyes) is not what a rectangular drag chooses.
Rectangular marks are left for later if they are wanted; a set of cells
covers both.

**The clipboard is the terminal's clipboard (OSC 52), a text string.** A
text string of `⬛`/`⬜` would leave `utu` dependent on the terminal's
clipboard support and on the terminal's font, and a sprite shape is cells,
not text. It stays in memory, as in `baya_edit`, and the first cut does not
persist it.

**Undo keeps a copy of the whole grid per edit, or a snapshot of the file.**
Copying 4096 cells per keystroke is a copy of the file per press, and a
sprite session of hundreds of presses grows quickly. A record of the cells
the edit changed is small and is what `baya_edit` already does.

**Undo is in the binary's `app.rs` beside the terminal.** The history is a
pure value and a pure function over it can be tested from `tests/` without a
terminal; the module layout RFC puts the Sans I/O core in the library, and
the first cut follows it.

## Open questions

- Should `Space` after `;` mark-and-space paint the marked cells, and with
  what? The design above has `Space` toggle the cell under the cursor when
  nothing is marked, and with a mark it applies the clipboard's shape only
  when the clipboard holds one. A mark without a clipboard then has no press
  to apply. Alternative: a marked-cell paint with `Space` that toggles every
  marked cell (each cell flipped). Expected answer to settle with the user.
- Should the clipboard's shape be previewed at the cursor before `y`/`Space`
  puts it down? `baya_edit` shows a reversed preview hanging off the cursor.
  First cut: no preview unless a mark is shown anyway; the caller paints the
  shape only on paste.
- Should `Cancel` (`g`) also drop a pending paste (a shape put down once and
  waiting for the next press)? With the design above there is no pending
  paste: `y` puts the shape down at once and keeps the clipboard. Expected
  answer: no pending paste in the first cut, so `g` only drops the mark.
- How are the new keys spelled in the legend? `baya_edit` uses `^u` for redo,
  `;` for mark, `x`, `d`, `y`, `u`, `g`; the legend's existing rows are
  `│p ↑` style. Expected answer: the same letter spellings as `baya_edit`.

## Outcome

