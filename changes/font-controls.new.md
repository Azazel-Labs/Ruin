**Variable fonts do all they can.** `font-width` (and `font-stretch`), `font-style: oblique 8deg` and `font-optical-sizing`
set a font's own axes beside `font-weight`, and `font-variation-settings` any other, for fonts a page brings and installed
ones.

- `@font-face` takes `font-width`, `font-named-instance`, `font-variation-settings`, `font-feature-settings`, `size-adjust`,
  `ascent-override`, `descent-override` and `line-gap-override`.
- `ruin check` warns about an axis in `font-variation-settings` that no font of its text has, and says which there are. An
  app asks with `Document::font_axis_lints`.
- `font-weight`, `font-style`, `font-width` and `font-variation-settings` transition and animate.
- `font-size-adjust` draws a font at the size that makes its lowercase, capitals or digits as big as you ask.
- Bold text is thickened in a family with no bold, and small capitals are made for a font with none, as browsers do.
  `font-synthesis` turns either off, and made italics too.
- `font-palette` picks a color font's palette: `light`, `dark`, or one an `@font-palette-values` rule names, with colors of
  the page's own in it.
- Text with a `lang` takes the forms its font has for that language, such as Romanian's ș, and `font-language-override`
  names another, for an element or in `@font-face`.
- `font-variant-emoji` draws the characters that can be either as text or as emoji.
- `@font-feature-values` names a font's alternates, stylistic sets, swashes and ornaments, and `font-variant-alternates`
  uses them by those names.
