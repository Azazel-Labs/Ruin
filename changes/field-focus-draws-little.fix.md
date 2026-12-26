- The first click into a text field no longer lays the whole page out and draws all of it again: it adds the caret and
  changes the rest in place.
- The CPU renderer can draw only what changed when things come and go on a page (`Renderer::render_spliced`), instead of
  the whole page.
