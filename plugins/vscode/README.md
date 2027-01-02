# Ruin for VS Code

Pages in [RNX (Rune + HTML)](https://github.com/Azazel-Labs/Ruin/blob/main/docs/rnx.md), which mixes HTML
and Rune in `.rnx` files, with all the help you have for `.tsx`:

- **Colors** for the code, the markup and the CSS, each as its own language, and for `rnx` blocks in Markdown.
- **Mistakes as you type**, the same ones `ruin check` tells, with a fix to pick where there is one.
- **Completion** that knows your components and their props, your types' fields, the classes in your stylesheets and every CSS
  property Ruin draws. A component of another file brings its `use` along.
- **What's under the pointer**: a component's props and its comment, a hook's explanation, what a CSS property takes.
- **Go to definition, find all references and rename**, across files. Rename a tag and its closing one follows.
- **One layout**, `ruin fmt`'s, with Format Document or on each save.
- Closing tags that write themselves, Enter between two tags, and comments in the language that the line is in.

## To start

The extension asks the `ruin` command, so install that first:

```sh
cargo install ruin --features cli,inspector
```

Then put the extension in VS Code. It isn't in the marketplace yet, so make the file it's installed from, out of Ruin's
repository:

```sh
python plugins/vscode/pack.py
code --install-extension target/plugins/ruin-vscode.vsix
```

When `ruin` isn't on your PATH, the setting `ruin.path` says where it is. To lay out files as you save them:

```json
"[rnx]": { "editor.formatOnSave": true }
```

`ruin.closeTags` turns the closing tags off. After you install a newer `ruin`, run **Ruin: Start ruin lsp Again**.

In a folder that you haven't said you trust, only the colors and snippets work, as the rest runs a program.

## Another editor

All but the colors comes from `ruin lsp`, a language server that any editor can start. [docs/rnx.md](https://github.com/Azazel-Labs/Ruin/blob/main/docs/rnx.md#in-your-editor)
has the lines for Neovim and Helix.

## To work on it

There's nothing to build or install: it's plain JavaScript with no packages. `node plugins/vscode/test/run.mjs` opens a VS
Code of its own, apart from yours, and types, renames and lays out in it. It wants `target/debug/ruin`, from
`cargo build -p ruin --features cli --bin ruin`.
