# RFC: A mode for changing the shape of the mark — move it, flip it, turn it

## Summary

`utu edit` gains one notion of a **mode**: a state the editor enters to work
on the marked cells as a shape instead of writing pixels. The first modes
are the shape edits of the mark: move it by an offset, flip it upside down or
left to right, and turn it by a quarter turn. A mode is a pending state, so
`Cancel` leaves it; a shape edit is one edit in the undo history, with the
cells and the mark before and after.

This RFC settles only the concept and these first modes. The mode is
entered and left by a key of its own (for now `Tab`), with a mark required
to enter it, and the status line shows the mode the editor is in; the
legend shows the mode's row as an emoji. What direction the move steps in
and the preview on the screen are left to a later RFC if they are wanted.

## Motivation

There are no modes in `utu edit` yet: the editor has immediate edits
(`Ink`, `Blank`) and the mark, and `Paste` was settled to be immediate too.
A mode would let the user act on the marked cells as a whole rather than
cell by cell:

- A user draws an eye as a scatter of eight cells, then wants it one cell
  to the right. Today the only way is to blank the eight cells and ink the
  eight new cells by hand. With a move mode the user marks the eye, enters
  the mode, and the eight cells go over as one edit.
- A user draws a mouth that is one cell too high, or an asymmetric ear that
  should face the other way: flip and turn are the same operation on the
  marked cells, and both are shape edits of the mark in the same mode.
- A user wants to try moving a shape a couple of cells and look at it before
  keeping it: with the shape edits as a mode, the mark is left on the
  screen, moved, and taken back with `Undo` or `Cancel` as any edit.

## Design

### What a mode is

The editor has no modes now. A **mode** is a state the editor is in until
something leaves it; while it is in a mode, what the keys do is what the
mode does. A mode is a pending state in the sense of
[20261230-rfc-edit-phase2](20261230-rfc-edit-phase2.md): `Cancel` returns
the editor to its neutral state from any mode, and a mode that a later RFC
adds is a pending state too.

What a mode acts on is the mark: the marked cells are the shape a shape
edit works on. Entering the mode requires a mark: with no mark the key
does nothing and says so on the message line, as `Cut` and `Paste` with no
mark do. The mark is the shape the mode was entered to work on, so there
is no mode to be in without one.

This RFC settles one mode and one kind of edit in it: the **shape edit**
mode, where the user moves, flips or turns the marked cells. The key that
enters the mode is `Tab` for now (the binding RFC settles whether to keep
it), and the legend shows the mode's row as an emoji. The exact direction
of each shape edit is left to a later RFC.

### Shape edits

A shape edit takes the marked cells as a shape and puts it down elsewhere,
or the same place facing another way:

- `Move` moves the marked cells by a step: the cells are lifted from where
they were (set to `⬜`) and written at the offset. The shape keeps its
orientation. The mark moves with it: it becomes the cells the shape was
written at.
- `Flip` mirrors the shape about its bounding box's middle: left to right
  or upside down. The cells stay where they are in the sprite, facing the
  other way. The mark becomes the flipped shape.
- `Turn` turns the shape by a quarter turn about the middle of its bounding
  box. The mark becomes the turned shape.

A shape edit that takes the shape outside the sprite drops the part that
does not fit, as `Paste` does; the mark keeps only the cells that were
written. A shape edit that changes no cell and no mark (a `Flip` of a shape
that is symmetric, a `Move` of an empty mark) records nothing, as an edit
that changes nothing does.

What the mark is after a shape edit is the shape at its new place: a user
who moved an eye keeps it marked, so a second move or a flip acts on the
same shape. A shape edit does not end the mode: the mode is entered, a
shape edit is made, and the editor stays in the mode on the new shape so
the user can step it again. Pressing the mode's key (`Tab`) again, or
`Cancel`, leaves the mode and returns the editor to its neutral state,
where the drawing keys are themselves again.

### Undo and the history

A shape edit is one edit in the undo history, with the cells and the mark
before and after, as any edit in
[20261230-rfc-mark](20261230-rfc-mark.md) is. One `Undo` takes back one
`Move` (or one `Flip`, or one `Turn`), cells and mark together. Entering
or leaving a mode is a pending state change and not an edit: it records
nothing, like `Cancel`'s work.

### Structure

- `edit_state.rs`: `EditState` gains the mode (a field that is the neutral
  state or the shape edit mode, an enum), and the shape edits `move_by`,
  `flip`, `turn` there. The shape edits record the same way the other edit
  methods do: cells, then the mark before and after.
- `edit_action.rs`: the actions `EnterShapeEdit` (name to be settled),
  `Move`, `Flip`, `Turn`; `apply_action` applies them and a `Cancel` leaves
  the mode.
- `edit_render.rs`: the legend gains the mode's row, an emoji row for now,
  and the status line shows the mode the editor is in (nothing in the
  neutral state); a preview is not part of this cut.
- `app.rs`: unchanged; the keys go through the same resolver.

## Alternatives

**Shape edits as immediate keys, without a mode.** Then `Flip` and `Turn`
could be a key press each on the mark, as `Cut` and `Copy` are. But a
`Move` has a direction (up, down, left, right), so the user needs a way to
say which way; a mode makes the shape edit's keys the subject of the mode,
and lets the user step a shape around before leaving it.

**A mode that changes what every key does, as Vim's modes do.** Then the
whole keyboard means something else in the mode, and a user who enters it by
mistake cannot draw until they leave. The mode here is only for the shape
edits of the mark; the drawing keys stay themselves.

**A mode entered without a mark.** A mode that works on no shape is a mode
that does nothing; requiring the mark makes entering it a clear step, and
a user with no mark hears why nothing happened.

**A shape edit that writes a new shape without lifting the old one.** A
`Move` that copies the marked cells leaves the old shape behind, which is
what `Copy` and `Paste` do; a move that the user means to move the shape
must lift it. Lifting is what `Cut` does, and the shape edit is `Cut` plus a
write at a new place, as one edit.

## Settled questions

- The mode is entered by a key of its own (`Tab` for now), so entering is a
  visible step and the user knows what the next press acts on; the binding
  RFC decides whether `Tab` stays.
- A shape edit does not end the mode: the editor stays in it on the new
  shape so the user can step it again. Pressing the mode's key (`Tab`)
  again, or `Cancel`, leaves the mode and the drawing keys are themselves
  again.
- The status line shows the mode the editor is in, so the user sees at a
  glance that the mode is still on; the neutral state shows nothing there.
- The mark keeps the shape after a shape edit, so a second shape edit acts
  on the same shape.
- Entering the mode with no mark does nothing and says so on the message
  line, as `Paste` with no mark says so.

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
