On a page in a 3D world, `:root { -ruin-spatial: page }` is all it takes for `translate: 0 0 24px` to stand something off the
panel, where it took a `perspective` and a `transform-style: preserve-3d` on everything between. It's `spatial` from the CSS
Spatial Layout draft, with a prefix as no browser has it.

<!-- upgrade: about page property perspective: if it's only here so that `translateZ` stands off the panel of a page in a 3D world, `:root { -ruin-spatial: page }` does that now, with `transform-style: preserve-3d` on anything turned in 3D. Keep it if the page is shown flat too and should look the same -->
