Write a page in `.rnx` files: [Rune](https://rune-rs.github.io), a small scripting language like Rust, with HTML and CSS in
it, as `.tsx` is TypeScript with them. It has components with checked props, `use_state` and the other hooks, modules, live
reload with everything kept, and each mistake at your line. A `ref` has an element that handlers and effects can focus, scroll,
measure, or open as a dialog, all at once. The feature `rnx` adds it (`ruin::rnx`), an app without it
carries none of it, and [the guide](https://github.com/Azazel-Labs/Ruin/blob/main/docs/rnx.md) starts at the first component.

The `ruin` command knows these files too: `ruin view ui/main.rnx` opens a page as you write it, and `ruin render`, `ruin record`
and `ruin check` (with `--json` for an editor) draw one and say what's wrong with it. `--prop name=Ada` gives `App` a prop, and
`--in page.html` has the page it goes in.
