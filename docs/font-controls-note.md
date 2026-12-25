# Font controls: where this branch stands

A note for whoever picks up `claude/project-thread-f498aa`. Delete it before the branch lands: `docs/guide.md`,
`docs/design.md` and `changes/font-controls.*.md` have what stays.

## The plan, and what of it is done

In the order they were worth most to a page:

1. **Done.** Variable fonts: `font-variation-settings`, `font-width` and `font-stretch`, `oblique` angles,
   `font-optical-sizing`, and faces matched by width, style and weight as CSS says.
2. **Done.** `@font-face`'s descriptors: widths and ranges, `font-named-instance`, `font-variation-settings`,
   `font-feature-settings`, `size-adjust`, `ascent-override`, `descent-override` and `line-gap-override`.
3. **Done.** `font-synthesis` and its longhands, with bold and small capitals made for fonts that have none.
4. **Done.** `font-size-adjust`, `font-palette` with `@font-palette-values`, `font-variant-alternates`' names with
   `@font-feature-values`, and `font-variant-emoji`.
5. **Not started.** What's under "Next".

Fonts go from 47 gaps in `docs/css-backlog.md` to 10.

## What was checked

- Chrome (headless, on Linux) drew every line of `crates/ruin/fonts/{axes,palettes,emoji}/*.txt`, and Ruin is compared
  with it in `document/tests/font_controls.rs`. A line that starts with `!` is one where Ruin differs, with why above it.
  `node scripts/measure-fonts.mjs --check` measures again.
- Live changes match a fresh frame, and the smoke page has tiles for axes, palettes and emoji.
- The unit tests of `ruin-css`, `ruin-layout`, `ruin-paint`, `ruin` and `ruin-capi`, layout conformance, and the GPU suite
  on Mesa's software GPU. There `examples_match_the_cpu_reference` fails at `blend.html`, and fails the same on main, so
  the examples after it in that test weren't compared.

## What wasn't

- A real GPU, Windows, macOS, phones, ARM and the web build. No CI was asked for, as a release was going through it.
- Installed variable fonts, such as Segoe UI Variable and San Francisco: their `opsz` axis now follows the size of the
  text, so look at a page with system fonts on Windows and a Mac before landing.
- The web platform tests, and how long any of it takes: `Bench` hasn't run on it.

## Choices that are easy to change

- An axis's place is part of the font chosen, so each place is a font of its own, with its glyphs in the atlas. `opsz` is
  rounded to whole pixels, and `oblique` angles to whole degrees, to keep those few.
- An `@font-face` with no `font-weight` has every weight of its file's axis, not 400 alone.
- A made slant is for `italic` and `oblique` of 14 degrees and over; made small capitals are 0.7 of the size.
- An `@font-palette-values` rule outside layers wins over one in a layer, as other rules do. Chrome was seen to differ.
- `ComputedStyle::font_variant_alternates` moved into `FontControls`, which a page that uses none of this shares.
- A character said to be text (U+FE0E, `font-variant-emoji: text`) leaves a color font for the built-in one or a fallback
  font, and stays in the color font when no other has it.

## Merging `css-font-units`

It merges with main cleanly, and with `css-font-units` conflicts in `style/mod.rs` (the size bound) and
`layout/builder.rs`. After resolving those: take the font in its `font_units` from `choose_for(style)` and `drawn_size`,
count `FontControl` declarations as early in `apply.rs`, add `font_control` to its check that a font differs from its
parent's, and drop the `!` from the `ex` and `ch` lines of `axes/cases.txt`.

## Next

1. Transitions and animations of weight, width and axes. Each step would be a font of its own, so decide first how many
   steps are drawn and when their glyphs leave the atlas.
2. `font-size-adjust: from-font`, and adjusting fallback fonts by their own metric.
3. `font-palette` for emoji drawn in a fallback font.
4. `font-synthesis-position`, with made subscripts and superscripts.
5. `font-language-override`, as the language and the descriptor.
6. A diagnostic for an axis that the font doesn't have.
