<img alt="A poster drawn by Ruin: the word Ruin in heavy black type on cream under 'Leave a mark', the line 'UI for games, apps and gadgets. GPU, CPU, tinyU. Redrawn only where it changed. Write it your way:' over three tiles, HTML and CSS, immediate mode like ImGui, and declarative like Slate; on the right, on big tomato, cobalt, mustard and mint shapes, a pile of every kind of UI: a player's health bars, an inventory grid, a minimap, tabs, a chat bubble, a download ring, a frame-time stat, sliders and switches, a search field, a pause menu, a dropdown, a play button, a tooltip and an achievement toast, with a frosted glass PAUSED panel blurring what's under it and charts out of focus at the bottom of the pile" src="docs/readme/hero.png" width="100%">

<p align="center">
  <!-- Try it, and the proof -->
  <a href="https://azazel-labs.github.io/Ruin/playground/"><img alt="Try it in your browser" src="https://img.shields.io/badge/try_it-in_your_browser-ff8a3d?logo=webassembly&logoColor=white"></a>
  <a href="https://azazel-labs.github.io/Ruin/conform/#standards"><img alt="Web standards tests that Ruin passes" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fazazel-labs.github.io%2FRuin%2Fconform%2Fbadge.json"></a>
  <a href="https://azazel-labs.github.io/Ruin/history/"><img alt="Performance history" src="https://img.shields.io/badge/perf-measured_every_release-8a63d2"></a>
  <br>
  <!-- What it works with -->
  <a href="https://www.rust-lang.org"><img alt="Rust 1.93 or later" src="https://img.shields.io/badge/rust-1.93%2B-dea584?logo=rust&logoColor=white"></a>
  <a href="crates/ruin-capi/include/ruin.h"><img alt="C API" src="https://img.shields.io/badge/C%2FC%2B%2B-ruin.h-00599c"></a>
  <a href="https://azazel-labs.github.io/Ruin/playground/"><img alt="WebGPU and WebAssembly" src="https://img.shields.io/badge/web-WebGPU_%2B_wasm-005a9c?logo=webgpu&logoColor=white"></a>
  <br>
  <!-- The engines it draws in -->
  <a href="examples/unreal/README.md"><img alt="Unreal Engine" src="https://img.shields.io/badge/Unreal_Engine-5-0e1128?logo=unrealengine&logoColor=white"></a>
  <a href="examples/unity/README.md"><img alt="Unity 6" src="https://img.shields.io/badge/Unity-6-222c37?logo=unity&logoColor=white"></a>
  <a href="examples/godot/README.md"><img alt="Godot 4" src="https://img.shields.io/badge/Godot-4-478cbf?logo=godotengine&logoColor=white"></a>
  <a href="examples/bevy/README.md"><img alt="Bevy 0.20" src="https://img.shields.io/badge/Bevy-0.20-232326?logo=bevy&logoColor=white"></a>
  <a href="examples/macroquad/README.md"><img alt="macroquad 0.4" src="https://img.shields.io/badge/macroquad-0.4-3f5fbf"></a>
  <a href="examples/lumina/README.md"><img alt="Lumina 0.1" src="https://img.shields.io/badge/Lumina-0.1-1f2129?logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjkxIDkxIDMzMCAzMzAiPjxwYXRoIGZpbGw9IiNmZmYiIGQ9Ik0yNTEgOTRDMjQ5IDEyNSAyMTkgMTM1IDIxNyAxNjJDMjI2IDIxNSAyMjYgMjcwIDIxNyAzMjNDMjUwIDM0MyAzMTAgMzQyIDM1MiAzMzNDMzcyIDMyNSAzODcgMzA4IDM5MyAyODhDMzkwIDM1MCAzNTUgNDAwIDI5NyA0MTlDMzEyIDQxMSAzMjMgMzk3IDMyMiAzODRDMjkwIDM2NyAxODAgMzc1IDEzMCA0MTBDMTY1IDM1MCAxNzggMjYwIDE2NSAxNzhDMTYwIDE2MyAxMzAgMTcwIDExOSAxOTJDMTI1IDE2OCAxNDAgMTUyIDE2MCAxNDdDMTk1IDEzOCAyMjUgMTI1IDI1MSA5NHoiLz48L3N2Zz4%3D"></a>
  <br>
  <!-- The project -->
  <a href="https://github.com/Azazel-Labs/Ruin/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Azazel-Labs/Ruin?label=release&color=2ea44f"></a>
  <a href="https://github.com/Azazel-Labs/Ruin/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Azazel-Labs/Ruin/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="LICENSE"><img alt="License: MIT-0" src="https://img.shields.io/badge/license-MIT--0-blue"></a>
  <a href="https://discord.gg/utUp8xXV9e"><img alt="Chat on Discord" src="https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white"></a>
</p>

<h3 align="center">UI for games, apps and gadgets. GPU, CPU, tinyU. Redrawn only where it changed.  Write like the web or imgui or Slate(ish), does not need to run on the game/main thread, drawn on the GPU, or the CPU if that's all you've got - fast as hell.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Try it in your browser</b></a> ·
  <a href="#how-it-works-by-a-button">How it works, the film</a> ·
  <a href="#see-it-in-action">See it in action</a> ·
  <a href="#write-it-your-way">Write it your way</a> ·
  <a href="#put-it-in-your-engine">Put it in your engine</a> ·
  <a href="#ui-for-everybody">UI for everybody</a> ·
  <a href="#tried-by-humans">Tried by humans</a> ·
  <a href="#fast-and-measured">Fast</a> ·
  <a href="#web-standards">Web standards</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Press kit</a>
</p>

<!-- languages -->
<p align="center">
  <b>English</b> ·
  <a href="docs/i18n/README.zh-Hans.md">简体中文</a> ·
  <a href="docs/i18n/README.zh-Hant.md">繁體中文</a> ·
  <a href="docs/i18n/README.ja.md">日本語</a> ·
  <a href="docs/i18n/README.ko.md">한국어</a> ·
  <a href="docs/i18n/README.es.md">Español</a> ·
  <a href="docs/i18n/README.pt-BR.md">Português (Brasil)</a> ·
  <a href="docs/i18n/README.fr.md">Français</a> ·
  <a href="docs/i18n/README.de.md">Deutsch</a> ·
  <a href="docs/i18n/README.it.md">Italiano</a> ·
  <a href="docs/i18n/README.pl.md">Polski</a> ·
  <a href="docs/i18n/README.ru.md">Русский</a> ·
  <a href="docs/i18n/README.tr.md">Türkçe</a> ·
  <a href="docs/i18n/README.ar.md">العربية</a> ·
  <a href="docs/i18n/README.hi.md">हिन्दी</a> ·
  <a href="docs/i18n/README.bn.md">বাংলা</a> ·
  <a href="docs/i18n/README.ta.md">தமிழ்</a> ·
  <a href="docs/i18n/README.ur.md">اردو</a> ·
  <a href="docs/i18n/README.id.md">Bahasa Indonesia</a> ·
  <a href="docs/i18n/README.vi.md">Tiếng Việt</a> ·
  <a href="docs/i18n/README.af.md">Afrikaans</a> ·
  <a href="docs/i18n/README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

**Ruin** is a UI system for games and apps. You write HTML and CSS, or Rust in immediate mode, or retained
widgets, or all three on one page. Ruin lays the page out by the rules of CSS, draws it on the GPU, and after
that does only the work a change needs: a hover repaints one button, a counter reshapes one line of text, and an
idle frame costs a fraction of a microsecond.

It also tells you exactly what it can't do. Every property it ignores and every value it can't read is a
diagnostic with a line, a column and a fix, so you (or [your coding agent](llms.txt)) learn what works by being told
instead of guessing.

## Who and Why???

Hi - I'm [Nick](https://www.nickdarnell.com/), Human  - and I would like to *Ruin* your UI.  I've been in the game industry for around 20 years writing software (with hands).  Most of that time has been spent writing lots and lots of UI.  I spent at least a decade of that time at Epic Games, a chunk of that time was spent working on Slate and creating UMG.  Look, if you've ever made a complex project like a game you end up with at least 2+ UI systems.  Unreal has Slate + SlateIM + UMG, Canvas UI, Motion Graphics, and a WebView.  That's a lot of different UI systems.  Most games end up with whatever they use for their game UI and dear imgui for debugging stuff or their editor UI.  The story for Apps is similar but different; make it run everywhere, make it feel native.

