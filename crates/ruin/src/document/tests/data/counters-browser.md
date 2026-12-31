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
not an invalid-declaration browser result.

Four strings are not what Ruin shows, and the test says which: those of the two elements after a sibling that resets a
counter their parent has too. Chrome goes back to the parent's, as the
[published definition](https://www.w3.org/TR/css-lists-3/#inheriting-counters) says. Ruin goes on from the sibling's, as
web-platform-tests (`css/CSS2/generated-content/content-counter-006.xht` and others) and the
[newest draft](https://drafts.csswg.org/css-lists-3/#inheriting-counters) have it.
