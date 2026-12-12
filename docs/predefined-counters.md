# Predefined counter styles

The local development checkout implements the 55 predefined names in the
[published CSS Counter Styles Level 3 specification](https://www.w3.org/TR/2021/CR-css-counter-styles-3-20210727/#predefined-counters).
They work in `list-style-type`, `list-style`, `counter()` and `counters()`, including through the C markup API.
This work has the same unpublished Glyphux dependency gate as [native lists](lists.md).

```css
ol { list-style: arabic-indic inside }
@counter-style sections { system: extends hebrew; prefix: "["; suffix: "] " }
h2::before { content: counter(section, sections) ": " }
```

Counter strings use the requested script independently of the application's translation system. The host
still chooses the locale, selects a style, supplies translations and makes suitable fonts available.
These styles do not perform locale negotiation or format general decimal quantities, dates or currencies.

## Names and domains

| Names | Supported values and behavior |
|---|---|
| `decimal`, `decimal-leading-zero` | All signed 32-bit values; leading-zero has a two-cluster minimum width, including a negative sign. |
| `arabic-indic`, `bengali`, `cambodian`, `khmer`, `devanagari`, `gujarati`, `gurmukhi`, `kannada`, `lao`, `malayalam`, `mongolian`, `myanmar`, `oriya`, `persian`, `tamil`, `telugu`, `thai`, `tibetan` | Decimal place values in the specified script, with all signed 32-bit values. |
| `armenian`, `upper-armenian`, `lower-armenian` | Additive numbering, 1–9,999. |
| `georgian` | Additive numbering, 1–19,999. |
| `hebrew` | Additive numbering, 1–10,999, including the special forms for 15 and 16. |
| `lower-roman`, `upper-roman` | Additive numbering, 1–3,999. |
| `lower-alpha`, `lower-latin`, `upper-alpha`, `upper-latin`, `lower-greek`, `hiragana`, `hiragana-iroha`, `katakana`, `katakana-iroha` | Bijective alphabets for positive values; kana uses `、` as its marker suffix. |
| `cjk-decimal` | Nonnegative decimal place values using `〇一二三四五六七八九`; suffix `、`. |
| `cjk-earthly-branch`, `cjk-heavenly-stem` | Fixed sequences of 12 and 10 symbols; fallback `cjk-decimal`, suffix `、`. |
| `japanese-informal`, `japanese-formal` | Longhand numbering from −9,999 to 9,999; Japanese negative sign, suffix `、`, fallback `cjk-decimal`. |
| `korean-hangul-formal`, `korean-hanja-informal`, `korean-hanja-formal` | Longhand numbering from −9,999 to 9,999; Korean negative sign, suffix comma-space, fallback `cjk-decimal`. |
| `simp-chinese-informal`, `simp-chinese-formal`, `trad-chinese-informal`, `trad-chinese-formal`, `cjk-ideographic` | Longhand numbering from −9,999 to 9,999, including zero suppression and informal tens; localized negative sign, suffix `、`, fallback `cjk-decimal`. |
| `ethiopic-numeric` | Positive signed 32-bit values, paired digits and hundred/ten-thousand separators; suffix `/ `. |
| `disc`, `circle`, `square`, `disclosure-open`, `disclosure-closed` | Cyclic symbols across all values, with a space suffix. Closed disclosure points right in LTR and left in RTL; open disclosure points down. Vertical writing modes remain unsupported. |

Out-of-range values use decimal unless another fallback is listed. Negative `cjk-decimal` itself falls back
to decimal. Prefix/suffix belong to the requested marker style even after fallback; counter functions omit
them. General custom-style output remains bounded to 256 Unicode code points. See [counters](counters.md).

The fixed CJK fallbacks include the correction in the
[2 November 2026 draft](https://drafts.csswg.org/css-counter-styles-3/#simple-fixed).
Korean fallbacks follow the published normative prose and the corrected draft stylesheet.
The draft's newer short CJK names, N’Ko ordinal style, extended longhand algorithm and required ready-made
style collection are not implemented here. Accepting an unknown custom identifier still uses decimal;
it does not imply a predefined implementation of that name.

## Shared definitions and live changes

Predefined numeric, alphabetic, fixed and additive styles use the same algorithms as authored rules.
Chinese zero suppression and Ethiopic grouping have bounded dedicated algorithms. Definitions are static
data, initialized once without parsing CSS at runtime. Ordinary documents share the registry and resolved
handles. Documents with custom rules build a registry containing the winning rules and predefined defaults.
There is no new runtime dependency.

Authors can replace overridable predefined names. Standard `extends` aliases and fallback names participate
in the same dependency graph, so changing `lower-alpha` updates the default `lower-latin`, and changing
`cjk-decimal` updates a fixed CJK style's fallback. A separately defined alias remains independently
overridable. Protected decimal/bullet names cannot be replaced. Rule removal restores the default.
RTL selection is resolved from the styled element, including inherited and custom disclosure styles.

## Validation and browser differences

The [Chrome fixture](../crates/sprig-document/src/tests/data/predefined-counters-browser.html) captures
5,066 marker/content strings from Chrome 158.0.8127.108: 55 styles, 42 signed/boundary values each, four
values through `extends` for each style, and six directional disclosure markers. Of those, 4,744 match
exactly; [322 explicit expectations](../crates/sprig-document/src/tests/data/predefined-counters-differences.tsv)
record these differences without replacing the [raw browser strings](../crates/sprig-document/src/tests/data/predefined-counters-browser.tsv):

- Chrome supports Armenian beyond 9,999 and Hebrew zero and values above 10,999.
- Chrome extends Korean and Chinese longhand forms beyond the required signed 9,999 range. Sprig uses the
  specified fallback outside that range. This does not affect Japanese strings in this capture.
- Chrome returns U+25A0 BLACK SQUARE; Sprig uses the normative U+25AA BLACK SMALL SQUARE string.
- Chrome's DOM snapshot reports a right-pointing disclosure character for RTL markers. Sprig selects the
  left-pointing character. A string capture does not establish Chrome's final painted orientation.

A [second capture](../crates/sprig-document/src/tests/data/predefined-override-browser.html) records five
overridden alias/fallback cases. Chrome keeps those built-in references pinned to its original definitions;
Sprig follows the normative UA definition graph, so the dependent output changes. The test asserts the
standard result and retains the differing Chrome strings.

Live style/direction changes match separately built serial and worker documents. C markup mutations and
CPU/GPU parity cover script changes and directional markers. Browser fixtures assert generated strings,
not font availability or glyph geometry. The data's [W3C license](../crates/sprig-style/src/counters/named/predefined/LICENSE-counter-styles)
and source URLs are retained with the implementation.
