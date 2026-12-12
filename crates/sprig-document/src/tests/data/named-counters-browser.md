# Named counter styles browser oracle

Captured in an isolated headless Chrome 158.0.8127.108 profile on Windows using
`DOMSnapshot.captureSnapshot`. [HTML](named-counters-browser.html) contains 295 list items;
[TSV](named-counters-browser.tsv) records their 590 marker and ::before strings. Expected strings are
quoted to preserve empty values and trailing spaces; this fixture contains no embedded quotes.
No glyph geometry is asserted.

Covers all seven systems, signed fixed starts, additive zero and non-representable values, explicit range
unions, signs, prefixes/suffixes, extended built-ins, extends/fallback cycles, missing names, case distinctions,
alias redefinitions, empty/multi-character symbols, Unicode escapes and signed integer limits.
Negative decimal-leading-zero and inherited forms check that the negative sign counts toward the two-cluster
width: -5 stays -5, parentheses produce (5), and an empty negative sign produces 05.

586 strings match exactly. For s21-11 and s21-12 (empty symbolic symbols at i32::MIN/MAX), Chrome falls back
to decimal. Sprig instead emits '-' and '' (plus '. ' in markers), without looping over empty copies. These
four differences are asserted separately in the test; the TSV retains the actual browser result. The
[standard](https://www.w3.org/TR/css-counter-styles-3/#counter-style) permits a fallback bound on emitted
Unicode code points, which Sprig sets at 256. Empty repeated symbols do not exceed that bound.

Separate tests cover descriptor recovery, protected names, a 4096-style extends/fallback chain, unchanged
content sharing, normalized range boundaries, live replacements, generated list markers, inheritance,
serial/worker equality, origin/layer order and media/supports conditions. CPU/GPU and C markup mutations
use the same implementation. Padding, speech and image descriptors are outside the implemented subset.
