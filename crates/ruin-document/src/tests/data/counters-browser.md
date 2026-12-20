# Counter oracle

`counters-browser.html` is authored for this test. `counters-browser.tsv` records 51 resolved pseudo-element
texts captured from Chrome 158.0.8127.108 with CDP `DOMSnapshot.captureSnapshot` on 2026-12-12.
The test compares actual generated text rather than `getComputedStyle().content`, which returns counter syntax.
The empty and absent pseudo-elements and hidden subtree are checked separately in the Rust test.

Cases cover nested/sibling scope, parent precedence, descendant value propagation, pseudo-element operations,
empty/absent content, repeated operations, case-sensitive names, implicit zero, mixed quotes/attributes,
visibility/display, style containment and signed 32-bit limits.

Chrome reports `CSS.supports('counter-reset','reversed(n)') == false`. Reversed counter tests therefore use the
[current draft's automatic-start algorithm](https://drafts.csswg.org/css-lists-3/#instantiating-counters),
not an invalid-declaration browser result. Parent-first counter inheritance follows the
[published definition](https://www.w3.org/TR/css-lists-3/#inheriting-counters) and captured Chrome behavior.
The April 2026 editor draft's counter-inheritance steps differ from that published definition.
