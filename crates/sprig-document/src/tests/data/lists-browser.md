# Native list browser oracle

Captured from Chrome 158.0.8127.108 on 2026-12-12, with the repository's Ahem font loaded and document.fonts.ready resolved. The HTML is authored for this test. DOMSnapshot supplies actual generated marker text; getBoundingClientRect supplies principal element boxes. The capture helper and raw snapshot are in the local sprig-c-api-review artifacts.

Covers outside and inside numeric markers, wrapping, an empty item, padding, block children, a custom ::marker, a larger marker font, start/value/reversed attributes, nested alphabetic lists and RTL placement. The larger inside marker currently exposes a mixed-font line-height mismatch: Chrome makes that line 33px, while Sprig makes it 30px. The test intentionally retains the failing browser expectation until the underlying text metrics are fixed.
