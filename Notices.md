# Notices

Ruin's own code is under the license in [LICENSE](LICENSE). This file lists the material in this repository that
comes from elsewhere, under its own terms.

## Lottie Animation Format 1.0.1

- **What:** [conform/lottie/spec/lottie-1.0.1.schema.json](conform/lottie/spec/lottie-1.0.1.schema.json), the JSON
  schema of the Lottie Animation Format specification, version 1.0.1, copied unchanged.
- **By:** the Lottie Animation Community, a working group of the Linux Foundation's Joint Development Foundation.
- **Source:** <https://lottie.github.io/lottie-spec/1.0.1/lottie.schema.json>, from
  <https://github.com/lottie/lottie-spec> at tag 1.0.1.
- **License:** [Community Specification License 1.0](https://github.com/CommunitySpecification/1.0). Ruin
  implements the specification in its Lottie parser (`crates/ruin-paint/src/paint/lottie/spec.rs`) and accepts the
  license's terms, its patent terms included, for that implementation.
- **Use:** a test walks the schema and checks every object type and property it defines against what the parser
  reads. Details are in [conform/lottie/spec/NOTICE](conform/lottie/spec/NOTICE).

## Pictures of gamepads' buttons

- **What:** the pictures `<img src="pad:south">` shows (`crates/ruin/src/document/pads/draw.rs`).
- **By:** drawn for Ruin, in code, and under its license. They copy no console maker's files and have no maker's logo.
- **Names:** Xbox, PlayStation, Nintendo Switch and Steam Deck are trademarks of Microsoft, Sony Interactive
  Entertainment, Nintendo and Valve. Ruin uses the names, and draws the letters and shapes printed on each controller's
  buttons, to say which button is meant; none of them made or endorses it.
- **On a console:** its maker's certification rules decide what button pictures a game may show there. Load the maker's own
  under the same addresses to use them ([docs/input.md](docs/input.md#pictures-of-the-buttons)).

## Kenney Blocks and Kenney Space

- **What:** [examples/fonts/kenney-blocks.woff2](examples/fonts/kenney-blocks.woff2) and
  [examples/fonts/kenney-space.ttf](examples/fonts/kenney-space.ttf), two fonts copied unchanged.
- **By:** [Kenney](https://www.kenney.nl).
- **License:** [Creative Commons Zero 1.0](http://creativecommons.org/publicdomain/zero/1.0/).
- **Use:** the text showcase sample (`examples/text-showcase.html`); the playground has them built in.

## Everything else

| What | Where | License |
|---|---|---|
| Inter | `crates/ruin/fonts/Inter*`, `press/inter.woff` | [SIL Open Font License](crates/ruin/fonts/Inter-OFL.txt) |
| STIX Two Math | `crates/ruin/fonts/STIXTwoMath.woff2` | [SIL Open Font License](crates/ruin/fonts/STIXTwoMath-OFL.txt) |
| Noto Sans Arabic and Hebrew | `crates/ruin/fonts/NotoSans*.ttf` | [SIL Open Font License](crates/ruin/fonts/Noto-OFL.txt) |
| Noto Color Emoji | `crates/ruin-emoji/Noto-COLRv1.ttf` | [SIL Open Font License](crates/ruin-emoji/OFL.txt) |
| Three of its emoji | `examples/film/emoji.ttf` | [SIL Open Font License](examples/film/emoji-LICENSE.txt) |
| Ahem, a test font | `conform/fonts/Ahem.ttf` | [Public domain](conform/fonts/COPYING) |
| Taffy's box layout, which Ruin's began as | `crates/ruin-layout/src/flow` | [MIT](crates/ruin-layout/src/flow/LICENSE) |
| The code editor's commands, which do what VS Code's do | `crates/ruin/src/code/editor` | [MIT](crates/ruin/src/code/editor/LICENSE) |
| Taffy's layout test pages | `conform/taffy` | [MIT](conform/taffy/LICENSE) |
| Unicode CLDR's quotation marks | `scripts/data`, `crates/ruin-css/src/style/quotes` | [Unicode License V3](crates/ruin-css/src/style/quotes/UNICODE-LICENSE.txt) |
| W3C's predefined counter styles | `crates/ruin-css/src/style/counters/named/predefined` | [W3C](crates/ruin-css/src/style/counters/named/predefined/LICENSE-counter-styles) |
| W3C Webref's list of CSS features | `conform/compatibility/catalog.json` | [MIT](conform/compatibility/LICENSE.webref) |
| web-features' browser data | `conform/compatibility/baseline.json` | [Apache 2.0](conform/compatibility/LICENSE.web-features) |
| Kenney's alien, cake and tile models | `examples/bevy/assets/models/AlienCake` | [Creative Commons Zero 1.0](http://creativecommons.org/publicdomain/zero/1.0/) |
| Epic Games' Manny and rifle, in pictures | `examples/film/world-*.webp` | [Unreal Engine EULA](https://www.unrealengine.com/eula) |
