# Ruin in an audio plugin

![Phosphor, a synthesizer, playing in REAPER: the scope draws the sound, the needle and lamps follow it, and the filter's knobs turn with the song](phosphor.webp)

HTML and CSS as the window of a VST3 and CLAP plugin. Phosphor is a small synthesizer that really plays: eight voices,
a filter you can sweep, a scope and a meter that follow the sound. The clip is the plugin's own window in
[REAPER](https://www.reaper.fm), as REAPER plays a song and turns the filter's knobs.

There are two crates here, in a workspace of their own, so the plugin framework never becomes a dependency of Ruin's:

- [`nice-plug-ruin`](nice-plug-ruin/src/lib.rs) is the part to take for a plugin of yours: an editor for
  [nice-plug](https://codeberg.org/RustAudio/nice-plug), the Rust framework for VST3 and CLAP, whose window is a page.
  It isn't on crates.io yet: depend on it by path or git.
- [`phosphor`](phosphor/src/lib.rs) is the synthesizer.

nice-plug's license (ISC) and the VST3 SDK's (MIT, since version 3.8) let you sell what you make with them, and ask
only that you keep their notices.

## Running it

```sh
cd examples/audio-plugin
cargo xtask bundle
```

That makes `Phosphor.vst3` and `Phosphor.clap` in `target/bundled`. Copy one to where your music app looks for plugins,
or add that folder to the ones it looks in:

| | VST3 | CLAP |
|---|---|---|
| Windows | `C:\Program Files\Common Files\VST3` | `C:\Program Files\Common Files\CLAP` |
| macOS | `~/Library/Audio/Plug-Ins/VST3` | `~/Library/Audio/Plug-Ins/CLAP` |
| Linux | `~/.vst3` | `~/.clap` |

`cargo xtask bundle --debug` makes one that reads [`page.html`](phosphor/ui/page.html) and
[`page.css`](phosphor/ui/page.css) from this folder and shows them again whenever you save them, with the song playing.

## A page for your plugin

```html
<plug-knob data-param="cutoff">Cutoff</plug-knob>
<p>Now at <span data-param-text="cutoff"></span></p>
```

```rust
fn editor(&mut self, _: AsyncExecutor<Self>) -> Option<RuinEditor<MyParams>> {
    let knob = ElementDef::new().template(include_str!("../ui/knob.html")).attr("role", "slider");
    let page = Page::new((940.0, 560.0), include_str!("../ui/page.html"), include_str!("../ui/page.css"))
        .knob("plug-knob", knob)
        .param("cutoff", |p: &MyParams| &p.cutoff);
    Some(RuinEditor::new(page, self.params.clone(), self.params.editor.clone()))
}
```

- **`data-param="cutoff"`** keeps the element's `--value` at the parameter's, from 0 to 1. The rest is CSS: a knob is
  `rotate: calc(var(--value) * 270deg - 135deg)`, and a bar's width works the same way. It follows the host's
  automation too.
- **An element made with `Page::knob`** changes the parameter: drag it up and down (with Shift, finely), use the wheel
  or the arrow keys, or double-click for the default. A drag is one step of the host's undo.
- **`data-param-text`** shows the value as the parameter writes it (`1.40 kHz`). In an `<input>`, it can be typed.
- **`Page::animate`** runs each frame, for what isn't a parameter. [`panel.rs`](phosphor/src/panel.rs) draws the scope
  and the filter's curve by setting an SVG's `points`, and turns the needle.

Put an `EditorSize` in your parameters with `#[persist = "editor-size"]`, and a song remembers how big its editors were.

## What it takes care of

- **The window is the host's.** The page fills what it's given, at any size from half to three times its own and any
  shape. It's as sharp as the screen, also in a host that doesn't say what the screen's scale is.
- **The keyboard is the host's too,** so Space plays the song with the editor open. The editor has it only while a value
  is typed, and gives it back to whoever had it.
- **The audio thread never waits.** It stores numbers in atomics ([`link.rs`](phosphor/src/link.rs)) and allocates
  nothing; the window looks at them when it draws.
- **Drawing is on the CPU, and only what changed.** A plugin shares its process with the host and every other plugin, and
  a GPU device for each window is a lot to ask of it. Nothing is drawn while the sound and the mouse are still.
- **No threads are left over.** Several help draw a whole page, and end with the drawing. On Windows the plugin's library
  stays loaded once an editor has opened, because of [a thread of softbuffer's](nice-plug-ruin/src/loaded.rs).

A page that changes all over, all the time, costs the CPU accordingly: keep what moves small, and leave `filter` and
`backdrop-filter` out of the parts around it.

## What's been tried

In REAPER 7 on Windows, on a screen at 150%, as VST3 and as CLAP: notes, automation both ways, typed values, resizing to
any shape, eight at once, opening them again 80 times, saving and loading a song, and quitting.

It compiles for macOS and Linux, but nobody has opened it there yet. Neither has anyone in another host: if you do,
[tell us how it went](https://github.com/Azazel-Labs/Ruin/issues).

`cargo test` tests the synthesizer, and the page with the mouse and keys but without a host.

## Not done yet

- Drawing on the GPU.
- Screen readers.
- Showing a parameter's modulation (CLAP) apart from its value.
- On Linux the editor doesn't give the keyboard back after a value is typed: click the host's window.
