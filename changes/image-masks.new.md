**Masks of pictures.** `mask-image` takes picture files, so an icon can be any color:
`background: currentColor; mask: url(icon.svg) center / contain no-repeat`.
- It takes several images, too, joined as `mask-composite` says. Two of them draw a border with a gradient: `background: linear-gradient(red, blue);
  padding: 2px; mask: linear-gradient(#000, #000) content-box exclude, linear-gradient(#000, #000)`.
- All of it works on the shapes in an svg, which took only an svg `mask` before. `width` and `height` in a style sheet size an svg's `rect`.
- Masks fade into each other in keyframes and transitions, picture or gradient, and what a gradient hides isn't clicked.
