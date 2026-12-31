An SVG file with only a width or only a height is sized as CSS says when it's a background: the side it gives is kept under
`background-size: auto 32px` and `auto`, and with no `viewBox` there's no shape to keep, so `contain` and `cover` fill the box.
