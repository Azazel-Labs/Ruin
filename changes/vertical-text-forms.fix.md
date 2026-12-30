**Vertical text is set as Japanese and Chinese typesetting has it.** In `writing-mode: vertical-rl` and `vertical-lr`, characters take the room down the line that the font gives them, and its own vertical forms: small kana and punctuation sit where they should, and brackets and long vowel marks are the ones drawn for vertical lines. Letters set `text-orientation: upright` no longer overlap, and `text-combine-upright: all` takes one character's room however many digits it combines.

- `ch` and `ic` are measured down the line where a `0` or a `水` stands upright in it, so `5ch` is as long as five upright digits.
- Changing only `writing-mode`, `text-orientation` or `text-combine-upright` lays the text out again.
