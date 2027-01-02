<!-- From README.md 651c4805eb455521b33d26290919225569d222c0, 2027-01-01. Correct the words here freely; scripts/readme_languages.py keeps them when README.md changes. -->

<!-- languages -->
<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.zh-Hans.md">简体中文</a> ·
  <a href="README.zh-Hant.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.fr.md">Français</a> ·
  <b>Deutsch</b> ·
  <a href="README.it.md">Italiano</a> ·
  <a href="README.pl.md">Polski</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.bn.md">বাংলা</a> ·
  <a href="README.ta.md">தமிழ்</a> ·
  <a href="README.ur.md">اردو</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> Diese Seite ist eine maschinelle Übersetzung der [englischen README](../../README.md) vom 2027-01-01. Bei Abweichungen gilt die englische. Fehler gefunden? [Sag uns Bescheid](https://github.com/Azazel-Labs/Ruin/issues) oder korrigiere diese Seite.

<img alt="A poster drawn by Ruin: the word Ruin in heavy black type on cream under 'Leave a mark', the line 'UI for games, apps and gadgets. GPU, CPU, tinyU. Redrawn only where it changed. Write it your way:' over three tiles, HTML and CSS, immediate mode like ImGui, and declarative like Slate; on the right, on big tomato, cobalt, mustard and mint shapes, a pile of every kind of UI: a player's health bars, an inventory grid, a minimap, tabs, a chat bubble, a download ring, a frame-time stat, sliders and switches, a search field, a pause menu, a dropdown, a play button, a tooltip and an achievement toast, with a frosted glass PAUSED panel blurring what's under it and charts out of focus at the bottom of the pile" src="../../docs/readme/hero.png" width="100%">

<p align="center">
  <!-- Try it, and the proof -->
  <a href="https://azazel-labs.github.io/Ruin/playground/"><img alt="Try it in your browser" src="https://img.shields.io/badge/try_it-in_your_browser-ff8a3d?logo=webassembly&logoColor=white"></a>
  <a href="https://azazel-labs.github.io/Ruin/conform/#standards"><img alt="Web standards tests that Ruin passes" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fazazel-labs.github.io%2FRuin%2Fconform%2Fbadge.json"></a>
  <a href="https://azazel-labs.github.io/Ruin/history/"><img alt="Performance history" src="https://img.shields.io/badge/perf-measured_every_release-8a63d2"></a>
  <br>
  <!-- What it works with -->
  <a href="https://www.rust-lang.org"><img alt="Rust 1.93 or later" src="https://img.shields.io/badge/rust-1.93%2B-dea584?logo=rust&logoColor=white"></a>
  <a href="../../crates/ruin-capi/include/ruin.h"><img alt="C API" src="https://img.shields.io/badge/C%2FC%2B%2B-ruin.h-00599c"></a>
  <a href="https://azazel-labs.github.io/Ruin/playground/"><img alt="WebGPU and WebAssembly" src="https://img.shields.io/badge/web-WebGPU_%2B_wasm-005a9c?logo=webgpu&logoColor=white"></a>
  <br>
  <!-- The engines it draws in -->
  <a href="../../examples/unreal/README.md"><img alt="Unreal Engine" src="https://img.shields.io/badge/Unreal_Engine-5-0e1128?logo=unrealengine&logoColor=white"></a>
  <a href="../../examples/unity/README.md"><img alt="Unity 6" src="https://img.shields.io/badge/Unity-6-222c37?logo=unity&logoColor=white"></a>
  <a href="../../examples/godot/README.md"><img alt="Godot 4" src="https://img.shields.io/badge/Godot-4-478cbf?logo=godotengine&logoColor=white"></a>
  <a href="../../examples/bevy/README.md"><img alt="Bevy 0.20" src="https://img.shields.io/badge/Bevy-0.20-232326?logo=bevy&logoColor=white"></a>
  <a href="../../examples/macroquad/README.md"><img alt="macroquad 0.4" src="https://img.shields.io/badge/macroquad-0.4-3f5fbf"></a>
  <a href="../../examples/lumina/README.md"><img alt="Lumina 0.1" src="https://img.shields.io/badge/Lumina-0.1-1f2129?logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjkxIDkxIDMzMCAzMzAiPjxwYXRoIGZpbGw9IiNmZmYiIGQ9Ik0yNTEgOTRDMjQ5IDEyNSAyMTkgMTM1IDIxNyAxNjJDMjI2IDIxNSAyMjYgMjcwIDIxNyAzMjNDMjUwIDM0MyAzMTAgMzQyIDM1MiAzMzNDMzcyIDMyNSAzODcgMzA4IDM5MyAyODhDMzkwIDM1MCAzNTUgNDAwIDI5NyA0MTlDMzEyIDQxMSAzMjMgMzk3IDMyMiAzODRDMjkwIDM2NyAxODAgMzc1IDEzMCA0MTBDMTY1IDM1MCAxNzggMjYwIDE2NSAxNzhDMTYwIDE2MyAxMzAgMTcwIDExOSAxOTJDMTI1IDE2OCAxNDAgMTUyIDE2MCAxNDdDMTk1IDEzOCAyMjUgMTI1IDI1MSA5NHoiLz48L3N2Zz4%3D"></a>
  <br>
  <!-- The project -->
  <a href="https://github.com/Azazel-Labs/Ruin/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Azazel-Labs/Ruin?label=release&color=2ea44f"></a>
  <a href="https://github.com/Azazel-Labs/Ruin/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Azazel-Labs/Ruin/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="../../LICENSE"><img alt="License: MIT-0" src="https://img.shields.io/badge/license-MIT--0-blue"></a>
  <a href="https://discord.gg/utUp8xXV9e"><img alt="Chat on Discord" src="https://img.shields.io/badge/discord-join-5865F2?logo=discord&logoColor=white"></a>
</p>

<h3 align="center">UI für Spiele, Apps und Gadgets. GPU, CPU, tinyU. Neu gezeichnet nur dort, wo sich etwas geändert hat. Schreib sie wie im Web, wie mit imgui oder (so ungefähr) wie mit Slate. Sie muss nicht auf dem Game-/Main-Thread laufen, wird von der GPU gezeichnet, oder von der CPU, wenn du nichts anderes hast – und ist verdammt schnell.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Im Browser ausprobieren</b></a> ·
  <a href="#how-it-works-by-a-button">So funktioniert es, der Film</a> ·
  <a href="#see-it-in-action">In Aktion</a> ·
  <a href="#write-it-your-way">Schreib, wie du willst</a> ·
  <a href="#put-it-in-your-engine">In deiner Engine</a> ·
  <a href="#ui-for-everybody">UI für alle</a> ·
  <a href="#tried-by-humans">Von Menschen getestet</a> ·
  <a href="#fast-and-measured">Schnell</a> ·
  <a href="#web-standards">Webstandards</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Press Kit</a>
</p>

**Ruin** ist ein UI-System für Spiele und Apps. Du schreibst HTML und CSS, oder Rust im Immediate Mode, oder Retained-Widgets, oder alle drei auf einer Seite. Ruin legt die Seite nach den Regeln von CSS aus, zeichnet sie auf der GPU und erledigt danach nur noch die Arbeit, die eine Änderung braucht: Ein Hover zeichnet einen Button neu, ein Zähler setzt eine Textzeile neu, und ein Frame ohne Änderung kostet den Bruchteil einer Mikrosekunde.

Ruin sagt dir auch genau, was es nicht kann. Jede Eigenschaft, die es ignoriert, und jeder Wert, den es nicht lesen kann, wird zu einer Meldung mit Zeile, Spalte und Lösungsvorschlag. So erfährst du (oder [dein Coding-Agent](../../llms.txt)), was funktioniert, statt zu raten.

<a id="who-and-why"></a>

## Wer und warum???

Hi, ich bin [Nick](https://www.nickdarnell.com/), Mensch, und ich würde gern deine UI *ruinieren*. Ich bin seit rund 20 Jahren in der Spielebranche und schreibe Software (mit den Händen). Die meiste Zeit davon habe ich UI geschrieben, sehr, sehr viel UI. Mindestens zehn Jahre davon war ich bei Epic Games, wo ich lange an Slate gearbeitet und UMG entwickelt habe. Schau, wer je etwas so Komplexes wie ein Spiel gebaut hat, landet am Ende bei mindestens zwei UI-Systemen. Unreal hat Slate + SlateIM + UMG, Canvas-UI, Motion Graphics und eine WebView. Das sind ganz schön viele verschiedene UI-Systeme. Die meisten Spiele enden bei dem, was sie für ihre Spiel-UI nutzen, plus dear imgui fürs Debuggen oder für die UI ihres Editors. Bei Apps ist es ähnlich und doch anders: Sie sollen überall laufen und sich nativ anfühlen.

Für dieses Projekt habe ich mehrere Prototypen gebaut, und ein paar kleinere Teile wie [Glyphux](https://github.com/Azazel-Labs/Glyphux) habe ich behalten. Am Ende habe ich aber entschieden, HTML/CSS als Grundlage fürs Styling zu nehmen. Es ist erweiterbar, und seien wir ehrlich: In kaum etwas anderes ist so viel menschliche Arbeit und Diskussion geflossen, um einen Weg zu finden, alle Informationen im Web visuell zu vermitteln. Alles andere wäre nur eine schlechtere Version mit mehr eigenen Meinungen.

Aber wenn ich es NUR bei einer WebView oder etwas wie libRocket belassen hätte, wäre es bloß eine weitere UI-Engine geworden, neben der man irgendwann doch noch ein anderes UI-System für alles Übrige braucht.

So, da wären wir. Ich will versuchen, das letzte UI-System zu bauen, das du für dein Spiel oder deine App brauchst. Du brauchst eine Debug-UI? Kriegst du. 3D-Minimaps? Kriegst du. Eine schicke, stilisierte UI? Kriegst du. Richtig portabel? Kriegst du. Schnell? Kriegst du. Alle Sprachen der Welt? Kriegst du. Du willst starke eingebaute Debug-Werkzeuge, Widget-Reflektoren, Style-Debugger, Timeline-Rekorder, um Frames zu untersuchen? Kriegst du. UI für eingebettete Geräte? E-Book-Reader? VR? UI fürs Auto? Kriegst du.

Komm, mach mit, lass uns UI für immer *ruinieren*.

Moment, einen hab ich noch: Reparier’s nicht in der UI, *Ruin* it.

**Neuigkeiten** in Bildern. Die neuesten drei, und [alle Versionshinweise](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Warum Ruin

Ein UI-System für das HUD, die Debug-Panels, den Editor und die App, auf allem, wofür du veröffentlichst:

| | Wo es läuft |
|---|---|
| 🖥️ **Computer** | Windows, macOS und Linux, auch [Linux ganz ohne Desktop](../../examples/installer/README.md), für Kioske und Installationsprogramme |
| 📱 **Handys und Tablets** | [Android](../../docs/guide.md#an-android-app) und [iOS](../../docs/guide.md#an-ios-app), mit Tastatur, Zwischenablage, Schriften und Textgröße des Systems, [HarmonyOS](../../examples/harmony/README.md), bisher mit allem außer der Zwischenablage, dazu [Handys, auf denen Linux selbst läuft](../../examples/linux-phone/README.md), mit Phosh oder Plasma Mobile |
| 🌐 **Das Web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), mit WebGPU oder WebGL 2, oder ohne beide auf der CPU, dazu [Handys mit Tasten](../../examples/cloud-phone/README.md), die ihre Apps von den Servern von Cloud Phone bekommen |
| 🎮 **Spiel-Engines** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md) oder [deine eigene](../../docs/engines.md), aus Rust oder C |
| 📺 **Fernseher** | [Android TV, Google TV](../../examples/tv/README.md) und [Apple TV](../../examples/tv/README.md#on-an-apple-tv), vom Sofa aus, mit der Fernbedienung |
| 📖 **E-Reader** | [reMarkable und Kobo](../../examples/ereader/README.md), per Touch, in den 16 Graustufen ihrer Tinte |
| ⌚ **Uhren und Autos** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) und [Android Automotive](../../examples/car/README.md), per Touch, Krone oder Drehregler des Autos |
| 🥽 **Headsets** | [VR im Browser](../../docs/guide.md#in-a-headset), per Controller, Hand oder Kopfdrehung, und eine iPad-App in einem Fenster auf der [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), mit Blicken und Fingertipp |
| 👓 **Smarte Brillen** | [Meta Ray-Ban Display und die Even Realities G2](../../examples/glasses/README.md), in dünnen Lichtlinien, hinter denen nichts ist, per Wischen und mit einem Fingertipp |
| 🎹 **Audio-Plugins** | [VST3 und CLAP](../../examples/audio-plugin/README.md), im Fenster des Musikprogramms, mit Reglern, die an die Parameter des Plugins gebunden sind |
| 📟 **Terminals** | [In Zeichen](../../examples/terminal/README.md), oder in echten Pixeln, wo das Terminal Bilder anzeigt, auch über SSH |
| 👾 **Handheld-Konsolen** | [Nintendo DS](../../examples/nds/README.md), mit einer Seite auf jedem Bildschirm und einem Stift, [Nintendo 3DS](../../examples/3ds/README.md), mit echter Tiefe auf dem oberen, [PS Vita](../../examples/vita/README.md), per Touch und per Taste, [PSP](../../examples/psp/README.md), und [die von Anbernic und andere mit Linux](../../examples/handheld/README.md), über ihre eigenen Tasten, ohne Desktop und ohne GPU |
| 🎛️ **Stream Deck** | [Eine Seite hinter allen Tasten](../../examples/streamdeck/README.md): Was darauf ist, geht von Taste zu Taste weiter, und über USB geht nur, was sich geändert hat |
| 🕹️ **Winzlinge** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) und elektronisches Papier, [schlafend im Batteriebetrieb](../../examples/epaper/README.md) oder [unter dem Finger](../../examples/papers3/README.md): Die Seite wird im Voraus kompiliert, und das ganze Programm ist 46 bis 240 KB groß |

Die Handy-Apps, Fernseher, E-Reader, Uhren, Autos, Headsets, smarten Brillen, Handheld-Konsolen, das Stream Deck und Winzlinge sind bisher nur in Emulatoren und Simulatoren gelaufen, die Handys mit Tasten nur in einem Browser, der wie eines eingestellt war, und ein echtes Gamepad oder Steam Deck hat noch niemand ausprobiert. Du hast eins? [Erzähl uns, wie es lief](#tried-by-humans).

- ✍️ **Drei Schreibweisen, frei gemischt.** HTML und CSS für Bildschirme und Menüs, Immediate Mode für Debug-Panels und Werkzeuge, und Retained-Widgets mit einem beim Kompilieren geprüften `ui!`-Makro für Apps.
- 🔗 **Markup, das deinen Code aufruft.** `{money(gold)}` zeigt einen Wert, `{if ready}…{/if}` bestimmt, was erscheint, und `on:activated="{buy(item.id)}"` ruft deinen Handler auf, in Rust, C, C#, Lua, Python, Godot oder einem Skript ([so geht’s](../../docs/binding.md)).
- 📐 **Layout nach den Standards des Webs.** Flexbox, Grid, Floats, Positionierung und Inline-Text, gemessen an den Tests, die sich die Browserhersteller teilen. Ruin besteht fast drei Viertel der 21.317 CSS-Tests, die ohne JavaScript auskommen ([was sie abdecken](#web-standards)).
- ⚡ **Schnell, und zwar in jedem Frame.** Nur was eine Änderung erreicht, wird neu gestylt, ausgelegt oder gezeichnet. Transitions, Keyframes und 3D-Drehungen laufen nach der Uhr der GPU, ohne dass etwas neu ausgelegt wird. Ein Frame ohne Änderung braucht weniger als eine Mikrosekunde.
- 🎮 **Für Spiele gebaut.** Ruins eigenes Fenster [liest Gamepads](../../docs/guide.md#gamepads-in-the-window), und Seiten zeigen [die Tasten](../../docs/input.md#pictures-of-the-buttons) des Gamepads, das man gerade in der Hand hat. Im Splitscreen bekommt jeder eine eigene Textmarke und eine eigene Bildschirmtastatur, und `ruin check --deck` findet Text, der für ein Steam Deck zu klein ist. In deiner Engine kann Ruin dein Job-System und deinen Renderer nutzen.
- 🛰️ **UI, die in der Welt steht.** In [jeder Engine von oben außer macroquad](../../docs/world.md) kann eine Seite in der 3D-Szene hängen, direkt in deren Frame gezeichnet, ohne Textur dazwischen: scharf aus jeder Entfernung, um die Lesenden gebogen, mit abgehobenen Ebenen und den Dingen des Spiels davor. In Unreal kann ihr Hebel oder ihre Anzeige [ein echter Gegenstand in der Welt](../../examples/unreal/README.md#controls-the-game-draws) sein: [Cold Berth](../../examples/unreal/README.md#cold-berth) ist ein Spiel ganz ohne anderes HUD.
- 🏠 **Auf jedem System zu Hause.** Ein Stil, `ruin:native`, sieht aus wie Windows 11, macOS, GNOME, KDE, iOS oder Android, je nachdem, wo er läuft, und folgt dem Dunkelmodus. Screenreader lesen die Seite in Ruins Fenster vor, auf Computern und im Web. Oder du ignorierst das System und lässt sie aussehen wie nichts anderes.
- 🔌 **Keine GPU nötig.** Ruins CPU-Renderer zeichnet dieselben Seiten und zeichnet, wie der für die GPU, nur neu, was sich geändert hat. Ohne den GPU-Code gebaut passt er auch auf eingebettete Linux-Geräte: Kioske, Bedienfelder, kleine Boards.
- 🌍 **Echter Text.** Geformter Text, Seiten von rechts nach links aus demselben Stylesheet, farbige Emojis, Mathematik, MSDF-Text, der in jeder Größe scharf bleibt, und Text, der in jeder Sprache schrumpft oder wächst, bis er in seine Box passt.
- ✨ **Die schönen Sachen.** Backdrop-Blur, Filter, 3D-Transformationen und 3D-Ansichten, Rahmenbilder, SVG, Lottie, Verläufe, eigene GPU-Effekte, in Rust geschrieben und per CSS gesetzt, Docking, virtualisierte Tabellen mit 100.000 Zeilen und Drag-and-drop.
- 🔍 **Inspektor und Frame-Debugger eingebaut.** Drück Strg+Umschalt+W in einem Ruin-Fenster oder in deinem Spiel in einer der Engines oben, wähle ein Element und sieh seine Stile, seine Animationen und die Zeile Markup oder Code, die es erzeugt hat. Nimm die Frames rund um einen Ruckler auf und geh sie rückwärts durch, um zu sehen, was jeder gekostet hat, oder halte einen fest und spiel ihn Zeichenaufruf für Zeichenaufruf ab. Ein kleines Leistungs-Overlay zeigt die letzten 120 Frames und nennt das Element hinter dem letzten Neuaufbau, und `ruin capture` liest einen gespeicherten Frame oder eine Aufnahme später ein ([so geht’s](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Wie es funktioniert, erklärt von einem Button

<a href="https://azazel-labs.github.io/Ruin/film/#lang=de"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Film abspielen**](https://azazel-labs.github.io/Ruin/film/#lang=de): neunundzwanzig Minuten darüber, wie ein Button vom Markup zu Pixeln wird und ein Klick zurück zur Seite findet. Es ist kein Video. Ruin zeichnet jedes Bild, während du zuschaust, und der Film, sein Erzähler, seine Geräusche und der Player sind [eine einzige HTML-Datei](../../examples/film/player), die keine andere braucht.

<a id="see-it-in-action"></a>

## In Aktion

In jedem Clip unten zeichnet Ruin selbst: eine Seite oder eine Rust-App, bedient wie von einem Menschen, mit Zeiger, Tasten und Tippen, und Bild für Bild aufgenommen.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>Layout nach den Regeln von CSS</b>: Flex-Umbrüche, Grids und Text, in jeder Breite neu ausgelegt (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Responsive Grids</b>: Media Queries, Spans und <code>order</code> bringen ein Live-Dashboard von vier Spalten auf eine, und seine Balken bewegen sich dabei durchgehend auf der GPU (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100.000 Zeilen</b> im Immediate Mode, immer nur ein Bildschirm voll auf einmal: sortieren, Spaltenbreite ändern, filtern und auswählen (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>Ein Spiel-HUD, das nie stillsteht</b>: Balken, Abklingzeiten, ein Radar mit 2.400 Punkten, Gegner und Schadenszahlen, Tausende Elemente, die die App in jedem Frame über Ruins schnelle Wege schreibt, und ein Pausenmenü für Pfeiltasten oder Steuerkreuz, über einer Welt, die das Spiel selbst in ein Canvas zeichnet, in einem Shader-Durchgang (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14.400 Animationen auf einmal</b>: 4.800 Kacheln drehen sich, wechseln die Farbe und blenden aus, nach der Uhr der GPU, und nichts wird dabei neu ausgelegt (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Felder und Fokus</b>: hovern, drücken, tippen, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ live</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>Ein Spielmenü</b>, mit Maus und mit Tasten, so wie es das Steuerkreuz eines Gamepads täte (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Drag-and-drop</b> ohne Code: <code>draggable</code>, <code>dropzone</code> und <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ live</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Alle Bedienelemente</b>, ein Stylesheet aus Tokens (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>Von rechts nach links</b> aus demselben Stylesheet: Logische Eigenschaften (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) folgen <code>direction</code>, und arabischer Text wird geformt und umgeordnet (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>Modernes CSS, kein Code</b>: <code>:has(input:checked)</code> gestaltet jede Karte, den Zähler und den Button danach, was angehakt ist, jede Farbe ist <code>oklch()</code> oder mit <code>color-mix()</code> und relativen Farben daraus gemacht, und die Regeln sind verschachtelt (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container Queries</b>: eine Einheitenkarte, drei Layouts, jedes von <code>@container</code> nach der Breite des Panels gewählt, in dem sie liegt, statt nach der des Fensters, und dazu ein Einklappen, das <code>:has()</code> an einer Checkbox auslöst und die Truppliste mit einer <code>width</code>-Transition schiebt, während die Karten unterwegs ihr Layout wechseln (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Flex-Transitions</b>: eine Heldenauswahl aus Inline-SVG-Silhouetten mit <code>drop-shadow</code>-Leuchten, bei der Hovern <code>flex-grow</code> überblendet; jedes Panel skaliert seinen Namen mit <code>cqi</code>-Einheiten und zeigt beim Breiterwerden über <code>@container</code> seine Werte, alles mitten in der Bewegung; die Wahl eines Helden ist ein Radiobutton und <code>:has()</code>, kein Code (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Layout-Transitions</b>: Jede Zeile merkt sich ihren Platz in jeder Sortierung als Custom Property, und ihr <code>top</code> folgt der gewählten; <code>top</code> hat eine Transition, also wird die Seite in jedem Frame neu ausgelegt und die Zeilen gleiten an ihre neuen Plätze, mit einem Radiobutton und <code>:has()</code> und ohne Code (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Gamepad-Navigation</b>: <code>navkeys="dpad"</code> läuft mit hoch und runter durch eine Einstellungsliste, vorbei an Slidern, Radiobuttons und einem Dropdown, die links und rechts annehmen, und Enter legt einen Schalter um; Vorschau und Hilfe antworten über <code>:has()</code>, ohne Code (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Tastaturen im Splitscreen</b>: Vier Leute durchsuchen gleichzeitig jeweils ihr eigenes Lager mit eigenem Gamepad und eigener Bildschirmtastatur, in QWERTY, AZERTY, einem Raster von A bis Z und einem fürs Steuerkreuz angelegten Raster, ganz ohne Systemtastatur; jede Tastatur bleibt in der Ansicht ihres Spielers (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Anchor Positioning</b>: Jeder Tooltip und jedes Menü wird mit <code>position-area</code> an seinem Slot platziert und klappt mit <code>position-try-fallbacks</code> an den Rändern um, und eine Markierung folgt ihrer Quest, während das Log scrollt, von <code>position-visibility</code> versteckt, sobald die Quest außer Sicht ist, ohne Code (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Text, der passt</b>, in jeder Sprache: <code>text-fit: shrink</code> macht jede Beschriftung gerade klein genug für ihren Button, <code>text-fit: grow</code> macht den Titel so groß, wie er breit sein darf, und Ruins eigenes <code>text-fit: shrink box</code> bricht den Tipp in der Größe neu um, die in seine Box passt (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Immediate Mode</b>, geschrieben wie ImGui (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ live</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Retained-Widgets</b> mit dem <code>ui!</code>-Makro und Datenbindung (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>Ein Spiel-Editor</b> im Immediate Mode: Baum, Dropdowns, Menüs und ein Inspektor, der <a href="../../docs/properties.md">aus einem Struct</a> entsteht (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ live</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Keyframes und Transitions</b> nach der Uhr der GPU, nichts wird neu ausgelegt (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Registrierte Custom Properties</b> (<code>@property</code>) haben Transitions und Animationen, sodass sich der Winkel eines Verlaufs oder der Fortschritt eines Rings weich bewegt (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>3D-Transformationen</b> in Perspektive, mit Flächen, die verschwinden, wenn sie weggedreht sind (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Perspektive</b>: Jedes in 3D gedrehte Cover wird direkt durch seine Projektion gezeichnet, sodass Titel und Bilder in jeder Tiefe scharf bleiben; wohin sich jedes dreht, ergibt sich aus seinem Platz neben dem gewählten, über <code>:has()</code> und Geschwister-Kombinatoren, und sie gleiten mit einer <code>transform</code>-Transition dorthin (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D-Ansichten</b>: Die Box eines Elements bekommt eine eigene Kamera, und ein paar Zeilen Rust zeichnen in jedem Frame Ringe, Bögen, Scheiben und Pfeile hinein, aus jedem Winkel exakt projiziert; Klicks treffen die Form darunter, und die Rufzeichen sind einfaches Markup, an Punkten der Szene festgemacht (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Beleuchtete Kugeln und Kapseln</b>: In einer 3D-Ansicht ist eine Kugel ihr exakter Umriss, gefüllt mit einem Verlauf, der sie von einem Licht aus schattiert, samt Glanzpunkt, und eine Kapsel ist quer wie ein Stab schattiert; eine kleine Rust-App sortiert die Atome und Bindungen von Koffein von hinten nach vorn und zeichnet sie in jedem Frame, und die Beschriftung über dem gewählten Atom ist daran festgemachtes Markup (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>Eine ganze Insel als eine Karte</b>: Eine 3D-Ansicht reicht von der Küste bis zu den Straßen, ohne Laden dazwischen. Eine Rust-App erzeugt die Insel und übergibt sie als Modelle, die auf der GPU bleiben, grobe in der Ferne und feinere in der Nähe; Namen und Symbole sind am Boden festgemachtes Markup und machen einander Platz, und das Navi findet nach einem falschen Abzweig einen anderen Weg. Bedienbar mit Maus, Fingern oder Gamepad (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Boden zum Graben</b>: Voxel-Gelände in einer 3D-Ansicht, dessen Oberfläche mit Marching Cubes gefunden wird, also mit Höhlen und Überhängen und trotzdem glatt. Graben, Aufschütten und Glätten bauen nur den Teil neu, den sie berühren (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Beute-Namen, die stillhalten</b>: Jeder Name ist ein Button, den die App anlegt, wenn ein Gegenstand fällt, und in einer 3D-Ansicht über ihn setzt. Er nimmt den nächsten freien Platz und behält ihn, während die Kamera der Figur folgt; hebst du etwas auf, rührt sich kein anderer Name. Die Platzierung ist eine kleine eigene Datei, die du dir ausleihen kannst (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>Eine Visual Novel, getippt</b>: Jeder Buchstabe erscheint nach seiner eigenen Animationsverzögerung, also kostet eine Zeile beim Tippen nichts außer der Uhr, und die Figuren reagieren, wenn das Tippen das Wort erreicht, das sie dazu bringt. Auch die Geschichte ist Markup, auf Englisch, Deutsch und Arabisch, mit Antworten zur Wahl und zwei Enden; eine kleine Rust-App liest sie (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Verdeckte Linien, verblasst</b>: In einer 3D-Ansicht verdecken gefüllte Kugeln und Kapseln die Linien dahinter, und Ruin teilt jede Linie, jeden Ring und jede Bahn dort, wo sie außer Sicht gerät, und zeichnet diesen Teil blass, sodass die Rückseite des Planeten und die Bahnen dahinter noch lesbar sind; die Namen der Monde sind in 3D gesetzter Text (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Clip-Path-Formen</b>: <code>polygon()</code>, <code>circle()</code> und <code>inset()</code>, im Shader für jedes Pixel exakt berechnet, scharf in jeder Größe, ohne Masken; die zwölf Punkte des Emblems liegen auf registrierten Custom Properties, also verwandelt es sich per Transition von Form zu Form (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Docking</b>: Zieh einen Tab an den Rand eines Panels, um es zu teilen, zwischen dessen Tabs, um ihn dort einzureihen, oder in sein eigenes Panel, um es in einem Fenster schweben zu lassen, das du verschieben und vergrößern kannst; das Layout ist ein Wert, den die App behält und als eine Zeile Text speichert (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>Der Widget-Inspektor</b>: Strg+Umschalt+W in jedem Ruin-Fenster, oder über die C-API in dem eines Spiels. Wähle ein Element und sieh seine Box, wo es geschrieben wurde, seine Stile, seine Kaskade und seine Animationen, am Rand angedockt oder schwebend als Fenster, das du verschieben und vergrößern kannst (<a href="../../docs/inspector.md">Inspektion</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Er kennt deinen Code.</b> In einer UI aus Rust oder C zeigt der Inspektor die Zeile, die jedes Widget erzeugt hat. Zeig auf die App, und er folgt; klick auf eine Zeile, um sie in deinem Editor zu öffnen, oder filtere nach einer, um alles zu finden, was sie erzeugt hat (<a href="../../docs/inspector.md#where-code-built-a-widget">Codestellen</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: Ein Aufruf gestaltet alle Bedienelemente um, vom dichten Editor bis zum Spiel-HUD über der Szene (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ live</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
<b>Lottie</b>-Animationen, als Element (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ live</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Backdrop-Filter</b>: Unschärfe und Sättigung, animiert (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Effekte in Rust</b>, mit einem Namen registriert und per CSS gesetzt: <code>effect: lightning</code>, mit Custom Properties für Farbe, Anzahl und Reichweite, die Transitions weich überblenden (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ live</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Mischmodi</b>: alle sechzehn <code>mix-blend-mode</code>-Werte von CSS, von multiply bis luminosity, auf GPU und CPU gleichermaßen (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ live</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Schreib, wie du willst

Neu hier? [Erste Schritte](../../docs/start.md) hat für jede dieser Arten ein ganzes Programm zum Kopieren.

**HTML und CSS**, beim Bearbeiten live neu geladen, mit CSS nach Webstandard, wo Ruin es unterstützt:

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

Um es zu sehen, speichere es als `menu.html` und öffne es mit dem Befehl `ruin`, den [Rust](https://rustup.rs) ab Version 1.93 installiert:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Unter Linux installiere zuerst die Header von libudev (`apt install libudev-dev` oder `dnf install systemd-devel`): Damit liest das Fenster Gamepads.

Oder bearbeite eine Seite [in deinem Browser](https://azazel-labs.github.io/Ruin/playground/), ganz ohne Installation. In einer Rust-App ist es eine Zeile:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Immediate Mode**, geschrieben wie Dear ImGui. Ein Frame, der dieselbe UI aufbaut, ändert nichts:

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

**Retained-Widgets**, die deinen Daten folgen, und Fehler fallen schon beim Kompilieren auf:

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

<a id="put-it-in-your-engine"></a>

## In deiner Engine

Für Unreal, Unity, Godot, Bevy, macroquad und Lumina gibt es bei [jedem Release](https://github.com/Azazel-Labs/Ruin/releases/latest) ein Plugin zum Herunterladen: Entpacke es und starte sein `setup.bat` oder `setup.sh` mit dem Ordner deines Spiels. Es installiert Rust, falls du es brauchst, baut aus dem Quellcode und legt das Plugin dorthin, wo die Engine sucht.

- **Rust:** eine Crate, `ruin`, mit Fenster, GPU-Renderer und jedem Frontend hinter einem eigenen Feature. Ohne sie wird überhaupt kein GPU- oder Fenstercode kompiliert.
- **Dein eigener Renderer:** Lies Ruins Display-Liste oder das Delta jedes Frames und zeichne es auf deine Art.
- **C und C++:** Binde eine Bibliothek ein, ruf sie einmal pro Frame auf und zeichne mit einem Shader, was sie zurückgibt, wie bei Dear ImGui. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) wird generiert und in der CI geprüft.
- **C# und Unity:** P/Invoke-Bindings der gesamten C-API, zusammen mit dem Header generiert und in der CI getestet ([Doku](../../docs/csharp.md)), und eine Unity-Komponente, die eine Seite zeigt ([Beispiel](../../examples/unity/README.md)).
- **Lua:** eine Seite, die eine einfache Lua-Tabelle zeigt, für LuaJIT und LÖVE, über die gesamte C-API ([Doku](../../docs/lua.md)).
- **Swift:** ein Element einer Seite als Wert, mit allem, was dazugehört, über die gesamte C-API ([Doku](../../docs/swift.md)), und eine [Apple-Watch-App](../../examples/apple-watch/README.md).
- **Python:** Fenster und Bilder, deren Werte gewöhnliche Listen, Dicts und Dataclasses sind, mit Dekoratoren für das, was die Seite aufruft ([Doku](../../docs/python.md)).
- **Jede andere Sprache:** Die C-API ist in einer JSON-Datei beschrieben, aus der sich ein Wrapper generieren lässt ([Anleitung](../../docs/other-languages.md)).
- **Eine ganz eigene Schreibweise:** Der Abgleich jeder neuen Fassung mit der vorigen ist in Rust und C öffentlich, sodass ein Spiel seine eigene Sprache haben kann. Das Beispiel ist HTML und CSS, gemischt mit Lua ([Anleitung](../../docs/front-ends.md)).
- **Godot 4:** ein `RuinView`-Node, gezeichnet von Godots eigenem `RenderingDevice`, über deiner 3D-Szene, und `RuinPage`, dasselbe in C# ([Beispiel](../../examples/godot/README.md)).
- **Bevy 0.20:** eine `RuinPage`-Komponente, gezeichnet auf Bevys eigenem GPU-Gerät, mit Klicks als Bevy-Events ([Beispiel](../../examples/bevy/README.md)).
- **Unreal Engine 5:** ein `URuinView`, in Rust geschrieben mit [Ferreal](https://github.com/Azazel-Labs/Ferreal), gezeichnet von Ruins eigenem Shader auf Unreals GPU ([Beispiel](../../examples/unreal/README.md)). Ein Plugin nur in C++ nimmt stattdessen eine fertig gebaute Bibliothek und braucht kein Rust ([so geht’s](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** eine Seite über dem Fenster oder in einer Welt stehend, gezeichnet vom Vulkan-Renderer einer C++-Engine über die C-API, mit Shadern in Slang ([Beispiel](../../examples/lumina/README.md)).
- **macroquad 0.4:** eine `RuinPage`, die du in deiner Spielschleife aktualisierst und zeichnest, auf Computern, in Browsern und auf Handys ([Beispiel](../../examples/macroquad/README.md)).
- **Audio-Plugins:** eine Seite als Editor eines VST3- oder CLAP-Plugins, im Fenster des Musikprogramms, mit Reglern, die an die Parameter des Plugins gebunden sind ([Beispiel](../../examples/audio-plugin/README.md)).
- **Eingebettete Geräte:** Unter Linux mit X11 oder Wayland öffnet das Feature `window-software` ein Fenster, das allein die CPU zeichnet, ganz ohne wgpu im Build. Es braucht Rusts Standardbibliothek und ist also für Boards mit einem Betriebssystem gedacht, nicht für nackte Mikrocontroller. Ein Canvas, das dein eigener GPU-Shader zeichnet, braucht weiterhin eine GPU.
- **Linux ohne Desktop:** ein Installationsprogramm, ein Kiosk oder ein Bedienfeld, ohne X11 oder Wayland. Mit dem Feature `linux-console-kms` kommt die Seite direkt auf den Bildschirm (KMS), und Ruin liest Tastatur, Maus und Touchscreen selbst ([Beispiel](../../examples/installer/README.md), [so geht’s](../../docs/guide.md#on-linux-without-a-desktop)). Überall sonst zeichnest du mit `ruin::paint::cpu::Renderer` in den Speicher und kopierst die RGBA8-Pixel auf deinen Bildschirm.
- **Linux-Retro-Handhelds:** ein Spielestarter für Geräte wie die von Anbernic, von der CPU direkt in den Framebuffer des Kernels gezeichnet und mit den Tasten des Handhelds bedient. Eine virtuelle Maschine mit dem gleichen Prozessor spielt ihn jede Nacht, auf einem echten lief er noch nicht ([Beispiel](../../examples/handheld/README.md)).
- **Linux-Handys:** dasselbe Fenster auf einem Handy mit Phosh oder Plasma Mobile, im Aussehen dieses Handys und mit seiner eigenen Tastatur. Es läuft jede Nacht auf virtuellen Handys, auf einem echten lief es noch nicht ([Beispiel](../../examples/linux-phone/README.md), [so geht’s](../../docs/guide.md#a-linux-phone-app)).
- **Ein Terminal:** dieselbe Seite, gezeichnet aus Text, Rahmen und Blockzeichen, mit Maus, auch über SSH, oder in echten Pixeln, wo das Terminal Bilder anzeigt ([Beispiel](../../examples/terminal/README.md), [so geht’s](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** eine Seite hinter allen fünfzehn Tasten, wobei verborgen bleibt, was zwischen ihnen liegt, und über USB geht nur, was sich geändert hat. Sie läuft mit einem virtuellen, das Linux für angeschlossen hält, und ist noch nicht auf einem echten gelaufen ([Beispiel](../../examples/streamdeck/README.md)).
- **Nintendo DS:** ein Xylophon mit einer Seite auf jedem Bildschirm, mit dem Stift angetippt, dessen Seiten [im Voraus kompiliert](../../examples/small/README.md) sind, in 239 KB. Ein Emulator spielt es jede Nacht, mit Bild und Ton, und auf der Konsole selbst ist es noch nicht gelaufen ([Beispiel](../../examples/nds/README.md)).
- **Nintendo 3DS:** ganz Ruin, auf der CPU gezeichnet und vom Grafikchip der Konsole auf beide Bildschirme gebracht, auf den oberen mit Tiefe. Ein Emulator spielt es jede Nacht, und auf der Konsole selbst ist es noch nicht gelaufen ([Beispiel](../../examples/3ds/README.md)).
- **PS Vita:** ganz Ruin, auf der CPU gezeichnet; Bilder, die gleiten und wachsen, übernimmt der Grafikchip der Konsole. Ein Emulator spielt es jede Nacht, und auf der Konsole selbst ist es noch nicht gelaufen ([Beispiel](../../examples/vita/README.md)).
- **Sony PSP:** ganz Ruin auf einer Konsole von 2004. Ein Emulator spielt es jede Nacht, und auf der Konsole selbst ist es noch nicht gelaufen ([Beispiel](../../examples/psp/README.md)).
- **Smarte Brillen:** die Seite als Licht über dem, was du siehst, auf Meta Ray-Ban Display (70 KB zum Herunterladen) und der Even Realities G2, die Bilder zeigt, die Ruin auf dem Handy zeichnet. Es läuft in Chrome in der Größe der Brille und in Evens Simulator und ist noch nicht auf echten gelaufen ([Beispiel](../../examples/glasses/README.md)).
- **Playdate:** eine Konsole, die für ganz Ruin zu klein ist. Deshalb [wird die Seite im Voraus kompiliert](../../examples/small/README.md), und Ruins Flexbox-Layout und ein kleiner Painter zeigen sie in 66 KB. Sie läuft in Panics Simulator und ist noch nicht auf einer Playdate gelaufen ([Beispiel](../../examples/playdate/README.md)).
- **Game Boy Advance:** auf dieselbe Art, in 91 KB, mit 60 Bildern pro Sekunde. Ein Emulator spielt es jede Nacht, und auf der Konsole selbst ist es noch nicht gelaufen ([Beispiel](../../examples/gba/README.md)).
- **Analogue Pocket:** auf dieselbe Art, mit 320 mal 240 Pixeln in 16-Bit-Farbe, auf openfpgaOS. Ein Emulator spielt es jede Nacht, und auf einem echten Pocket ist es noch nicht gelaufen ([Beispiel](../../examples/pocket/README.md)).
- **ESP32-C3:** ein Touchscreen an einem Chip mit 400 KB Speicher und ohne Betriebssystem, auf dieselbe Art gemacht, in etwa 125 KB. Es läuft jede Nacht in Espressifs Emulator und ist noch nicht auf einem echten ESP32-C3 gelaufen ([Beispiel](../../examples/esp32/README.md)).
- **ESP32:** derselbe Thermostat auf einem echten Board, dem ESP32-2432S028R oder „billigen gelben Display“, seit dem 29. Dezember 2026. Sein ganzer Touchscreen mit 320 mal 240 Pixeln lässt sich 61-mal pro Sekunde neu zeichnen, in 16-Bit-Farbe ([worauf es lief und was gemessen wurde](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** auf dieselbe Art, in weniger als 64 KB, davon 29 für Ruin, auf einem aufsteckbaren Bildschirm mit vier Tasten. Ein Emulator seines Chips führt es bei jeder Änderung aus, und auf einem echten Pico ist es noch nicht gelaufen ([Beispiel](../../examples/pico/README.md)).
- **Flipper Zero:** ein Würfelspiel auf 128 mal 64 Pixeln, die an oder aus sind, auf dieselbe Art gemacht, in 72 KB. Ein Emulator spielt es jede Nacht, und auf einem echten ist es noch nicht gelaufen ([Beispiel](../../examples/flipper/README.md)).
- **TI-89:** ein Periodensystem auf einem Grafikrechner von 1998, auf dieselbe Art gemacht für seinen 68000 und seine 256 KB Speicher. Ein Emulator spielt es jede Nacht, und auf einem echten ist es noch nicht gelaufen ([Beispiel](../../examples/calculator/README.md)).
- **NumWorks:** welche Note du in der Abschlussprüfung brauchst, auf einem Grafikrechner mit Farbbildschirm, auf dieselbe Art gemacht, in 66 KB. Der Simulator von NumWorks selbst führt es jede Nacht aus, und auf einem echten ist es noch nicht gelaufen ([Beispiel](../../examples/numworks/README.md)).
- **Elektronisches Papier:** ein Dashboard fürs Zuhause auf einem 7,5-Zoll-Panel, auf dieselbe Art gemacht, für einen ESP32-C3 im Batteriebetrieb, der zwischen den Aktualisierungen schläft. Ruin zeichnet mit den wenigen Tinten des Panels und frischt nur auf, was sich geändert hat. Es läuft in einem Simulator und ist noch nicht auf einem echten Panel gelaufen ([Beispiel](../../examples/epaper/README.md), [so geht’s](../../docs/guide.md#electronic-paper)).
- **E-Reader:** eine Lese-App für das reMarkable und die neueren von Kobo, deren Seiten in einer einzigen Aktualisierung ohne Aufblitzen umblättern und deren Tasten zuerst in Schwarzweiß antworten. Sie läuft auf einem emulierten reMarkable 2 mit dem System des Herstellers und ist noch nicht auf einem echten gelaufen. Für den Kobo wurde sie nur kompiliert, weil es für ihn keinen Emulator gibt ([Beispiel](../../examples/ereader/README.md)).
- **Elektronisches Papier, das sich bewegt:** eine Einkaufsliste für das M5Stack PaperS3, die unter dem Finger scrollt und weitergleitet. Das Programm steuert das nackte Panel selbst, und jeder Tintenpunkt dreht um, wo immer er gerade ist, ohne auf eine Aktualisierung zu warten. Es läuft auf einem simulierten Panel und ist noch nicht auf einem echten gelaufen ([Beispiel](../../examples/papers3/README.md)).
- **Pebble Time 2:** auf dieselbe Art, eine Uhren-App mit Touch in 57 KB. Sie läuft in Pebbles Emulator und ist noch nicht auf einer Uhr gelaufen ([Beispiel](../../examples/pebble/README.md)).
- **Apple Watch:** eine Seite in einer SwiftUI-App, von der CPU gezeichnet, da die Apple Watch Apps kein Metal gibt, und mit der Krone gescrollt. Sie ist in Apples Simulator gelaufen, aber noch nicht auf einer Uhr ([Beispiel](../../examples/apple-watch/README.md)).
- **Android TV und Google TV:** eine App, die zeigt, was läuft, und es abspielt, mit der Fernbedienung. Sie läuft jede Nacht in Googles TV-Emulator und ist noch nicht auf einem echten Fernseher gelaufen ([Beispiel](../../examples/tv/README.md), [so geht’s](../../docs/guide.md#a-tv)).
- **Apple TV:** dieselbe App, mit den Tasten der Fernbedienung und mit Wischen, schnellem Wischen und Kreisen auf ihrer Touch-Oberfläche. Ihre Tasten werden jede Nacht in Apples Simulator gedrückt, wo die CPU sie zeichnet. Das Zeichnen mit der GPU eines Apple TV und das Wischen auf einer echten Fernbedienung müssen noch ausprobiert werden ([Beispiel](../../examples/tv/README.md#on-an-apple-tv)).
- **Plattformen:** Die CI testet Ruin auf Windows (x86-64 und ARM), macOS (Apple-Chips und Intel), Linux (x86-64, 64-Bit- und 32-Bit-ARM, glibc und musl) und im Web. Jede Nacht lässt sie außerdem Apps in den Simulatoren für iPhone und Apple TV und in Androids Emulatoren für Uhren, Autos und Fernseher laufen. Für RISC-V-Linux und FreeBSD prüft sie nur, dass Ruin kompiliert. Ruin kann eine ganze App zeichnen, auf [Android](../../examples/android/README.md) und [dem iPhone](../../examples/ios/README.md), im Look des Handys, auf [einer Wear-OS-Uhr](../../examples/wear/README.md) und auf [dem Bildschirm eines Autos](../../examples/car/README.md). Die iPhone-App öffnet sich auch auf dem iPad und in einem Fenster auf der [Apple Vision Pro](../../docs/guide.md#an-ios-app). Dort ist sie in Apples Simulator gelaufen, aber noch nicht auf einer echten Vision Pro.
- **HarmonyOS:** eine App von der eigenen Art des Systems, ganz ohne Android: Die Seite reagiert auf Touch und nutzt die Tastatur des Handys, seine Schrift, seine Emojis und seinen Dunkelmodus. Sie läuft in einem Emulator von OpenHarmony, dem Open-Source-System unter HarmonyOS, und ist noch nicht auf einem Huawei-Handy gelaufen ([Beispiel](../../examples/harmony/README.md)).
- **Das Web:** derselbe Renderer als WebAssembly, mit WebGPU oder WebGL 2, oder ohne beide auf der CPU ([Playground](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** eine Kasse für einen Marktstand auf günstigen Handys mit Tasten, deren Apps in einem Browser auf einem Server laufen, der dem Handy schickt, was es zeichnen soll. Ruin hat die Seite und die Tasten als WebAssembly, und Text und Boxen des Browsers selbst zeigen sie, mit 240 mal 320 und 128 mal 160 Pixeln. Es läuft in Chrome, das wie das Handy eingestellt ist, und ist noch nicht auf Cloud Phone gelaufen ([Beispiel](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md) führt dich durch den Einbau von Ruin in deine eigene Engine, und [`docs/input.md`](../../docs/input.md) durch das Anschließen ihrer Eingaben.

In fünf Engines. Ruin zeichnet die Seite, und das Spiel macht den Rest:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, über der Third-Person-Vorlage</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, über Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, über der Demo Third Person Shooter</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, über Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, mit der Seite in der Welt, hinter dem Orrery, dem sie folgt</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
Noch einmal <b>Lumina</b>, mit HUD und Pausenmenü eines kleinen Spiels</td></tr>
</table>

Die ersten vier Demos stammen von ihren eigenen Machern: In der README jedes Beispiels steht, von wem, unter welcher Lizenz und wie du die Seite darüberlegst.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Skeuomorphe Bedienelemente aus den Meshes deines Spiels

Die Bedienelemente einer Seite müssen nicht auf der Seite sein. In [Cold Berth](../../examples/unreal/README.md#cold-berth), einem Unreal-Beispiel, ist der Laden ein Hologramm, und zwei seiner Bedienelemente sind Dinge auf dem Tresen: ein Hebel, der es dimmt, und ein großer Button zum Kaufen.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

Der Hebel und der Button sind Unreals eigene Meshes, mit dessen Licht und Schatten darauf. Zugleich sind sie ein einfacher Slider und ein einfacher Button im HTML des Ladens:

```html
<style>
  @property --in { syntax: "<number>"; inherits: false; initial-value: 0; }
  #dimmer { appearance: host(lever); }
  #pay { appearance: host(big-button); transition: --in 70ms; }
  #pay:active { --in: 1; }
</style>
<input id="dimmer" type="range" min="25" max="160" value="{light}">
<button id="pay" on:activated="{deal()}">Buy</button>
```

- **Ruin hat das Bedienelement.** `appearance: host(...)` sagt Ruin, dass es dort nichts malen soll. Es behält trotzdem den Wert des Sliders, kümmert sich um Hover, Drücken, Fokus, Maus und Gamepad und ruft das Spiel auf, wenn der Button gedrückt wird.
- **Unreal hat den Gegenstand.** Der Hebel schwenkt, wenn sich der Wert des Sliders ändert, und die Maus kann das Mesh selbst greifen.
- **CSS hat das Gefühl.** Wie schnell der Button einsinkt und wie er leuchtet, wenn er fokussiert oder gedrückt ist oder zu viel kostet, sind Custom Properties mit Transitions, die Unreal liest, während sie sich ändern.

Die Lichter am Rücken der Pilotenfigur funktionieren genauso: Sie sind Meshes am Anzug, beleuchtet von einer Seite, die die Gesundheit anzeigt. [Eigene zu bauen](../../examples/unreal/README.md#controls-the-game-draws) braucht eine Komponente und ein paar Zeilen C++, und [jede Engine](../../docs/engines.md#controls-the-engine-draws) kann dasselbe über Ruins API tun.

<a id="on-devices-large-and-small"></a>

## Auf großen und kleinen Geräten

Die kleinen, die Handys, die Uhren, ein Auto, ein Fernseher, ein E-Reader, ein Headset und Brillen, jeweils im Emulator oder Simulator aufgenommen, oder bei Metas Brille und Cloud Phone in Chrome in ihrer Größe:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux-Retro-Handheld</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Elektronisches Papier</b></td>
</tr>
</table>
<table>
<tr><td><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="400" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>Nintendo 3DS</b></td>
<td><a href="../../examples/vita/README.md"><img src="../../examples/vita/voyages.webp" width="480" alt="A row of postcards on the console's screen in the emulator: a finger swipes through them, a voyage is stamped SAILED, and the D-pad goes on to a market on a raft"></a><br>
<b>PS Vita</b></td>
</tr>
<tr><td align="center"><a href="../../examples/nds/README.md"><img src="../../examples/nds/xylophone.webp" width="230" alt="A toy xylophone on both screens in the emulator: a stylus taps notes into a grid on the lower one, and the bars on the upper one flash as they play them, faster and faster"></a><br>
<b>Nintendo DS</b></td>
<td><a href="../../examples/psp/README.md"><img src="../../examples/psp/market.webp" width="480" alt="A night market on the console's screen in the emulator: dumplings are bought at the food stall, a paper kite at the next one, and a comet jar and a paper fox among the charms"></a><br>
<b>Sony PSP</b></td>
</tr>
</table>
<table>
<tr><td width="26%"><a href="../../examples/esp32/README.md"><img src="../../examples/esp32/thermostat.webp" width="100%" alt="The thermostat in the simulator: a finger taps + twice and holds it, from 21.5° to 25.5°, then picks Away, which stops the heating, Night, and Home again"></a><br>
<b>ESP32-C3</b></td>
<td width="17%"><a href="../../examples/pebble/README.md"><img src="../../examples/pebble/today.webp" width="100%" alt="The app in the emulator: a finger flicks the list up, taps water three times and starts the tea, which counts down, and the buttons go back up to the steps"></a><br>
<b>Pebble Time 2</b></td>
<td width="14%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="100%" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>M5Stack PaperS3</b></td>
<td width="14%"><a href="../../examples/ios/README.md"><img src="../../examples/ios/settings.webp" width="100%" alt="An app's settings in the simulator: a finger flips two of them and drags the volume, and the page follows the phone to its dark appearance and back"></a><br>
<b>iPhone</b></td>
<td width="14%"><a href="../../examples/android/README.md"><img src="../../examples/android/settings.webp" width="100%" alt="The same settings in the emulator, in Android's look: a finger flips two of them and drags the volume, and the page follows the phone's dark theme"></a><br>
<b>Android</b></td>
<td width="15%"><a href="../../examples/harmony/README.md"><img src="../../examples/harmony/market.webp" width="100%" alt="A shopping list in the emulator: a finger puts the bread and the lemons in the basket, kiwis are typed on the system's keyboard and join the list, and Clear empties the basket"></a><br>
<b>HarmonyOS</b></td>
</tr>
</table>
<table>
<tr><td width="41%"><a href="../../examples/linux-phone/README.md"><img src="../../examples/linux-phone/diary.webp" width="100%" alt="A garden's diary on two virtual phones side by side, with Phosh and with Plasma Mobile, in the look of each: a finger opens it from its icon, turns the beans on and types a note on the phone's keyboard"></a><br>
<b>Linux-Handys</b></td>
<td width="30%"><a href="../../examples/cloud-phone/README.md"><img src="../../examples/cloud-phone/market-stall.webp" width="100%" alt="A till for a market stall on a small phone's screen: arrows move over the nine goods, number keys add mangoes, fish and more to the bill, a line of the bill goes down by one, 500 is given for 416, and the change is 84"></a><br>
<b>Cloud Phone</b></td>
<td width="30%"><a href="../../examples/ereader/README.md"><img src="../../examples/ereader/reading.webp" width="100%" alt="A reading app on an emulated reMarkable: a finger opens a book from the shelf, turns its pages, makes the letters larger from a menu and goes back to the shelf, with one flash along the way that clears the ghosts"></a><br>
<b>reMarkable</b></td>
</tr>
</table>
<table>
<tr><td><a href="../../examples/pico/README.md"><img src="../../examples/pico/tea-timer.webp" width="320" alt="A tea timer in the emulator: buttons pick Oolong and start it, the tea sinks in the cup as three minutes go by quickly, picking another tea says to stop it first, and at zero it says to take the leaves out"></a><br>
<b>Raspberry Pi Pico</b></td>
<td><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="380" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Stream Deck</b></td>
<td><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="320" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89</b></td>
</tr>
<tr><td><a href="../../examples/flipper/README.md"><img src="../../examples/flipper/five-dice.webp" width="320" alt="A game of five dice in the emulator, in black on orange: they tumble and stop at two pairs, two of them are kept and come down onto the table, the others are rolled twice more, and a new game starts"></a><br>
<b>Flipper Zero</b></td>
<td colspan="2"><a href="../../examples/pocket/README.md"><img src="../../examples/pocket/lantern-bay.webp" width="400" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, tips are turned off and on, the list scrolls to its end, the music goes down, and Select shows how long the longest frame took"></a><br>
<b>Analogue Pocket</b></td>
</tr>
<tr><td><a href="../../examples/numworks/README.md"><img src="../../examples/numworks/final-grade.webp" width="320" alt="The app in the simulator: marks are typed for homework, quizzes and the midterm, and the panel says what an A takes on the final. With the midterm counting for more it says 103, too late. With 88 on the midterm it says 93, and a 96 on the final makes it 91 overall: got it"></a><br>
<b>NumWorks</b></td>
</tr>
</table>
<table>
<tr><td width="34%"><a href="../../examples/glasses/README.md"><img src="../../examples/glasses/ray-ban.webp" width="100%" alt="A guide to the stars in lines of light on black: Orion is drawn line by line, a ring closes on Betelgeuse, and Cassiopeia, the Big Dipper, Cygnus and Scorpius follow"></a><br>
<b>Meta Ray-Ban Display</b></td>
<td width="66%"><a href="../../examples/glasses/README.md"><img src="../../examples/glasses/g2.webp" width="100%" alt="The same guide in the simulator, in shades of green with the constellation beside the words"></a><br>
<b>Even Realities G2</b></td>
</tr>
</table>
<table>
<tr><td width="48%"><a href="../../examples/car/README.md"><img src="../../examples/car/rest-stop.webp" width="100%" alt="A game of pairs in the emulator: a finger finds two tents, the car's control knob finds two waves, and the game turns dark with the car"></a><br>
<b>Android Automotive</b></td>
<td width="28%"><a href="../../examples/wear/README.md"><img src="../../examples/wear/clock.webp" width="100%" alt="A world clock in the emulator: the crown scrolls from the time down to Tokyo, a tap puts it under the time, another picks 24 hours, and the screen dims"></a><br>
<b>Wear OS</b></td>
<td width="24%"><a href="../../examples/apple-watch/README.md"><img src="../../examples/apple-watch/clock.webp" width="100%" alt="The same clock in the simulator: the crown scrolls down to Sydney, a tap puts it under the time, and another picks 24 hours"></a><br>
<b>Apple Watch</b></td>
</tr>
</table>
<table>
<tr><td width="54%"><a href="../../examples/tv/README.md"><img src="../../examples/tv/lamplight.webp" width="100%" alt="An app in Google's TV emulator: a remote goes along two rows of shows, with a large picture and the story of each above them, then plays one, winds it forward, pauses it and goes back"></a><br>
<b>Android TV und Google TV</b>, und dieselbe App läuft auf Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, wo sich das iPhone-Beispiel unverändert öffnet</td>
</tr>
</table>

Und in einem Terminal, erst in Zeichen, dann in den Pixeln, die manche Terminals anzeigen können. Das Programm kann auf einem anderen Rechner laufen, über SSH:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

Und unter Linux ganz ohne Desktop, wo der Seite der ganze Bildschirm, die Tastatur und die Maus gehören:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Um eine eigene App anzufangen:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitposts

Nichts davon hat irgendwer gebraucht. Trotzdem fängt jedes als Seite in HTML und CSS an, und nichts hier ist ein Mock-up.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>Ein Boss, den du in seinen eigenen Einstellungen besiegst</b>: Du bist ein Mauszeiger, und der Riese ist ein Einstellungsfenster mit Armen. Klettere hinauf, schalte <code>Armor</code> ab und stell <code>Target</code> auf <code>Itself</code>. Er wehrt sich mit Schütteln zum Rückgängigmachen, aber nach drei seiner eigenen Schläge darfst du seine <code>Size</code> herunterziehen, bis er etwa so groß ist wie du. Jedes Bedienelement an ihm funktioniert, in Unreal Engine 5, und es spielt ein Bot. Es war ein spaßiges Nebenprojekt, und es gibt keinen Download.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>Ein Speichermenü, an dem man sich den Zeh stoßen könnte</b>: Das Kassettendeck, die Kassetten und das Beschriftungsgerät sind Webseiten, und Unreal macht aus jeder Taste, jedem Buchstaben und jeder Spule darauf ein festes, beleuchtetes Ding. Wie dick eine Taste ist und wie tief sie einsinkt, sind Custom Properties, <code>--depth</code> und <code>--lift</code>, und Drücken ist schlicht <code>:active</code>. Tippe anderes CSS auf seine Karte, und die Tasten ändern sich beim Tippen. Ja, du musst zurückspulen (<a href="../../examples/unreal/README.md#magpie">das Beispiel</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40.000 Glühwürmchen, ein Menü</b>: Die Seite hat Buttons, Regler und Hover-Stile wie jede andere, und sie wird nie gezeichnet, nicht einmal als Bild. Unreal fragt Ruin, wo ihre Buchstaben und Linien sind, und jedes Glühwürmchen fliegt an seinen eigenen Platz darauf (<a href="../../examples/unreal/README.md#fireflies">das Beispiel</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ live</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox auf einem TI-89</b>, einem Grafikrechner von 1998. Ein Tastendruck dauert 1,2 Sekunden. Der Chemieunterricht dauert länger.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Eine Seite hinter fünfzehn Tasten</b>: Manche sehen ein Stream Deck. Wir sahen einen sehr kleinen Monitor hinter Gittern.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS in 3D, ohne Brille</b>: Ist der Regler eines Nintendo 3DS oben, steht das, was du ausgewählt hast, vor dem Hafen.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Weiches Scrollen auf elektronischem Papier</b>, das lieber stillhalten würde. Das Programm schiebt jeden Punkt Tinte selbst herum.</td></tr>
</table>

Die letzten vier sind bisher nur in Emulatoren und Simulatoren gelaufen, und auf einem virtuellen Stream Deck, das Linux für echt hält. Du hast eins davon? [Erzähl uns, wie es lief](#tried-by-humans). Und wenn du etwas Schlimmeres angestellt hast, [zeig es uns auf Discord](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## UI für alle

Ein Menü, das jemand nicht lesen, erreichen oder hören kann, ist eine verschlossene Tür. Hier steht, was sie heute öffnet, jeweils mit Tests dahinter, und was noch nicht.

- 🔊 **Screenreader.** Jede Seite sagt, was auf ihr ist: Namen, Rollen, Werte, Tabellen und was sich gerade geändert hat. Tests suchen all das in Chromes eigenem Accessibility-Baum und prüfen, was Unity, Unreal und Bevy gesagt bekommen. Orca, ein echter Screenreader, hat Seiten in Ruins Fenster unter Linux und in Chrome vorgelesen.
- ⌨️ **Keine Maus nötig.** Tab, die Pfeiltasten oder ein Gamepad gehen von Element zu Element, und wer sich einen Bildschirm teilt, hat jeweils einen eigenen Fokus.
- 🌍 **Die Sprachen deiner Spieler.** `{t('menu.start')}` in einer Seite fragt deinen Code nach den Worten, und die Seite wechselt die Sprache, während sie läuft. Dieselbe Seite geht von rechts nach links, Zeilen können aufrecht stehen, und Text kann schrumpfen, damit eine längere Übersetzung passt. [So geht’s](../../docs/localization.md)
- 🎚️ **Die eigenen Einstellungen der Spieler.** Wer sein System um weniger Bewegung oder mehr Kontrast gebeten hat, wird gehört, wie im Browser: `@media (prefers-reduced-motion: reduce)` funktioniert in Ruins Fenster und im Web. Das Fenster kennt auch die gewünschte Textgröße.
- 🔎 **Eine Prüfung vor dem Ausliefern.** `ruin check --access` findet Bedienelemente ohne Namen, zu blassen Text und zu kleine Buttons.

**Noch nicht da:** Screenreader in macroquad, Lumina, Audio-Plugins und auf Konsolen, Plurale und Datumsangaben in Übersetzungen, Zeilenumbrüche zwischen den Wörtern von Thai, Lao, Khmer und Birmanisch, und die Kontrastdesigns von Windows.

**Noch nicht ausprobiert:** Orca ist der einzige Screenreader, dem wir zugehört haben. Godots bekommt ebenfalls gesagt, was auf einer Seite ist, aber kein Test liest dort eine. Wenn du NVDA, Narrator, VoiceOver, TalkBack, einen Schalter oder eine Braillezeile benutzt, [sag uns, wie es lief](#tried-by-humans). Wir hören lieber, dass es schlecht ist, als zu raten, dass es gut ist.

<a id="tried-by-humans"></a>

## Von Menschen getestet

Tests können sagen, dass Ruin irgendwo funktioniert, aber nicht, ob es dort auch gut ist. Also bewerten es Menschen. Hast du es an einem dieser Orte benutzt? Klick auf die blauen Wörter darunter und sag, wie es lief. Die Sterne eines Ortes öffnen seine Bewertungen:

<table>
<tr>
<td rowspan="2"><b>🖥️ Computer</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux ohne Desktop<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Handys und Tablets</b></td>
<td nowrap>Android-App<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone- oder iPad-App<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux-Handy<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS-App<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 Das Web</b></td>
<td nowrap>Browser am Computer<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Browser auf Handy oder Tablet<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Spiel-Engines</b></td>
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
<td nowrap>Deine eigene Engine<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Andere Sprachen</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua oder LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# ohne Engine<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 In anderen Programmen</b></td>
<td nowrap>Audio-Plugin<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Overlay in OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 Fernseher</b></td>
<td nowrap>Android TV oder Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 E-Reader</b></td>
<td nowrap>reMarkable oder Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Uhren und Autos</b></td>
<td nowrap>Wear-OS-Uhr<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Auto mit Android Automotive<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Headsets</b></td>
<td nowrap>Browser eines VR-Headsets<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Smarte Brillen</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Handheld-Konsolen</b></td>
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
<td nowrap>Linux-Retro-Handheld<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Winzlinge</b></td>
<td nowrap>Eingebettetes Linux-Gerät<br>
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
<td nowrap>Elektronisches Papier<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (noch nicht auf einem echten Gerät) heißt, dass Ruin dort höchstens in einem Emulator, einem Simulator oder einer virtuellen Maschine gelaufen ist. Wer es dort als Erstes bewertet, ändert das.

Jedes Konto zählt pro Ort einmal, mit seiner neuesten Bewertung, sechs Monate lang. Lies, [was die Leute gesagt haben](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), Gutes wie Schlechtes, oder [dieselbe Tabelle in Worten](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## Schnell und gemessen

Wie lange dauert es, bis ein Frame fertig gezeichnet ist? Im **CPU-Modus** lässt die CI bei jedem Release jede Szene auf ein und derselben Linux-Maschine laufen. Ruin und ThorVG zeichnen direkt auf der CPU. Dear ImGui, egui und RmlUi nutzen Software-Grafiktreiber auf dieser CPU. ThorVG zeichnet ein von Hand platziertes Layout. Die CPU des Runners kann sich von Release zu Release ändern.

Jede Zelle zeigt den neuesten Median in Mikrosekunden und wie lange es im Vergleich zur schnellsten Zeit in dieser Zeile gedauert hat. **1× ist am schnellsten. 2× dauert doppelt so lange.** Die Faktoren gehen von Grün in Gelb über, je größer der Abstand wird. Die Linie darunter zeigt den Verlauf dieser Bibliothek über die Releases. Nach unten heißt schneller. Ein Strich bedeutet, dass es kein Ergebnis gibt.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Wähle im [Leistungsverlauf](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) **Version**, um ein Release nachzuschlagen, oder **Hardware**, um Releases auf einem System zu vergleichen. Sieh dir auch an, [wie jede Szene gemessen wird](../../bench/README.md#completed-rendering-and-the-software-fallback), und die [CPU-Zeit zum Vorbereiten eines Frames](../../bench/README.md#frame-preparation).

**Der GPU-Modus kommt bald.** Wir haben den [Linux-PC fürs Profiling](../../bench/README.md#gpu-mode) noch nicht gebaut. Die Zeit, um einen Frame zu aktualisieren und unsichtbar im Speicher zu zeichnen, messen wir getrennt davon, wie lange du wartest, bis du eine Änderung [auf dem Bildschirm](../../bench/README.md#comparing-pages-on-screen) siehst.

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Webstandards

Die Browserhersteller teilen sich eine Testsammlung für die Standards des Webs, [web-platform-tests](https://github.com/web-platform-tests/wpt). Ruin führt daraus die CSS-Tests aus, die kein JavaScript brauchen: Jeder ist eine Seite, die Pixel für Pixel genauso herauskommen muss wie eine zweite Seite, die mit einfacherem CSS geschrieben ist. Am 30. Dezember 2026 hat Ruin **15.735 von 21.317** bestanden, also 74 %. Das sind 815 von 933 für Flexbox, 394 von 487 für Hintergründe und 1.350 von 1.678 für Grid. Die Tests decken ganz CSS ab, also auch das, was Ruin fehlt, etwa Seitenumbrüche.

Die [Ergebnisse für jeden Teil von CSS](https://azazel-labs.github.io/Ruin/conform/#standards) stammen aus einem neuen Lauf bei jeder Änderung an `main`, und eine nächtliche Prüfung schlägt fehl, wenn ein bestandener Test nicht mehr besteht.

Der [Kompatibilitätsbericht](https://azazel-labs.github.io/Ruin/conform/#compatibility) führt jede CSS-Eigenschaft, jeden Selektor, jede At-Regel und jede Funktion auf, die das W3C definiert, ob Ruin sie unterstützt und ob alle großen Browser sie haben.

<a id="learn-more"></a>

## Mehr erfahren

- [Erste Schritte](../../docs/start.md): von einem leeren Ordner zu einem Fenster mit funktionierender UI, und welche Art, sie zu schreiben, du wählen solltest.
- [API-Doku](https://docs.rs/ruin): jeder Rust-Typ und jede Methode, mit Beispielen.
- [Die gesamte Doku](../../docs/README.md), nach Themen.
- [Ruin benutzen](../../docs/guide.md): die Rust-API, Immediate Mode, Widgets, Datenbindung, Effekte, Einbetten aus C und die Entwicklungswerkzeuge.
- [Design](../../docs/design.md): der Plan, die unterstützte Teilmenge von CSS und was heute anders ist als im Browser.
- [Engines](../../docs/engines.md), [Seiten in einer 3D-Welt](../../docs/world.md), [Eingabe](../../docs/input.md), [Threads und Jobs](../../docs/jobs.md), [der Inspektor](../../docs/inspector.md) und [Lokalisierung](../../docs/localization.md).
- [Änderungsprotokoll](../../CHANGELOG.md).
- [Mitmachen](../../CONTRIBUTING.md), und [ein Sicherheitsproblem vertraulich melden](../../SECURITY.md).
- Fragen, Ideen oder etwas, das du damit gemacht hast: [Komm auf Discord vorbei](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Lizenz

[MIT-0](../../LICENSE): Nutze es für alles, ohne Namensnennung. Wenn du Ruin trotzdem in den Credits deines Spiels erwähnen möchtest, findest du im [Press Kit](https://azazel-labs.github.io/Ruin/press/) das Logo und Zeilen zum Einfügen.

Die eingebaute Schrift Inter steht unter der SIL Open Font License ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), ebenso STIX Two Math, in der Formeln gesetzt werden ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). Die Layout-Testseiten stammen von Taffy, unter dessen MIT-Lizenz ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), und deren Schrift Ahem ist gemeinfrei ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). Den Rest listet [Notices.md](../../Notices.md) auf.
