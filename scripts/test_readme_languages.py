"""Checks how README.md is cut into pieces and put together again: python -m unittest discover -s scripts

It works on a README of its own, so that nobody's change to the real one, or to a translation, fails here."""
import unittest

import readme_languages as r

README = """<h3 align="center">
  UI for games.<br>
  Fast.
</h3>

<p align="center">
  <a href="https://example.com/play/"><b>Try it</b></a> ·
  <a href="docs/guide.md">Guide</a>
</p>

**Ruin** draws `a|b`, on
[one GPU](docs/gpu.md) or [none](docs/cpu.md).

## Where it runs

| | | |
| --- | --- | ---: |
| **Windows** | [Yes](docs/windows.md) | 1.5 µs |

- One [thing](LICENSE),
  on two lines.
- Another.

<table>
  <tr>
    <td><img src="docs/a.webp" alt="A menu"><br>
      <sub><b>A menu</b>, with `:has()` (<a href="https://example.com/play/#menu">▶ live</a>, <a href="examples/menu.html"><code>menu.html</code></a>).</sub></td>
    <td nowrap>Your own engine<br>
<a href="https://example.com/rate"><picture><source srcset="https://example.com/dark.svg"><img alt="Rating" src="https://example.com/light.svg"></picture></a></td>
  </tr>
</table>

```sh
cargo run # not translated
```
"""
OTHER = "0" * 40, "2026-01-02"


def pieces(text):
    return [p for p in r.english(text) if isinstance(p, r.Piece)]


class Languages(unittest.TestCase):
    def words(self):
        """A translation that's each piece in capitals, but for its code and links."""
        import re
        return {p.text: re.sub(r"`[^`]*`|\{\d+\}|[^`{]+", lambda m: m[0] if m[0][0] in "`{" else m[0].upper(), p.text)
                for p in pieces(README)}

    def test_pieces(self):
        texts = [p.text for p in pieces(README)]
        self.assertIn("**Ruin** draws `a|b`, on [one GPU](1) or [none](2).", texts)
        self.assertIn("One [thing](1), on two lines.", texts)
        self.assertIn("**A menu**, with `:has()` ({2}, {1}).", texts)
        self.assertIn("A menu", texts)
        self.assertIn("Your own engine", texts)
        self.assertFalse([t for t in texts if "Windows" in t or "example.com" in t or "{3}" in t or "µs" in t or "cargo" in t], "these stay as they are")

    def test_a_page_reads_back(self):
        words = self.words()
        for code in "de", "ar":
            page = r.page(code, r.english(README), words, *OTHER)
            self.assertEqual(r.translations(page, README), words, code)

    def test_a_page_keeps_what_isnt_words(self):
        page = r.page("de", r.english(README), self.words(), *OTHER)
        for kept in ("| --- | --- | ---: |", "cargo run # not translated", "../../docs/a.webp", "](../../LICENSE)",
                     '<a id="where-it-runs"></a>\n\n## WHERE IT RUNS', "https://example.com/play/#menu\">▶ live</a>"):
            self.assertIn(kept, page)

    def test_code_reads_from_the_left_in_arabic(self):
        page = r.page("ar", r.english(README), self.words(), *OTHER)
        self.assertIn('DRAWS <span dir="ltr">`a|b`</span>, ON', page)
        self.assertIn('WITH <span dir="ltr"><code>:has()</code></span> (', page)
        self.assertIn('<div dir="ltr">\n\n```sh\ncargo run', page)

    def test_only_new_english_is_asked_for(self):
        page = r.page("de", r.english(README), self.words(), *OTHER)
        new = r.names("docs/i18n/", "en") + README.replace("Another.", "Another one.").replace("## Where", "New here.\n\n## Where")
        left = [p.text for _, p in r.missing(r.english(new), r.translations(page, README))]
        self.assertEqual(left, ["New here.", "Another one."])

    def test_the_order_of_links_may_change(self):
        piece = next(p for p in pieces(README) if "GPU" in p.text)
        turned = "[Keine](2) oder [eine GPU](1): **Ruin** zeichnet `a|b`."
        self.assertIsNone(r.wrong(piece, turned))
        page = r.page("de", r.english(README), {**self.words(), piece.text: turned}, *OTHER)
        self.assertIn("[Keine](../../docs/cpu.md) oder [eine GPU](../../docs/gpu.md)", page)
        self.assertEqual(r.translations(page, README)[piece.text], turned)

    def test_what_a_translation_may_not_lose(self):
        piece = next(p for p in pieces(README) if "GPU" in p.text)
        for text in ("**Ruin** zeichnet `a|b` auf [GPU](1).", "**Ruin** zeichnet auf [GPU](1) oder [ohne](2).",
                     "Ruin zeichnet `a|b` auf [GPU](1) oder [ohne](2)."):
            self.assertTrue(r.wrong(piece, text), text)


if __name__ == "__main__":
    unittest.main()
