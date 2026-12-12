# CSS counters

Counters number generated text without storing the numbers in the document. The Rust and C document APIs
share this implementation. For example:

```html
<style>
main { counter-reset: section }
h2 { counter-increment: section }
h2::before { content: counter(section) ". " }
</style>
<main><h2>Preparation</h2><h2>Installation</h2></main>
```

This displays `1. Preparation` and `2. Installation`. Changes to styles, content, visibility, insertion,
removal and ordering update numbering and layout on the next document update.

## Operations and scope

Each of `counter-reset`, `counter-increment` and `counter-set` accepts `none` or one or more names with
optional integers. Names are case-sensitive CSS custom identifiers; escapes work. CSS-wide values and cascade
layers work normally. These properties are not inherited unless explicitly requested with `inherit`.

On each element, resets run first, then increments, then sets, then content reads. A reset creates a new
instance with a default value of zero. Increment defaults to one; set defaults to zero. Increment and set
create a zero-valued instance when none exists. Repeated increments compound; the last reset or set for a
name wins. Values saturate at signed 32-bit bounds. Literal integer precision is retained, including 16777217
and both bounds; fractional/exponent number tokens are invalid integer syntax. Math expressions such as
`calc(3 / 2)` round to the nearest integer, with ties toward positive infinity.

`counter(name)` displays the innermost instance. `counters(name, ".")` displays all nested instances, joined
by the given string. Both default to decimal and accept a final counter-style argument. Reading an unknown
counter instantiates it at zero. Strings, attributes, counters and quote tokens can share a content list.

Instances nest at descendant resets. A new counter name can carry to later siblings, but an ancestor's
same-named instance takes precedence over a sibling's nested reset. Descendants can update an ancestor's
value without replacing its identity. This follows the [published Lists Level 3 inheritance rules](https://www.w3.org/TR/css-lists-3/#inheriting-counters)
and the captured Chrome oracle. The April 2026 editor draft's inheritance steps differ from that definition.

Generated boxes participate as first/last children. `content:none` or `display:none` does not change counters;
an empty content string still generates a box and can change them. `visibility:hidden` also counts.
`contain:style` scopes descendant increments and sets: the first local mutation creates a local instance,
while a read can still see an outer instance. Containment excludes the scoping element's own operations.
This also applies through `contain:content`.

## Reversed counters

```css
.countdown { counter-reset: reversed(step) }
.countdown > div { counter-increment: step -1 }
.countdown > div::before { content: counter(step) ". " }
```

Three rows display `3`, `2`, `1`. `reversed(step) 20` starts explicitly at 20, so the first decrement displays
19. Ordinary `counter-increment:step` still defaults to positive one; reversal does not change that property's
default. Native list items use separate implicit increments; see [native lists](lists.md) for the local
implementation and its release gate.

For an automatic start, Sprig counts applicable increments in the instance's scope, including pseudo-elements,
and stops at the first set, following the [draft automatic-start algorithm](https://drafts.csswg.org/css-lists-3/#instantiating-counters).
It performs a discovery pass followed by evaluation, without scanning each subtree separately. Insertion,
removal and changed increments recompute the start. Chrome 158 rejects this syntax; reversed tests therefore
check the draft algorithm and live/fresh equality independently of the Chrome oracle.

## Representations and remaining limits

Supported styles are `decimal`, `decimal-leading-zero`, `lower-alpha`/`lower-latin`, `upper-alpha`/`upper-latin`,
`lower-greek`, `lower-roman`, `upper-roman`, `disc`, `circle`, `square` and `none`. Alphabetic styles use positive
values; Roman styles use 1 through 3999. Values outside those ranges fall back to decimal. Representations
omit list-marker prefixes and suffixes; put punctuation in the content string.

The local development checkout also accepts anonymous string counter styles through
[`symbols()`](https://www.w3.org/TR/css-counter-styles-3/#symbols-function):

```css
ol { list-style: symbols(cyclic "*" "**" "***") inside }
h2::before { content: counter(section, symbols(numeric "0" "1")) ": " }
```

All five systems work: `cyclic` repeats the alphabet across all signed values, `fixed` uses one symbol per
value starting at one, `symbolic` repeats each symbol on successive cycles, `alphabetic` uses bijective
numbering, and `numeric` uses positional digits with a minus sign for negatives. Omitting the system selects
`symbolic`. Numeric and alphabetic styles need at least two strings; the others need one. Empty strings,
Unicode, CSS escapes, inheritance and custom-property substitution work. Systems fall back to decimal
outside their supported range. Markers add one U+0020 space, including after fallback; `counter()` and
`counters()` add no prefix or suffix. Representations above 256 Unicode code points fall back to decimal,
including the negative sign in that bound. Empty symbols do not allocate repeated empty copies. The standard
permits this bound (its minimum is 60); browsers can choose a different limit.

The [Chrome oracle](../crates/sprig-document/src/tests/data/symbols-browser.md) checks 200 generated strings.
Live changes match independently rebuilt serial/worker documents; C markup and CPU/GPU rendering use the
same formatter. Native list integration still needs a reproducible Glyphux dependency before release.

Other predefined counter styles, named `@counter-style`, image symbols, counter-property animation and
discrete content animation are not implemented and report diagnostics. Native `list-item` counters,
`::marker`, list-style properties and HTML numbering are implemented locally; see [lists](lists.md).
Generated text does not provide platform screen-reader support, which also remains open.

See [the example](../examples/counters.html) and [browser oracle notes](../crates/sprig-document/src/tests/data/counters-browser.md).
