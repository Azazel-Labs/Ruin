# Vertical text: where it is and what's next

Ruin has had `writing-mode`, `text-orientation` and `text-combine-upright` for a while (see "Writing modes" in the
Status section of [design.md](design.md)): boxes, margins, padding and sizes turn with the text. What it lacked was the
typesetting: each character took its width as its room down the line, and was drawn in its form for horizontal lines.
This note is about the change that fixed that, what it cost, and the work left, most useful first.

## What changed

| | Before | Now |
|---|---|---|
| Letters with `text-orientation: upright` | As far apart as they're wide, so `I` and `L` overlapped | Each takes its font's height |
| Small kana, `、`, `。` | Small kana at the bottom left of the cell; commas moved by a guess | The font's vertical forms (`vert`) |
| `「」`, `（）`, `ー`, `〜` | The horizontal glyph, turned | The font's vertical forms, turned only if it has none |
| `text-combine-upright: all` | Kept its width as its room, so `2026` left a gap of more than an em | One em, in the font's narrow digits (`hwid`, `twid`, `qwid`), squeezed across only |
| `★`, `①`, `※` in `mixed` | Turned | Upright: the whole of Unicode 19's `Vertical_Orientation` |
| Changing only `text-orientation` or `text-combine-upright` | Could keep the old layout | Lays out again |

## How it works

A vertical line is still shaped across and turned, which keeps one line breaker, one cache and one set of incremental
paths. `ruin::text`'s `standing` module splits a run's spans where a character's height differs from its width, and sets
the difference as letter spacing: the way tabs already work. So lines break, and boxes fit, by the room characters take.
The layout then places the upright glyphs from the font's vertical metrics.

Choices worth knowing:

- **The heights of fonts without vertical metrics** (most Latin ones, Inter among them) are their ascent and descent.
  CSS leaves this open; Chromium does the same. In Inter that's 1.21em a letter, so an upright title may want a
  little negative `letter-spacing`.
- **Upright text has no kerning or ligatures,** which are for neighbors across the page.
- **Combined text ignores `letter-spacing`,** as web-platform-tests ask, and is squeezed across alone: `100` keeps its
  height.

## What it costs

- **Text across the page:** a comparison for each run laid out, and no splitting. `RunSpacing` has a new
  one-byte field.
- **Han and kana** are as tall as they're wide in most fonts, so a paragraph of them stays one span.
- **Upright letters, and proportional kana,** are a span for each change of spacing: slower to shape, for text that's
  usually a short title.
- Each character's form is shaped once for each font and kept. The orientation table is 195 ranges, about 2 KB.

None of this has been timed: that's for the CI's bench, not done yet.

## The web's tests

Of the 1,097 tests in web-platform-tests' `css-writing-modes`, 306 passed before and 308 pass now. None stopped passing
there, in `css-text` or in `css-ruby`. The number barely moves because few of them look at glyph forms, and most of the
rest fail for something else:

- **228 are one feature: where an absolutely positioned box goes when nothing places it, after text on a line.** Ruin puts
  it under the text instead of after it, in horizontal text too.
- About 100 size a box whose axes are turned from its parent's (`sizing-orthog-*`, `available-size-*`).
- 22 want `body`'s `writing-mode` to become the page's (`wm-propagation-*`).
- About 135 use tables, or test bidi text.

## What's next

1. **Tests of ruby in vertical lines** (furigana), which games' Japanese text leans on. It's drawn on the right side,
   beside its base, but nothing checks it, and it looked further from its base than print sets it.
2. **Scrolling `vertical-rl` to the left.** Content that overflows that way can't be reached, so a long vertical story
   can't be read.
3. **Carets and selection** in editable vertical text: carets are drawn as if it were horizontal.
4. **The place of an absolutely positioned box after text,** for the 228 tests above. Floats already find their place in
   a line, which is most of what it needs.
5. **`body`'s writing mode for the page,** a small change.
6. **`text-combine-upright: digits 2`,** which combines each short run of digits by itself, so a date needs no markup.
7. **Closer spacing of punctuation** (`text-spacing-trim`, `vhal`, `vpal`): `」「` set solid.

## What it needs from Glyphux

None of it stops the above. In order of use:

- **A span lines don't break in.** A line can break inside combined text that has a space or a hyphen, or is Han or
  kana, when there's no room for all of it. A flag on `paragraph::Span` would end it.
- **Shaping down the line** (HarfBuzz's top-to-bottom direction), which would give advances and origins from `vmtx`,
  `VORG` and `VVAR`, `vkrn` and `vpal`, and look for `vert` under every script in a font, as HarfBuzz does. Ruin now asks
  for `vert` across, which finds it only under the text's own script, and reads the tables itself.
- **A line's central baseline** in `line_metrics`, so fonts of different sizes on a vertical line are centered on each
  other rather than on their Latin baseline.
