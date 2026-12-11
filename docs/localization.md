# Localization and Fluent

Sprig can display Fluent-formatted strings today. It does not load Fluent resources or choose a locale for
the app. The existing markup translator is sufficient for key-only messages; parameterized Fluent messages
are best formatted by the host and passed to Sprig as ordinary text until the binding API grows typed arguments.

## What works now

`Model::translate` takes a callback receiving a key and an empty output string. `data-t="settings-title"`
shows that key's translation. Call `Model::locale_changed()` after replacing the active translations, then
flush the bindings. Only bindings depending on the locale are invalidated; document setters take care of
text/layout changes. Empty output falls back to the key, so this hook cannot represent an intentionally empty
translation.

For a message with Fluent arguments, format it in your app, put the resulting string in a bound `Var<String>`,
and use `{{message}}` in markup. Refresh that value when its arguments or locale change. The app can bind
translated attributes through `data-attr-NAME="message"` too. Direct Rust document setters and the C functions
`sprig_document_set_text` and `sprig_document_set_attr` provide the same route without Rust bindings.

For example, the app can format this resource with a numeric `count`, then bind the complete result:

```ftl
items = { $count ->
    [one] One item
   *[other] { $count } items
}
```

Use Fluent's `get_message`, select its value or attribute, and call `format_pattern` with `FluentArgs`.
Keep numbers numeric so Fluent can select plurals and format them correctly. Report the errors it returns.
Treat the resulting string as opaque display text: do not parse it as HTML, strip its directionality marks,
or interpolate it again. Sprig's current `t(key, ...)` performs positional brace substitution after its
key-only callback and is therefore not a general Fluent argument adapter.

Keep a bundle on the thread owning the model/document, or format elsewhere and send owned strings to that
owner. No translation lookup needs to run in the GPU renderer. The app owns resource loading, locale selection
and message fallback. A `FluentBundle` stores one locale's messages; its formatter locale fallback list does
not implement fallback lookup across message bundles.

These behaviors follow the [FluentBundle API](https://docs.rs/fluent-bundle/latest/fluent_bundle/bundle/struct.FluentBundle.html).
Fluent is an app dependency today, not a dependency of Sprig's core.

CSS `direction` and inherited `dir="ltr"` / `dir="rtl"` now set the containing block's paragraph base.
HTML `dir` values are ASCII-insensitive, so `dir="RTL"` works too; attribute text is preserved.
Mixed-direction strings retain their Unicode bidi behavior, while `text-align: left/right` stays physical and
`start/end` follows the block direction. Direction changes invalidate shaping and layout through the normal
style-update path. Inline `direction` alone does not open an embedding; CSS `unicode-bidi` is still missing.

## Remaining work

- A translator receiving typed named arguments and an optional message attribute, returning an explicit
  missing-message result separately from an empty translation. Its formatted output must remain untouched.
- Reactive text and attribute bindings using that contract, with locale changes invalidating both. An optional
  Fluent adapter/example can then supply resource lookup, errors and the app's chosen fallback policy.
- Complete direction semantics: CSS `unicode-bidi`, HTML `dir="auto"` and inline bidi markup, and
  direction-aware ellipsis and editing. Glyphux already performs Unicode bidi reordering and handles
  isolation characters in formatted strings.
- Grapheme-aware caret movement/deletion, locale-aware case conversion, and end-to-end coverage for Arabic,
  Hebrew, combining characters, emoji, mixed-direction placeholders and long translations. Font coverage
  remains necessary; the app can supply fonts, or opt into the existing system-font fallback.

These are separate from translating labels. A key lookup hook is not a claim of complete internationalization.
