# RFC: What `utu export` does

The settled behaviour of the `utu export` subcommand, the fourth of the four
commands built first (see `20261226-rfc-subcommands`).
It fixes the name, what a multi-tick picture becomes and where the file goes.

## Motivation

`draw` prints a picture to a terminal, and a terminal cannot keep it: the
colours are escape sequences, the size is the terminal's, and a picture that is
for a document, a README or a game has to be a file. `export` is the command
that writes a file, through `nopng`, so a script can make a PNG from a utul
document without a terminal at all.

What is left open by the subcommand RFC is how much a picture becomes. A
rendering has a `timescale` and a picture has a length in ticks, so a picture
can be an animation whose frames differ in time; a single frame is what most
pictures are. The two answers give different commands: one writes one frame,
the other writes every tick as an animated PNG. The name of the command is
open the same way: `export` promises formats, `png` names the one it writes.

## Design

### Arguments

```
utu export <FILE> [-i NAME] [-o PATH] [-s N]
```

- `-i NAME`, `--item NAME` — the item to export, the same option `draw` takes,
  with the same default `main` and the same resolution (aliases followed with
  `Library::resolve_item`, a rendering with its palettes, a picture with the
  default colours). The name is resolved in `frame.rs`, so `draw` and `export`
  cannot disagree about which item they mean.
- `-o PATH`, `--out PATH` — the file to write. Without it the file is
  `<NAME>@<FILE>.png`: the item's local name, `@`, the document's file name
  with a `.json` suffix dropped, and `.png`. The directory is kept in front,
  so `doodles/cat.json` with `main` writes `doodles/main@cat.png` beside it.
  The item name is in the file name so that a document holding several items
  does not overwrite one export with the next, and the document name is kept
  so that the same item name from several documents stays apart.
  Writing over an existing file is allowed, as `fmt` rewrites a file in place.
- `-s N`, `--scale N` — the block size: every pixel is written as an `N` by
  `N` block of copies of itself, so a small picture comes out large enough to
  look at. The default is 8 (`--scale 8`), since a pixel-by-pixel PNG of a
  32 pixel doodle is too small to see. `N` is a non-zero `u32`: `--scale 0`
  is an error and writes nothing. Scaling is nearest-neighbour (no blending),
  and a transparent pixel stays transparent.
- No `--tick`, no `--animation`, no `--size`. Whether the file
  is a still PNG or an animated PNG is decided by the picture itself (see
  *What is written*), not by a flag: a still picture is written tick 0, and a
  picture of several ticks is written whole as an animated PNG.

### What is written

`export` draws every tick from 0 to the end of the picture in `timescale`
order, the same frames `draw` prints, and writes them as one PNG file:

- A picture of length 1 (a still) is written as a plain PNG of tick 0
  (`nopng::encode_image`).
- A picture of length greater than 1 is written as an animated PNG
  (`nopng::encode_animation`), one frame per tick, each frame lasting
  `1 / timescale` seconds (the same delay `baya_export --animation` uses:
  `nopng::Delay { num: 1, den: timescale }`). The animation plays forever
  (`nopng::PlayCount::Infinite`), the way utul's `timescale` is a rate and
  not a count.
- A picture of length 0 has no tick at all, so it is `TickPastEnd` and an
  error, the same one `draw` gives, and no file is written.

There is no way to export only one tick of a multi-tick picture: a single
frame is a picture of length 1. The frames of a multi-tick picture are drawn
at the same size, since the picture has one size; `png.rs` checks that and
reports the mismatch rather than writing a file a decoder would reject.

The frames are written as they are drawn: transparent pixels stay transparent
(the PNG's alpha channel is the frame's), a pixel with `a > 0` keeps its `r`,
`g`, `b` and `a` unblended, and each pixel is repeated into the `--scale`
block (default 8) by nearest neighbour, so the written size is the frame's
size times the scale.

`png.rs` returns the bytes and `main.rs` writes them to `PATH`; `main.rs`
writes the file through a temporary file in the same directory and a rename,
as `fmt` does, so a failed write does not leave a half-written PNG.

