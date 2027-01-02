# Localization and Fluent

Ruin's markup bindings can call an app-owned translator with typed named arguments and an optional message
attribute. This works in Rust and C. Ruin displays the returned text unchanged; the app owns Fluent resources,
locale selection, message fallback and formatting-error reporting. Fluent is not a core dependency.

## Reactive messages

```html
<h1>{{t('settings-title', 'Settings')}}</h1>
<p>{{t('hold', 'Hold {used} of {size}', used: used, size: ship.size)}}</p>
<p>{{t('items', '{count} items', count: item_count)}}</p>
<input placeholder="{{t_attr('search', 'placeholder', 'Search for {name}', name: user_name)}}">
```

## The page's own words

Write the page in your own language, with a key before each text. Your words show until a translator has something
better, so a missing translation is a line in your language, and never a key on the player's screen:

| In the page | What shows without a translation |
|---|---|
| `{{t('title', 'Settings')}}` | the words after the key |
| `{{t('hold', 'Hold {used} of {size}', used: used, size: ship.size)}}` | the words with their values: a name in single braces is where its value goes |
| `{{t('items', '{count} item', plural: '{count} items', count: n)}}` | the first words when `count` is 1, and what's after `plural:` for every other |
| `<input placeholder="{{t('search', 'Search')}}">` | the same in an attribute |
| `{{t('items')}}` | the key, as it has no words |

Name a value that's worked out as you would any other: `{{t('total', '{gold} gold', gold: price * count)}}`. To put an
apostrophe in the words, write them in the other quotes: `{{t('sure', "Don't save")}}`.

`Translation::source` has these words for the translator, for a system that finds a translation by its text. In C it's
`ruin_translation_source`. `Translation::plural`, `ruin_translation_plural` in C, has those after `plural:`. Your language needs only
the two; a translator gives as many as theirs has, by the rules of the system that has the translations.

## A list for translators

```
ruin messages assets/ui -o messages.pot
```

lists every text that the pages in a folder ask a translator for, with their own words, the names of the values in them and the
lines they're on. It's a gettext template, which Poedit, Weblate, Crowdin and Godot open, with the key as each message's
context. `--json` prints the same for a tool of your own. When two places give one key different words, it says where.

`Model::messages` gives a program the same list, and `ruin_model_find_messages` in C. Text whose key is worked out as the
page runs, `t(kind)`, isn't in it.

## A test before there are translations

```
ruin check --pseudo menu.html
ruin render --pseudo menu.html -o menu.png
```

`--pseudo` puts the page in a made-up language that you can read: `[Ñééééŵ ğááámééé]` for "New game". Its words are as much
longer as a translation's may be, twice as long for a word or two and a third longer for a paragraph. In the picture, what has
no brackets isn't asked for from a translator, and what has lost one is cut off. `ruin check --pseudo` finds both without a look:

- `untranslated`: text on the page, or in an attribute that's shown or read out (`placeholder`, `title`, `alt`,
  `aria-label`), that asks no translator for its words. A name that's the same in every language goes in an element with `translate="no"`.
- `no-room-to-translate`: a message that fits in the page's own words, but is cut off or runs out of its box once it's longer.
  Text in a box that scrolls or grows is fine. It lays the page out at `--size`, before a model is bound to it, so a value
  counts with the length of its name.

A game shows itself so while it runs, with its values in place, when its translator answers with `Translation::pseudo`:

```rust
model.translate(|asked| Some(asked.pseudo()));
```

From Rust, `Document::translation_lints` has the warnings and `Document::show_pseudo` the page.

## Letters the game's fonts don't have

```
ruin check menu.html --words translations/
```

A letter that no font has is an empty box on the player's screen, and nobody sees it who doesn't play in that language. `--words`
takes a translation file, or a folder of them, and looks for each of its letters in the fonts that the page loads and the one
built into Ruin. It says how many are missing from each file, which ones, and where the first is. Files can be gettext's `.po`, of which only the
translations count, or JSON, Fluent, CSV, XLIFF and others, of which every letter does, in UTF-8 or UTF-16. With `--system-fonts`, the fonts of
the computer it runs on count too: right for a game that uses those, but the player's computer may have others.

A game that adds its fonts from code asks `Document::letter_lints` with each file's text, once they're added.

## Ruin's own words

