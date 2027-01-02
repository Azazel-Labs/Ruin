Write a page in RNX (Rune + HTML), a language of Ruin's own that mixes HTML with [Rune](https://rune-rs.github.io), as TSX mixes it
with TypeScript. Rune is a scripting language made for Rust, so a page's code works with your own types and functions, and no
JavaScript engine comes along. It has components with checked props, `use_state` and the other hooks, modules, live
reload with everything kept, and each mistake at your line. A `ref` has an element that handlers and effects can focus, scroll,
measure, or open as a dialog, all at once. The feature `rnx` adds it (`ruin::rnx`), an app without it
carries none of it, and [the guide](https://github.com/Azazel-Labs/Ruin/blob/main/docs/rnx.md) starts at the first component.

Its events are the web's: `onclick` on anything, `ondblclick`, `onchange`, `onblur`, `onkeyup`, `onpointerenter`, `onscroll`,
`onresize` and more, with `use_event` for a shortcut that works wherever the focus is. A form gives its `onsubmit` all that's in
it as `e.data`, once it's filled in as it asks.

`use_timeout`, `use_interval` and `use_frame` run on the page's clock for as long as their component is there. Handlers and
effects can be `async`, and wait for a `sleep` or for your own Rust: `game.save().await?`. `use_resource` loads what a
component needs, says whether it's there yet, and leaves an answer that comes too late. `ruin::rnx::background` makes any
slow function one that the page can wait for.

A `<style>` in a component styles what's written in it and nothing else, so its rules can be as short as `b { color: gold }`, and
whoever uses the component can still style the element it's made of.

`<ErrorBoundary fallback={…}>` keeps what goes wrong in one part of a page there, and can try again. `<Portal>` puts a menu or a
tooltip over the rest of the page, while its state and events stay with the component that wrote it. `use_reducer` has all that
can happen to a state in one function, `use_id` joins a label to its field, and a list whose items forgot something because
they have no `key` is told.

Props have types as precise as TypeScript's: `size: "small" | "large"`, `crew?: Vec<Crew>`, objects with the fields they need, and
`type BoatProps = { … }` to share them between files. `size="smal"` is told at its place before the page runs, with what it was
meant to be. Habits from JavaScript, `===`, `null`, `(e) => …` and `export` among them, are told with what Rune has for them.

`ruin fmt` lays these files out, markup, code and CSS together, as Prettier does `.tsx`. `--check` is for a build, and `ruin fmt -`
for an editor that formats as you save. It never changes what a page does, down to the spaces between words.

Your editor knows them as well as it knows `.tsx`. `ruin lsp` is a language server with mistakes as you type and fixes for them,
completion of props, fields, hooks, classes and CSS that brings a component's `use` along, go to definition, and rename across
files. [The VS Code extension](https://github.com/Azazel-Labs/Ruin/blob/main/plugins/vscode/README.md) adds the colors, and tags
that close themselves.

The `ruin` command knows these files too: `ruin view ui/main.rnx` opens a page as you write it, and `ruin render`, `ruin record`
and `ruin check` (with `--json` for an editor) draw one and say what's wrong with it. `--prop name=Ada` gives `App` a prop, and
`--in page.html` has the page it goes in.

What it costs: the feature `rnx` brings 34 more crates to an app with a window, Rune and what it's made of, and an app without it
gets none of them. Twenty of those are new to Ruin's own `Cargo.lock`. The `ruin` command has all of it, which makes it 9 MB larger on
Windows (53.6 MB, from 44.6), and it's 0.2 MB of the `ruin` crate's download.
