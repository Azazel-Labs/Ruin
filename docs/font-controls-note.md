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
5. **Done.** Each family of `font-family` draws what those before it lack, at its own adjusted size and in its own palette.
6. **Done.** `font-weight`, `font-style`, `font-width` and `font-variation-settings` transition and animate.
7. **Done.** A font's letters for the text's `lang`, and `font-language-override`, as the property and the descriptor.
8. **Done.** `ruin check` warns about an axis no font of the text has (`unknown-font-axis`).
9. **Not started.** What's under "Next".

Fonts go from 47 gaps in `docs/css-backlog.md` to 8.

## What was checked

- Chrome (headless, on Linux) drew every line of `crates/ruin/fonts/{axes,palettes,emoji}/*.txt`, and Ruin is compared
  with it in `document/tests/font_controls.rs`. A line that starts with `!` is one where Ruin differs, with why above it.
  `node scripts/measure-fonts.mjs --check` measures again.
- Live changes match a fresh frame, and the smoke page has tiles for axes, one on the way between two widths,
  a language's letters, palettes and emoji.
- The unit tests of `ruin-css`, `ruin-layout`, `ruin-paint`, `ruin` and `ruin-capi`, clippy with every feature, layout conformance, and the GPU suite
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
- A transition of weight, slant, width or axes is drawn in 64 steps (`AnimatedFont::STEPS`), so that it makes at most 65
  fonts, and the way back uses them again. Fewer steps cost less and show on large text.
- A paragraph is shaped in one language, its first run's whose font has forms for it, as Glyphux takes one a shaping.
- A made slant is for `italic` and `oblique` of 14 degrees and over; made small capitals are 0.7 of the size.
- An `@font-palette-values` rule outside layers wins over one in a layer, as other rules do. Chrome was seen to differ.
- `ComputedStyle::font_variant_alternates` moved into `FontControls`, which a page that uses none of this shares.
- A character said to be text (U+FE0E, `font-variant-emoji: text`) leaves a color font for the built-in one or a fallback
  font, and stays in the color font when no other has it.

## Main

Main is merged in as of the font units (`f8932fe6`), after 0.219.0. `ex`, `ch`, `cap` and `ic`, and
`vertical-align: middle`, are of the font an element's axes, width and size choose, at its adjusted size, as in Chrome.

## Next

1. See a font transition on a real page: what 65 fonts cost to shape with and to keep glyphs of, on `Bench`.
2. A language for each run rather than each paragraph. Glyphux would take languages by range, as it does features.
3. Fallback fonts chosen by `lang`, so that Chinese, Japanese and Korean text each get their own shapes of a character.
4. `palette-mix()`, and palettes that transition with it.
5. `font-synthesis-position`, with made subscripts and superscripts, is left out on purpose: Chrome makes none.
