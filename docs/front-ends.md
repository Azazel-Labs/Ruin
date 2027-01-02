# A way of your own to write Ruin

Markup, immediate mode and retained widgets are three ways to write the same page. This is how to add a fourth: a
language, a builder or a format that suits your game. It gets what the others have: Ruin's CSS, layout, focus, input,
animation, accessibility and inspector work on elements, and don't know who made them.

It needs nothing inside Ruin. You write it in Rust, or in any language that can call C, over public functions.

- [What Ruin does, and what you do](#what-ruin-does-and-what-you-do)
- [A small one, in Rust](#a-small-one-in-rust)
- [Sharing HTML components](#sharing-html-components)
- [A larger one: Lua with HTML and CSS in it](#a-larger-one-lua-with-html-and-css-in-it)
- [One that Ruin comes with: `.rnx` files](#one-that-ruin-comes-with-rnx-files)
- [Which element is which](#which-element-is-which)
- [Input](#input)
- [Mistakes, at the author's own line](#mistakes-at-the-authors-own-line)
- [Live reload](#live-reload)
- [Fields](#fields)
- [What it costs](#what-it-costs)

## What Ruin does, and what you do

Your front end reads what the author wrote and says the whole page, from top to bottom, whenever it may have changed:
each frame, or after input. Ruin's `Reconciler` matches that with what you said the last time and changes only what
differs. So your front end never has to work out what changed, and an element that stays keeps its focus, scroll offset,
typed text and transitions.

| | Rust, [`ruin::reconcile`](https://docs.rs/ruin/latest/ruin/reconcile/) | C |
|---|---|---|
| Make one, for the element your page goes in | `Reconciler::new(root)` | `ruin_reconciler_new`, `_free` |
| The same, after what's in that element already: a dialog of a component that's deep in the page | `Reconciler::at_end(root)` | `ruin_reconciler_at_end` |
| Start saying the page | `begin` | `ruin_reconciler_begin` |
| An element, with its key, attributes and place | `open`, given an `Element` | `ruin_reconciler_open`, given a `RuinElement` |
| Text | `text` | `ruin_reconciler_text` |
| The end of an element | `close` | `ruin_reconciler_close` |
| The end of the page, and whether it changed | `end` | `ruin_reconciler_end` |
| Stop halfway, when the author's code failed | `cancel` | `ruin_reconciler_cancel` |
| Its style sheet | `Document::set_stylesheet` | `ruin_document_set_stylesheet` |
| One component's own styles, and the elements they're for | `Document::set_component_stylesheet`, `Element::styled_by` | `ruin_document_set_component_stylesheet`, `ruin_document_set_styled_by` |
| The author's file, to show in errors | `Document::set_source_text` | `ruin_document_set_source_text` |
| What's wrong | `Reconciler::diagnostics`, `Document::diagnostics` | `ruin_reconciler_diagnostics`, `ruin_document_diagnostics` |
| What the user did | `Document::events` | `ruin_document_event` |
| Draw at this time, for a timer of yours | `Document::wake_at` | `ruin_document_wake_at` |

They're calls one after another, with no callbacks, as many languages can't give C a function of theirs, or only a few.

## A small one, in Rust

A page as an outline, where indentation says what's in what. It's a whole front end: it has classes, text and errors at
the author's line, and editing the outline while it's shown keeps everything that's still there.

```rust
use ruin::reconcile::{Element, Reconciler};
use ruin::{Change, Document};

/// Shows an outline: a line is `tag.class text`, inside the nearest line above it that's indented less.
fn show(doc: &mut Document, page: &mut Reconciler, file: &str, outline: &str) -> Change {
    doc.set_source_text(file, outline);
    if page.begin(doc).is_err() {
        return page.cancel(doc);
    }
    let mut open = Vec::new();
    for (i, line) in outline.lines().enumerate() {
        let written = line.trim_start();
        if written.is_empty() {
            continue;
        }
        let indent = line.len() - written.len();
        while open.last().is_some_and(|&above| above >= indent) {
            open.pop();
            page.close(doc);
        }
        let (name, text) = written.split_once(' ').unwrap_or((written, ""));
        let (tag, class) = name.split_once('.').unwrap_or((name, ""));
        let attrs = [("class", class)];
        let element = Element::new(tag)
            .attrs(if class.is_empty() { &[] } else { &attrs })
            .at(file, i as u32 + 1, indent as u32 + 1);
        if page.open(doc, &element).is_err() || (!text.is_empty() && page.text(doc, text).is_err()) {
            return page.cancel(doc);
        }
        open.push(indent);
    }
    page.end(doc)
}

let mut doc = Document::from_html("game", "<body></body>");
let mut page = Reconciler::new(doc.body().unwrap());

let menu = "\
nav.menu
  button Play
  button.quiet Quit
";
assert_eq!(show(&mut doc, &mut page, "menu.outline", menu), Change::Changed);
assert_eq!(show(&mut doc, &mut page, "menu.outline", menu), Change::Unchanged);

let misspelled = menu.replace("button Play", "buton Play");
show(&mut doc, &mut page, "menu.outline", &misspelled);
let problem = doc.render_diagnostics(&doc.diagnostics());
assert!(problem.starts_with("menu.outline:2:3: warning[unknown-element]"), "{problem}");
```

## Sharing HTML components

Your language can keep its own expressions, loops and functions. When the author uses a tag that names
an [HTML component](binding.md#component-templates), give Ruin the values your language has already
evaluated. Ruin runs the bindings inside the definition. The rest of your page can use ordinary
`Reconciler` calls.

For example, put this in the page or a [linked file](binding.md#external-component-files).

```html
<template name="health-bar">
  <div role="progressbar" aria-valuenow="{{hp}}">
    <i style:width="{{hp + '%'}}"></i>
  </div>
  <slot name="label">Health</slot>
  <button on:activated="{{emit('heal')}}">Heal</button>
</template>
```

With the `bind` feature, make one `ComponentLibrary::new(&doc, doc.tree().root())` after loading the
files. Keep the definitions in the document, outside the area your front end rebuilds. During each build,
open the tag as usual. The library owns the children of that host.

```rust,ignore
let host = ui.open(doc, &Element::new("health-bar").key(player.id))?;
library.show(doc, host, &[("hp", Data::Num(player.health))])?;
ui.close(doc);
```

- Use `library.contains(tag)` to decide which tags to hand over. Pass text, numbers, booleans, lists
  and records as `ruin::bind::Data`. Strings containing braces stay literal.
- For children of your own, use `show_with`. Supply the names of the filled slots, with `""` for the
  default. In the callback, write to the reconciler Ruin gives you for that occurrence. Ruin starts and
  ends it. A slot in a loop has one reconciler per live row. Missing slots use their HTML fallback.
- Keep the host key stable. You can add or remove inputs and fill or empty slots between builds.
  Hosts using the same template, input names and filled slots share compiled instructions in the library.
  Input order and values can differ. Each host keeps its own data and live controls.
  Switching a slot replaces just its contents. Other controls keep their focus and typed text.
  Keep supplying the inputs the template reads, including any needed by a fallback you reveal.
  Ruin checks the new bindings before changing the live children. Call `library.finish(doc)` after
  `ui.end(doc)` to release removed instances.
- Once per input batch, before rebuilding, pass `doc.events()` to `library.take_events` with the
  document. Each result names the host and the action, here `heal`. Call the handler your front end
  saved for that pair. To receive a payload, use `library.take_events_with_payload` in place of
  `take_events`. It pairs each action with an `Option<Data>`. `library.input(host, name)` reads back a field
  edited through a two-way binding.
- For a two-way input, check `library.editable(host, name)` after mounting. Call `library.take_edits()`
  immediately after delivering events. For each `(host, name, value)` with a binding, update the caller's
  state before running its handlers. The next build supplies that state back to the template.

- A template's own values (`state="open: false"`) live with the host, and need nothing from you. What an event changes
  of them shows at the host's next `show`. If you don't build after every batch of events, call
  `library.flush(doc)` after `take_events`.

If part of the same page is written in HTML, `library.bind(&model, &mut binds, doc, html_root)`
gives that subtree the same definitions. Keep its root separate from the definitions and your own
front end's root.

### Inspecting components before mounting

```rust,ignore
for tag in library.names() {
    let info = library.describe(&doc, tag)?;
    println!("{tag} accepts {:?} and emits {:?}", info.inputs, info.events);
}
```

`describe` uses the binding compiler without creating controls or calling application code. It returns
sorted, unique names. `inputs` includes outside names read in branches and fallback content. A page
can supply some of those names itself. A loop's item and index stay local. `editable` lists inputs
connected to controls. `slots` uses `""` for the default slot. `events` includes forwarded actions and
`payloads` lists the ones that can carry a value.

The `required` and `optional` lists distinguish names read directly from names always guarded
by `??`. `defaults` pairs the input name with each distinct fallback expression as written.
For example, `{{title ?? 'Adventurer'}}` contributes `("title", "'Adventurer'")`. The editor
can show these defaults without running application code.

An editor can keep the result until definitions change. `ruin::rnx` uses it to check call sites
on screens that haven't opened yet. Mounting still checks actual values and which slots are filled.
After `show` or `show_with`, report `library.missing_inputs(host)` and `library.missing_fields(host)`
as warnings at the caller. The first lists omitted inputs for the current slot choices.
The second lists field paths such as `player.name` that the template read from this host's data
without a default. Refresh these warnings on each build. The view remains usable.

### Calling a component through the model

A front end using C can open a `health-bar` host with fixed binding expressions such as
`hp="{{health}}"` and `on:heal="{{heal()}}"`. Register the host's values and handlers on its own model,
then call `ruin_model_bind(model, doc, host)` once. Binding a single component looks up the page's
definitions and keeps the host handle. Its initial children supply the slots. Leave the expanded
children to the model. Update values with `ruin_model_set` and `ruin_model_flush` and collect calls
with `ruin_model_take_events` and `ruin_model_next_call`. Free the model when the host goes away.
Keep user data in model values so it never becomes an expression. Rust's `Model::bind` works the
same way for a single host.

## A larger one: Lua with HTML and CSS in it

[examples/luax](../examples/luax/README.md) is to Lua what TSX is to TypeScript:

```lua
return function(game)
    return <main>
        <style>.dear { opacity: 0.5 }</style>
        <p>You have {game.gold} g</p>
        <button onclick={function() game:buy(lamp) end}>Buy the lamp</button>
    </main>
end
```

It has components, lists, handlers, live reload and errors at the author's line, in two Lua files that use Ruin's C API
as any program would:

- [compile.lua](../examples/luax/compile.lua) makes plain Lua of it. Each element becomes a call,
  `__e("p",4,9,{{…}},{"You have ",(game.gold)," g"})`, with its line and column, and all code stays on the line it was on.
  So an error of Lua's own names the right line, with no source map.
- [luax.lua](../examples/luax/luax.lua) runs it. The author's function returns the page as tables, which are then said to
  the reconciler.

Copy it to start a language of your own. For another syntax, change the first file; for another scripting language, both.

## One that Ruin comes with: `.rnx` files

[`ruin::rnx`](rnx.md), behind the feature `rnx`, is a whole front end made this way: [Rune](https://rune-rs.github.io) with
HTML and CSS in it, with components, hooks, modules, live reload and an error for each mistake at the author's line and
column. It uses the same public functions as yours would and has no way in of its own, so what it does, yours can. Two
parts of it are worth a look when you write a language in Rust:

- [markup.rs](../crates/ruin/src/rnx/markup.rs) makes plain Rune of a file. Code may move to other lines here, so it keeps
  where each piece came from, and [program.rs](../crates/ruin/src/rnx/program.rs) puts Rune's own errors back there.
- [tree.rs](../crates/ruin/src/rnx/tree.rs) runs the components, keeps what each remembers, and says the page to the
  reconciler.

[examples/rune](../examples/rune/README.md) is a small game with all of its UI in such files.

## Which element is which

An element with a key is matched with the last build's of the same tag and key in the same parent, wherever it was among
the others. One without is matched by its place: the third `li` with the third `li`. So let authors give a list's items
keys, as `<Item key={{item.name}}/>` does, and say so in your documentation: without them, taking the first row away looks
like changing every row and taking the last away, and the focus is then on the wrong one.

Two of the same tag and key in one parent are a warning, `duplicate-key`, in the reconciler's diagnostics.

Say an element's text and attributes as the author means them now. One that isn't said any more is taken away. What the
game itself changes on an element, through the document, stays until your front end says something new of it.

## Input

The app gives the document its input, as with any page. Your front end then reads what came of it:

1. Turn the event log on once: `Document::set_event_log(true)`, `ruin_document_set_event_log`.
2. When you open an element that has handlers, keep them in a table by the node that `open` returned.
3. Before you say the page, go through the events. Each names its node: call that node's handler, then its parents', if
   your language's events bubble.
4. Start the table anew with each build, so that a handler goes when its element does.

Handlers run before the build, so the page shows what they did in the same frame.

## Mistakes, at the author's own line

Give each element its place, with `Element::at` or `RuinElement`'s `site`: the file, the line, and the column if you have
it. Give Ruin the file's text too, with `set_source_text`. Then a misspelled element, attribute or inline style is
reported as it would be in an HTML file:

```text
shop.luax:7:9: warning[unknown-element]: `<spam>` isn't an element Ruin knows
  7 |         <spam>{{item.name}}</spam>
    |         ^^^^^
  help: did you mean `<span>`?
```

The inspector shows an element's place as well.

For CSS inside the author's file, give `set_stylesheet` the file's own name, and the rules with a line break for each line
and a space for each character that comes before them. Every rule is then where it was in the file.

The author's code can fail in the middle of a page. There are two ways to keep the page as it was:

- Run all of it first and keep what it returns, as luax does. Nothing has been changed yet when it fails.
- Say the page as the code runs, and call `cancel` when it fails. What it said by then has been applied, and what it
  hadn't come to stays. The next build sets it right.

## Live reload

Read the file again, and say the page to the *same* reconciler with the new code. That's all: the elements that are
still there are the same ones, so a player who's typing goes on typing. A file that doesn't compile shouldn't replace the
code that did. Show the error, and go on with the old.

`ruin::rnx` also watches the page's HTML file and `Document::linked_files()`, including shared HTML
components. It builds a new document, library and view before calling `doc.replace_page(next)`.
This carries over the user's state with `Document::keep_state_from` and transfers the host clipboard
and display settings. Use the new view's node handles after the swap.

## Fields

A field's `value` attribute is what it starts with, as in HTML. What the user has typed since is its value, which
`Document::value` reads and `Document::set_value` sets. Decide which your language means by `value={{game.search}}`. If it's
that the field always shows what the game has, set the value when it differs, after opening the element.

## What it costs

Saying a page that hasn't changed allocates no memory in Ruin, and is about the work that immediate mode does for the same
elements. The document sees no change, so nothing is laid out or drawn. From a scripting language most of the time is its
own: building the tables and strings. If that shows, build only when there was input or the state changed.
