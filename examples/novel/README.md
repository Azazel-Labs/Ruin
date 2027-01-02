# The visual novel's pictures

The art of [`visual-novel.html`](../visual-novel.html), and what each picture has to show. To change one, save the new
one under the same name and the sample shows it, with nothing else to change. They are WebP at quality 90, a seventh of
the size of the PNGs they were made from, as the web playground downloads them.

## What every picture needs

- **Characters:** WebP, 1024 × 1536, transparent background, no shadow on the ground. The figure is centered, cut off by
  the bottom edge at the thighs, with the top of the hair about 5% down from the top.
- **Biscuit:** WebP, 768 × 768, transparent background. He sits on the bottom edge of the picture, feet touching it: in
  the sample that edge is the top of the dialogue box.
- **Places:** WebP, 1920 × 1080, no transparency. The bottom third is behind the dialogue and the characters stand left
  and right, so what matters goes in the middle and the upper half.
- **One character, one look:** the sample swaps one expression for another in place. Keep the head at the same spot and
  size, and the outfit, colors, light and line style the same, in all of a character's pictures. Only the face, the
  tilt of the head and the arms change.
- **Style:** storybook adventure, clean dark outlines, warm lamp light from above, the same for all three characters.

## Wren, the clerk

**Always the same:** a slim person around 30 with light brown skin and dark auburn hair in a high bun with a yellow
pencil stuck through it. Round brass glasses. A fitted teal railway uniform jacket with brass buttons and gold cuffs,
a cream shirt, a red necktie, a brass badge on their left chest and a brown belt. Stands on the left of the screen,
turned slightly to the right.

| File | Shows |
| --- | --- |
| `wren-neutral.webp` | Polite and a little bored, holding a clipboard in front of them with both hands |
| `wren-smile.webp` | A small warm smile, one hand adjusting their glasses |
| `wren-surprised.webp` | Eyes wide, mouth a small o, both hands up at their cheeks |
| `wren-stern.webp` | Arms crossed, one flat look over the glasses, mouth turned down |
| `wren-worried.webp` | Brows up in the middle, a wobbly mouth, hands clasped at the chest, one drop of sweat |
| `wren-delighted.webp` | Eyes closed in a big open grin, both arms thrown up |

## Dame Ottoline, the knight

**Always the same:** a big, broad-shouldered woman around 40 with fair freckled skin, a small scar on her left cheek
and bright orange hair in two thick braids tied with gold, under a thin gold circlet with a red gem. Heavy polished
steel armor with huge round shoulder plates and gauntlets, a golden flame on the breastplate, a brown belt with a gold
buckle and a plum cape. Stands on the right of the screen, turned slightly to the left.

| File | Shows |
| --- | --- |
| `ottoline-proud.webp` | Chin up, confident smile, fists on her hips |
| `ottoline-worried.webp` | Brows up in the middle, looking aside, wringing her gauntlets |
| `ottoline-crying.webp` | Eyes shut, mouth wide in a wail, two cartoon streams of tears, hands clasped |
| `ottoline-shocked.webp` | Eyes wide, mouth a small o, both hands on her head |
| `ottoline-joyful.webp` | Eyes closed, huge grin, both arms up in the air |
| `ottoline-sheepish.webp` | An embarrassed smile with clenched teeth, red cheeks, one hand behind her neck, one drop of sweat |

## Biscuit, the dragon

**Always the same:** a chubby baby dragon the size of a cat, moss green with a cream belly and muzzle, small cream
horns, orange wings, back spikes and tail tip, amber eyes. Sitting, facing us.

| File | Shows |
| --- | --- |
| `biscuit-sleepy.webp` | Half awake, eyes half open, head tipped to one side, a small “zz” beside it |
| `biscuit-happy.webp` | Eyes closed, a big open smile, wings a little up |
| `biscuit-sneeze.webp` | Eyes squeezed shut, mouth open, a burst of flame going to the left, all of it inside the picture |

## Places

| File | Shows |
| --- | --- |
| `place-office.webp` | A railway station's lost property office at night. A tall arched window in the middle with a moon and a passing train, a clock over it at five to midnight, shelves on both sides packed with labeled crates, suitcases, hats, umbrellas and a teddy bear, two hanging lamps with green shades, a wooden counter with a brass bell along the bottom. Nobody in it. |
| `place-platform.webp` | The platform outside at dawn. A pink and orange sky over low hills, a teal train with lit windows coming in from the right, an iron station roof with two posts, a hanging sign that says LOST PROPERTY, a wooden bench on the left. Nobody in it. |

## Adding to the cast's faces

A face is an `<img data-face="...">` of its actor in `visual-novel.html`; the story names it with `face="..."`. A
picture that's new, not replaced, also goes in `PICTURES` in `crates/ruin/src/bin/ruin/sample_files.rs`, for the
playground.
