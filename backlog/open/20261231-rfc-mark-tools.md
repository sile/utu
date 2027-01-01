# RFC: Mark tools — pick the marked cells with a point, a line, a rectangle, a lasso or a bucket

## Summary

`utu edit` gains **mark tools**: ways of picking the cells of a mark that
are more than one cell at a time. The tools are a point (the cell under
the cursor, toggled as it is today), a straight line between two points,
a rectangle between two corners in two kinds (its outline only, and
filled), a lasso that follows the cursor along a path, and a bucket that
marks the connected region of one pixel colour that the cursor's cell
belongs to. A line and a lasso are two kinds of the same thing: a path
through the cells. A line marks the cells the path passes through; a
lasso also marks the cells inside its closed path — it is the filled
kind, where a line is not. `Cancel` is not a tool: it
drops the pick in progress. A tool is what the
editor always has: in the neutral editor one of the tools is active, and
the user switches to another tool with a key; the active tool's press and
click are how the user sets the points of the pick (or points at a cell),
and the tool adds the pick's cells to the mark. A
tool is not a mode in the sense of
[20261231-rfc-mark-modes](20261231-rfc-mark-modes.md): it has no legend of
its own and only the interpretation of a press or a click changes with the
tool. The mark's core is in
[20261230-rfc-mark](20261230-rfc-mark.md); this RFC settles the tools, not
the keys (which are picked where each tool is implemented), and not the
shape edits of the mark.

## Motivation

[20261230-rfc-mark](20261230-rfc-mark.md) settles that a mark is a set of
cells and leaves how the user picks the cells to its own RFCs. Today the
only way to pick a cell is one press per cell, which is slow for a shape:

- A user wants to move a long horizontal line of ink (a mouth, a hat brim)
  one cell down. Marking sixteen cells one at a time is sixteen presses; a
  straight-line tool picks them in two, and the lasso walked along the
  line and closed back on itself picks the same cells.
- A user wants to cut a 6 by 4 block out of a sprite. A filled rectangle
  tool picks the block in two corners.
- A user wants to move only the outline of a box without its inside. An
  outline rectangle tool picks the border in two corners.
- A user wants to pick an irregular shape (an ear, a tail) whose cells do
  not make a rectangle. A lasso lets the user walk the cursor around the
  shape, close the path, and the tool marks the cells inside the path.
- A user wants to recolour everything inside an outline: the face inside
  the head's ink line, the background around the sprite. A rectangle would
  catch the outline too; a bucket marks the region of one pixel colour that
  the cursor's cell belongs to, so the outline (another colour) bounds it.

Each of these is the same mark as a scatter picked one press per cell; only
the way the cells get into the mark differs.

## Design

### What a tool is

A tool is a means of picking cells of the mark. It exists only in the
neutral editor: the neutral editor always has an active tool, and the user
switches to another tool with a key. There is no neutral state without a
tool, and no step of entering or leaving a tool; switching replaces the
active tool. A mode (the transform mode of
[20261231-rfc-mark-modes](20261231-rfc-mark-modes.md), and any later mode)
has no tools: a tool is a thing of the neutral state, not of a mode. Which
tool is the default active one, and the keys that switch, are settled where
the tools are implemented; this RFC settles the tools, not the keys.

A tool is not a **mode**. A mode, as
[20261231-rfc-mark-modes](20261231-rfc-mark-modes.md) settles it, has its own
keys and its own legend, so the whole keyboard means something else in it.
A tool keeps the neutral editor's keys and legend. The tool changes the
meaning of two things of the neutral editor:

- `Enter` is the tool's press: it places a point of the pick, or finishes
the pick where the tool has no more points to take (the second point of
`Line` and `Rect`, the end of `Lasso`, the one press of `Point` and
`Bucket`).
- A click is a cursor move to the clicked cell and the same as `Enter`
there: the cursor goes to the clicked cell and the tool's press acts on
that cell, as `Enter` would.

Every other key does what it does in the neutral editor, and the legend
does not change per tool.

A tool adds the cells it picks to the mark:

