# RFC: Mark tools — pick the marked cells with a point, a line, a rectangle, a bucket or a stroke

## Summary

`utu edit` gains **mark tools**: ways of picking the cells of a mark that
are more than one cell at a time. The tools are a point (the cell under
the cursor, toggled as it is today), a straight line between two points,
a rectangle between two corners (its outline only), and a bucket that marks
the connected region of one pixel colour that the cursor's cell belongs
to, and a stroke that joins a series of points in the order they were set.
A line marks the cells its path passes through, and only those.
Filling the
mark's own interior is not a tool but a neutral editor's action (`Fill`):
it marks the unmarked cells connected to the cursor's cell, bounded by the
mark and the sprite's edge, as the bucket marks the region of one colour.
`Cancel` is not a tool: it drops the pick in progress. A tool is what the
editor always has: in the neutral editor one of the tools is active, and
the user switches to another tool with a key; the active tool's press and
click are how the user sets the points of the pick (or points at a cell),
and the tool adds the pick's cells to the mark. A tool that takes more
than one point may also have a key of its own to finish its pick: the
stroke does. A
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
  straight-line tool picks them in two.
- A user wants to cut a 6 by 4 block out of a sprite. A rectangle tool
  picks the block's outline in two corners, and `Fill` inside the outline
  picks the block.
- A user wants to move only the outline of a box without its inside. An
  outline rectangle tool picks the border in two corners.
- A user wants to pick an irregular shape (an ear, a tail) whose cells do
  not make a rectangle. A rectangle picks around it and `Fill` or the
  bucket fills the shape.
- A user wants to recolour everything inside an outline: the face inside
  the head's ink line, the background around the sprite. A rectangle would
  catch the outline too; a bucket marks the region of one pixel colour that
  the cursor's cell belongs to, so the outline (another colour) bounds it.
- A user wants to pick a path that turns (a curl, a tail, a zigzag): a line
  has only two ends, and a rectangle is straight. A stroke takes any number
  of points in turn, marking each line from one point to the next.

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
has no tools: a tool is a thing of the neutral state, not of a mode. The
tool that is active by default is `Point`, which is the cell press the mark
already has; the keys that switch between tools are the digits `0` to `4`,
which pick `Point`, `Line`, `Rect`, `Bucket` and `Stroke` in that order.
The keys are settled where the tools are implemented; this RFC
settles the tools, not the keys.

A tool is not a **mode**. A mode, as
[20261231-rfc-mark-modes](20261231-rfc-mark-modes.md) settles it, has its own
keys and its own legend, so the whole keyboard means something else in it.
A tool keeps the neutral editor's keys and legend. The tool changes the
meaning of two things of the neutral editor:

- `Enter` is the tool's press: it places a point of the pick, or finishes
the pick where the tool has no more points to take (the second point of
`Line` and `Rect`, the one press of `Point` and `Bucket`). A tool whose
pick the user finishes with a key of its own (the stroke) has that key too;
it ends the pick, leaving the points it took in the mark.
- A click is a cursor move to the clicked cell, and when the neutral
editor's `click-mark` state is on it is also the same as `Enter` there:
the cursor goes to the clicked cell and the tool's press acts on that
cell, as `Enter` would. With `click-mark` off, as it is by default, a
click is the cursor move alone. See
[20270102-rfc-click-mark](20270102-rfc-click-mark.md).

Every other key does what it does in the neutral editor, and the legend
does not change per tool.

A tool adds the cells it picks to the mark:

