# Localization and Fluent

Sprig's markup bindings can call an app-owned translator with typed named arguments and an optional message
attribute. This works in Rust and C. Sprig displays the returned text unchanged; the app owns Fluent resources,
locale selection, message fallback and formatting-error reporting. Fluent is not a core dependency.

## Reactive messages

```html
<h1 data-t="settings-title"></h1>
<p>{{t('items', count: item_count)}}</p>
<input data-attr-placeholder="t_attr('search', 'placeholder', name: user_name)">
```

`Model::translate` receives a `Translation` with `key`, `attribute: Option<&str>` and `args`, a slice of
`TranslationArg { name, value }`. `Value` distinguishes booleans, f64 numbers and strings. `request.arg("count")`
looks up a name without conversion. Argument names are unique; quoted names support hyphens. Expressions can
supply the key, attribute and values. Duplicate names and positional arguments are binding errors.

The callback returns `Some(String)` for a message, including an intentionally empty string. `None` means
missing and displays `key`, or `key.attribute` for an attribute request. Return the app's own fallback text
instead if that is the desired policy. The formatted result is never parsed as markup, re-interpolated or
stripped of directionality marks. Literal `{0}`, `{{name}}`, `<b>` and isolation characters stay literal text.

```rust
use sprig::bind::{Bindings, Model, Value};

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

**API change:** the previous key/output-buffer callback and positional `t(key, value)` substitution are removed.
Use `t(key, name: value)` and do all message formatting in the callback. Do not run a second formatter over
Fluent output to emulate the old behavior.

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
around lookup and report formatting errors. The example adapter is illustrative; Sprig's tests use host
formatters and do not exercise the Fluent crate or certify its plural rules.

Keep the bundle with the model on the page thread, or format elsewhere and send owned strings to that owner.
The GPU renderer never needs to look up translations. A preformatted `Var<String>` or direct document
text/attribute setter remains useful when the host owns all binding logic.

## C hosts

[`examples/c/localization.c`](../examples/c/localization.c) is an executable C99 example with locale changes,
numeric arguments, message attributes, empty/missing messages, literal braces and two-way field editing.
Register scalar values with `sprig_model_set`, install `sprig_model_set_translator`, then call
`sprig_model_bind` once. Bind reports invalid expressions and unknown names through `sprig_model_problems`;
valid bindings still run. `sprig_model_flush` applies later value changes. `sprig_model_locale_changed`
invalidates translations. Flush before updating the document.

The translator receives a borrowed `SprigTranslation` and an output handle. Call `sprig_translation_write`
with temporary UTF-8 strings: each write copies immediately. Return true for found (even without writing),
false for missing. Invalid UTF-8 makes bind/flush return an error even if the callback ignores the write's
status. Callback input views are length-delimited and need not be NUL terminated. Never retain the request,
its views, or the output handle; never reenter the model or document from the callback. The host owns callback
data until it replaces the translator or frees the model. Models stay on the thread that created them.

For two-way fields, enable the document event log, call `sprig_model_take_events` after input, then flush and
update. Text fields write strings and checkboxes write booleans. C models currently register scalars, not Rust
records/lists. Recreate the model and bind fresh markup on document reload; binding consumes interpolation
syntax, so rebinding already-bound text is not a reload strategy. Direct `sprig_document_set_text` and
`sprig_document_set_attr` work without a model.

## Text direction and remaining work

CSS `direction` and inherited `dir="ltr"` / `dir="rtl"` set the containing block's paragraph base. HTML `dir`
values are ASCII-insensitive. Mixed-direction strings retain Unicode bidi behavior, while `text-align:
left/right` stays physical and `start/end` follows the block direction. Direction changes invalidate shaping
and layout. Inline `direction` alone does not open an embedding; CSS `unicode-bidi` is still missing.

Remaining work includes `unicode-bidi`, `dir="auto"`, inline bidi markup, direction-aware ellipsis/editing,
grapheme-aware caret movement/deletion and locale-aware casing. Font coverage still matters; the app can
supply fonts or opt into system-font fallback. An optional Fluent adapter with resource reload and end-to-end
Fluent tests could build on the callback; no Fluent resource loader is included today. Translating labels does
not by itself provide complete internationalization.

## Language-dependent styles

Set `lang` on the translated container, and update it alongside the translator's locale. Descendants inherit it;
an explicit override changes that subtree's content language. This is independent of message formatting:

```rust
model.locale_changed();
doc.set_attr(translated_root, "lang", Some("fr-BE"));
bindings.flush(&mut doc);
```

C hosts use `sprig_document_set_attr` for `lang` and the model's locale-change API as usual.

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

Sprig reads `lang`, including on its SVG elements, without guessing from HTTP headers, metadata or the machine's
locale. XML namespaced language attributes are not implemented. Set `dir` separately when required; `lang` does
not currently change shaping language, casing or editing behavior. This is not a replacement for Fluent's locale
negotiation or message fallback. The checked Chrome build implements older identifier/prefix matching; Sprig's
Level 4 range syntax and BCP 47 normalization go further.

The generated registry tables are pinned to IANA's 2026-11-30 snapshot and include source/checksum metadata.
`python scripts/update-language-registry.py --check` verifies them offline against the checked-in snapshot.
To refresh, replace `scripts/data/language-subtag-registry.txt`, review the registry changes, update the script's
date/checksum together, regenerate and run the language
selector tests. Builds require no network or new runtime dependency.

## Quotation marks

`lang` also selects automatic `<q>` quotation marks from pinned CLDR data. Set it when the app changes locale;
Sprig updates the generated marks and layout. Use CSS `quotes` to override the pairs or suppress them.
Translation output remains plain text, so use `<q>` around a translated binding when the UI needs structural
quotation marks. See [quotation marks](quotes.md) for nesting, fallback and browser differences.