- A point marks the cell under the cursor, or unmarks it when it is
  already marked (the mark's cell press of today).
- A line between two points marks every cell on the line between the two,
  both ends included: it is the path with nothing inside it.
- A rectangle between two corners marks the rectangle's outline, both
  corners included, or every cell inside the rectangle, both corners
  included, in the filled kind.
- A lasso's path is walked cell by cell and then closed, and the lasso
  marks every cell inside the closed path, the cells the path passes
  through included: it is the filled kind of a path, where a line is the
  unfilled one.
- A bucket marks every cell connected to the cursor's cell by cells of the
  same pixel colour, the cursor's cell included; connected means sharing
  an edge, not only a corner.

While the user is setting a tool's points the selected cells are not yet
in the mark, and `Cancel` drops the points taken so far and leaves the
mark as it was before the pick started. When the pick finishes, its cells
are added to the mark in one change, recorded in the undo history as one
mark change with the mark before and after, as
[20261230-rfc-mark](20261230-rfc-mark.md) settles.

### The tools

The tools are `Point`, `Line`, `Rect`, `FillRect`, `Lasso` and `Bucket`.

- **Point**: one press marks the cell under the cursor, or unmarks it when
  it is already marked, and the pick finishes at once. This is the mark's
  cell press of [20261230-rfc-mark](20261230-rfc-mark.md) as a tool.
- **Line**: the first press sets one end and the pick stays open; the
  second press sets the other end and the pick finishes. The cursor moves
  between the two presses without changing the mark. A line marks the
  cells on the line between the two points, and nothing else; a line is
  an unfilled path: it threads the cells, without enclosing any. Since the
  path has two ends, the second press is the one that finishes the pick.
- **Rect**: the first press sets one corner, the second press sets the
  opposite corner, and the pick finishes. Only the outline of the
  rectangle is marked: the cells on its four sides between the corners,
  the corners included.
- **FillRect**: the same two corners and the same pick as `Rect`, but
  every cell inside the rectangle is marked as well.
- **Lasso**: the user walks the cursor, each move adding a point to the path,
  and finishes the pick with a press; the path closes from the last point
  back to the first, and every cell inside the closed path is marked, the
  cells the path passes through included. A lasso is the filled kind of a
  path, as a line is unfilled. A click finishes the lasso as `Enter`
  does.
- **Bucket**: the cursor's cell is the seed, and the pick finishes in one
  press, marking the connected region of that cell's colour. The region
  is bounded by the sprite's edge: a bucket on a blank cell of a sprite
  whose background is blank marks the whole background around the sprite.
  Which pixel colour a cell holds is read from the sprite, not from the
  mark: the bucket is the one tool that looks at pixels.

A tool with no points set, or a lasso of one point (the path closes to
itself), marks nothing and records nothing, and says so on the message
line. A bucket always has its seed, so it always picks at least that one
cell. A lasso walked over the same cell twice marks it once: the mark is
a set of cells. A line between a cell and the same cell is one cell
and marks it. A tool that picks cells already in the mark leaves the
mark as it was and records nothing, as an edit that changes nothing does.

When a tool finishes its pick, the next press starts a new pick with the
same active tool (its points are empty again, and `Point` marks the cell
under the cursor again), or the user switches to another tool first.

A line and a lasso are two ways of walking a path: `Line` places the two
ends of the path with two presses, and `Lasso` walks it cell by cell with
the cursor. Both mark the cells the path passes through. A line is open
and marks only those cells; a lasso's path is closed and marks the cells
inside it as well. So a lasso walked along a straight line and closed
back on itself marks the line, the same as a `Line` between the same two
ends; a lasso walked around a shape picks the shape.

Switching the active tool while a pick is in progress drops the pick's
points so far and leaves the mark as it was before the pick started, as
`Cancel` does: a pick's points belong to the tool that took them. The
editor is then in the new tool with an empty pick, and the next `Enter` or
click starts a new pick there. Switching the tool records nothing, as
entering or leaving the mode does not.

### Undo and the history

A tool's pick is one mark change in the undo history: the mark before the
pick and the mark after it, as one record. One `Undo` takes the
picked cells back. The cursor moved during the pick is not an edit and is
not recorded, as a cursor move is not recorded anywhere.

### Structure

- `edit_state.rs`: `EditState` gains the active tool (a field that is one
  of the tools at all times, and the points the active tool has taken so
  far for the current pick), and the tools pick their cells there.
  `Point` is the mark's cell press (`Mark`) as a tool: it toggles the cell
  under the cursor, so the neutral editor's `Enter` is `Point`'s press.
  The bucket's region search reads the sprite's cells. The pick is recorded the same way the other mark
  changes are: the mark before and after, in one `UndoStep`.
- `edit_action.rs`: the actions that switch the active tool and that set
  a point, and `apply_action` applying them; `Cancel` drops the points of
  the pick in progress. A tool's cursor moves go through the same move
  actions as anywhere else, so the tool sees them as cursor moves; where
  the path of a lasso is kept is the implementation's to settle.
- `edit_render.rs`: the legend gains the rows that switch the tools, and no
  more: a tool's legend is the neutral editor's, as a tool is not a mode. A
  preview of the cells a tool would pick is not part of this cut.
- `app.rs`: the click becomes the cursor move plus the tool's press: where the editor resolves a click to `CursorTo`, it now also resolves it to the `Enter` action of the neutral editor, so a click on a cell moves the cursor there and does what `Enter` would.

## Alternatives

**The tools as immediate keys, without an active tool.** Then a line
could be one key press on a mark and a rectangle another. But a line and a
rectangle need two points, and a lasso needs a path: the user has to be in
the tool while setting them, and the tool is where the points are
collected.

**The tools as modes with a legend of their own.** Then each tool could
show its own legend with its own keys. But the keys a tool changes are
only the press and the click, and a legend per tool would hide the rest of
the editor's keys for one change of interpretation.

**A neutral state without any tool, and tools entered and left by a key.**
Then the editor would be in no tool until the user entered one, and a tool
would finish and leave the editor in the neutral state. But picking cells
is what the editor does all the time, and the one-cell mark is itself a
mean of picking: the editor always has a tool active, and the user
switches it rather than enters and leaves one.

**A tool that replaces the mark instead of adding to it.** Then a user
who picks a line and then a rectangle would lose the line. A tool adds to
the mark, and a user who wants a new mark clears it with `Cancel` or uses
an edit that ends the mark.

**One rectangle tool with a key that toggles a filled or an outline
rectangle.** Then the tools would be one `Rect` and a setting shared by
the editor. But a filled rectangle and an outline rectangle are two
picks the user chooses by what the mark is for, and two tools make the
choice in the same switch as the other tools.

**A lasso that marks only the cells the path passes through.** Then a
lasso walked around a shape would mark the shape's outline alone, as
`Rect` marks a box's outline and a `Line` marks a line. A user who walks
the cursor around a shape means the shape, so the lasso marks the cells
inside the closed path as well.

**A bucket that looks at marks instead of pixels.** A bucket is the point
fill of a sprite editor: it grows over the cells of one colour. A bucket
over the mark would be the complement test (a line close, a rectangle
inside out), which is another tool, not this one.

**A bucket that also grows over cells touching at a corner.** Then a
bucket on a blank background would leak through the diagonal joins between
the ink of an outline and mark the inside of the shape as well. Sharing an
edge is the common crossing and stays inside the outline.

## Open questions

- Do the tools add to the mark or replace it? Expected answer: add, so
  that several picks make one mark.
- Which tool is the active one by default, and how does the user switch
  to another? Expected answer: a tool is always active and the switch is a
  key; the default and the keys are settled where each tool is implemented.
- Is the lasso's path closed from its last point back to its first, or
  left open? Expected answer: closed, so that a lasso that walks around a
  shape encloses it.
- Does a tool pick record the mark once or per cell? Expected answer: one
  record per pick, as one `Ink` is one record.
- A tool pick that adds no cell (a tool with no points, or a lasso of one
  point) marks nothing: is it silent, or a message? Expected answer: a
  message on the message line, as a key that does nothing says so
  (`Paste` with no mark).
- Is a bucket's region the cells of one colour sharing an edge, or also
  those sharing only a corner? Expected answer: sharing an edge, so that a
  blank background does not leak through a diagonal join in an outline.
- Does a bucket finish the pick in one press at the cursor, or wait for a
  second press to confirm? Expected answer: finishes in one press, as the
  seed is already the cursor's cell and the bucket has no second point to
  take.
- Is a click a cursor move only, or the same as `Enter` on the clicked
  cell? Expected answer: the same as `Enter`; the click moves the cursor
  there and the tool's press acts on that cell.
- What happens to a pick in progress when the user switches the active
  tool? Expected answer: the points are dropped as `Cancel` drops them, the
  mark stays as it was before the pick, and the new tool starts with an
  empty pick.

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
