# Nested generated list marker oracle

Captured with Chrome 158.0.8127.108 on Windows, 12 December 2026, at device scale 1.
The fixture embeds the checked-in Ahem font and waits for document.fonts.ready.
DOMSnapshot supplies generated text and the first layout bounds for each pseudo path.
The TSV files preserve Chrome's output without normalization.

Sprig matches the before/after principal boxes and outside marker bounds. The inside
b::before::marker snapshot is a glyph rectangle in a combined inline paragraph;
the geometry test does not compare it as an independent Sprig box.

The [CSS Lists draft sections 2 and 4.6](https://drafts.csswg.org/css-lists-3/#list-item-counter)
require every display:list-item box to increment list-item in counter tree order,
unless an explicit increment overrides it. The [pseudo-element draft](https://drafts.csswg.org/css-pseudo-4/#marker-pseudo)
places a nested marker as the first child of its generated list item. Sprig follows
these rules. Chrome's implicit generated-item increments and nested counter reads
differ, so the text fixture is evidence of a difference, not a passing comparison.

| Content | Sprig | Chrome |
| --- | --- | --- |
| list::before | before 1 | before 0 |
| list::before::marker | [1] | [0] |
| a::marker | 2. | 2. |
| b::marker | 3. | 3. |
| b::before | inner 6 | inner 3 |
| b::before::marker | F. | C. |
| c::marker | 7. | 4. |
| list::after | after 8 | after 3 |
| list::after::marker | <8> | <3> |

An independent Chrome control replaced list-item references with a custom probe
counter, explicitly incremented it on all list items, and used probe for marker
content. Its principal generated strings are before 1, inner 6, after 8, and authored
markers are 2, 3, 7, confirming ordinary counter propagation. Nested marker reads
still lag their parent's increment: [0], C., <7>. This is not used to alter the
standard counter evaluator.