For this project I built several prototypes, and some smaller bits like [Glyphux](https://github.com/Azazel-Labs/Glyphux) I kept, but eventually I decided I should use html/css as the basis for styling.  It's extensible and let's face it, more human effort and debate has gone into it than practically anything else to come up with a solution to communicate visually all the information on the web.  Anything else - would just be a crappier more opinionated version.

But - if I kept the design to JUST a webview or libRocket type thing, it would be just another UI engine that you eventually have to have another UI system alongside it for other things.

So - here we are.  I'm going to try and build the last UI system you need for your game or app.  You need a debugging UI?  I gotchu.  How about being able to do 3D minimaps?  I gotchu.  How about doing a fancy stylized UI?  I gotchu.  How about very portable?  I gotchu.  How about fast?  I gotchu.  How about works for all the languages of the world?  I gotchu.  You want strong builtin debugging tools, widget reflectors, style debuggers, timeline recorders to debug frames?  I gotchu.  How about embedded device UI?  ebook reader?  VR?  Automotive UI?  I gotchu.

Come - join me, let's *Ruin* UI forever.

Wait, one more - Don't fix it in UI, *Ruin* it.

**What's new**, in pictures. The newest three, and [all the release notes](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

## Why Ruin

One UI system for the HUD, the debug panels, the editor and the app, on whatever you ship to:

| | Where it runs |
|---|---|
| 🖥️ **Computers** | Windows, macOS and Linux, and [Linux with no desktop at all](examples/installer/README.md), for kiosks and installers |
| 📱 **Phones and tablets** | [Android](docs/guide.md#an-android-app) and [iOS](docs/guide.md#an-ios-app), with the system's own keyboard, clipboard, fonts and text size, [HarmonyOS](examples/harmony/README.md), with all but the clipboard so far, and [phones that run Linux itself](examples/linux-phone/README.md), with Phosh or Plasma Mobile |
| 🌐 **The web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), on WebGPU or WebGL 2, or the CPU without them, and [phones with buttons](examples/cloud-phone/README.md) that get their apps from Cloud Phone's servers |
| 🎮 **Game engines** | [Unreal](examples/unreal/README.md), [Unity](examples/unity/README.md), [Godot](examples/godot/README.md), [Bevy](examples/bevy/README.md), [Lumina](examples/lumina/README.md), [macroquad](examples/macroquad/README.md), or [your own](docs/engines.md), from Rust or C |
| 📺 **TVs** | [Android TV, Google TV](examples/tv/README.md) and [Apple TV](examples/tv/README.md#on-an-apple-tv), from the couch, with a remote |
| 📖 **E-readers** | [reMarkable and Kobo](examples/ereader/README.md), by touch, in the 16 grays of their ink |
| ⌚ **Watches and cars** | [Wear OS](examples/wear/README.md), [Apple Watch](examples/apple-watch/README.md) and [Android Automotive](examples/car/README.md), by touch, crown or the car's own knob |
| 🥽 **Headsets** | [VR in the browser](docs/guide.md#in-a-headset), by controller, hand or a turn of the head, and an iPad app in a window on [Apple Vision Pro](examples/ios/README.md#on-an-apple-vision-pro), by eyes and a pinch |
| 👓 **Smart glasses** | [Meta Ray-Ban Display and the Even Realities G2](examples/glasses/README.md), in thin lines of light with nothing behind them, by a swipe and a pinch or a tap |
| 🎹 **Audio plugins** | [VST3 and CLAP](examples/audio-plugin/README.md), in the music app's own window, with knobs tied to the plugin's parameters |
| 📟 **Terminals** | [In characters](examples/terminal/README.md), or in real pixels where the terminal shows images, over SSH too |
| 👾 **Handheld consoles** | [Nintendo DS](examples/nds/README.md), with a page on each screen and a stylus, [Nintendo 3DS](examples/3ds/README.md), with real depth in the top one, [PS Vita](examples/vita/README.md), by touch and by button, [PSP](examples/psp/README.md), and [Anbernic's and others that run Linux](examples/handheld/README.md), by their buttons, with no desktop and no GPU |
| 🎛️ **Stream Deck** | [One page behind all of its keys](examples/streamdeck/README.md), so what's on it goes on from key to key, sent over USB only where it changed |
| 🕹️ **Tiny things** | [Playdate](examples/playdate/README.md), [Game Boy Advance](examples/gba/README.md), [Analogue Pocket](examples/pocket/README.md), [ESP32](examples/esp32/README.md), [Raspberry Pi Pico](examples/pico/README.md), [Flipper Zero](examples/flipper/README.md), [Pebble](examples/pebble/README.md), [TI-89](examples/calculator/README.md), [NumWorks](examples/numworks/README.md) and electronic paper, [asleep on a battery](examples/epaper/README.md) or [under a finger](examples/papers3/README.md): the page is compiled ahead of time, and the whole program is 46 to 240 KB |

The phone apps, TVs, e-readers, watches, cars, headsets, smart glasses, handheld consoles, the Stream Deck and tiny things
have only run in emulators and simulators so far, the phones with buttons only in a browser set up like one, and nobody
has tried a real gamepad or Steam Deck yet. Got one? [Tell us how it went](#tried-by-humans).

- ✍️ **Three ways to write it, mixed freely.** HTML and CSS for screens and menus, immediate mode for debug panels
  and tools, and retained widgets with a compile-checked `ui!` macro for apps.
- 🔗 **Markup that calls your code.** `{{money(gold)}}` shows a value, `{{if ready}}…{{/if}}` chooses what appears, and
  `on:activated="{{buy(item.id)}}"` calls your handler, in Rust, C, C#, Lua, Python, Godot or a script
  ([how](docs/binding.md)).
- 📐 **Layout by the web's own standards.** Flexbox, grid, floats, positioning and inline text, held to the tests that
  browser makers share. Ruin passes over three quarters of the 21,317 CSS tests that need no JavaScript
  ([what they cover](#web-standards)).
- ⚡ **Fast, and fast every frame.** Only what a change reaches is restyled, laid out or repainted. Transitions,
  keyframes and 3D flips run on the GPU's clock with nothing laid out again. An idle frame takes less than a
  microsecond.
- 🎮 **Built for games.** Ruin's own window [reads gamepads](docs/guide.md#gamepads-in-the-window), and pages show
  [the buttons](docs/input.md#pictures-of-the-buttons) of the one in the player's hands. Each split-screen player gets a
  text caret and an on-screen keyboard, and `ruin check --deck` finds text too small for a Steam Deck. In your engine, Ruin
  can use your job system and your renderer.
- 🛰️ **UI that stands in the world.** In [every engine above but macroquad](docs/world.md), a page can hang in the 3D scene,
  drawn straight into its frame with no texture between: sharp from any distance, bent around its reader, with its layers
  standing off it and the game's things in front of it. In Unreal its lever or gauge can be
  [a real one there](examples/unreal/README.md#controls-the-game-draws): [Cold Berth](examples/unreal/README.md#cold-berth) is
  a game with no other HUD.
- 🏠 **At home on every system.** One style, `ruin:native`, looks like Windows 11, macOS, GNOME, KDE, iOS or Android,
  whichever it's on, and follows the user's dark mode. Screen readers read the page in Ruin's window on
  computers, and on the web.
  Or ignore the system and make it look like nothing else.
- 🔌 **No GPU needed.** Ruin's CPU renderer draws the same pages and, like the GPU's, redraws only what changed.
  Built without the GPU code, it suits embedded Linux devices too: kiosks, control panels, small boards.
- 🌍 **Real text.** Shaped text, right-to-left pages from the same style sheet, color emoji, math, MSDF text
  that stays sharp at any scale, and text that shrinks or grows to fit its box in every language.
- ✨ **The good stuff.** Backdrop blur, filters, 3D transforms and 3D views, border images, SVG, Lottie, gradients,
  custom GPU effects written in Rust and set from CSS, docking, virtualized tables of 100,000 rows, and drag and drop.
- 🔍 **An inspector and a frame debugger built in.** Press Ctrl+Shift+W in a Ruin window, or inside your game in any of
  the engines above, to pick an element and see its styles, its animations and the line of markup or code that made it.
  Record the frames around a hitch and step back through them to see what each one cost, or capture one and play it back
  draw by draw. A small performance overlay shows the last 120 frames and names the element behind the latest rebuild,
  and `ruin capture` reads a saved frame or recording later ([how](docs/inspector.md)).

## How it works, by a button

<a href="https://azazel-labs.github.io/Ruin/film/"><img src="docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Play the film**](https://azazel-labs.github.io/Ruin/film/): twenty-nine minutes on how a button gets from markup to pixels, and a click back to the page.
It isn’t a video. Ruin draws every frame as you watch, and the film, its narrator, its sounds and the player are
[one HTML file](examples/film/player) that needs no other.

## See it in action

Every clip below is Ruin drawing itself: a page or a Rust app played as a user would, by pointer, keys and
typing, and recorded frame by frame.

<table>
<tr><td colspan="2"><img src="docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>Layout by the rules of CSS</b>: flex wrapping, grids and text laid out again at every width (<a href="examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Responsive grids</b>: media queries, spans and <code>order</code> move a live dashboard from four columns to one, its bars animating on the GPU throughout (<a href="examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100,000 rows</b> in immediate mode, built a screenful at a time: sort, size columns, filter and pick (<a href="examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>A game HUD that never sits still</b>: bars, cooldowns, a radar of 2,400 blips, foes and damage numbers, thousands of elements written by the app every frame on Ruin's fast paths, and a pause menu run by the arrow keys or a d-pad, over a world the game draws itself in a canvas, one shader pass (<a href="examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14,400 animations at once</b>: 4,800 tiles turning, changing color and fading on the GPU's clock, with nothing laid out again while they play (<a href="examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Fields and focus</b>: hover, press, type, Tab (<a href="examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ live</a>).</td>
<td width="50%"><img src="docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>A game menu</b>, by mouse and by keys, as a gamepad's d-pad would (<a href="examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Drag and drop</b> with no code: <code>draggable</code>, <code>dropzone</code> and <code>drop-action="move"</code> (<a href="examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ live</a>).</td>
<td width="50%"><img src="docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Every control</b>, one style sheet of tokens (<a href="examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>Right to left</b> from the same style sheet: logical properties (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) follow <code>direction</code>, and Arabic text is shaped and reordered (<a href="examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>Modern CSS, no code</b>: <code>:has(input:checked)</code> styles each card, the count and the button by what's checked, every color is <code>oklch()</code> or made from one with <code>color-mix()</code> and relative colors, and the rules nest (<a href="examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container queries</b>: one unit card, three layouts, each picked by <code>@container</code> from the width of the panel it sits in rather than the window's, and a fold toggled by <code>:has()</code> on a checkbox that slides the roster with a <code>width</code> transition, the cards changing layout mid-flight (<a href="examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Flex transitions</b>: a hero select of inline-SVG silhouettes with <code>drop-shadow</code> glows, where hovering transitions <code>flex-grow</code>, and each panel scales its name with <code>cqi</code> units and shows its stats through <code>@container</code> as it widens, all mid-flight; picking a hero is a radio and <code>:has()</code>, no code (<a href="examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Layout transitions</b>: each row keeps its place in every sort as a custom property and its <code>top</code> follows the picked one; <code>top</code> transitions, so the page lays out again each frame and the rows slide to their new places, with a radio and <code>:has()</code> and no code (<a href="examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Pad navigation</b>: <code>navkeys="dpad"</code> walks a settings list with up and down past sliders, radio buttons and a drop-down, which take left and right, and Enter toggles a switch; the preview and the help answer through <code>:has()</code>, with no code (<a href="examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Split-screen keyboards</b>: four players each search their own stash with their own pad and on-screen keyboard, in QWERTY, AZERTY, an A to Z grid and a grid laid out for the d-pad, all at once and with no system keyboard; each keyboard stays inside its player's view (<a href="examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Anchor positioning</b>: every tooltip and menu is placed against its slot by <code>position-area</code> and flips at the edges with <code>position-try-fallbacks</code>, and a tag follows the quest it marks as the log scrolls, hidden by <code>position-visibility</code> once the quest is out of sight, with no code (<a href="examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Text that fits</b> in any language: <code>text-fit: shrink</code> sets each label just small enough for its button, <code>text-fit: grow</code> sets the title as large as its width, and Ruin's own <code>text-fit: shrink box</code> wraps the tip again at the size that fits its box (<a href="examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Immediate mode</b>, written as ImGui is (<a href="examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ live</a>).</td>
<td width="50%"><img src="docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Retained widgets</b> with the <code>ui!</code> macro and data binding (<a href="examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>A game editor</b> in immediate mode: tree, dropdowns, menus, and an inspector built <a href="docs/properties.md">from a struct</a> (<a href="examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ live</a>).</td>
<td width="50%"><img src="docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Keyframes and transitions</b> on the GPU's clock, nothing laid out again (<a href="examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Registered custom properties</b> (<code>@property</code>) transition and animate, so a gradient's angle or a ring's progress moves smoothly (<a href="examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>3D transforms</b> in perspective, with faces that hide when turned away (<a href="examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Perspective</b>: every cover turned in 3D is drawn straight through its projection, so titles and art stay sharp at every depth; where each one turns comes from where it sits next to the picked one, through <code>:has()</code> and sibling combinators, and they glide there with a <code>transform</code> transition (<a href="examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D views</b>: an element's box gets a camera of its own, and a few lines of Rust draw rings, arcs, discs and arrows in it each frame, projected exactly at any angle; clicks pick the shape under them, and the callsigns are plain markup pinned to points in the scene (<a href="examples/radar.html"><code>radar.html</code></a>, <a href="examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Lit spheres and capsules</b>: in a 3D view, a sphere is its exact outline filled with a gradient that shades it from one light, highlight and all, and a capsule is shaded across as a rod; a small Rust app sorts caffeine's atoms and bonds back to front and draws them every frame, and the label over the picked atom is markup pinned to it (<a href="examples/molecule.html"><code>molecule.html</code></a>, <a href="examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>A whole island as one map</b>: one 3D view goes from the coast to the streets with no loading in between. A Rust app makes the island and hands it over as models the GPU keeps, coarse ones far off and finer ones nearer; the names and icons are markup pinned to the ground, which make room for each other, and the sat nav finds another way after a wrong turn. It takes a mouse, fingers or a gamepad (<a href="examples/city.html"><code>city.html</code></a>, <a href="examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Ground you can dig</b>: voxel terrain in a 3D view, its surface found by marching cubes, so it has caves and overhangs and stays smooth. Digging, building and smoothing remake only the part they touch (<a href="examples/voxels.html"><code>voxels.html</code></a>, <a href="examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Loot labels that hold still</b>: each name is a button the app makes as an item drops, set over it in a 3D view. It takes the nearest free spot and keeps it as the camera follows the hero; picking an item up moves no other name. The placement is a small file of its own to borrow (<a href="examples/loot.html"><code>loot.html</code></a>, <a href="examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>A visual novel, typed out</b>: each letter shows at an animation delay of its own, so a line that's typing costs nothing but the clock, and the cast reacts when the typing reaches the word that has them do it. The story is markup too, in English, German and Arabic, with answers to pick and two endings; a small Rust app reads it (<a href="examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Hidden lines, faded</b>: in a 3D view, filled spheres and capsules hide the lines behind them, and Ruin splits each line, ring and orbit where it goes out of sight and draws that part faint, so the planet's far side and the orbits going behind it still read; the moons' names are text set in 3D (<a href="examples/orbits.html"><code>orbits.html</code></a>, <a href="examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Clip-path shapes</b>: <code>polygon()</code>, <code>circle()</code> and <code>inset()</code> worked out exactly for each pixel in the shader, sharp at any size, with no masks; the emblem's twelve points sit on registered custom properties, so it morphs from shape to shape by transition (<a href="examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Docking</b>: drag a tab to a panel's edge to split it, between its tabs to stack it there, or into its own panel to float it in a window you move and size; the layout is a value the app keeps and saves as a line of text (<a href="examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>The widget inspector</b>: Ctrl+Shift+W in any Ruin window, or a game's, through the C API. Pick an element to see its box, where it was written, its styles, cascade and animations, docked at the edge or floating as a window you move and size (<a href="docs/inspector.md">inspection</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>It knows your code.</b> In a UI built in Rust or C, the inspector shows the line that built each widget. Point at the app and it follows; click a line to open it in your editor, or filter by one to find everything it built (<a href="docs/inspector.md#where-code-built-a-widget">code sites</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: one call restyles every control, from a dense editor to a game HUD over the scene (<code>set_flavor</code>, <a href="examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
<b>Lottie</b> animations, as an element (<a href="examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ live</a>).</td>
<td width="50%"><img src="docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Backdrop filters</b>: blur and saturation that animate (<a href="examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Effects written in Rust</b>, registered by name and set from CSS: <code>effect: lightning</code>, with custom properties for color, count and reach that transitions ease (<a href="examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Blend modes</b>: all sixteen of CSS's <code>mix-blend-mode</code>s, from multiply to luminosity, on the GPU and CPU alike (<a href="examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ live</a>).</td></tr>
</table>

## Write it your way

New here? [Getting started](docs/start.md) has a whole program to copy for each of these.

**HTML and CSS**, live-reloaded as you edit, with web-standard CSS where Ruin supports it:

```html
<div class="menu">
  <h1>Paused</h1>
  <button>Resume</button>
  <button>Settings</button>
  <button class="quit">Quit</button>
</div>
<style>
  .menu { display: grid; gap: 12px; padding: 32px; backdrop-filter: blur(12px); }
  .menu button { padding: 12px 24px; border-radius: 10px; transition: background-color 0.2s; }
  .menu button:hover, .menu button:focus { background: #ff8a3d; }
  .menu h1 { text-fit: grow; }
</style>
```

To see it, save it as `menu.html` and open it with the `ruin` command, which [Rust](https://rustup.rs) 1.93 or later installs:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

On Linux, install libudev's headers first (`apt install libudev-dev`, or `dnf install systemd-devel`): the window reads
gamepads with it.

Or edit a page [in your browser](https://azazel-labs.github.io/Ruin/playground/), with nothing to install. In a Rust app, it's a line:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Immediate mode**, as Dear ImGui is written. A frame that builds the same UI changes nothing:

```rust
im.frame(&mut doc, |ui| {
    ui.window("Settings", |ui| {
        ui.text(format_args!("{fps} fps"));
        if ui.button("Reset").clicked() { volume = 0.5; }
        ui.checkbox("Vsync", &mut vsync);
        ui.slider("Volume", &mut volume, 0.0..=1.0);
    });
});
```

**Retained widgets** that follow your data, with mistakes caught when it compiles:

```rust
ui! { &mut ui, &mut doc, app; [volume, muted, players]
    window("Settings") {
        slider("Volume", volume, 0.0..=1.0)
        checkbox("Muted", muted)
        for p in players by p.id {
            text("{} ({} pts)", p.get().name, p.get().score)
        }
        button("Reset") => volume.set(0.5)
    }
}
```

## Put it in your engine

For Unreal, Unity, Godot, Bevy, macroquad and Lumina, [each release](https://github.com/Azazel-Labs/Ruin/releases/latest) has a
plugin to download: unpack it and run its `setup.bat` or `setup.sh` with your game's folder. It installs Rust if you
need it, builds from source, and puts the plugin where the engine looks.

- **Rust:** one crate, `ruin`, with a window, the GPU renderer and each front end behind a feature. Without
  them it compiles no GPU or windowing code at all.
- **Your own renderer:** read Ruin's display list or each frame's delta, and draw it your way.
- **C and C++:** link one library, call it once a frame, and draw what it hands back with one shader, as you
  would Dear ImGui. [`ruin.h`](crates/ruin-capi/include/ruin.h) is generated and checked in CI.
- **C# and Unity:** P/Invoke bindings of the whole C API, generated with the header and tested in CI
  ([docs](docs/csharp.md)), and a Unity component that shows a page ([example](examples/unity/README.md)).
- **Lua:** a page that shows a plain Lua table, for LuaJIT and LÖVE, over the whole C API ([docs](docs/lua.md)).
- **Swift:** an element of a page as a value with everything on it, over the whole C API ([docs](docs/swift.md)), and an
  [Apple Watch app](examples/apple-watch/README.md).
- **Python:** windows and images whose values are ordinary lists, dicts and dataclasses, with decorators for what the
  page calls ([docs](docs/python.md)).
- **Any other language:** the C API is described in one JSON file, made to generate a wrapper from
  ([guide](docs/other-languages.md)).
- **A way of your own to write it:** matching each build with the last is public in Rust and C, so a game can have a
  language of its own. The sample is HTML and CSS mixed with Lua ([guide](docs/front-ends.md)).
- **Godot 4:** a `RuinView` node drawn by Godot's own `RenderingDevice`, over your 3D scene, and
  `RuinPage`, the same in C# ([example](examples/godot/README.md)).
- **Bevy 0.20:** a `RuinPage` component, drawn on Bevy's own GPU device, with clicks as Bevy events
  ([example](examples/bevy/README.md)).
- **Unreal Engine 5:** a `URuinView` written in Rust with [Ferreal](https://github.com/Azazel-Labs/Ferreal), drawn by
  Ruin's own shader on Unreal's GPU ([example](examples/unreal/README.md)). A plugin in C++ alone takes a prebuilt library
  instead, and needs no Rust ([how](docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** a page over the window or standing in a world, drawn by a C++ engine's own Vulkan renderer through the C
  API, with its shaders in Slang ([example](examples/lumina/README.md)).
- **macroquad 0.4:** a `RuinPage` you update and draw in your game loop, on computers, in browsers and on phones
  ([example](examples/macroquad/README.md)).
- **Audio plugins:** a page as the editor of a VST3 or CLAP plugin, in the music app's own window, with knobs tied to
  the plugin's parameters ([example](examples/audio-plugin/README.md)).
- **Embedded devices:** on Linux with X11 or Wayland, the `window-software` feature opens a window drawn by the CPU
  alone, with no wgpu in the build. It needs Rust's standard library, so it's for boards that run an operating system,
  not bare-metal microcontrollers. A canvas drawn by your own GPU shader still needs a GPU.
- **Linux without a desktop:** an installer, a kiosk or a control panel, with no X11 or Wayland. With the
  `linux-console-kms` feature the page goes straight on the screen (KMS), and Ruin reads the keyboard, mouse and touch
  screen itself ([example](examples/installer/README.md), [how](docs/guide.md#on-linux-without-a-desktop)). Anywhere
  else, draw into memory with `ruin::paint::cpu::Renderer` and copy the RGBA8 pixels to your screen.
- **Linux retro handhelds:** a game launcher for the likes of Anbernic's, drawn by the CPU straight into the kernel's
  framebuffer, and played by the handheld's own buttons. A virtual machine with their processor plays it every night, and
  it hasn't run on a real one yet ([example](examples/handheld/README.md)).
- **Linux phones:** the same window on a phone with Phosh or Plasma Mobile, in that phone's look, with its own keyboard. It
  runs on virtual phones every night, and hasn't run on a real one yet ([example](examples/linux-phone/README.md),
  [how](docs/guide.md#a-linux-phone-app)).
- **A terminal:** the same page drawn in text, borders and block characters, with the mouse, over SSH too, or in real
  pixels where the terminal shows images ([example](examples/terminal/README.md), [how](docs/guide.md#in-a-terminal)).
- **Stream Deck:** one page behind all fifteen keys, with what's between them hidden, sent over USB only where it changed. It
  runs with a virtual one that Linux believes is plugged in, and hasn't run on a real one yet
  ([example](examples/streamdeck/README.md)).
- **Nintendo DS:** a xylophone with a page on each screen, tapped by stylus, its pages [compiled ahead of
  time](examples/small/README.md) into 239 KB. An emulator plays it every night, both pictures and sound, and it hasn't run
  on the console itself yet ([example](examples/nds/README.md)).
- **Nintendo 3DS:** the whole of Ruin, drawn on the CPU and put on both screens by the console's graphics chip, the top one
  with depth. An emulator plays it every night, and it hasn't run on the console itself yet
  ([example](examples/3ds/README.md)).
- **PS Vita:** the whole of Ruin, drawn on the CPU, with the pictures that slide and grow left to the console's graphics chip.
  An emulator plays it every night, and it hasn't run on the console itself yet ([example](examples/vita/README.md)).
- **Sony PSP:** the whole of Ruin on a console from 2004. An emulator plays it every night, and it hasn't run on the console
  itself yet ([example](examples/psp/README.md)).
- **Smart glasses:** the page as light over what you see, on Meta Ray-Ban Display (70 KB to download) and the Even Realities
  G2, which shows pictures that Ruin draws on the phone. It runs in Chrome at the glasses' size and in Even's simulator, and
  hasn't run on real ones yet ([example](examples/glasses/README.md)).
- **Playdate:** a console too small for the whole of Ruin, so [the page is compiled ahead of time](examples/small/README.md),
  and Ruin's flexbox layout and a small painter show it in 66 KB. It runs in Panic's simulator, and hasn't run on a
  Playdate yet ([example](examples/playdate/README.md)).
- **Game Boy Advance:** the same way, in 91 KB, at 60 frames a second. An emulator plays it every night, and it hasn't run
  on the console itself yet ([example](examples/gba/README.md)).
- **Analogue Pocket:** the same way, at 320 by 240 in 16-bit color, on openfpgaOS. An emulator plays it every night, and it
  hasn't run on a real Pocket yet ([example](examples/pocket/README.md)).
- **ESP32-C3:** a touchscreen on a chip with 400 KB of memory and no operating system, made the same way in about 125 KB.
  Espressif's emulator runs it every night, and it hasn't run on a real ESP32-C3 yet ([example](examples/esp32/README.md)).
- **ESP32:** the same thermostat on a real board, the ESP32-2432S028R or "cheap yellow display", since December 29, 2026. All
  of its 320 by 240 touchscreen can be drawn anew 61 times a second, in 16-bit color
  ([what it ran on, and what was measured](examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** the same way, in under 64 KB, of which Ruin is 29, on a plug-on screen with four buttons. An
  emulator of its chip runs it on every change, and it hasn't run on a real Pico yet
  ([example](examples/pico/README.md)).
- **Flipper Zero:** a dice game on 128 by 64 pixels that are on or off, made the same way in 72 KB. An emulator plays it
  every night, and it hasn't run on a real one yet ([example](examples/flipper/README.md)).
- **TI-89:** a periodic table on a graphing calculator from 1998, made the same way for its 68000 and its 256 KB of memory. An
  emulator plays it every night, and it hasn't run on a real one yet ([example](examples/calculator/README.md)).
- **NumWorks:** what grade you need on the final, on a graphing calculator with a color screen, made the same way in 66 KB.
  NumWorks' own simulator runs it every night, and it hasn't run on a real one yet
  ([example](examples/numworks/README.md)).
- **Electronic paper:** a home dashboard on a 7.5 inch panel, made the same way for a battery-powered ESP32-C3 that sleeps
  between refreshes. Ruin draws with the panel's few inks and refreshes only what changed. It runs in a simulator, and
  hasn't run on a real panel yet ([example](examples/epaper/README.md), [how](docs/guide.md#electronic-paper)).
- **E-readers:** a reading app for the reMarkable and Kobo's newer ones, whose pages turn in one refresh with no flash, and
  whose buttons answer in black and white first. It runs on an emulated reMarkable 2 with its maker's own system, and
  hasn't run on a real one yet. For the Kobo it has only been compiled, as that has no emulator
  ([example](examples/ereader/README.md)).
- **Electronic paper that moves:** a shopping list for the M5Stack PaperS3 that scrolls under a finger and glides on. The
  program works the bare panel itself, and each dot of ink turns round wherever it is, with no refresh to wait for. It
  runs on a simulated panel, and hasn't run on a real one yet ([example](examples/papers3/README.md)).
- **Pebble Time 2:** the same way, a watch's app with touch in 57 KB. It runs in Pebble's emulator, and hasn't run on a
  watch yet ([example](examples/pebble/README.md)).
- **Apple Watch:** a page in a SwiftUI app, drawn by the CPU, as Apple Watch gives apps no Metal, and scrolled by the
  crown. It has run in Apple's simulator, but not on a watch yet ([example](examples/apple-watch/README.md)).
- **Android TV and Google TV:** an app that shows what's on and plays it, with a remote. It runs in Google's TV emulator
  every night, and hasn't run on a real TV yet ([example](examples/tv/README.md), [how](docs/guide.md#a-tv)).
- **Apple TV:** the same app, with the remote's buttons, and with swipes, flicks and circles on its touch surface. Its
  buttons are pressed in Apple's simulator every night, where the CPU draws it. Drawing with an Apple TV's GPU and
  swiping on a real remote are still to be tried ([example](examples/tv/README.md#on-an-apple-tv)).
- **Platforms:** CI tests Ruin on Windows (x86-64 and ARM), macOS (Apple silicon and Intel), Linux (x86-64, 64-bit and
  32-bit ARM, glibc and musl) and the web. Every night it also runs apps in the iPhone and Apple TV simulators and in
  Android's watch, car and TV emulators. For RISC-V Linux and FreeBSD it checks only that Ruin compiles. Ruin can draw
  a whole app on [Android](examples/android/README.md) and [the iPhone](examples/ios/README.md), in the phone's own
  look, on [a Wear OS watch](examples/wear/README.md) and on [a car's own screen](examples/car/README.md). The
  iPhone's app opens on the iPad and in a window on [Apple Vision Pro](docs/guide.md#an-ios-app) too. It has run there
  in Apple's simulator, but not on a real Vision Pro yet.
- **HarmonyOS:** an app of the system's own kind, with no Android in it: the page takes touch, the phone's keyboard, its
  font and emoji and its dark mode. It runs in an emulator of OpenHarmony, the open-source system under HarmonyOS, and
  hasn't run on a Huawei phone yet ([example](examples/harmony/README.md)).
- **The web:** the same renderer as WebAssembly, on WebGPU or WebGL 2, or the CPU without them
  ([playground](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** a till for a market stall on cheap phones with buttons, whose apps run in a browser on a server that sends
  the phone what to draw. Ruin has the page and the keys as WebAssembly, and the browser's own text and boxes show it, at 240 by
  320 and 128 by 160. It runs in Chrome set up like the phone, and hasn't run on Cloud Phone yet
  ([example](examples/cloud-phone/README.md)).

[`docs/engines.md`](docs/engines.md) walks through putting Ruin in an engine of your own, and
[`docs/input.md`](docs/input.md) wiring up its input.

In five engines. Ruin draws the page, and the game does the rest:

<table>
<tr><td width="50%"><a href="examples/unreal/README.md"><img src="examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, over the Third Person template</td>
<td width="50%"><a href="examples/unity/README.md"><img src="examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, over Boat Attack</td></tr>
<tr><td width="50%"><a href="examples/godot/README.md"><img src="examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, over the Third Person Shooter demo</td>
<td width="50%"><a href="examples/bevy/README.md"><img src="examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, over Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="examples/lumina/README.md#a-page-in-a-world"><img src="examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, with the page standing in the world, behind the orrery it follows</td>
<td width="50%"><a href="examples/lumina/README.md#a-hud-and-a-menu"><img src="examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
<b>Lumina</b> again, with a small game's HUD and pause menu</td></tr>
</table>

The first four demos are their makers' own: each example's README says whose, under which license, and how to put the page
over it.

## Skeuomorphic controls, made of your game's meshes

A page's controls don't have to be on the page. In [Cold Berth](examples/unreal/README.md#cold-berth), an Unreal sample,
the store is a hologram, and two of its controls are things on the counter: a lever that dims it and a big button that buys.

<a href="examples/unreal/README.md#cold-berth"><img src="examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

The lever and the button are Unreal's own meshes, with its lights and shadows on them. They are also a plain slider and a
plain button in the store's HTML:

```html
<style>
  @property --in { syntax: "<number>"; inherits: false; initial-value: 0; }
  #dimmer { appearance: host(lever); }
  #pay { appearance: host(big-button); transition: --in 70ms; }
  #pay:active { --in: 1; }
</style>
<input id="dimmer" type="range" min="25" max="160" value="{{light}}">
<button id="pay" on:activated="{{deal()}}">Buy</button>
```

- **Ruin has the control.** `appearance: host(...)` tells it to paint nothing there. It still keeps the slider's value and
  handles hover, press, focus, the mouse and the gamepad, and calls the game when the button is pressed.
- **Unreal has the object.** The lever swings as the slider's value changes, and the mouse can take hold of the mesh itself.
- **CSS has the feel.** How fast the button sinks, and how it glows when it's focused, pressed or costs too much, are custom
  properties with transitions, which Unreal reads as they change.

The lights down the pilot's spine work the same way: they're meshes on the suit, lit by a page that shows health. [How to
make your own](examples/unreal/README.md#controls-the-game-draws) takes a component and a few lines of C++, and
[any engine](docs/engines.md#controls-the-engine-draws) can do the same through Ruin's API.

## On devices, large and small

The small ones, the phones, the watches, a car, a TV, an e-reader, a headset and glasses, each recorded in its emulator or
simulator, or for Meta's glasses and Cloud Phone in Chrome at their size:

<table>
<tr><td width="27%"><a href="examples/playdate/README.md"><img src="examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="examples/gba/README.md"><img src="examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="examples/handheld/README.md"><img src="examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux retro handheld</b></td>
<td width="27%"><a href="examples/epaper/README.md"><img src="examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Electronic paper</b></td>
</tr>
</table>
<table>
<tr><td><a href="examples/3ds/README.md"><img src="examples/3ds/satchel.webp" width="400" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>Nintendo 3DS</b></td>
<td><a href="examples/vita/README.md"><img src="examples/vita/voyages.webp" width="480" alt="A row of postcards on the console's screen in the emulator: a finger swipes through them, a voyage is stamped SAILED, and the D-pad goes on to a market on a raft"></a><br>
<b>PS Vita</b></td>
</tr>
<tr><td align="center"><a href="examples/nds/README.md"><img src="examples/nds/xylophone.webp" width="230" alt="A toy xylophone on both screens in the emulator: a stylus taps notes into a grid on the lower one, and the bars on the upper one flash as they play them, faster and faster"></a><br>
<b>Nintendo DS</b></td>
<td><a href="examples/psp/README.md"><img src="examples/psp/market.webp" width="480" alt="A night market on the console's screen in the emulator: dumplings are bought at the food stall, a paper kite at the next one, and a comet jar and a paper fox among the charms"></a><br>
<b>Sony PSP</b></td>
</tr>
</table>
<table>
<tr><td width="26%"><a href="examples/esp32/README.md"><img src="examples/esp32/thermostat.webp" width="100%" alt="The thermostat in the simulator: a finger taps + twice and holds it, from 21.5° to 25.5°, then picks Away, which stops the heating, Night, and Home again"></a><br>
<b>ESP32-C3</b></td>
<td width="17%"><a href="examples/pebble/README.md"><img src="examples/pebble/today.webp" width="100%" alt="The app in the emulator: a finger flicks the list up, taps water three times and starts the tea, which counts down, and the buttons go back up to the steps"></a><br>
<b>Pebble Time 2</b></td>
<td width="14%"><a href="examples/papers3/README.md"><img src="examples/papers3/shopping.webp" width="100%" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>M5Stack PaperS3</b></td>
<td width="14%"><a href="examples/ios/README.md"><img src="examples/ios/settings.webp" width="100%" alt="An app's settings in the simulator: a finger flips two of them and drags the volume, and the page follows the phone to its dark appearance and back"></a><br>
<b>iPhone</b></td>
<td width="14%"><a href="examples/android/README.md"><img src="examples/android/settings.webp" width="100%" alt="The same settings in the emulator, in Android's look: a finger flips two of them and drags the volume, and the page follows the phone's dark theme"></a><br>
<b>Android</b></td>
<td width="15%"><a href="examples/harmony/README.md"><img src="examples/harmony/market.webp" width="100%" alt="A shopping list in the emulator: a finger puts the bread and the lemons in the basket, kiwis are typed on the system's keyboard and join the list, and Clear empties the basket"></a><br>
<b>HarmonyOS</b></td>
</tr>
</table>
<table>
<tr><td width="41%"><a href="examples/linux-phone/README.md"><img src="examples/linux-phone/diary.webp" width="100%" alt="A garden's diary on two virtual phones side by side, with Phosh and with Plasma Mobile, in the look of each: a finger opens it from its icon, turns the beans on and types a note on the phone's keyboard"></a><br>
<b>Linux phones</b></td>
<td width="30%"><a href="examples/cloud-phone/README.md"><img src="examples/cloud-phone/market-stall.webp" width="100%" alt="A till for a market stall on a small phone's screen: arrows move over the nine goods, number keys add mangoes, fish and more to the bill, a line of the bill goes down by one, 500 is given for 416, and the change is 84"></a><br>
<b>Cloud Phone</b></td>
<td width="30%"><a href="examples/ereader/README.md"><img src="examples/ereader/reading.webp" width="100%" alt="A reading app on an emulated reMarkable: a finger opens a book from the shelf, turns its pages, makes the letters larger from a menu and goes back to the shelf, with one flash along the way that clears the ghosts"></a><br>
<b>reMarkable</b></td>
</tr>
</table>
<table>
<tr><td><a href="examples/pico/README.md"><img src="examples/pico/tea-timer.webp" width="320" alt="A tea timer in the emulator: buttons pick Oolong and start it, the tea sinks in the cup as three minutes go by quickly, picking another tea says to stop it first, and at zero it says to take the leaves out"></a><br>
<b>Raspberry Pi Pico</b></td>
<td><a href="examples/streamdeck/README.md"><img src="examples/streamdeck/going-live.webp" width="380" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Stream Deck</b></td>
<td><a href="examples/calculator/README.md"><img src="examples/calculator/ti89.webp" width="320" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89</b></td>
</tr>
<tr><td><a href="examples/flipper/README.md"><img src="examples/flipper/five-dice.webp" width="320" alt="A game of five dice in the emulator, in black on orange: they tumble and stop at two pairs, two of them are kept and come down onto the table, the others are rolled twice more, and a new game starts"></a><br>
<b>Flipper Zero</b></td>
<td colspan="2"><a href="examples/pocket/README.md"><img src="examples/pocket/lantern-bay.webp" width="400" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, tips are turned off and on, the list scrolls to its end, the music goes down, and Select shows how long the longest frame took"></a><br>
<b>Analogue Pocket</b></td>
</tr>
<tr><td><a href="examples/numworks/README.md"><img src="examples/numworks/final-grade.webp" width="320" alt="The app in the simulator: marks are typed for homework, quizzes and the midterm, and the panel says what an A takes on the final. With the midterm counting for more it says 103, too late. With 88 on the midterm it says 93, and a 96 on the final makes it 91 overall: got it"></a><br>
<b>NumWorks</b></td>
</tr>
</table>
<table>
<tr><td width="34%"><a href="examples/glasses/README.md"><img src="examples/glasses/ray-ban.webp" width="100%" alt="A guide to the stars in lines of light on black: Orion is drawn line by line, a ring closes on Betelgeuse, and Cassiopeia, the Big Dipper, Cygnus and Scorpius follow"></a><br>
<b>Meta Ray-Ban Display</b></td>
<td width="66%"><a href="examples/glasses/README.md"><img src="examples/glasses/g2.webp" width="100%" alt="The same guide in the simulator, in shades of green with the constellation beside the words"></a><br>
<b>Even Realities G2</b></td>
</tr>
</table>
<table>
<tr><td width="48%"><a href="examples/car/README.md"><img src="examples/car/rest-stop.webp" width="100%" alt="A game of pairs in the emulator: a finger finds two tents, the car's control knob finds two waves, and the game turns dark with the car"></a><br>
<b>Android Automotive</b></td>
<td width="28%"><a href="examples/wear/README.md"><img src="examples/wear/clock.webp" width="100%" alt="A world clock in the emulator: the crown scrolls from the time down to Tokyo, a tap puts it under the time, another picks 24 hours, and the screen dims"></a><br>
<b>Wear OS</b></td>
<td width="24%"><a href="examples/apple-watch/README.md"><img src="examples/apple-watch/clock.webp" width="100%" alt="The same clock in the simulator: the crown scrolls down to Sydney, a tap puts it under the time, and another picks 24 hours"></a><br>
<b>Apple Watch</b></td>
</tr>
</table>
<table>
<tr><td width="54%"><a href="examples/tv/README.md"><img src="examples/tv/lamplight.webp" width="100%" alt="An app in Google's TV emulator: a remote goes along two rows of shows, with a large picture and the story of each above them, then plays one, winds it forward, pauses it and goes back"></a><br>
<b>Android TV and Google TV</b>, and the same app runs on Apple TV</td>
<td width="46%"><a href="examples/ios/README.md#on-an-apple-vision-pro"><img src="examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, where the iPhone's sample opens as it is</td>
</tr>
</table>

And in a terminal, first in characters, then in the pixels some terminals can show. The program can be on another
machine, over SSH:

<a href="examples/terminal/README.md"><img src="examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

And on Linux with no desktop at all, where the page has the whole screen, the keyboard and the mouse:

<a href="examples/installer/README.md"><img src="examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

To start an app of your own:

```sh
cargo add ruin --features window,im,widgets
```

## Shitposts

Nobody needed any of these. Each one still starts as a page in HTML and CSS, and nothing here is a mock-up.

<table>
<tr><td colspan="2"><img src="docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>A boss you beat in its own settings</b>: you're a mouse pointer, and the giant is a preferences window with arms. Climb it, uncheck <code>Armor</code> and set <code>Target</code> to <code>Itself</code>. It fights back with shake to undo, but after three of its own punches you get to drag its <code>Size</code> down until it's about yours. Every control on it works, in Unreal Engine 5, and a bot is playing. It was a fun side project, and there's no download.</td></tr>
<tr><td colspan="2"><a href="examples/unreal/README.md#magpie"><img src="examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>A save menu you could stub a toe on</b>: the deck, the cassettes and the label maker are web pages, and Unreal makes a solid, lit thing of every key, letter and reel on them. How thick a key is and how far it sinks are custom properties, <code>--depth</code> and <code>--lift</code>, and pressing one is plain <code>:active</code>. Type other CSS on its card, and the keys change as you type. Yes, you have to rewind (<a href="examples/unreal/README.md#magpie">the sample</a>).</td></tr>
<tr><td colspan="2"><a href="examples/unreal/README.md#fireflies"><img src="examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40,000 fireflies, one menu</b>: the page has buttons, sliders and hover styles like any other, and it's never drawn, not even as a picture. Unreal asks Ruin where its letters and lines are, and each firefly flies to its own place on one (<a href="examples/unreal/README.md#fireflies">the sample</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ how it works</a>).</td></tr>
<tr><td width="50%"><a href="examples/calculator/README.md"><img src="examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox on a TI-89</b>, a graphing calculator from 1998. A key takes 1.2 seconds. Chemistry class takes longer.</td>
<td width="50%"><a href="examples/streamdeck/README.md"><img src="examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>One page behind fifteen keys</b>: some people see a Stream Deck. We saw a very small monitor behind bars.</td></tr>
<tr><td width="50%"><a href="examples/3ds/README.md"><img src="examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS in 3D, no glasses</b>: with a Nintendo 3DS's slider up, what you picked stands in front of the harbor.</td>
<td width="50%"><a href="examples/papers3/README.md"><img src="examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Smooth scrolling on electronic paper</b>, which would rather hold still. The program pushes every dot of ink around itself.</td></tr>
</table>

The last four have only run in emulators and simulators so far, and on a virtual Stream Deck that Linux believes is real.
Got one of them? [Tell us how it went](#tried-by-humans). And if you've ruined something worse,
[show us on Discord](https://discord.gg/utUp8xXV9e).

## UI for everybody

A menu that someone can't read, reach or hear is a locked door. Here's what opens it today, each with tests behind it, and
what doesn't yet.

- 🔊 **Screen readers.** Every page says what's on it: names, roles, values, tables, and what just changed. Tests
  look for all of it in Chrome's own accessibility tree, and check what Unity, Unreal and Bevy are told. Orca, a real
  screen reader, has read pages aloud in Ruin's window on Linux and in Chrome.
- ⌨️ **No mouse needed.** Tab, the arrow keys or a gamepad go from control to control, and players who share a screen each
  have a focus of their own.
- 🌍 **Your players' languages.** `{{t('menu.title', 'Settings')}}` asks your code for the words in the player's
  language, and shows "Settings" when there are none. The page changes language while it runs, and `ruin messages` lists
  all the text for your translators. `ruin check --pseudo` finds the text you missed, and what a longer language has no
  room for, before you have a translation. The same page goes right to left, lines can stand upright, and text can shrink to
  fit a longer translation. [How](docs/localization.md)
- 💬 **Captions.** `ui.captions(..)` writes what's said and heard over the game, with who speaks, at the size and background
  the player picks, and has room for a video of someone who signs it.
- 🎚️ **The player's own settings.** Someone who asked their system for less motion or more contrast is heard, as in a
  browser: `@media (prefers-reduced-motion: reduce)` works in Ruin's window and on the web. The window knows the size they
  want text in, too.
- 🔎 **A check before you ship.** `ruin check --access` finds controls with no name, text that's too faint, buttons that
  are too small and what flashes fast enough to bring on a seizure. `--text-size 2` finds what breaks with big text, and
  `ruin view --color-vision deuteranopia` shows a page as a color-blind player sees it.

**Not there yet:** screen readers in macroquad, Lumina, audio plugins and on consoles, plurals and dates in
translations, and Windows' contrast themes.

**Not tried yet:** Orca is the only screen reader we've listened to. Godot's is told what's on a page as well, but no test
reads one there. If you use NVDA, Narrator, VoiceOver, TalkBack, a switch or a braille display,
[say how it went](#tried-by-humans). We'd rather hear that it's bad than guess that it's good.

## Tried by humans

Tests can say that Ruin works somewhere, but not whether it's any good there. So people rate it. Used it in one of these
places? Click the blue words under it and say how it went. A place's stars open its reviews:

<table>
<tr>
<td rowspan="2"><b>🖥️ Computers</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux with no desktop<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Phones and tablets</b></td>
<td nowrap>Android app<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone or iPad app<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS app<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 The web</b></td>
<td nowrap>Browser on a computer<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Browser on a phone or tablet<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Game engines</b></td>
<td nowrap>Unreal Engine<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Unreal%20Engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/unreal-stars-dark.svg"><img alt="Rating for Unreal Engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/unreal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Unreal%20Engine&amp;place=Unreal%20Engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/unreal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/unreal-rate.svg"></picture></a></td>
<td nowrap>Unity<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Unity%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/unity-stars-dark.svg"><img alt="Rating for Unity" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/unity-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Unity&amp;place=Unity"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/unity-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/unity-rate.svg"></picture></a></td>
<td nowrap>Godot<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Godot%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/godot-stars-dark.svg"><img alt="Rating for Godot" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/godot-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Godot&amp;place=Godot"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/godot-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/godot-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Bevy<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Bevy%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/bevy-stars-dark.svg"><img alt="Rating for Bevy" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/bevy-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Bevy&amp;place=Bevy"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/bevy-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/bevy-rate.svg"></picture></a></td>
<td nowrap>Lumina<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lumina%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lumina-stars-dark.svg"><img alt="Rating for Lumina" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lumina-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lumina&amp;place=Lumina"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lumina-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lumina-rate.svg"></picture></a></td>
<td nowrap>macroquad<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macroquad%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macroquad-stars-dark.svg"><img alt="Rating for macroquad" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macroquad-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macroquad&amp;place=macroquad"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macroquad-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macroquad-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Your own engine<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Other languages</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua or LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# without an engine<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 In other programs</b></td>
<td nowrap>Audio plugin<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Overlay in OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 TVs</b></td>
<td nowrap>Android TV or Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 E-readers</b></td>
<td nowrap>reMarkable or Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Watches and cars</b></td>
<td nowrap>Wear OS watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive car<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Headsets</b></td>
<td nowrap>VR headset's browser<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Smart glasses</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Handheld consoles</b></td>
<td nowrap>Nintendo DS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Nintendo%20DS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/nds-stars-dark.svg"><img alt="Rating for Nintendo DS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/nds-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Nintendo%20DS&amp;place=Nintendo%20DS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/nds-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/nds-rate.svg"></picture></a></td>
<td nowrap>Nintendo 3DS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Nintendo%203DS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/3ds-stars-dark.svg"><img alt="Rating for Nintendo 3DS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/3ds-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Nintendo%203DS&amp;place=Nintendo%203DS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/3ds-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/3ds-rate.svg"></picture></a></td>
<td nowrap>PS Vita<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20PS%20Vita%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vita-stars-dark.svg"><img alt="Rating for PS Vita" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vita-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20PS%20Vita&amp;place=PS%20Vita"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vita-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vita-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Sony PSP<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Sony%20PSP%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/psp-stars-dark.svg"><img alt="Rating for Sony PSP" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/psp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Sony%20PSP&amp;place=Sony%20PSP"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/psp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/psp-rate.svg"></picture></a></td>
<td nowrap>Linux retro handheld<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Tiny things</b></td>
<td nowrap>Embedded Linux device<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Embedded%20Linux%20device%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/embedded-stars-dark.svg"><img alt="Rating for Embedded Linux device" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/embedded-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Embedded%20Linux%20device&amp;place=Embedded%20Linux%20device"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/embedded-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/embedded-rate.svg"></picture></a></td>
<td nowrap>Playdate<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Playdate%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/playdate-stars-dark.svg"><img alt="Rating for Playdate" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/playdate-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Playdate&amp;place=Playdate"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/playdate-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/playdate-rate.svg"></picture></a></td>
<td nowrap>Game Boy Advance<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Game%20Boy%20Advance%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/gba-stars-dark.svg"><img alt="Rating for Game Boy Advance" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/gba-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Game%20Boy%20Advance&amp;place=Game%20Boy%20Advance"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/gba-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/gba-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Analogue Pocket<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Analogue%20Pocket%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/analogue-pocket-stars-dark.svg"><img alt="Rating for Analogue Pocket" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/analogue-pocket-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Analogue%20Pocket&amp;place=Analogue%20Pocket"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/analogue-pocket-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/analogue-pocket-rate.svg"></picture></a></td>
<td nowrap>ESP32<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20ESP32%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/esp32-stars-dark.svg"><img alt="Rating for ESP32" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/esp32-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20ESP32&amp;place=ESP32"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/esp32-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/esp32-rate.svg"></picture></a></td>
<td nowrap>Raspberry Pi Pico<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Raspberry%20Pi%20Pico%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/pico-stars-dark.svg"><img alt="Rating for Raspberry Pi Pico" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/pico-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Raspberry%20Pi%20Pico&amp;place=Raspberry%20Pi%20Pico"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/pico-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/pico-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Flipper Zero<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Flipper%20Zero%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/flipper-stars-dark.svg"><img alt="Rating for Flipper Zero" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/flipper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Flipper%20Zero&amp;place=Flipper%20Zero"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/flipper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/flipper-rate.svg"></picture></a></td>
<td nowrap>TI-89<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20TI-89%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ti89-stars-dark.svg"><img alt="Rating for TI-89" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ti89-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20TI-89&amp;place=TI-89"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ti89-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ti89-rate.svg"></picture></a></td>
<td nowrap>NumWorks<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20NumWorks%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/numworks-stars-dark.svg"><img alt="Rating for NumWorks" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/numworks-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20NumWorks&amp;place=NumWorks"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/numworks-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/numworks-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Pebble<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Pebble%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/pebble-stars-dark.svg"><img alt="Rating for Pebble" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/pebble-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Pebble&amp;place=Pebble"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/pebble-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/pebble-rate.svg"></picture></a></td>
<td nowrap>Electronic paper<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* means that Ruin has only run there in an emulator, a simulator or a virtual machine, if at all. The
first person to rate it there changes that.

Each account counts once per place, with its newest rating, for six months. Read [what people
said](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), good and bad, or [the same table in
words](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

## Fast and measured

How long does it take to finish drawing a frame? In **CPU mode**, CI runs each scene on one Linux machine per release.
Ruin draws directly on the CPU. Dear ImGui, egui and RmlUi use software graphics drivers on that
CPU. The runner's CPU can change between releases.

Each cell shows the latest median in microseconds and how long it took compared with the fastest time
in that row. **1× is fastest. 2× takes twice as long.** The multipliers turn from green to yellow as the
gap grows. The line below tracks that library over releases. Down is faster. A dash means there’s no result.
**Nothing changed** has no multipliers: Ruin checks for changes, finds none and draws nothing.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Pick **Version** in the [performance history](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title)
to look up a release, or **Hardware** to compare releases on one setup. See
[how each scene is measured](bench/README.md#completed-rendering-and-the-software-fallback) and the
[CPU time to prepare a frame](bench/README.md#frame-preparation).

**GPU mode is coming soon.** We haven’t built the [Linux profiling PC](bench/README.md#gpu-mode) yet.
We’ll measure the time to update and draw a frame offscreen separately from how long you wait to see a change
[on screen](bench/README.md#comparing-pages-on-screen).

<a href="bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

## Web standards

Browser makers share one set of tests for the web's standards, [web-platform-tests](https://github.com/web-platform-tests/wpt).
Ruin runs its CSS tests that need no JavaScript: each is a page that must come out the same, pixel for pixel, as a second
page written with simpler CSS. On January 1, 2027 Ruin passed **16,166 of 21,317**, or 76%. That's 827 of 933 for
flexbox, 395 of 487 for backgrounds and 1,378 of 1,678 for grid. The tests cover all of CSS, and so also what Ruin lacks,
such as page breaks.

The [results for each part of CSS](https://azazel-labs.github.io/Ruin/conform/#standards) come from a new run each time
`main` changes, and a nightly check fails when a test that passed no longer does.

The [compatibility report](https://azazel-labs.github.io/Ruin/conform/#compatibility) lists every CSS property,
selector, at-rule and function the W3C defines, whether Ruin supports it, and whether every major browser ships
it.

## Learn more

- [Getting started](docs/start.md): from an empty folder to a window with working UI, and which way of writing it to pick.
- [API docs](https://docs.rs/ruin): every Rust type and method, with examples.
- [All the docs](docs/README.md), by subject.
- [Using Ruin](docs/guide.md): the Rust API, immediate mode, widgets, data binding, effects, embedding from C,
  and the development tools.
- [Design](docs/design.md): the plan, the CSS subset and what differs from a browser today.
- [Engines](docs/engines.md), [pages in a 3D world](docs/world.md), [input](docs/input.md), [threads and jobs](docs/jobs.md),
  [the inspector](docs/inspector.md) and [localization](docs/localization.md).
- [Changelog](CHANGELOG.md).
- [Contributing](CONTRIBUTING.md), and [reporting a security problem](SECURITY.md) privately.
- Questions, ideas or something you made with it: [come say hi on Discord](https://discord.gg/utUp8xXV9e).

## License

[MIT-0](LICENSE): use it for anything, no attribution required. If you'd like to mention Ruin in your game's credits
anyway, the [press kit](https://azazel-labs.github.io/Ruin/press/) has the logo and lines to paste.

The built-in Inter font is under the SIL Open
Font License ([`crates/ruin/fonts/Inter-OFL.txt`](crates/ruin/fonts/Inter-OFL.txt)), as is STIX Two Math, which
formulas are set in ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](crates/ruin/fonts/STIXTwoMath-OFL.txt)). The
layout test pages are Taffy's, under its MIT license ([`conform/taffy/LICENSE`](conform/taffy/LICENSE)), and
their Ahem font is in the public domain ([`conform/fonts/COPYING`](conform/fonts/COPYING)).
[Notices.md](Notices.md) lists the rest.
