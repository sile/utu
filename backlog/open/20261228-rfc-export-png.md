# RFC: What `utu export` does

The settled behaviour of the `utu export` subcommand, the fourth of the four
commands built first (see [20261226-rfc-subcommands](20261226-rfc-subcommands.md)).
It fixes the name, what a multi-tick picture becomes, which tick is written and
where the file goes.

## Motivation

`draw` prints a picture to a terminal, and a terminal cannot keep it: the
colours are escape sequences, the size is the terminal's, and a picture that is
for a document, a README or a game has to be a file. `export` is the command
that writes a file, through `nopng`, so a script can make a PNG from a utul
document without a terminal at all.

What is left open by the subcommand RFC is how much a picture becomes. A
rendering has a `timescale` and a picture has a length in ticks, so a picture
can be an animation whose frames differ in time; a single frame is what most
pictures are. The two answers give different commands: one writes one file
for one tick, the other writes every tick as an animated PNG. The name of the
command is open the same way: `export` promises formats, `png` names the one
it writes.

## Design

### Arguments

```
utu export <FILE> [-i NAME] [--tick N] [--out PATH]
```

- `-i NAME`, `--item NAME` — the item to export, the same option `draw` takes,
  with the same default `main` and the same resolution (aliases followed with
  `Library::resolve_item`, a rendering with its palettes, a picture with the
  default colours). The name is resolved in `frame.rs`, so `draw` and `export`
  cannot disagree about which item they mean.
- `--tick N` — the tick to write, an integer starting at 0. Without it the
  tick is 0. A tick at or past the end of the picture is an error
  (`TickPastEnd`), the same one `draw` gives, and writes no file. A picture of
  length 0 has no tick at all, so exporting one without `--tick` is the same
  error as exporting tick 0.
- `--out PATH` — the file to write. Without it the file is `<FILE>.png`: the
  document path with `.json` replaced by `.png` when it ends in `.json`, and
  `.png` appended otherwise. Writing over an existing file is allowed, as
  `fmt` rewrites a file in place.
- No `--animation`, no `--size`, no `--scale`: one tick, one PNG, at the
  frame's own size. Scaling is left to the viewer or a later flag; the pixels
  of the PNG are the pixels of the frame.

### What is written

One PNG of one frame: the `utul::Frame` that `frame.rs` draws for the tick,
written as RGBA8 by `png.rs`. Nothing else: no single-frame APNG, no
animation, no directory of numbered files. A picture with several ticks is
exported one tick at a time, with `--tick`, into whatever names the caller
chooses:

```sh
for t in 0 1 2; do utu export doodle.json --tick "$t" --out "frame-$t.png"; done
```

A still image is one frame at tick 0, and an animation is the frames
individually, which the shell turns into an animation or keeps as stills with
no option of utu's. The frame is written as it is drawn: transparent pixels
stay transparent (the PNG's alpha channel is the frame's), a pixel with
`a > 0` keeps its `r`, `g`, `b` and `a` unblended, and the frame is not
scaled.

`png.rs` returns the bytes and `main.rs` writes them to `PATH`; `main.rs`
writes the file through a temporary file in the same directory and a rename,
as `fmt` does, so a failed write does not leave a half-written PNG.

### Name

The command is `export`, not `png`. It writes PNG today and the option that
names the output (`--out`) and the wording of errors (`cannot export ...`) do
not promise another format; a second output format would be a second command
(`svg`, `gif`) rather than a flag of this one. `export` reads as the action
(`export this item to a file`), and `png` reads as the file's format, which
is what `--out` already says.

### Errors

`export` fails on what `check` does (a file that cannot be read, a document
that does not parse or check, a `@path` document missing), on what `draw`
does (an unknown `-i` name, a `palette` named by `-i`, a picture of length 0),
and on `--tick` past the end (`TickPastEnd`). A write failure (a read-only
directory, a full disk) is also an error. Each goes to stderr through
`Display`, with a non-zero exit, and no file is written when the frame could
not be drawn.

## Alternatives

**An animated PNG of every tick, as `baya_export --animation` does.** `nopng`
has `encode_animation`, and an APNG of every tick at `1 / timescale` seconds
would be one file that plays as the picture does. But a still picture is the
common case, and an APNG of one frame is a still PNG with animation chunks; a
picture of many ticks is a large file whose frames a still-image viewer shows
only the first of. `--animation` stays on the table as a flag of its own if
an animation is wanted; `export` without it writes one frame.

**One frame per tick into a directory (`--out DIR`).** A directory of
`000.png`, `001.png`, ... is what a video encoder or a sprite sheet takes.
But the names are chosen by the tool, the directory has to exist, and a
script that wants that is a `for` loop over `--tick` in the shell. The loop
writes where it wants and is easy to read.

**`--out` required.** `export doodle.json` would fail without a name, and the
caller would have to spell a default. An optional `--out` with `<FILE>.png`
as the default lets `export doodle.json` do the obvious thing and still lets
`--out` put the file elsewhere; the name is the document's, not the item's,
so it does not change with `-i`.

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
- Should the default output name be `<FILE>.png` or `<item name>.png`, as
  `baya_export` names it after the image? Expected answer: `<FILE>.png`, so
  the name does not depend on `-i`.
- Does a second output format need a flag (`--format`) or a second command?
  Expected answer: a second command, which is why the command is named
  `export` and not `png`.

## Outcome
