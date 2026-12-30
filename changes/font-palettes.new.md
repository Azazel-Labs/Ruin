**Color fonts in your colors.** `font-palette` draws emoji and other color letters in another of the font's palettes,
`light` or `dark`, or in one of yours: `@font-palette-values --team { font-family: Bixa; override-colors: 0 #0af }`.

**A font's other letters, by name.** `@font-feature-values Fira { @styleset { open-digits: 3 } }` names what a font has by
number, for `font-variant-alternates: styleset(open-digits)`, and `font-feature-settings` works in `@font-face`.
