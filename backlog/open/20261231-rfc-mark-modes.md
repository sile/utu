# RFC: A mode for transforming the mark — move it, flip it, turn it

## Summary

`utu edit` gains one notion of a **mode**: a state the editor enters to
transform the mark instead of writing pixels. The first mode is the
**transform** mode: in it the mark is moved by an offset, flipped upside
down or left to right, and turned by a quarter turn. A transform changes
only the set of marked cells and leaves the sprite's cells alone —
painting the marked range is `Ink`'s work. A mode is a pending state, so `Cancel` leaves it; a
transform is one edit in the undo history, with the mark before and after.

This RFC settles only the concept and this first mode. The mode is
entered and left by a key of its own (for now `Tab`), with a mark required
to enter it; the legend is the mode's own, and the status line shows the
mode the editor is in. The move is the editor's ordinary move keys
(one cell per press, the cursor staying put on a key and moving with a
click, which moves the mark by the same step); `Flip` is `h` and `v`, and
`Turn` is `r`, a quarter turn clockwise. There is no preview.

## Motivation

There are no modes in `utu edit` yet: the editor has immediate edits
(`Ink`, `Blank`) and the mark, and `Paste` was settled to be immediate too.
A mode would let the user act on the marked cells as a whole rather than
cell by cell:

- A user draws an eye as a scatter of eight cells and wants the next
  `Ink` one cell to the right. Today the mark has to be made cell by cell
  on the new spot. With a move mode the user marks the eye, enters the
  mode, moves the mark over, and inks it.
- A user marks a mouth or an ear that is one cell too high, or facing the
  wrong way: flip and turn are the same operation on the set of marked
  cells, and both are transforms of the mark in the same mode.
- A user wants to try moving a mark a couple of cells and look at it before
  using it: the transforms are edits of the mark, so the move can be taken
  back with `Undo` or `Cancel` as any edit.

## Design

### What a mode is

The editor has no modes now. A **mode** is a state the editor is in until
something leaves it; while it is in a mode, what the keys do is what the
mode does. A mode is a pending state in the sense of
[20261230-rfc-edit-phase2](20261230-rfc-edit-phase2.md): `Cancel` returns
the editor to its neutral state from any mode, and a mode that a later RFC
adds is a pending state too.

What a mode acts on is the mark: the marked cells are what a transform
works on. The mode is named **transform**. Entering the mode requires a
mark: with no mark the key does nothing and says so on the message line,
as `Cut` and `Paste` with no mark do. The mark is what the mode was
entered to work on, so there is no mode to be in without one.

This RFC settles one mode: the **transform** mode, where the user moves,
flips or turns the marked cells. The key that enters the mode is `Tab` for
now (the binding RFC settles whether to keep it); the legend is the mode's
own (see below). A transform is `Move` (the ordinary move keys), `Flip`
(`h` and `v`) or `Turn` (`r`).

### Transforms

A transform changes the set of marked cells and only that: the sprite's
cells, whether `⬛` or `⬜`, stay as they are, because what they hold has
nothing to do with the mark. Painting the marked range is `Ink`'s work,
not a transform's.

- `Move` moves the mark by a step of one cell: every marked cell becomes
the cell one step away. The step is the editor's ordinary move: the
arrow keys and their like, one cell per press, with the cursor staying
where it is, and a click on a cell moving the cursor there and the mark by
the same distance. The mark keeps its orientation.
- `Flip` mirrors the mark within its bounding box, left to right on `h` or
  upside down on `v`: a cell's column and row swap with the other end of
  their span (the first with the last, the second with the second-last, and
  so on — no centre is computed, so an even span is no special case).
- `Turn` turns the mark by a quarter turn clockwise on `r` (90 degrees
  each press) within its bounding box: a cell at `(dx, dy)` from the box's
  top-left goes to `(box_height - 1 - dy, dx)` in the turned box, whose
  width is the old height and whose height is the old width. Again the
  box's span is used as indices, so a cell lands on a cell whatever the
  parity of the sides.

A transform that takes the mark outside the sprite drops the part that
does not fit, as `Paste` does: the mark keeps only the cells inside the
sprite. A transform that changes no marked cell (a `Flip` of a symmetric
mark) records nothing, as an edit that changes nothing does.

A transform does not end the mode: the mode is entered, a transform is
made, and the editor stays in the mode on the new mark so the user can
step it again. Pressing the mode's key (`Tab`) again, or
`Cancel`, leaves the mode and returns the editor to its neutral state,
with the neutral editor's own keys and legend.

### The mode's bindings and legend

