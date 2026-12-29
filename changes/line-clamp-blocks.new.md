**`line-clamp` works on whole blocks, as in the current standard.** It counts the lines of the paragraphs, lists and other blocks
inside, and what comes after the last line kept takes no room and can't be tabbed to.
- `line-clamp: auto` keeps the lines that fit in the block's `height` or `max-height`.
- `line-clamp: 3 " (more)"` ends the last line in words of your own, and `line-clamp: 3 no-ellipsis` in nothing.
- `max-lines`, `block-ellipsis` and `continue` set each part by itself.
- `display: -webkit-box` with `-webkit-box-orient: vertical`, which `-webkit-line-clamp` needs elsewhere, is no longer a warning.
- The last line gives up whole words to make room for the ellipsis, where it gave up letters.
- `text-wrap: balance` balances the lines that are kept.
- `lh` and `rlh` are the font's own line height with `line-height: normal`, where they were 1.2 of the font's size.
- The margins of what is in a `fieldset` stay inside it, as the standard has it.
