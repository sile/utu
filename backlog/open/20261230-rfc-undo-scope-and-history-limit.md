# RFC: What undo takes back, and how much of it is kept

## Summary

Undo takes back cell changes only: the edits `Ink`, `Blank`, `Cut`, `Delete`
and `Paste` make, and not the mark a user built with `;` or the mark that
`Cut`, `Paste` and `Cancel` drop or replace. The history keeps the last 100
edits. Both replace what
[20261230-rfc-edit-phase2](20261230-rfc-edit-phase2.md)
leaves as a one-line rule ("A mark is not an edit") and to the implementation
(the length of the history), and say why that is the rule rather than a
matter of taste.

## Motivation

[20261230-rfc-edit-phase2](20261230-rfc-edit-phase2.md) says a mark is not an
edit because it changes no cell, and that undo does not step back through
it. That says how the editor is built, not what a user expects: the rule is
stated in terms of the grid, so it can be read as an accident of the data
rather than a decision.

Take the case the rule is written against: a user marks ten cells of a face
with `;`, cuts them with `x`, and then presses undo to take the cut back. The
cells come back, because they changed, but the mark does not: it was dropped
by the cut. The user who wanted the cut undone has to mark the ten cells
again to do anything else with them. If instead the user marked the ten
cells and then pressed undo to unmark them, nothing happens at all, because
a mark is not an edit to step back through.

The mark is a pending state the user built out of many presses. It is not
painted into the grid, so "changed a cell" picks it out, but it is what the
next `Cut`, `Delete` or `Paste` is about. What undo is about is not obvious
from the grid alone, so the rule has to be decided as a rule about the user's
actions, not inferred from what a cell holds.

The length of the history is likewise left to the implementation in that
RFC, and an implementation that picks a number without saying why cannot be
argued with; a number written down can be changed later, on purpose.

## Design

### Undo takes back edits, not the mark

The history holds edits: a change of cells made by `Ink`, `Blank`, `Cut`,
`Delete` or `Paste`. It does not hold the mark, and it does not hold a change
to the mark that an edit also makes:

- `;` toggling a cell in the mark is not recorded, and undo does not unmark
  it. There is no one-key way to undo a mark; `Cancel` drops the mark (which
  is what the user wants when half-way through marking and changing their
  mind) and the same `;` on a marked cell unmarks it.
- `Cut` drops the mark and `Paste` replaces it, and undo of a cut or a paste
  moves the cells back but leaves the mark as it now is. The mark is not a
  file, it is a selection the user has; undo does not put a selection back.
- `Cancel` drops the mark with no edit and nothing to record.

The recorded unit is the edit: one `Ink` or `Blank` on the cell under the
cursor, or one whole `Ink`/`Blank`/`Cut`/`Delete`/`Paste` over all marked
cells, is one record of the cells it changed with their before and after
pixels. An edit that changes no cell records nothing. A new edit clears the
redo stack. Undo after a save moves the grid and brings the `*` back; redo
marks the session dirty the same way.

### The history keeps 100 edits

The undo stack holds at most `HISTORY_LIMIT` = 100 edits; when a new edit is
recorded with the stack full, the oldest is dropped from the bottom and is
no longer undoable. The redo stack is not bounded, but it cannot grow past the
number of edits that were undone.

## Alternatives

**Undo also takes back the mark.** Each record could carry the mark before and
after the edit as well as the cells, so that undoing a `Cut` restores the
mark too. That makes undo "put the session back to the last state", which is
a fair thing to want, but it makes the record depend on the mark, and marking
is the one thing in the editor that is not painted. The user who marks ten
cells, cuts, and is unsure of the cut wants the cells back, and marking them
again is cheap (`;` per cell, the cursor already there). The user who wants a
selection restored is the rarer case, and `Cancel` is what drops a mark when
the user changes their mind about it. Keeping the mark out keeps a record one
kind of change and keeps the history about the sprite, not the session.

**Every mark press is a history step.** Undoing would walk back through the
`;` presses one by one. That turns a selection into a stack of edits and
makes undo do the work of unmarking, which `;` on the same cell already does;
with fifty marked cells, fifty undos to unmark them is not what a selection is
for.

**No bound on the history.** A bound is a guess about how long a session
runs, and an unbounded stack is simple, but it grows with every edit for the
life of the process and is never freed. A grid editor session is long and
`Ink` is cheap, so a bound is kept; 100 is small enough to bound the memory
and large enough to cover any undo a user reaches for in one sitting.

**The bound counts cells, not edits.** A `Cut` of fifty cells would cost
fifty, so a user who cuts a block many times would reach the bound sooner.
The edit is the action the user took and the one undo steps back; a record of
many cells is one step, so the unit is the edit.

## Open questions

None. If experience shows that 100 edits ends a session before a user is
finished undoing, the number is the one thing to change.

## Outcome

<!-- NOKORI_TODO: the one section written later, when `nokori close` moves
this file. It stays empty while the RFC is open, this comment and all, and
the comment is deleted in the same edit that writes the section -- which is
the close, since `close` refuses a file whose outcome is still empty.

The sections above are written before the item moves: by the time `nokori
close` moves this file, they are written and their comments are gone.

Those sections may be rewritten as long as the item is open, as often as the
understanding changes. What they may not become is a description of work
already done.

Say whether the RFC was accepted or rejected, and why. When it is accepted,
name the change that implements it, or the item that does, if the work happens
somewhere else.

To refer to another item, link it:
[20261114-bug-empty-input](../closed/20261114-bug-empty-input.md). Link only an item
that is already closed: never link one that is still open, not even as
background. The rule is about this section and not the file: a closed item
may not cite an open one, while an open item may cite either, so a section
above this one may link an open item. Run `nokori explain references` for the
paths and the rule.

An accepted RFC can still be overturned later. Say so in the later item and
cite this one; do not edit this file afterwards to follow it.

Once this section is written, treat the file as closed: do not
edit any part of it again, and append nothing later. If something turns up
later, leave the file as it is and open a new item that cites this one and
acts on it.

Delete this comment in the same edit that writes the section, and commit both
together with the move. -->
