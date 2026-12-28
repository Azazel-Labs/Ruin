The overdraw map counts a big blur where it is on the page: a blur of 4px or more is drawn shrunk, and its shrunk passes
were counted nearer the page's top left corner, where nothing had been drawn that often. Each now counts its part of a
fragment for the page's pixels it covers. The same goes for the draws of a pixel, and their quads, in `ruin capture` and
the inspector's **Frame** section.
