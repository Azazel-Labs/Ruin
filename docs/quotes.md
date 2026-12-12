# Quotation marks

`<q>` is an inline quotation. Its default `::before` and `::after` content uses `open-quote` and
`close-quote`. Authors can override either pseudo-element. `cite` is URL metadata, not a resource request.

```html
<div lang="de"><q>Outside <q>inside</q></q></div>
```

This produces German outer and inner marks: `„Outside ‚inside‘“`. The same markup and style behavior is
available through the Rust and C document APIs. Changing an inherited `lang` updates marks on the next update.

## Explicit pairs and depth

```css
.article { quotes: "«" "»" "‹" "›" }
.silent { quotes: none }
.continued::before { content: no-open-quote }
.ending::after { content: no-close-quote }
.isolated { contain: style }
```

`quotes` inherits. Explicit string pairs select outer, inner and subsequent levels; deeper nesting repeats
the last pair. Empty strings are valid. `none` hides marks while quote tokens still change depth.
`open-quote` emits a mark and increases depth; `close-quote` decreases depth then emits a mark. A close at
zero does nothing. The `no-*` forms change depth without printing a mark. These tokens can mix with strings
and `attr(name)` in pseudo-content. DOM order controls depth, independently of visual flex/grid ordering.

`display:none` subtrees and pseudo-elements do not affect depth. `visibility:hidden` content still does.
Style containment starts at the incoming depth and restores that depth on exit; it does not reset nesting
to zero. `contain:content` includes this behavior. Containment scopes descendants: a pseudo-element's own `content` tokens are outside its own scope.

These behaviors follow [CSS quotation rules](https://www.w3.org/TR/css-content-3/#quotes) and
[style containment](https://www.w3.org/TR/css-contain-2/#containment-style).

## Automatic marks and language

The initial value is `auto`. For a pseudo-element it uses its originating element's inherited `lang`.
Sprig canonicalizes that BCP 47 tag with its pinned IANA registry, looks for an exact CLDR locale, and drops
trailing subtags until it finds a match. Unknown or explicitly empty language uses English. This is a
specified Sprig fallback policy, not full CLDR locale negotiation or likely-subtag maximization.

The pinned CLDR 48.0.0 snapshot supplies 766 locale entries in 26 distinct quotation systems. Each has an
outer and inner pair; deeper levels repeat the inner pair. English and British English in this snapshot
use double outer and single inner curly marks. German uses low opening marks, and Japanese uses corner
brackets. Browser defaults can differ: CSS allows user agents to select language data. Use explicit pairs
when exact typography matters. Automatic quotes do not translate text or choose the app's language.

Data provenance and regeneration are in [the snapshot notes](../scripts/data/QUOTES.md).
The implementation adds no runtime library dependency.

## Current limits

List markers, image content, and discrete animation of `content` or `quotes` are not implemented.
Supported paint properties still animate on generated boxes. The draft `quotes:match-parent` value emits an
unsupported-value diagnostic; use explicit inherited pairs to freeze a quotation system. Native generated
text is not a substitute for meaningful accessibility text; platform screen-reader integration remains open.

See [the example](../examples/quotes.html) for language, custom-pair and containment cases.

[CSS counters](counters.md) can be mixed with quotation tokens and attributes in the same pseudo-content.
