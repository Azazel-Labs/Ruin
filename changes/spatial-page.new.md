On a page in a 3D world, `:root { -ruin-spatial: page }` is all it takes for `translate: 0 0 24px` to stand something off the
panel, where it took a `perspective` and a `transform-style: preserve-3d` on everything between. It's `spatial` from the CSS
Spatial Layout draft, with a prefix as no browser has it.
