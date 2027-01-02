# RFC: Choosing the glyphs `utu edit` shows for ink and blank

## Summary

This is a memory note for a later RFC, not a design yet: let the editor's
cell display use a pair of glyphs chosen by the user instead of the fixed
`⬛` and `⬜`, since some terminals show other glyphs more reliably. Both
glyphs take two display columns; an ASCII character is written doubled, as
`##`, so that it still fills the two columns. The details are settled later.

## Motivation

`utu edit` shows a sprite's cells as `⬛` (ink) and `⬜` (blank), one glyph
per cell. A terminal or font that does not draw these emoji well (a missing
glyph box, a different width, a font without them) makes the canvas hard to
read, and the user has no way to ask for other characters. A plain ASCII
display would be legible everywhere, and the grid keeps its shape only if
every cell is still two columns wide.

## Design

Not settled yet. The points so far:

- The user can choose the glyph shown for ink and the glyph shown for
  blank, instead of the fixed `⬛` and `⬜`.
- Every cell of the canvas is two display columns wide (the width a `⬛` or
  `⬜` takes), so the sprite keeps its aspect ratio whatever the glyphs are.
- A glyph therefore has to be two columns wide, or be written as a doubled
  character: an ASCII character is given as `##` (two copies of the same
  character), not as a single `#`.

## Alternatives

None named yet.

## Open questions

- How the pair is chosen: command-line options of `utu edit`, an
  environment variable, or a setting in the document? Which names the
  options take, and whether the default stays `⬛`/`⬜`?
- Is a doubled ASCII character the only form for a one-column glyph, or
  are double-width characters that are not emoji (a full-width form, a
  box-drawing character) allowed as they are?
- What is refused when the given glyph is not two columns wide, and how is
  that checked (a character count, a width table)?
- Does the choice change the cursor's reverse-video cell, the legend, or
  only the canvas?

## Outcome

Considered and not taken up: the editor still shows the fixed `⬛` and `⬜`
cells. Choosing the glyph pair is the user's own setting in the terminal and
font, and it is a heavy thing to specify well; the need is not yet clear
enough to settle it.