- A point marks the cell under the cursor, or unmarks it when it is
  already marked (the mark's cell press of today).
- A line between two points marks every cell on the line between the two,
  both ends included: it is the path with nothing inside it.
- A rectangle between two corners marks the rectangle's outline, both
  corners included.
- A bucket marks every cell connected to the cursor's cell by cells of the
  same pixel colour, the cursor's cell included; connected means sharing
  an edge, not only a corner.
- A stroke marks the points it took and the lines between each point and
  the next, in the order they were taken.

A tool's press is one mark change: the cells it picks at that press are
added to the mark and recorded in the undo history as a mark change with
the mark before and after, as [20261230-rfc-mark](20261230-rfc-mark.md)
settles. The first press of `Line` and `Rect` picks the one cell it is
set on and adds it to the mark as `Point` marks its cell; the
second press picks the rest of the shape and adds it too, as a second
record. So a line is two records: the first end on its own, and
the line it drew; one `Undo` takes the line back and leaves the end cell
marked and as the pick's first point again, so the next press finishes
the line from it; another `Undo` takes that back too. The cursor moved
between the presses is not an edit and is not recorded. A press also
records the pick's points before and after it, so `Undo` puts back the
points a press's mark change ended (or started), as it puts back the
mark. `Cancel` drops the points taken so far, leaving the mark as it was
after the presses already taken: the end cell stays marked.

### The tools

The tools are `Point`, `Line`, `Rect`, `Bucket` and `Stroke`.

- **Point**: one press marks the cell under the cursor, or unmarks it when
  it is already marked, and the pick finishes at once. This is the mark's
  cell press of [20261230-rfc-mark](20261230-rfc-mark.md) as a tool.
- **Line**: the first press sets one end, marks that cell in the mark and
  the pick stays open; the second press sets the other end, marks the
  cells of the line between the two ends and the pick finishes. The cursor
  moves between the two presses without changing the mark. A line marks the
  cells on the line between the two points, and nothing else; a line is
  an unfilled path: it threads the cells, without enclosing any. Since the
  path has two ends, the second press is the one that finishes the pick.
- **Rect**: the first press sets one corner and marks that cell, the
  second press sets the opposite corner, marks the rectangle and the pick
  finishes. Only the outline of the
  rectangle is marked: the cells on its four sides between the corners,
  the corners included.
- **Bucket**: the cursor's cell is the seed, and the pick finishes in one
  press, marking the connected region of that cell's colour. The region
  is bounded by the sprite's edge: a bucket on a blank cell of a sprite
  whose background is blank marks the whole background around the sprite.
  Which pixel colour a cell holds is read from the sprite, not from the
  mark: the bucket is the one tool that looks at pixels.
- **Stroke**: a line that can turn. Each press sets a point and marks that
  cell, and each press after the first also marks the line from the point
  before it to the new one, both ends included, as `Line` marks a line; the
  pick stays open until the user finishes it with the finish key (`d`),
  which ends the pick and records nothing, since the marks are already in
  the mark. A stroke of one point is a single marked cell. A stroke is the
  same kind of path as a line: it marks the cells the path passes through
  and nothing inside it, and the lines are the same cells `Line` would mark
  between the same two points.

A tool's press that picks no cell beyond what is already marked records
nothing. A bucket always has its seed, so it always picks at least that
one cell. A line between a cell and the same cell is one cell and marks
it. A tool that picks cells already in the mark leaves the
mark as it was and records nothing, as an edit that changes nothing does.

When a tool finishes its pick, the next press starts a new pick with the
same active tool (its points are empty again, and `Point` marks the cell
under the cursor again), or the user switches to another tool first. The
stroke starts a new stroke on its next press after the finish key.

Switching the active tool while a pick is in progress drops the pick's
points so far and leaves the mark as it was after the presses already
taken, as `Cancel` does: a pick's points belong to the tool that took
them. The editor is then in the new tool with an empty pick, and the next
`Enter` or click starts a new pick there. Switching the tool records nothing, as
entering or leaving the mode does not. A switch that dropped a pick says
so on the message line, as a pick that marks nothing does; a switch with
no pick in progress says nothing.

A tool's finish key does nothing when there is no pick in progress, as
`Cancel` does; it records nothing and says nothing there. The finish key
belongs to the stroke, and the other tools do not use it (a press that
finishes a `Line` or a `Rect` is still `Enter`).

### Filling the mark's inside

Filling an unmarked area inside the mark is not a tool but an action of
the neutral editor, `Fill`: it marks the unmarked cells connected to the
cursor's cell by unmarked cells, sharing an edge and bounded by the mark
and the sprite's edge. It is the bucket's twin with the mark in place of
one pixel colour: the bucket grows over cells of one colour, `Fill` grows
over unmarked cells until it reaches the mark or the sprite's edge. The
cursor's cell being marked, or outside the sprite, does nothing and
records nothing. `Fill` is a mark change like any other: it records the
mark before and after, records nothing when it adds no cell, and leaves
the session's dirty flag alone. It is not a tool because it needs no
pick: one key marks the whole region at once. A mark that bounds the
region may be a rectangle's outline or a circle a tool made later; a
filled rectangle tool would fill only a rectangle.

### Undo and the history

Each press of a tool is one mark change in the undo history: the mark
before the press and the mark after it, as one record, together with the
points of the pick before and after the press when the press changed
them. `Undo` takes back the cells one press picked and puts the pick back
to how it stood before that press, so a line is two records — the first
end cell, and the line — and one `Undo` takes the line back alone and
leaves the first point in the pick again. A stroke's presses are records
the same way, one per press: the first point, then each line from the
previous point to the new one. Its finish key changes no cell and records
nothing; an `Undo` after finishing a stroke takes back the stroke's last
line and puts its last point in the pick again, so the next press
continues the stroke from it, as a line's undo puts its first end back in
the pick. The cursor moved between the
presses is not an edit and is not recorded, as a cursor move is not
recorded anywhere; the pick is recorded with the press that changes it,
not with each move of the cursor.

### Structure

- `edit_state.rs`: `EditState` gains the active tool (a field that is one
  of the tools at all times, and the points the active tool has taken so
  far for the current pick), the finish key's action (an action that ends
  the pick in progress), and the tools pick their cells there.
  `Point` is the mark's cell press (`Mark`) as a tool: it toggles the cell
  under the cursor, so the neutral editor's `Enter` is `Point`'s press.
  The bucket's region search reads the sprite's cells, and `Fill`'s
  region search reads the mark and the sprite's edge. Each press is
  recorded the same way the other mark changes are: the mark before and
  after, in one `UndoStep`, and, when the press changed the pick's points,
  the pick before and after in another `UndoStep`, so undo and redo put
  the pick back with the mark; the first press of a two-point tool records
  the one cell it marks.
