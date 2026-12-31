# RFC: What undo takes back, and how much of it is kept

## Summary

Undo is not limited to the cells: it takes back what an edit to the mark
changes as well. A mark changed by `Ink`, `Blank`, `Cut`, `Copy` or `Paste`,
a mark change by a means of picking cells, and the cells an edit writes
(`Ink`, `Blank`, `Cut`, `Paste`), are all part of what undo takes
back. The details of how each edit touches the mark
are settled with the mark in [20261230-rfc-mark](20261230-rfc-mark.md). The
history keeps the last 1000 edits. This replaces what
[20261230-rfc-edit-phase2](20261230-rfc-edit-phase2.md)
leaves as a one-line rule ("A mark is not an edit") and to the implementation
(the length of the history), and says why that is the rule rather than a
matter of taste.

## Motivation

[20261230-rfc-edit-phase2](20261230-rfc-edit-phase2.md) says a mark is not an
edit because it changes no cell, and that undo does not step back through
it. That says how the editor is built, not what a user expects: the rule is
stated in terms of the grid, so it can be read as an accident of the data
rather than a decision.

Take the case the rule is written against: a user marks ten cells of a face
with the mark key, cuts them, and then presses undo to take the cut back. If
undo moves only the cells, the ten cells come back, but the mark does not
(the cut turned it into the cells it lifted, and undo leaves it there). The
user who wanted the cut undone has to mark the ten cells again to do
anything else with them. If instead the user marked the ten cells and then
pressed undo to unmark them, nothing happens at all, because a mark is not a
cell change to step back through.

The mark is state the user built out of many presses, and the next `Cut`,
`Copy` or `Paste` is about it. It is not painted into the grid, so
"changed a cell" picks it out as a side effect rather than as a thing undo
is for, but the user thinks of it as what was done.
What undo is about is not obvious from the grid alone, so the rule has to be
decided as a rule about the user's actions, not inferred from what a cell
holds.

The length of the history is likewise left to the implementation in that
RFC, and an implementation that picks a number without saying why cannot be
argued with; a number written down can be changed later, on purpose.

## Design

### Undo takes back the edit, and the session state it changed

The rule is about the object of undo, not its form: undo is not limited to
the cells, and it includes the mark. A change to the mark — a mark press on a
cell, or a mark changed by `Ink`, `Blank`, `Cut`, `Copy` or `Paste` — is part of what undo
takes back, along with the cells that the same edit changed. Undo puts the
mark back as it was before the edit; how
exactly each edit touches the mark, whether one mark press is one step or
merged with its neighbours, and so what each record carries, is settled
in [20261230-rfc-mark](20261230-rfc-mark.md), not here.

- What the record holds (the changed cells with before and after pixels,
the mark before and after) is the form, and is left to the implementation
beside the mark. What matters here is that the record has room for both,
and that a record of cells alone is not enough.
- An edit that changes nothing records nothing. A new edit clears the redo
stack. Undo after a save moves the grid and brings the `*` back; redo
marks the session dirty the same way. The flag follows the cells: a
record that changed only the mark leaves the flag as it was, since the
file holds the cells and a mark change leaves the file as it was.
- `Cancel` drops what is pending (the mark, and whatever pending state a
later RFC adds) and records that change, so an `Undo` after a `Cancel` puts
the mark back. An edit is left to `Undo`; cancelling a half-done mark is not
undoing an edit, but the cancelled mark is itself undoable.

### The history keeps 1000 edits

The undo stack holds at most `HISTORY_LIMIT` = 1000 edits; when a new edit
is recorded with the stack full, the oldest is dropped from the bottom and
is no longer undoable. The redo stack is not bounded, but it cannot grow
past the number of edits that were undone.

## Alternatives

**Undo takes back cells only, not the mark.** The earlier form of this
rule: undo moves the cells and nothing else. That makes every edit one kind
of change, but it is the rule this RFC replaces: the user who cuts ten
marked cells and undoes has the cells back with the mark left where the cut
put it, so the undo is half done. It also leaves no undo for marking at
all.

**A mark is not a history step; undo skips marking.** The earlier form of
this rule: a mark changes no cell, so undo walks past it and only `Cancel`
or a press on the cell again drops a mark. That leaves a user who marked
the wrong cell with no undo for it, and makes undo of a cut put the cells
back but not the mark that was cut. A mark is part of what undo takes back;
whether one mark press is one step or merged with the presses beside it is
settled in [20261230-rfc-mark](20261230-rfc-mark.md).

**No bound on the history.** A bound is a guess about how long a session
runs, and an unbounded stack is simple, but it grows with every edit for the
life of the process and is never freed. A grid editor session is long and
an edit is cheap, so a bound is kept; 1000 is large enough that a long drawing
session is entirely undoable and still bounds the memory to a fixed size.

**The bound counts cells, not edits.** A `Cut` of fifty cells would cost
fifty, so a user who cuts a block many times would reach the bound sooner.
The edit is the action the user took and the one undo steps back; a record of
many cells is one step, so the unit is the edit.

## Open questions

None. If experience shows that 1000 edits ends a session before a user is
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