Ruin puts some words on a page by itself: Copy and Paste in the menu over selected text, Done on the on-screen keyboard's
Enter, Close on a dock's tab, "No properties match" in an empty property grid. Screen readers and a
[narrator](engines.md#a-voice-of-the-games-own) say more of them, such as "check box" and "not checked". All are English until you give
others, which changes what's on the page already:

```rust
for word in Document::words() {
    doc.set_word(word, my_table.get(word).unwrap_or(word));
}
```

Do it once the page is open, and again when the language changes. `{1}` and `{2}` in a word, as in `{1} items`, are where a number or a
name goes, and can come in another order. In C they're `ruin_document_words` and `ruin_document_set_word`. A page can still
name the menu's items itself, with [`--ruin-edit-copy` and the rest](input.md), which win.

## The page's language

Say which language the words are in, once the page is open and when it changes:

```rust
doc.set_language("ar"); // "" gives the page back what its markup says
```

It puts `lang` on the page's `html` element, or on every outermost element of a page without one, and `dir="rtl"` for Arabic,
Hebrew and the other languages that read from the right, so the layout turns around. Quotation marks, line breaks, the shapes
of letters, `:lang()` and a screen reader's voice go by it. Put `dir="ltr"` on an element inside it that should never turn. An
engine's `pt_BR` works as `pt-BR` does. In C it's `ruin_document_set_language`, and in C# `Document.SetLanguage`.

## In Unreal, Unity and Godot

In all three, this is done for you, by the engine's own localization. Unreal's Localization Dashboard gathers a page's words and
Ruin's ([Unreal](../examples/unreal/README.md#translation)), a menu in Unity's editor puts them in its Localization tables
([Unity](../examples/unity/README.md#translation)), and Godot's editor puts them in its POT file
([Godot](../examples/godot/README.md#translation)). The page follows the player's language.

## The translator

`Model::translate` receives a `Translation` with `key`, `attribute: Option<&str>` and `args`, a slice of
`TranslationArg { name, value }`. `Value` distinguishes booleans, f64 numbers and strings. `request.arg("count")`
looks up a name without conversion. Argument names are unique; quoted names support hyphens. Expressions can
supply the key, attribute and values. Duplicate names and values without a name are binding errors.

The callback returns `Some(String)` for a message, including an intentionally empty string. `None` means
missing and displays the page's own words, or `key` (`key.attribute` for an attribute request) where it has none. The formatted result is never parsed as markup, re-interpolated or
stripped of directionality marks. Literal `{0}`, `{{name}}`, `<b>` and isolation characters stay literal text.

```rust
use ruin::bind::{Bindings, Model, Value};

let mut bindings = Bindings::new();
let count = bindings.var(1u32);
let model = Model::new(&bindings);
model.value("item_count", &count);
model.translate(|request| {
    if request.key != "items" || request.attribute.is_some() { return None; }
    let Value::Num(n) = request.arg("count")? else { return None; };
    Some(format!("{n} {}", if *n == 1.0 { "item" } else { "items" }))
});
let root = doc.tree().root();
let bound = model.bind(&mut bindings, &mut doc, root);
assert!(bound.errors.is_empty());
count.set(2);
bindings.flush(&mut doc); // before doc.update(...)
```

This formatter only illustrates the callback. A localization library supplies real language-specific plural
rules. After changing the active resources or locale, call `model.locale_changed()` and flush. Text and
attribute translations rerun; bindings without translation dependencies do not. Installing a replacement
translator also invalidates translations. Values used by arguments trigger their dependent messages when changed.

Do all message formatting in the callback, and don't run a second formatter over Fluent's output.

## Connecting Fluent

For this resource, pass `count` as a number:

```ftl
items = { $count ->
    [one] One item
   *[other] { $count } items
}
search = Search
    .placeholder = Search for { $name }
```

With `bundle` an app-owned `Rc<RefCell<FluentBundle<FluentResource>>>`, the adapter can be:

```rust
model.translate(move |request| {
    let bundle = bundle.borrow();
    let message = bundle.get_message(request.key)?;
    let pattern = match request.attribute {
        Some(name) => message.get_attribute(name)?.value(),
        None => message.value()?,
    };
    let mut args = fluent_bundle::FluentArgs::new();
    for arg in request.args {
        match &arg.value {
            Value::Num(n) => args.set(arg.name, *n),
            Value::Str(s) => args.set(arg.name, s.as_ref()),
            // This adapter's convention: Boolean selectors use the strings true/false.
            Value::Bool(b) => args.set(arg.name, if *b { "true" } else { "false" }),
        }
    }
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, Some(&args), &mut errors);
    for error in errors { eprintln!("translation {}: {error}", request.key); }
    Some(text.into_owned())
});
```

The [FluentBundle API](https://docs.rs/fluent-bundle/latest/fluent_bundle/bundle/struct.FluentBundle.html)
provides message/attribute lookup and formatting; [FluentArgs](https://docs.rs/fluent-bundle/latest/fluent_bundle/struct.FluentArgs.html)
preserves numeric arguments for plural selection. Keep the output opaque. A bundle holds messages for one
locale; its formatter locale list is not message fallback across bundles. Implement the app's fallback policy
around lookup and report formatting errors. The example adapter is illustrative; Ruin's tests use host
formatters and do not exercise the Fluent crate or certify its plural rules.

Keep the bundle with the model on the page thread, or format elsewhere and send owned strings to that owner.
The GPU renderer never needs to look up translations. A preformatted `Var<String>` or direct document
text/attribute setter remains useful when the host owns all binding logic.

## C hosts

[`examples/c/localization.c`](../examples/c/localization.c) is an executable C99 example with locale changes,
numeric arguments, message attributes, empty/missing messages, literal braces and two-way field editing.
Register values with `ruin_model_set` ([binding.md](binding.md) has lists, functions and handlers), install `ruin_model_set_translator`, then call
`ruin_model_bind` once. Bind reports invalid expressions and unknown names through `ruin_model_problems`;
valid bindings still run. `ruin_model_flush` applies later value changes. `ruin_model_locale_changed`
invalidates translations. Flush before updating the document.

The translator receives a borrowed `RuinTranslation` and an output handle. Call `ruin_translation_write`
with temporary UTF-8 strings: each write copies immediately. Return true for found (even without writing),
false for missing. `ruin_translation_source` gives the page's own words for what's asked for. Invalid UTF-8 makes bind/flush return an error even if the callback ignores the write's
status. Callback input views are length-delimited and need not be NUL terminated. Never retain the request,
its views, or the output handle; never reenter the model or document from the callback. The host owns callback
data until it replaces the translator or frees the model. Models stay on the thread that created them.

For two-way fields, call `ruin_model_take_events` after input, then flush and update. Text fields write strings and
checkboxes write booleans. Recreate the model and bind fresh markup on document reload; binding consumes interpolation
syntax, so rebinding already-bound text is not a reload strategy. Direct `ruin_document_set_text` and
`ruin_document_set_attr` work without a model.

## Text direction

CSS `direction` and inherited `dir="ltr"` / `dir="rtl"` set the containing block's paragraph base. HTML `dir`
values are ASCII-insensitive. Mixed-direction strings retain Unicode bidi behavior, while `text-align:
left/right` stays physical and `start/end` follows the block direction. Direction changes invalidate shaping
and layout. `dir` on an inline element sets it apart, so that a name or a number in the other direction keeps its order
and leaves that of the text around it alone. Put one whose direction you don't know in `<bdi>`: it reads as its first
letter does. `<bdo dir="rtl">` turns every letter in it. CSS `direction` alone does none of this on an inline element:
give it `unicode-bidi: isolate` (or `embed`) as well.

Ruin doesn't have `dir="auto"` or locale-aware casing, and it includes no Fluent resource loader. Fields put the caret where the letters are in either direction, and a cut line read from the right
ends in its ellipsis at the left. Font coverage matters too: the app can supply fonts or opt into system-font
fallback.

## Language-dependent styles

[`Document::set_language`](#the-pages-language) sets `lang` for the whole page. For one part of it, set it on that part's
container, alongside the translator's locale. Descendants inherit it, and an explicit override changes that subtree's content
language. This is independent of message formatting:

```rust
model.locale_changed();
doc.set_attr(translated_root, "lang", Some("fr-BE"));
bindings.flush(&mut doc);
```

C hosts use `ruin_document_set_attr` for it and the model's locale-change API as usual.

```css
:lang(fr) .heading { font-size: 22px }
:lang(en, fr) .copy { line-height: 1.5 }
:lang("*-Latn") .copy { letter-spacing: 0.2px }
```

The range list is strict; quote or escape `*`. Matching ignores ASCII case and uses extended language filtering:
`de-DE` also matches `de-Latn-DE`. Registered aliases and extlang forms are normalized, so `iw` matches `he`, and
`zh` matches `cmn`. An explicit `lang=""` stops inheritance and matches `:lang("")`; it does not match `:lang("*")`.
`und` is a nonempty tag and does match the wildcard. Changes to languages, overrides and parents update matching
styles on the next document update. The C API and both Rust front ends share this behavior.

Ruin reads `lang`, including on its SVG elements, without guessing from HTTP headers, metadata or the machine's
locale. XML namespaced language attributes are not implemented. The attribute alone doesn't set `dir`; it also
chooses the shapes a font has for a language, and where Chinese and Japanese lines may break, but not casing or editing
behavior. This is not a replacement for Fluent's locale negotiation or message fallback. The checked Chrome build
implements older identifier/prefix matching; Ruin's Level 4 range syntax and BCP 47 normalization go further.

The generated registry tables are pinned to IANA's 2026-11-30 snapshot and include source/checksum metadata.
`python scripts/update-language-registry.py --check` verifies them offline against the checked-in snapshot.
To refresh, replace `scripts/data/language-subtag-registry.txt`, review the registry changes, update the script's
date/checksum together, regenerate and run the language
selector tests. Builds require no network or new runtime dependency.

## Quotation marks

`lang` also selects automatic `<q>` quotation marks from pinned CLDR data. Set it when the app changes locale;
Ruin updates the generated marks and layout. Use CSS `quotes` to override the pairs or suppress them.
Translation output remains plain text, so use `<q>` around a translated binding when the UI needs structural
quotation marks. See [quotation marks](quotes.md) for nesting, fallback and browser differences.
