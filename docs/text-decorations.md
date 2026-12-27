# Text decoration thickness

`text-decoration-thickness` accepts `auto`, `from-font`, lengths, percentages and mixed `calc()` values.
It also participates in the `text-decoration` shorthand: `text-decoration: underline red 3px` draws a
three-pixel line, and a later `text-decoration: underline` resets thickness to `auto`.
The property is not inherited by default. CSS-wide keywords, variables and cascade layers apply normally.

Relative lengths compute on the declaring element; explicit inheritance of `.2em` from a 20px parent is 4px
even on a 40px child. Percentages remain relative for explicit inheritance, so an inherited `20%` becomes 8px
when that child originates a decoration. A propagated ancestor decoration instead retains the ancestor's
used thickness. Descendants cannot resize it by setting their own thickness without originating a new line.

`from-font` uses the originating element's first available font, weight, style and size, even when its first
text is in a differently styled descendant. `auto` retains Ruin's existing first-decorated-run metric choice.
Decorated descendants share immutable records; undecorated styles allocate none. Painting uses the existing
fill, gradient and path commands on CPU and GPU, with no new shader or renderer binding.

The [current Text Decoration draft](https://drafts.csswg.org/css-text-decor-4/#text-decoration-thickness-property)
also admits `thin`, `medium` and `thick`; Ruin uses 1px, 3px and 5px, as for border widths. The captured Chrome
158 oracle does not accept those three keywords. The other captured syntax, inheritance and shorthand-reset
cases agree with Chrome. See [the runnable probe](fixtures/decoration-thickness-oracle.html) and
[captured computed values](fixtures/decoration-thickness-oracle.txt). These values do not establish pixel parity
with a browser's typography.

Existing decoration limits remain: geometry rounds thickness and positions to CSS pixels before device scaling,
with a minimum of one CSS pixel, including zero or negative thickness. Position still follows the first decorated
run's font; line-through uses an ascent estimate. Same-kind nested lines retain the innermost decoration rather
than stacking. SVG decoration, thickness animation and decoration shadows are not implemented. Unsupported
animation is diagnosed. Double/dotted/dashed/wavy styles use the selected thickness for their existing geometry.

# Underline placement and skip-ink

`text-underline-offset`, `text-underline-position` and `text-decoration-skip-ink` are inherited, and like an
explicit thickness they're the decorating element's: a descendant's own values don't move or break a line it
didn't declare. Relative offsets compute on the decorating element; a percentage is of its font size.

The underline's top is placed from a zero position by the offset, downward:

- `auto` with `text-underline-offset: auto`, and `from-font`, start at the top of the font's underline: a line
  as thick as the font's covers it, and a thicker one grows down, away from the text.
- `auto` with a length starts at the alphabetic baseline: `text-underline-offset: 0` touches it.
- `under` starts at the text's under edge (the font's descent), clear of descenders.
- In vertical typographic mode (`vertical-rl` or `vertical-lr`, not `sideways`), `right` puts the underline on
  the over side, the right, its offset outward from the text's over edge, and the overline then goes on the under
  side; `left` and `auto` keep it on the under side, the left. Across the page, and in sideways text, `left` and
  `right` alone are `auto`. Browsers put `auto` underlines of Chinese and Japanese vertical text on the right;
  Ruin doesn't look at the language.

Skip-ink breaks underlines and overlines (never line-throughs) where a glyph's ink crosses the band the line is
drawn in, leaving the line's thickness, at least one pixel, clear on each side. The crossings come from the
glyphs' outlines, flattened, once per glyph and band, cached by the text engine; the pieces are ordinary fills,
so CPU and GPU draw them alike and nothing new is rasterized. A double line skips the ink of both its lines'
band. Dotted and dashed pieces keep the whole line's phase. Wavy lines stay whole, as in browsers. `auto` skips
no Han, kana, Bopomofo or Hangul, whose ink is dense and close to the line; `all` skips them too. Upright glyphs
in vertical text and inline boxes are never skipped. `text-decoration-inset` is not implemented.

# Emphasis marks

`text-emphasis-style` (`none`, `filled` or `open` with `dot`, `circle`, `double-circle`, `triangle` or `sesame`, a
shape or fill alone, or a string), `text-emphasis-color` (`currentColor` by default) and `text-emphasis-position`
(`over` or `under`, and `right` or `left`) are inherited; the `text-emphasis` shorthand sets the style and color.
A fill alone is a circle across the page and sesame in vertical text; a shape alone is filled; a string uses its
first character.

Each character but spaces, punctuation and control or format characters gets a mark (one per cluster, so a
ligature gets one): the mark's character shaped in the run's font at half its size, centered on the character's
advance, its em box against the text's over or under edge. In vertical typographic mode the marks stand upright
to the right or left, against upright characters' em boxes. The marks are glyph runs, so CPU and GPU draw them as
any text. Unlike browsers, they don't make the line taller when the leading has no room for them, and on a ruby
base they overlap an annotation on the same side instead of going outside it. Text shadows don't shadow them.

# Caret color

`caret-color` (`auto` or a color, inherited) is the color of a field's caret: the caret element `ruin-caret`
takes it as its `currentColor`, which its background is drawn in. Other editing users' carets keep their own
colors (`ruin-caret[data-user]` in the user agent's sheet).
