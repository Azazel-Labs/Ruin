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