### Name

The command is `export`, not `png`. It writes PNG today and the option that
names the output (`--out`) and the wording of errors (`cannot export ...`) do
not promise another format; a second output format would be a second command
(`svg`, `gif`) rather than a flag of this one. `export` reads as the action
(`export this item to a file`), and `png` reads as the file's format, which
is what `--out` already says. It writes an animated PNG too, which is still a
PNG.

### Errors

`export` fails on what `check` does (a file that cannot be read, a document
that does not parse or check, a `@path` document missing), on what `draw`
does (an unknown `-i` name, a `palette` named by `-i`, a picture of length 0),
and on an encoding failure or a frame of a different size than the first.
A write failure (a read-only directory, a full disk) is also an error. Each
goes to stderr through `Display`, with a non-zero exit, and no file is
written when the frames could not be drawn.

## Alternatives

**A `--tick N` option to pick one frame.** A still image out of an animation
is `--tick N` and one PNG. But the picture already says how long it is and
what its frames are, and a command that writes every tick by default does the
one thing that matches the picture: a still is a PNG, an animation is an
APNG. Picking a tick out of an animation is not what `export` is for; it is a
second way of getting a frame, which `draw` already has in time order.

**Always an animated PNG, even for one tick.** `nopng::encode_animation`
would write a one-frame APNG, which is a valid PNG too. But a still picture
in a one-frame APNG carries animation chunks no still viewer needs, and the
common case (`doodles/*.json`) should come out as a plain image. The length of
the picture is what decides: 1 is a still, more than 1 is an animation.

**`--animation` flag, as `baya_export` has.** A flag makes the caller say what
the picture already says, and every user who forgets it gets the first tick
as a still of an animation. `export` reads the duration and writes the
APNG without being asked.

**One frame per tick into a directory (`--out DIR`).** A directory of
`000.png`, `001.png`, ... is what a video encoder or a sprite sheet takes.
But the names are chosen by the tool, the directory has to exist, and a
picture that has a duration is already one file as an APNG, which every
browser and most viewers play.

**`--out` required.** `export doodle.json` would fail without a name, and the
caller would have to spell a default. An optional `--out` with
`<NAME>@<FILE>.png` as the default lets `export doodle.json` do the obvious
thing and still lets `--out` put the file elsewhere.

**The name `png`.** `png` says exactly what is written and leaves nothing
unsaid. `export` is the wider word and `--out` names the file anyway; if a
second format is ever wanted (`--format svg` or a `svg` command), `export`
still reads right.

**Writing straight to `--out` with one `std::fs::write`.** Simpler, and a
short file usually lands in one write. But a failed write leaves a truncated
PNG under the name the user asked for, and a viewer that has the file open may
see half of it; the temporary file and the rename are what `fmt` does already.

**Refusing to overwrite an existing file.** `export` is the command a script
runs on every build, and refusing would need a `--force` flag. The file is
the caller's to choose with `--out`, and a name collision is the caller's to
avoid.

## Open questions

- The wording of `export`'s errors. As with `draw`, the error's own `Display`
is printed until the wording is settled separately.
- Does a second output format need a flag (`--format`) or a second command?
  Expected answer: a second command, which is why the command is named
  `export` and not `png`.

## Outcome

Implemented in `src/png.rs` (`PngError`, `encode` taking `scale:
NonZeroU32`) and `main.rs`'s `run_export`, with `tests/export.rs`.
`--scale`/`-s` was added after the rest, default 8, scaling each pixel into
an N by N block. The default output name is
`<NAME>@<FILE>.png` (settled while implementing, after `<FILE>.png` was
proposed), `--out` has the short `-o`, transparent pixels are written with
their alpha as drawn, a still is `nopng::encode_image` and a picture of
length > 1 is `nopng::encode_animation` at `1 / timescale` seconds with
`PlayCount::Infinite`. The open question on a second format is left as
written.
