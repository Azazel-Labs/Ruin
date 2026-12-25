# Compiled style sheets and style values

Status: a prototype on the branch `claude/project-thread-552zwn`. This page is its plan, what works, what isn't tested
and what's next. The numbers are from a shared cloud machine, for size of effect only: the bench on CI has the say.

## What it's for

`css!` parsed a sheet as the program compiled, to check it, threw the result away and left the text to be parsed again
by every process that opens a page. And whatever Rust changes about one element's look went through a `style` attribute:
a number written as text, compared as text, tokenized and parsed at each restyle.

Both are the same missing thing: declarations as a value, made once, that a rule or an element can hold.

| | made by | held by | what it is |
|---|---|---|---|
| Compiled rules | `css! { .a { width: 4px } }`, `include_css!("app.css")` | a document's sheets | `&'static CompiledSheet`: text, and the parsed sheet as bytes |
| A style value | `style! { width: 4px }`, `InlineStyle::parse(text)`, `InlineStyle::of([Decl::Width(..)])` | any number of elements, by `Document::set_style` | `InlineStyle`: a shared list of parsed declarations |

A rule's braces and an `InlineStyle` are the same type inside, `Arc<[Declaration]>`, and the same bytes in the program.
So whatever makes one faster to read, smaller or typed does it for both.

## Decisions

Each is easy to change until it's released.

- **Bytes, not generated Rust.** The macro could expand to code that builds the rules. A theme has about 1,200
  declarations, so that's thousands of calls for rustc and for the program, and every type inside a declaration made
  public. The bytes are read by one reader all sheets share. `style::compiled::wire` lists each type once, for writing
  and reading both, and a variant or a field left out doesn't compile.
- **The same crate on both sides.** `ruin-macros` parses with the `ruin-css` in the program, as Cargo picks one version
  for both. The bytes carry the version all the same: one that differs, and a user-agent sheet, is parsed from the
  text.
- **The text stays in the program,** beside the rules. Diagnostics quote it, the inspector shows it, and most of the
  rules' strings are places in it. See [what's next](#whats-next) for leaving it out.
- **`css!` is a `&'static CompiledSheet`, not a `&'static str`.** It dereferences to the text, so it still goes where a
  `&str` does, except in a constant (`const CSS: &str = css! { .. }` needs `.text()`) and where Rust wants the very type
  (an `if` whose `else` is `""`). That's a breaking change, and has its note. The other way, a macro of another name,
  would have left everyone who has `css!` with the slow one.
- **`set_stylesheet` takes either,** as `impl Into<Css>`: a sheet, or a `&str`, `&String`, `&Cow<str>` and so on. One
  method, so nobody has to know there's a faster one.
- **A style value needs no registration.** The design had planned handles with a class handle's lifetime: made by a
  document, refused by others, made again after a reload. A class is a name in a document's table, but a declaration has
  nothing of a document's in it. So it's a plain value: cloning one counts a reference, any document on any thread takes
  it, and it outlives a reload.
- **One style value on an element, under its `style` attribute.** They cascade as the attribute does, and the
  attribute's declarations come after, so what a page's author or a widget writes there still wins. No selector sees a
  style value. Several things that each turn a look on and off are classes.
- **Setting an equal one does nothing.** `set_style` compares the declarations (at once when it's the same value), so an
  app can set one every frame, as immediate mode would.

## What works

- `css!`, `include_css!` (one file or several, from the calling file, an error saying `app.css:12:3`) and `style!`.
- Everything a sheet holds: rules and nesting, layers, `@media`, `@container`, `@keyframes`, `@property`,
  `@counter-style`, `@font-face`, `@position-try`, `calc()`, anchor functions, custom properties.
- Ruin's own sheets for components (the theme, the flavors, the inspector's panel) are compiled.
- Sheets shared between documents work as before: the second document that uses a big one keeps it for the rest.
- A program that compiles no sheet has no reader in it.

## What it saves, and costs

Medians in a release build, for Ruin's component theme (1,221 declarations, 44 KB of text) and the HUD example's sheet
(1,232 declarations, 38 KB):

| | theme, parsed | theme, compiled | HUD, parsed | HUD, compiled |
|---|---|---|---|---|
| Making the sheet | 0.74 ms | 0.17 ms | 0.90 ms | 0.20 ms |
| Allocations | 3,767 | 2,401 | 4,503 | 2,462 |
| Bytes allocated | 1.39 MB | 0.40 MB | 2.41 MB | 0.45 MB |
| A new document and the sheet | 1.47 ms | 0.86 ms | 1.90 ms | 0.93 ms |

- **The program grows.** The HUD's sheet adds 118 KB to a stripped program: 34 KB of rules and 84 KB for the reader, which
  is there once however many sheets there are. A program with no compiled sheet stays as it was. The component themes are
  compiled, so everyone with `components` pays for the reader. On the web that may be a poor trade: if the release's
  `web` limit objects, the themes can stay text there (one line, `THEME_SHEET` in `components/mod.rs`).
- **A style value is a small gain by itself.** 500 calls that each change a bar's width take 69 µs with `set_style` and
  103 µs through the attribute, and the frame after costs the same (about 1.3 ms). What it adds is mostly that nothing is
  written as text, and typed values for `ui!` and immediate mode to build on.

## How it's tested

- Every sheet that `ruin-css`'s tests parse is also compiled, read back and compared with the parsed one, names and all:
  the parser calls the check in a test build. A new property's own tests cover its bytes.
- The same for every `.css` file and `<style>` in `examples/` and in Ruin.
- The HUD's page draws the same with its sheet compiled, when it's replaced too, and in three documents at once.
- `set_style` draws what the same `style` attribute draws, live and in a fresh frame.

## Not tested

- On a big-endian machine. Numbers are written byte by byte, so nothing should differ. (`ruin-css`'s tests pass on 32-bit
  x86, and `ruin` with `components` compiles for the web.)
- On Windows and macOS, and on a GPU: only Linux in the cloud so far. CI hasn't run on this branch.
- In an editor. rust-analyzer may not say where a file is; `include_css!` then gives the text alone, unchecked.
- `set_style` in a document with split work, on MathML, and in the frame recorder.
- The C API, which has neither yet.

## What's next

1. **Land it in two pieces:** the compiled sheets, then `set_style`. Each has its change note here.
2. **`ui!` and immediate mode write values.** `style:width = percent(x)` writes text into the `style` attribute at each
   change; it can be a `Decl` made straight from the number, in a style value. `style:margin = "0 auto"` can be a `style!`
   that every copy shares. Immediate mode's sliders, bars and lists set `style` in about 20 places.
3. **Constructors for values.** `InlineStyle::of` takes `Decl`s, which are Ruin's own parsed form: complete, but long to
   write, and they change as properties are added. Before it's public, a small set: `InlineStyle::new().width(px(4.0))`,
   with the lengths `ui!` has.
4. **The inspector says where they're from.** It reports a style value's declarations as inline, and shows the attribute.
5. **The user-agent sheet compiled,** as every document's first sheet. It's read before `ruin-macros` exists, so its bytes
   would be a file in the repository, written by a command and checked by a test as `ruin.h` is.
6. **The text left out,** for a device or a web page that counts bytes: a feature that keeps the strings the rules need
   and drops the rest. Diagnostics then say the sheet and not the line.
7. **The rules' index.** Reading a sheet leaves the index of its selectors to make, which is now a good part of a
   document's first frame. It's the same each time, so it could be written too.
8. **C:** `RuinStyle`, made from text once, shared and freed by the host, and `ruin_document_set_style`.
