Breaking: `Cmd::Backdrop` gains `own`, how many of the layers it's in are its own element's. A renderer that draws the display
list itself reads what's under them all; 0 is what it was before. Backends of the render core need no change, but for
one that draws `PassItem::Masked` (`RUIN_ITEM_MASKED` in C): draw it in a backdrop's late passes too, as in any other pass.

<!-- upgrade: none, a compiler finds it -->