- `edit_action.rs`: the actions that switch the active tool, that set a
  point and that finish the pick, and `apply_action` applying them; `Fill` is a neutral
  action applied in `edit_state.rs` as `fill`, over the same flood search
  as the bucket; `Cancel` drops the points of the pick in progress. A tool's cursor moves go through the same move
  actions as anywhere else.
- `edit_render.rs`: the legend gains the rows that switch the tools, and no
  more: a tool's legend is the neutral editor's, as a tool is not a mode. A
  preview of the cells a tool would pick is not part of this cut.
- `app.rs`: where the editor resolves a click to `CursorTo`, it resolves it to the `Enter` action of the neutral editor as well when the `click-mark` state is on, so a click on a cell moves the cursor there and does what `Enter` would; with `click-mark` off, the click is the cursor move alone. See
  [20270102-rfc-click-mark](20270102-rfc-click-mark.md).

## Alternatives

**The tools as immediate keys, without an active tool.** Then a line
could be one key press on a mark and a rectangle another. But a line and a
rectangle need two points: the user has to be in the tool while setting
them, and the tool is where the points are collected.

**The tools as modes with a legend of their own.** Then each tool could
show its own legend with its own keys. But the keys a tool changes are
only the press and the click, and a legend per tool would hide the rest of
the editor's keys for one change of interpretation.

**A pick recorded as one mark change when it finishes.** Then the cells of
a pick would never be in the mark before the pick finishes, and a line
would be one record: an `Undo` would take the whole line back, with no
way to go back to the first end alone. Each press is recorded on its own
so `Undo` takes back one press's cells at a time.

**A press recorded as the mark alone, leaving the pick out of the
history.** Then an `Undo` after a line would take the line back and leave
the first end cell marked, but not as a point of the pick: the next press
would start a new line there instead of finishing the one undone. The
pick is recorded with the press, so `Undo` gives the first point back to
the pick.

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

**A filled rectangle tool.** Then the tools would be a `Rect` and a
`FillRect`, two picks chosen by what the mark is for. But filling is not
only for a rectangle: a user fills the inside of a circle or of any
outline the mark has. A neutral editor's `Fill` action fills whatever
unmarked area the mark bounds around the cursor, rectangle or no.

**A lasso kept as a tool.** It was built and removed: the cursor added a
point to a path on each move, a press finished the path, and the path was
closed and the cells inside it marked. But it was one more way of picking
a shape's cells, not a different cell of work: a rectangle and `Fill`
pick a shape without a path, and a lasso that marked only the path's cells
was an outline a rectangle already drew. So the tool is gone and the tools
are the point, the line, the rectangle, the bucket and the stroke.

**A stroke that takes its points by moving the cursor, as the lasso did.**
Then a run of cursor moves would add points to the stroke, and every move
would be an edit; a user who only wants to look somewhere else would draw
with the cursor. The stroke takes a point on a press, as the line does, so
the cursor can move freely between two points.

**A stroke finished by a press on its first point, as a closed path.**
Then a stroke of three points would be closed by a fourth press on the
first point, and a path that is meant to be open would be closed too, or
would need a key that does not close it. The stroke is an open path like
the line, and its finish key ends it without adding a point or a line.

**A bucket that looks at marks instead of pixels.** A bucket is the point
fill of a sprite editor: it grows over the cells of one colour. A bucket
over the mark would be the complement test (a line close, a rectangle
inside out), which is another tool, not this one.

**A bucket that also grows over cells touching at a corner.** Then a
bucket on a blank background would leak through the diagonal joins between
the ink of an outline and mark the inside of the shape as well. Sharing an
edge is the common crossing and stays inside the outline.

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
