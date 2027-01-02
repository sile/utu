# RFC: `click-mark` — whether a click presses the tool as `Enter` does

## Summary

The neutral editor gains a toggle state, **click-mark**, which decides
whether a click is also the active tool's press. It is off by default:
a click is a cursor move to the clicked cell and nothing else, and the
tool's press is `Enter` alone. Turned on, a click is the cursor move and
the tool's press there, as a click is today. The `k` key toggles the
state, the status line shows it, and it lives in memory only. With
click-mark off a click puts no cell into the mark, so `Fill` no longer
undoes a marked cursor's cell: it stops at a marked cursor's cell again.

## Motivation

Today a click does two things at once: it moves the cursor to the clicked
cell and presses the active tool there, as `Enter` would. A user who only
wants to point the cursor at a cell cannot, and a user who clicks a cell
to look at it has already marked it (with `Point`, the default tool) or
placed a point of the pick (with `Line` or `Rect`).

The click being a press also forced `Fill` to make an exception: a click
marks the clicked cell, so `Fill` pressed on the marked cell under the
cursor did nothing, and `Fill` was made to take the cursor's cell out of
the mark first so that a click and then `Fill` fills from the clicked
cell. That exception exists only because a click presses.

## Design

### The state

`EditState` gains a boolean `click_mark`, off when the editor opens. It
lives in memory only: it is not saved with the document and does not
survive the session. It belongs to the neutral editor alone; the
transform mode has no click press (its click moves the cursor and the mark
together, as before) and `k` does nothing there.

A left click inside the canvas always moves the cursor to the clicked
cell. When `click_mark` is on and the editor is in the neutral editor, the
click is also the active tool's press at that cell, as it is today. When
`click_mark` is off, the click is the cursor move alone; a press is
`Enter` only.

### The key and the status line

The neutral editor's key `k` toggles `click_mark` and records nothing.
The status line shows the state while it is on, so the user can tell why
a click no longer presses; it shows nothing for the default off state.
The legend gains a row for the key, as it has a row for every other
neutral key.

### `Fill`

`Fill` returns to the rule it had before: the cursor's cell being marked,
or outside the sprite, does nothing and records nothing. The exception
that took a marked cursor's cell out of the mark is removed. A user who
wants to fill from a cell clicks it with `click-mark` off and presses
`F`; the cell is not in the mark, so the fill grows from it.

### Undo and saving

The toggle changes no cell, no mark and no pick, so it is not recorded in
the undo history and leaves the dirty flag alone, as the cursor move and
the legend toggle do.

### Structure

- `edit_state.rs`: `EditState` gains `click_mark` and a `toggle_click_mark`
  method; `fill` drops the marked-cursor exception.
- `edit_action.rs`: a neutral action for the toggle, `k` in the neutral
  binding table; the transform table is unchanged. A click is applied by
  `apply_click`, a library function the app calls with the cell: it moves
  the cursor there and, in the neutral editor with `click_mark` on, presses
  the active tool as `Enter` does, so the rule is tested with the other
  actions.
- `app.rs`: the click resolves to its cell and is passed to `apply_click`.
- `edit_render.rs`: the status line shows the state when it is on, and the
  legend gains the `k` row.

## Alternatives

**A click that always presses, as today, with `Fill` keeping its
exception.** Then a click would go on marking cells the user only wanted
to point at, and `Fill` would go on taking the cursor's cell out of the
mark for every user, not only the one who clicked it.

**A click that never presses, with no way to turn it on.** Then a user who
wants to place a line's points or toggle cells with the mouse would have
to reach the keyboard for `Enter`. The toggle keeps the click-as-press for
the user who wants it.

**Persisting the state with the document.** Then two documents opened one
after another could behave differently under the same click. It is a
preference of the session, not a property of the document, so it is kept
in memory only.

**A separate key in the transform mode.** The transform mode's click
never pressed the tool, so the state has nothing to change there; a key
that did nothing would be a surprise.

## Open questions

None.

## Outcome

Accepted and built: `EditState` has `click_mark`, the neutral `k` toggles it
(`ToggleClickMark`) and records nothing, `apply_click` presses the active
tool only when it is on, `Fill` drops its marked-cursor exception, and the
status line and legend show the state.
