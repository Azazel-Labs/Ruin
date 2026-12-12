# Anonymous counter style oracle

Captured with Chrome 158.0.8127.108 on Windows using an isolated headless profile and
`DOMSnapshot.captureSnapshot`. Both `list-style-type:symbols(...)` and `content:counter(n,symbols(...))`
passed `CSS.supports`. Source: [symbols-browser.html](symbols-browser.html).

The [TSV](symbols-browser.tsv) stores 200 strings for 100 list items, covering marker content and ::before
counter content. Each expected string is enclosed in quotes to preserve empty values and trailing spaces;
these fixtures contain no embedded quotes. Zero-length ::before text omitted by the browser snapshot is
recorded as an empty string. Marker suffix spaces remain present even when their glyph advance collapses.
No font geometry is asserted in this fixture.

Cases cover all five systems, the omitted-system default, negative/zero/positive values, signed 32-bit
extremes for bounded systems, Unicode escapes, multi-character and empty symbols. Extremely large symbolic
representations are tested against Sprig's explicit 256-code-point limit separately, since the standard
permits different implementation bounds. Nested counters, variable substitution, generated-list markers,
and live inherited style changes have separate document tests. The tests compare incremental frames and
independently rebuilt serial/worker documents.

Reference: [CSS Counter Styles Level 3](https://www.w3.org/TR/css-counter-styles-3/#symbols-function).