A mode has its own keys and its own legend: the transform mode resolves
input against its own binding table and shows its own legend rows, rather
than the neutral editor's rows with a few added. The keys of a mode are
therefore a namespace of their own, and the legend of the editor is one
legend per mode, not one list shared by all. The bottom row of the legend
keeps `Esc` as the neutral editor's does, the neutral legend shows the key
that enters the mode (`⇥ transform`) and the mode's legend shows the key
that leaves it (`⇥ leave`), and the status line shows the mode's name, so
a user always sees which mode is on and how to leave it. The name of the
mode is `transform`.

The mode's binding table is defined on its own, key by key, rather than
inheriting the neutral editor's and adding to it. The few keys that have
to work everywhere — `Undo`, `Redo` and `Quit` (and `Cancel`, which leaves
the mode) — are bound in the mode's own table as well, with the smallest
set that lets a user undo a transform or get out of the editor. A key the
mode does not bind does nothing there.

### Undo and the history

A transform is one edit in the undo history, with the mark before and
after and no cell change, as a mark-only change in
[20261230-rfc-mark](20261230-rfc-mark.md) is. One `Undo` takes back one
`Move` (or one `Flip`, or one `Turn`), putting the mark back. A transform
changes no cell, so the dirty flag is left as it was, as a mark change
leaves it. Entering or leaving a mode is a pending state change and not an
edit: it records nothing, like `Cancel`'s work.

### Structure

- `edit_state.rs`: `EditState` gains the mode (a field that is the neutral
  state or the transform mode, an enum), and the transforms `move_by`,
  `flip`, `turn` there. Each is a mark-only record: the mark before and
  after, no cell change. Moving in the mode is the ordinary cursor move: a
  key moves the mark without the cursor, a click moves both.
- `edit_action.rs`: the actions `TransformToggle` (to enter and leave),
  `Move`, `Flip`, `Turn`, resolved per mode as the search mode is (`h` and
  `v` for `Flip`, `r` for `Turn`, the move keys for `Move`); `apply_action`
  applies them and a `Cancel` leaves the mode.
- `edit_render.rs`: the legend is per mode (the transform mode has its own
  legend rows, the same bottom border as the neutral editor's), and the
  status line shows the mode the editor is in (nothing in the neutral
  state); there is no preview.
- `app.rs`: the keys go through the mode's resolver, as they do in the
  neutral editor.

## Alternatives

**Transforms as immediate keys, without a mode.** Then `Flip` and `Turn`
could be a key press each on the mark, as `Cut` and `Copy` are. But a
`Move` has a direction (up, down, left, right), so the user needs a way to
say which way; a mode makes the transform's keys the subject of the mode,
and lets the user step the mark around before leaving it.

**A mode that changes what every key does, as Vim's modes do.** Then the
whole keyboard means something else in the mode, and a user who enters it by
mistake cannot draw until they leave. The mode here carries only its own
bindings for the transforms; the neutral editor's keys and legend are not
in it, and the mode has no drawing keys of its own.

**A mode entered without a mark.** A mode that works on no mark is a mode
that does nothing; requiring the mark makes entering it a clear step, and
a user with no mark hears why nothing happened.

**A transform that writes the cells as well as the mark.** A `Move` that
blanked the old cells and inked the new ones would be `Cut` plus `Paste`;
but the mark is a set of cells and says nothing about what the sprite holds
there, so a transform changes only the set, and painting the range stays
`Ink`'s work.

## Settled questions

- The mode is entered by a key of its own (`Tab` for now), so entering is a
  visible step and the user knows what the next press acts on; the binding
  RFC decides whether `Tab` stays.
- A transform does not end the mode: the editor stays in it on the new
  mark so the user can step it again. Pressing the mode's key (`Tab`)
  again, or `Cancel`, leaves the mode and returns the neutral editor with
  its own keys and legend.
- The status line shows the mode the editor is in, so the user sees at a
  glance that the mode is still on; the neutral state shows nothing there.
- A mode has its own keys and its own legend, a namespace separate from the
  neutral editor's: the legend is per mode, its bottom row keeps `Esc`, and
  the status line shows the mode's name. The mode's table is defined on
  its own, key by key; only `Undo`, `Redo`, `Quit` (and `Cancel`) work in
  it, as the smallest set that lets a user undo or leave the editor, and
  anything the mode does not bind does nothing.
- The move is the editor's ordinary move keys (one cell per press, the
  cursor staying put on a key), except that a click moves the cursor too
  and moves the mark by the same distance.
- There is no preview of a transform on the screen.
- The mark keeps its cells after a transform, so a second transform acts on
  the same mark.
- A transform changes only the set of marked cells; the sprite's cells are
  left alone, and painting the marked range is `Ink`'s work. So a transform
  records a mark-only change and leaves the dirty flag as it was.
- `Flip` is `h` (left to right) and `v` (upside down); `Turn` is `r`, a
  quarter turn clockwise, 90 degrees per press.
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
