**Variable fonts, all of their axes.** `font-variation-settings` sets any axis a font has, `font-width` (or
`font-stretch`) picks a family's narrow or wide faces and sets a variable font's width, `font-style: oblique 10deg` leans
one that can, and fonts with an optical size axis are drawn for the size of their text (`font-optical-sizing`).
`@font-face` takes `font-width` and `font-variation-settings` too, and with no `font-weight` a variable font in it has all
of its weights.

**Bold for fonts that have none.** Bold text in a font with no bold face has its letters thickened, as browsers do;
`font-synthesis: none` turns that and slanted italics off.
