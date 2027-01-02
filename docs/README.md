# Ruin's docs

New to Ruin? [Getting started](start.md) takes you from an empty folder to a window with working UI in a few minutes.
[The examples](https://azazel-labs.github.io/Ruin/playground/) run in your browser, with their code beside them.

## The main ones

- [Getting started](start.md): your first window, and which way of writing UI to pick.
- [Using Ruin](guide.md): the whole guide. It's long, so search it for what you need.
- [The API docs](https://docs.rs/ruin): every Rust type and method, with examples.
- [What Ruin supports](guide.md#what-it-supports) of HTML and CSS.

## Pages of HTML and CSS

- [Values in markup](binding.md): `{{gold}}`, lists, conditions, and buttons that call your code.
- [Pages in RNX (Rune + HTML)](rnx.md), which mixes HTML and Rune as TSX does HTML and TypeScript: components with state, and edits that show as you save.
- [Registered classes](classes.md), and [functions, conditions and scopes](css-functions-and-scope.md): styles that stay
  tidy as a project grows.
- [Tables](tables.md), [lists](lists.md), [CSS counters](counters.md), [the counter styles built in](predefined-counters.md)
  and [quotation marks](quotes.md).
- [Anchor positioning](anchor.md): tooltips and menus that stay beside what they belong to.
- [Appearing, moving and changing pages](view-transitions.md), and [knowing when a transition ends](transition-events.md).
- [Text decoration thickness](text-decorations.md).

## Tools and editors in Rust

- [Immediate mode](guide.md#immediate-mode), as in Dear ImGui.
- [Property grids](properties.md), from a struct if you like.
- [Numeric spin boxes](spin.md) and [menus by keyboard and gamepad](menus.md).

## Games

- [Input](input.md): mouse, touch, keys and gamepads, and knowing which of them the UI took.
- [Touch game controls](touch-controls.md): sticks and buttons for a phone.
- [Pages in a 3D world](world.md), and [3D scenes in a page](scene3d.md).
- [Localization](localization.md).
- [A page shown somewhere else](cast.md): in OBS, a browser or a Twitch extension.

## In an engine

- [Ruin in a foreign engine](engines.md): the loop, the drawing, and what to do with each frame.
- [Worker pools](jobs.md): Ruin's work on your engine's threads.
- [Frames in C](frames.md), and [3D views on your own GPU code](render3d.md).
- [Consoles](consoles.md): what a licensed studio needs to do. No console has been tested yet.

## Other languages

- [C and C++](guide.md#embedding-from-c), [C#](csharp.md), [Lua](lua.md), [Swift](swift.md) and [Python](python.md).
- [Any other language](other-languages.md), from a description of the C API in JSON.
- [A library with only what your app needs](wrappers.md).
- [A way of your own to write Ruin](front-ends.md): a language or a builder beside the ones it comes with.

## Finding what's wrong, or slow

- [The inspector](inspector.md): a running page's elements, boxes, styles and events.
- [The perf overlay](perf-overlay.md): frame times over your app.
- [Profiling](profiling.md): where a frame's time goes.

## How Ruin is made

- [A map of the code](code-map.md): where things are, and what the words in it mean.
- [Design](design.md): how it works inside, and why.
- [How a hovered button is drawn](https://azazel-labs.github.io/Ruin/docs/hover/), step by step from the mouse to the screen.
- [What's left of CSS](css-backlog.md), and [of tables](tables-plan.md).
- [Contributing](../CONTRIBUTING.md), and [the careful review](careful-review.md) before a release.
- [Changelog](../CHANGELOG.md), and [the one up to 0.199](changelog-0.1-0.199.md).
