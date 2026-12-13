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
text is in a differently styled descendant. `auto` retains Sprig's existing first-decorated-run metric choice.
Decorated descendants share immutable records; undecorated styles allocate none. Painting uses the existing
fill, gradient and path commands on CPU and GPU, with no new shader or renderer binding.

The [current Text Decoration draft](https://drafts.csswg.org/css-text-decor-4/#text-decoration-thickness-property)
also admits `thin`, `medium` and `thick`; Sprig uses 1px, 3px and 5px, as for border widths. The captured Chrome
158 oracle does not accept those three keywords. The other captured syntax, inheritance and shorthand-reset
cases agree with Chrome. See [the runnable probe](fixtures/decoration-thickness-oracle.html) and
[captured computed values](fixtures/decoration-thickness-oracle.txt). These values do not establish pixel parity
with a browser's typography.

Existing decoration limits remain: geometry rounds thickness and positions to CSS pixels before device scaling,
with a minimum of one CSS pixel, including zero or negative thickness. Position still follows the first decorated
run; line-through uses an ascent estimate. Same-kind nested lines retain the innermost decoration rather than
stacking. SVG decoration, thickness animation, skip-ink and decoration shadows are not implemented. Unsupported
animation is diagnosed. Double/dotted/dashed/wavy styles use the selected thickness for their existing geometry.
