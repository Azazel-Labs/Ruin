# Ruin in a terminal

A noodle counter that takes orders in a terminal: a page in HTML and CSS ([`page.html`](page.html)) and the few lines of
Rust that add up the bill ([`main.rs`](src/main.rs)). Pick with the mouse or the keys, type a name, and order. Nothing is
cooked.

![The counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; then the page switches from characters to pixels](noodles.webp)

```sh
cd examples/terminal
cargo run
```

It works over SSH as it is: the program runs on the other machine, and only text comes back.

The page is drawn in characters. Text is the terminal's own, borders are box-drawing characters, and the bowl, which is
an `<svg>`, is block characters. Where the terminal shows images, press F2 (or start it with `--pixels`) and the same
page is drawn in real pixels.

| | Characters | Pixels |
| --- | --- | --- |
| Windows Terminal 1.25 | works | works, by Sixel |
| The same, with the program in WSL | works | works, by Sixel |
| Kitty 0.32 | checked nightly, also over SSH | checked nightly, by its own graphics |
| xterm 390 | checked nightly | checked nightly, by Sixel, started with `-ti vt340` |
| tmux 3.4 | works, in 256 colors | no |

The nightly check is [`check.py`](check.py), which orders in each with a mouse and keys. Anything else that follows the usual standards should work, and pixels where it has Kitty's graphics or Sixel.
[Tell us](https://github.com/Azazel-Labs/Ruin/issues) how yours does.

## Written for a terminal

A page on a terminal is on a grid, which CSS has a media query for: `@media (grid)`. A column is `1ch` and a row `1lh`,
and Ruin brings other lengths to whole cells, so an ordinary page works too. This one is laid out in cells, and has a
few lines for where it isn't on a grid (`@media (grid: 0)`). [The guide](../../docs/guide.md#in-a-terminal) says what
else changes.
