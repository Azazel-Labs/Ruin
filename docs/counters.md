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

Instances nest at descendant resets. An element has its preceding sibling's counters, or its parent's when it's the
first child: after `<li style="counter-reset: n 98">` the items that follow go on from 98, in a nested instance when the
parent has `n` too. Descendants can update an ancestor's value without replacing its identity. This follows CSS 2's tests
and the [newest draft of Lists Level 3](https://drafts.csswg.org/css-lists-3/#inheriting-counters). The
[published one](https://www.w3.org/TR/css-lists-3/#inheriting-counters) and Chrome 158 go back to the parent's instance.
So does Ruin for `list-item`, the counter of lists: HTML numbers each list by its own items, also after a list directly
inside it. One web-platform-test, `css/css-lists/counter-list-item-2.html`, follows the draft there and wants the item after
such a list to go on from it, so it doesn't pass.

So a reset that is only for what's inside an element shouldn't have a sibling that counts with the same name. Give each
level a name of its own, or put what belongs together in an element, where the reset ends:

```html
<style>
main, .sub { counter-reset: s }
h2, h3 { counter-increment: s }
h2::before, h3::before { content: counters(s, ".") " " }
</style>
<main>
  <section><h2>Tools</h2><div class="sub"><h3>Saw</h3><h3>Drill</h3></div></section>
  <section><h2>Parts</h2><div class="sub"><h3>Legs</h3></div></section>
</main>
```

This displays 1, 1.1, 1.2, 2 and 2.1. Without the `section`s, "Parts" is 1.3: it goes on from the `div` before it.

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
default. List items use separate implicit increments; see [lists](lists.md).

For an automatic start, Ruin counts applicable increments in the instance's scope, including pseudo-elements,
and stops at the first set, following the [draft automatic-start algorithm](https://drafts.csswg.org/css-lists-3/#instantiating-counters).
It performs a discovery pass followed by evaluation, without scanning each subtree separately. Insertion,
removal and changed increments recompute the start. Chrome 158 rejects this syntax; reversed tests therefore
check the draft algorithm and live/fresh equality independently of the Chrome oracle.

## Representations and remaining limits

Ruin supports the 55 predefined names in the published Counter Styles Level 3 specification,
including Arabic/Indic digits, Armenian, Georgian, Hebrew, Japanese, Korean, Chinese and Ethiopic numbering.
Another 134 ready-made styles work the same way, including through author overrides and `extends`.
See [predefined counter styles](predefined-counters.md) for the complete names, ranges and browser differences.
`none` suppresses a representation. Representations omit marker prefixes/suffixes; put punctuation in the
content string. Decimal-leading-zero counts the minus sign toward its two-character width: -5 stays -5,
while 5 becomes 05.

Ruin also accepts anonymous string counter styles through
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

The [Chrome oracle](../crates/ruin/src/document/tests/data/symbols-browser.md) checks 200 generated strings.

Named `@counter-style` rules work too. Rules can define `cyclic`, `numeric`,
`alphabetic`, `symbolic`, `fixed <integer>?`, `additive`, or `extends <name>` systems:

```css
@counter-style tally {
  system: additive;
  additive-symbols: 10 X, 5 V, 1 I;
  prefix: "[";
  suffix: "] ";
  fallback: decimal;
}
ol { list-style: tally inside }
h2::before { content: counter(section, tally) ": " }
```

Supported descriptors are `system`, `symbols`, `additive-symbols`, `negative`, `prefix`, `suffix`, `range`
and `fallback`. Symbols can be strings or custom identifiers. Additive weights must descend strictly;
the standard's greedy algorithm falls back when it cannot represent a value. Fixed systems can start at
negative or zero values. Explicit ranges can allow negative alphabetic/symbolic/additive values, which
use the configured negative sign. Ranges form a union, normalized once for binary-search lookup.

Custom names preserve case and escapes; predefined names normalize to lowercase. Missing names use decimal
while retaining their name in the computed style. Authors may redefine the supported predefined styles,
except the protected decimal and bullet names. Aliases such as `lower-alpha` and `lower-latin` can be
redefined separately. Predefined aliases and fallback references participate in the same definition
graph; replacing a referenced style updates its dependents. Chrome keeps some built-in references pinned
to their original definitions; the [override capture](../crates/ruin/src/document/tests/data/predefined-override-browser.tsv) records that difference. Unregistered names use the standard decimal fallback. The newer short CJK names remain unsupported.

Definitions follow origin, layer and source order, including active media/supports groups and style/link
media conditions. A winning rule replaces the entire earlier rule. Invalid descriptors preserve the last
valid value; rules with too few symbols or symbols on `extends` do not define a style. `!important` is not
valid in descriptors. Rule replacements and media changes rebuild the immutable registry and update live
markers, generated text and inherited styles. `extends` resolves once per registry build without recursion;
cycles extend decimal independently. Fallback walks also avoid recursion and use decimal when a cycle
cannot represent the value. Their bounds are computed per reachable component, so unrelated styles do not
increase the cost of a failed lookup. Marker punctuation remains that of the originally requested style.

[Browser captures](../crates/ruin/src/document/tests/data/named-counters-browser.md) cover 590 strings:
586 match Chrome 158, and four record its different handling of extreme empty-symbol repetitions. Ruin
emits empty output in constant work; Chrome uses decimal at those extreme values even though the output
would fit Ruin's code-point bound. Live origin/layer/media and rule changes match fresh documents.

`pad` counts characters as people do (an emoji, or a letter with its accents, is one), a negative number's signs too. A
number it would make longer than 256 code points is written as the fallback writes it.

The descriptor `speak-as` and image symbols aren't supported, and say so in a diagnostic. Counter
properties and `content` don't animate. For `list-item` counters, `::marker`, the list-style properties and HTML
numbering see [lists](lists.md). Screen readers don't get generated text.

See [the example](../examples/counters.html) and [browser oracle notes](../crates/ruin/src/document/tests/data/counters-browser.md).
