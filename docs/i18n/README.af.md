<!-- From README.md 503c83b0bde18bd3056d2f8469c286f1ddd030af, 2027-01-02. Correct the words here freely; scripts/readme_languages.py keeps them when README.md changes. -->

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
  <a href="README.de.md">Deutsch</a> ·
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
  <b>Afrikaans</b> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> Hierdie bladsy is 'n masjienvertaling van die [Engelse README](../../README.md) van 2027-01-02. As hulle verskil, geld die Engels. Sien jy 'n fout? [Laat weet ons](https://github.com/Azazel-Labs/Ruin/issues) of maak hierdie bladsy self reg.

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

<h3 align="center">UI vir speletjies, apps en toestelletjies. GPU, CPU, piepklein-U. Net oorgeteken waar dit verander het. Skryf soos vir die web, of soos imgui, of (min of meer) soos Slate, hoef nie op die speletjie se hoofdraad te loop nie, geteken op die GPU, of op die CPU as dit al is wat jy het - blitsvinnig.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Probeer dit in jou blaaier</b></a> ·
  <a href="#how-it-works-by-a-button">Hoe dit werk, die film</a> ·
  <a href="#see-it-in-action">Sien dit in aksie</a> ·
  <a href="#write-it-your-way">Skryf dit op jou manier</a> ·
  <a href="#put-it-in-your-engine">Sit dit in jou enjin</a> ·
  <a href="#ui-for-everybody">UI vir almal</a> ·
  <a href="#tried-by-humans">Deur mense getoets</a> ·
  <a href="#fast-and-measured">Vinnig</a> ·
  <a href="#web-standards">Webstandaarde</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Perspakket</a>
</p>

**Ruin** is 'n UI-stelsel vir speletjies en apps. Jy skryf HTML en CSS, of Rust in immediate mode, of widgets wat bly staan (retained), of al drie op een bladsy. Ruin lê die bladsy uit volgens die reëls van CSS, teken dit op die GPU, en doen daarna net die werk wat 'n verandering nodig het: 'n hover teken een knoppie oor, 'n teller vorm een reël teks oor, en 'n raam waarin niks gebeur nie, kos 'n breukdeel van 'n mikrosekonde.

Dit sê ook presies vir jou wat dit nie kan doen nie. Elke eienskap wat dit ignoreer en elke waarde wat dit nie kan lees nie, word 'n melding met 'n reël, 'n kolom en 'n oplossing, sodat jy (of [jou kodeer-agent](../../llms.txt)) leer wat werk omdat dit vir jou gesê word, en nie hoef te raai nie.

<a id="who-and-why"></a>

## Wie en Hoekom???

Hallo - ek's [Nick](https://www.nickdarnell.com/), Mens - en ek wil graag jou UI *Ruin* (dis Engels vir "verwoes"). Ek's al so 20 jaar in die speletjiebedryf en skryf sagteware (met hande). Die meeste van daardie tyd het gegaan aan hope en hope UI skryf. Minstens 'n dekade daarvan was by Epic Games, en 'n stuk dáárvan het ek aan Slate gewerk en UMG geskep. Kyk, as jy al ooit 'n ingewikkelde projek soos 'n speletjie gemaak het, sit jy op die ou end met minstens 2+ UI-stelsels. Unreal het Slate + SlateIM + UMG, Canvas UI, Motion Graphics en 'n WebView. Dis baie verskillende UI-stelsels. Die meeste speletjies eindig met wat hulle ook al vir die speletjie se UI gebruik, plus dear imgui vir ontfouting of vir hul redigeerder se UI. Met apps is die storie soortgelyk maar anders; laat dit oral loop, laat dit tuis voel.

Vir hierdie projek het ek 'n paar prototipes gebou, en 'n paar kleiner stukkies soos [Glyphux](https://github.com/Azazel-Labs/Glyphux) wat ek gehou het, maar uiteindelik het ek besluit om html/css as die grondslag vir styl te gebruik. Dis uitbreibaar, en kom ons wees eerlik, meer menslike moeite en debat het daarin gegaan as in feitlik enigiets anders om 'n manier te vind om al die inligting op die web visueel oor te dra. Enigiets anders - sou net 'n slegter weergawe met meer menings wees.

Maar - as ek die ontwerp by NET 'n webview of 'n libRocket-tipe ding gehou het, sou dit net nog 'n UI-enjin wees waarnaas jy uiteindelik 'n ander UI-stelsel vir ander goed moet hê.

So - hier is ons nou. Ek gaan probeer om die laaste UI-stelsel te bou wat jy vir jou speletjie of app nodig het. Jy't 'n ontfoutings-UI nodig? Ek het jou. Wat van 3D-minikaarte? Ek het jou. Wat van 'n deftige, gestileerde UI? Ek het jou. Wat van baie oordraagbaar? Ek het jou. Wat van vinnig? Ek het jou. Wat van iets wat vir al die tale van die wêreld werk? Ek het jou. Jy wil sterk ingeboude ontfoutingsgereedskap hê, widget-inspekteurs, stylontfouters, tydlynopnemers om rame te ontfout? Ek het jou. Wat van UI vir ingebedde toestelle? 'n E-leser? VR? UI vir motors? Ek het jou.

Kom - sluit by my aan, kom ons *Ruin* UI vir altyd.

Wag, nog een - Moenie dit in die UI regmaak nie, *Ruin* dit.

**Wat's nuut**, in prente. Die nuutste drie, en [al die vrystellingsnotas](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Hoekom Ruin

Een UI-stelsel vir die HUD, die ontfoutingspanele, die redigeerder en die app, waarop jy ook al uitreik:

| | Waar dit loop |
|---|---|
| 🖥️ **Rekenaars** | Windows, macOS en Linux, en [Linux sonder enige werkskerm](../../examples/installer/README.md), vir kiosks en installeerders |
| 📱 **Fone en tablette** | [Android](../../docs/guide.md#an-android-app) en [iOS](../../docs/guide.md#an-ios-app), met die stelsel se eie sleutelbord, knipbord, lettertipes en teksgrootte, [HarmonyOS](../../examples/harmony/README.md), tot dusver met alles behalwe die knipbord, en [fone wat self Linux loop](../../examples/linux-phone/README.md), met Phosh of Plasma Mobile |
| 🌐 **Die web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), op WebGPU of WebGL 2, of op die CPU daarsonder, en [fone met knoppies](../../examples/cloud-phone/README.md) wat hul apps van Cloud Phone se bedieners kry |
| 🎮 **Speletjie-enjins** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md), of [jou eie](../../docs/engines.md), vanuit Rust of C |
| 📺 **TV's** | [Android TV, Google TV](../../examples/tv/README.md) en [Apple TV](../../examples/tv/README.md#on-an-apple-tv), van die bank af, met 'n afstandbeheer |
| 📖 **E-lesers** | [reMarkable en Kobo](../../examples/ereader/README.md), met aanraking, in die 16 grys skakerings van hul ink |
| ⌚ **Horlosies en motors** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) en [Android Automotive](../../examples/car/README.md), met aanraking, die horlosie se kroon of die motor se eie knop |
| 🥽 **Kopstukke** | [VR in die blaaier](../../docs/guide.md#in-a-headset), met 'n kontroleerder, 'n hand of 'n draai van die kop, en 'n iPad-app in 'n venster op [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), met jou oë en 'n knyp |
| 👓 **Slimbrille** | [Meta Ray-Ban Display en die Even Realities G2](../../examples/glasses/README.md), in dun lyne lig met niks agter hulle nie, met 'n veeg en 'n knyp of 'n tik |
| 🎹 **Oudio-inproppe** | [VST3 en CLAP](../../examples/audio-plugin/README.md), in die musiekapp se eie venster, met knoppe wat aan die inprop se parameters gekoppel is |
| 📟 **Terminale** | [In karakters](../../examples/terminal/README.md), of in regte pixels waar die terminaal beelde wys, ook oor SSH |
| 👾 **Handkonsoles** | [Nintendo DS](../../examples/nds/README.md), met 'n bladsy op elke skerm en 'n stilus, [Nintendo 3DS](../../examples/3ds/README.md), met regte diepte in die boonste een, [PS Vita](../../examples/vita/README.md), met aanraking en met knoppies, [PSP](../../examples/psp/README.md), en [Anbernic s'n en ander wat Linux loop](../../examples/handheld/README.md), met hul eie knoppies, sonder werkskerm en sonder GPU |
| 🎛️ **Stream Deck** | [Een bladsy agter al sy sleutels](../../examples/streamdeck/README.md), sodat wat daarop is van sleutel tot sleutel aanhou, en net wat verander het, gaan oor USB |
| 🕹️ **Klein goedjies** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) en elektroniese papier, [aan die slaap op 'n battery](../../examples/epaper/README.md) of [onder 'n vinger](../../examples/papers3/README.md): die bladsy word vooraf gekompileer, en die hele program is 46 tot 240 KB |

Die foon-apps, TV's, e-lesers, horlosies, motors, kopstukke, slimbrille, handkonsoles, die Stream Deck en die klein goedjies het tot dusver net in emulators en simulators geloop, die fone met knoppies net in 'n blaaier wat soos een opgestel is, en niemand het nog 'n regte gamepad of Steam Deck probeer nie. Het jy een? [Vertel ons hoe dit gegaan het](#tried-by-humans).

- ✍️ **Drie maniere om dit te skryf, vrylik gemeng.** HTML en CSS vir skerms en kieslyste, immediate mode vir ontfoutingspanele en gereedskap, en widgets wat bly staan, met 'n `ui!`-makro wat by kompilering nagegaan word, vir apps.
- 🔗 **Opmaak wat jou kode roep.** `{{money(gold)}}` wys 'n waarde, `{{if ready}}…{{/if}}` kies wat verskyn, en `on:activated="{{buy(item.id)}}"` roep jou hanteerder, in Rust, C, C#, Lua, Python, Godot of 'n skrip ([hoe](../../docs/binding.md)).
- 📐 **Uitleg volgens die web se eie standaarde.** Flexbox, grid, floats, posisionering en teks in die reël, gemeet aan die toetse wat blaaiermakers deel. Ruin slaag meer as driekwart van die 21 317 CSS-toetse wat geen JavaScript nodig het nie ([wat hulle dek](#web-standards)).
- ⚡ **Vinnig, en vinnig in elke raam.** Net wat 'n verandering raak, word weer gestileer, uitgelê of geteken. Oorgange, keyframes en 3D-omdraaie loop op die GPU se klok sonder dat iets weer uitgelê word. 'n Raam waarin niks gebeur nie, neem minder as 'n mikrosekonde.
- 🎮 **Gebou vir speletjies.** Ruin se eie venster [lees gamepads](../../docs/guide.md#gamepads-in-the-window), en bladsye wys [die knoppies](../../docs/input.md#pictures-of-the-buttons) van die een in die speler se hande. Elke speler op 'n verdeelde skerm kry 'n tekswyser en 'n skermsleutelbord, en `ruin check --deck` vind teks wat te klein is vir 'n Steam Deck. In jou enjin kan Ruin jou taakstelsel en jou renderer gebruik.
- 🛰️ **UI wat in die wêreld staan.** In [elke enjin hierbo behalwe macroquad](../../docs/world.md) kan 'n bladsy in die 3D-toneel hang, reguit in die toneel se raam geteken met geen tekstuur tussenin nie: skerp van enige afstand, om sy leser gebuig, met sy lae wat daarvan af staan en die speletjie se goed daarvoor. In Unreal kan sy hefboom of meter ['n regte een daar](../../examples/unreal/README.md#controls-the-game-draws) wees: [Cold Berth](../../examples/unreal/README.md#cold-berth) is 'n speletjie met geen ander HUD nie.
- 🏠 **Tuis op elke stelsel.** Een styl, `ruin:native`, lyk soos Windows 11, macOS, GNOME, KDE, iOS of Android, watter een dit ook al op loop, en volg die gebruiker se donker modus. Skermlesers lees die bladsy in Ruin se venster op rekenaars, en ook op die web. Of ignoreer die stelsel en laat dit soos niks anders lyk nie.
- 🔌 **Geen GPU nodig nie.** Ruin se CPU-renderer teken dieselfde bladsye en teken, soos die GPU s'n, net oor wat verander het. Sonder die GPU-kode gebou, pas dit ook by ingebedde Linux-toestelle: kiosks, beheerpanele, klein bordjies.
- 🌍 **Regte teks.** Gevormde teks, bladsye van regs na links uit dieselfde stylblad, kleur-emoji, wiskunde, MSDF-teks wat op enige skaal skerp bly, en teks wat krimp of groei om in elke taal in sy boks te pas.
- ✨ **Die lekker goed.** Agtergrondvervaging, filters, 3D-transformasies en 3D-aansigte, beeldrande, SVG, Lottie, kleurverlope, eie GPU-effekte wat in Rust geskryf en vanuit CSS gestel word, dokking, gevirtualiseerde tabelle van 100 000 rye, en sleep en los.
- 🔍 **'n Inspekteur en 'n raamontfouter ingebou.** Druk Ctrl+Shift+W in 'n Ruin-venster, of binne jou speletjie in enige van die enjins hierbo, om 'n element te kies en sy style, sy animasies en die reël opmaak of kode wat dit gemaak het, te sien. Neem die rame rondom 'n hapering op en stap terug daardeur om te sien wat elkeen gekos het, of vang een vas en speel dit tekenopdrag vir tekenopdrag terug. 'n Klein prestasiepaneel wys die laaste 120 rame en noem die element agter die jongste herbou, en `ruin capture` lees later 'n gestoorde raam of opname ([hoe](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Hoe dit werk, deur 'n knoppie vertel

<a href="https://azazel-labs.github.io/Ruin/film/#lang=af"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Speel die film**](https://azazel-labs.github.io/Ruin/film/#lang=af): nege-en-twintig minute oor hoe 'n knoppie van opmaak tot pixels kom, en 'n klik terug tot by die bladsy. Dis nie 'n video nie. Ruin teken elke raam terwyl jy kyk, en die film, sy verteller, sy klanke en die speler is [een HTML-lêer](../../examples/film/player) wat geen ander nodig het nie.

<a id="see-it-in-action"></a>

## Sien dit in aksie

Elke snit hieronder is Ruin wat homself teken: 'n bladsy of 'n Rust-app, gespeel soos 'n gebruiker sou, met muis, sleutels en tikwerk, en raam vir raam opgeneem.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>Uitleg volgens die reëls van CSS</b>: flex wat na die volgende reël vou, roosters en teks wat by elke breedte weer uitgelê word (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Roosters wat aanpas</b>: media queries, spans en <code>order</code> skuif 'n lewendige kontroleskerm van vier kolomme na een, terwyl sy stawe die hele tyd op die GPU beweeg (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100 000 rye</b> in immediate mode, 'n skerm vol op 'n slag gebou: sorteer, maak kolomme groter of kleiner, filtreer en kies (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>'n Speletjie-HUD wat nooit stilsit nie</b>: stawe, afkoeltye, 'n radar met 2 400 kolletjies, vyande en skadesyfers, duisende elemente wat die app in elke raam op Ruin se vinnige paaie skryf, en 'n pouse-kieslys wat met die pyltjies of 'n d-pad werk, oor 'n wêreld wat die speletjie self in 'n canvas teken, met een shader-gang (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14 400 animasies gelyktydig</b>: 4 800 teëls wat op die GPU se klok draai, van kleur verander en vervaag, sonder dat iets weer uitgelê word terwyl hulle speel (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ probeer</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Velde en fokus</b>: hover, druk, tik, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ probeer</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>'n Speletjiekieslys</b>, met die muis en met sleutels, soos 'n gamepad se d-pad sou (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ probeer</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Sleep en los</b> sonder kode: <code>draggable</code>, <code>dropzone</code> en <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ probeer</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Elke kontrole</b>, een stylblad met tokens (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>Van regs na links</b> uit dieselfde stylblad: logiese eienskappe (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) volg <code>direction</code>, en Arabiese teks word gevorm en herorden (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>Moderne CSS, geen kode</b>: <code>:has(input:checked)</code> stileer elke kaart, die telling en die knoppie volgens wat gemerk is, elke kleur is <code>oklch()</code> of word met <code>color-mix()</code> en relatiewe kleure uit een gemaak, en die reëls is geneste reëls (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container queries</b>: een eenheidskaart, drie uitlegte, elk deur <code>@container</code> gekies volgens die breedte van die paneel waarin dit sit eerder as die venster s'n, en 'n vou wat deur <code>:has()</code> op 'n merkblokkie geskakel word en die spanlys met 'n <code>width</code>-oorgang laat gly, terwyl die kaarte midde-in die beweging van uitleg verander (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Flex-oorgange</b>: 'n heldkeuse van silhoeëtte in SVG met <code>drop-shadow</code>-gloed, waar 'n hover <code>flex-grow</code> laat oorgaan, en elke paneel sy naam met <code>cqi</code>-eenhede skaal en sy syfers deur <code>@container</code> wys soos dit wyer word, alles midde-in die beweging; 'n held kies is 'n radioknoppie en <code>:has()</code>, geen kode (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Uitlegoorgange</b>: elke ry hou sy plek in elke sorteervolgorde as 'n eie CSS-eienskap, en sy <code>top</code> volg die gekose een; <code>top</code> gaan geleidelik oor, so die bladsy word in elke raam weer uitgelê en die rye gly na hul nuwe plekke, met 'n radioknoppie en <code>:has()</code> en geen kode (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Navigasie met die d-pad</b>: <code>navkeys="dpad"</code> stap met op en af deur 'n lys instellings, verby skuiwers, radioknoppies en 'n aftreklys, wat links en regs vat, en Enter skakel 'n skakelaar; die voorskou en die hulpteks antwoord deur <code>:has()</code>, sonder kode (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Sleutelborde op 'n verdeelde skerm</b>: vier spelers soek elk in hul eie voorraad met hul eie gamepad en skermsleutelbord, in QWERTY, AZERTY, 'n rooster van A tot Z en 'n rooster wat vir die d-pad uitgelê is, almal gelyktydig en sonder 'n stelselsleutelbord; elke sleutelbord bly binne sy speler se aansig (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Ankerposisionering</b>: elke wenk en kieslys word met <code>position-area</code> teen sy gleuf geplaas en spring met <code>position-try-fallbacks</code> om by die kante, en 'n etiket volg die sending wat dit merk soos die logboek rol, en word deur <code>position-visibility</code> versteek sodra die sending uit sig is, sonder kode (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Teks wat pas</b>, in enige taal: <code>text-fit: shrink</code> maak elke etiket net klein genoeg vir sy knoppie, <code>text-fit: grow</code> maak die titel so groot soos sy breedte, en Ruin se eie <code>text-fit: shrink box</code> vou die wenk weer op die grootte wat in sy boks pas (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ probeer</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Immediate mode</b>, geskryf soos ImGui (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ probeer</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Widgets wat bly staan</b>, met die <code>ui!</code>-makro en databinding (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ probeer</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>'n Speletjieredigeerder</b> in immediate mode: boom, aftreklyste, kieslyste, en 'n inspekteur wat <a href="../../docs/properties.md">uit 'n struct</a> gebou is (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ probeer</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Keyframes en oorgange</b> op die GPU se klok, niks word weer uitgelê nie (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Geregistreerde eie eienskappe</b> (<code>@property</code>) het oorgange en animasies, so 'n kleurverloop se hoek of 'n ring se vordering beweeg glad (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>3D-transformasies</b> in perspektief, met vlakke wat wegkruip as hulle weggedraai is (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Perspektief</b>: elke omslag wat in 3D gedraai is, word reguit deur sy projeksie geteken, so titels en kuns bly op elke diepte skerp; waar elkeen draai, hang af van waar dit langs die gekose een sit, deur <code>:has()</code> en die kombineerders vir buurelemente, en hulle gly daarheen met 'n <code>transform</code>-oorgang (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D-aansigte</b>: 'n element se boks kry 'n kamera van sy eie, en 'n paar reëls Rust teken in elke raam ringe, boë, skywe en pyle daarin, presies geprojekteer uit enige hoek; klikke kies die vorm onder hulle, en die roepname is gewone opmaak wat aan punte in die toneel vasgepen is (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Verligte sfere en kapsules</b>: in 'n 3D-aansig is 'n sfeer sy presiese buitelyn, gevul met 'n kleurverloop wat dit vanaf een lig skadu, glans en al, en 'n kapsule kry skadu dwarsoor soos 'n staaf; 'n klein Rust-app sorteer kafeïen se atome en bindings van agter na voor en teken hulle in elke raam, en die etiket oor die gekose atoom is opmaak wat daaraan vasgepen is (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>'n Hele eiland as een kaart</b>: een 3D-aansig gaan van die kus tot by die strate sonder enige laaiery tussenin. 'n Rust-app maak die eiland en gee dit oor as modelle wat die GPU hou, growwes ver weg en fyneres nader; die name en ikone is opmaak wat aan die grond vasgepen is en vir mekaar plek maak, en die navigasie vind 'n ander pad ná 'n verkeerde afdraai. Dit werk met 'n muis, vingers of 'n gamepad (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Grond waarin jy kan grawe</b>: voxelterrein in 'n 3D-aansig, met sy oppervlak deur marching cubes gevind, so dit het grotte en oorhange en bly glad. Grawe, bou en gladmaak vervaardig net die deel wat hulle raak, oor (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Buit-etikette wat stilstaan</b>: elke naam is 'n knoppie wat die app maak wanneer 'n item val, en in 'n 3D-aansig daaroor sit. Dit vat die naaste oop plek en hou dit terwyl die kamera die held volg; as jy 'n item optel, skuif geen ander naam nie. Die plasing is 'n klein lêer op sy eie wat jy kan leen (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>'n Visuele roman, letter vir letter getik</b>: elke letter verskyn met 'n animasievertraging van sy eie, so 'n reël wat getik word, kos niks behalwe die klok nie, en die karakters reageer wanneer die tikkery die woord bereik wat hulle dit laat doen. Die storie is ook opmaak, in Engels, Duits en Arabies, met antwoorde om te kies en twee eindes; 'n klein Rust-app lees dit (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Versteekte lyne, dowwer</b>: in 'n 3D-aansig versteek gevulde sfere en kapsules die lyne agter hulle, en Ruin verdeel elke lyn, ring en wentelbaan waar dit uit sig gaan en teken daardie deel flou, sodat jy die planeet se agterkant en die wentelbane wat daaragter ingaan steeds kan volg; die mane se name is teks wat in 3D geset is (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Clip-path-vorms</b>: <code>polygon()</code>, <code>circle()</code> en <code>inset()</code> word in die shader vir elke pixel presies uitgewerk, skerp op enige grootte, sonder maskers; die embleem se twaalf punte sit op geregistreerde eie eienskappe, so dit verander deur oorgange van vorm tot vorm (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Dokking</b>: sleep 'n oortjie na 'n paneel se kant om dit te verdeel, tussen sy oortjies in om dit daar te stapel, of in sy eie paneel in om dit te laat dryf in 'n venster wat jy skuif en groter of kleiner maak; die uitleg is 'n waarde wat die app hou en as 'n reël teks stoor (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>Die widget-inspekteur</b>: Ctrl+Shift+W in enige Ruin-venster, of 'n speletjie s'n, deur die C-API. Kies 'n element om sy boks te sien, waar dit geskryf is, sy style, kaskade en animasies, teen die kant gedok of as 'n drywende venster wat jy skuif en groter of kleiner maak (<a href="../../docs/inspector.md">inspeksie</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Dit ken jou kode.</b> In 'n UI wat in Rust of C gebou is, wys die inspekteur die reël wat elke widget gebou het. Wys na die app en dit volg; klik 'n reël om dit in jou kodeprogram oop te maak, of filtreer volgens een om alles te vind wat dit gebou het (<a href="../../docs/inspector.md#where-code-built-a-widget">plekke in die kode</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Geure</b>: een oproep herstileer elke kontrole, van 'n digte redigeerder tot 'n speletjie-HUD oor die toneel (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ probeer</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
<b>Lottie</b>-animasies, as 'n element (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ probeer</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Agtergrondfilters</b>: vervaging en versadiging met animasie (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Effekte in Rust geskryf</b>, op naam geregistreer en vanuit CSS gestel: <code>effect: lightning</code>, met eie eienskappe vir kleur, aantal en reikwydte wat deur oorgange geleidelik verander (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ probeer</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Mengmodusse</b>: al sestien van CSS se <code>mix-blend-mode</code>s, van multiply tot luminosity, op die GPU en die CPU ewe goed (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ probeer</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Skryf dit op jou manier

Nuut hier? [Hoe om te begin](../../docs/start.md) het 'n hele program om te kopieer vir elkeen van hierdie maniere.

**HTML en CSS**, wat herlaai terwyl jy redigeer, met webstandaard-CSS waar Ruin dit ondersteun:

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

Om dit te sien, stoor dit as `menu.html` en maak dit oop met die `ruin`-opdrag, wat [Rust](https://rustup.rs) 1.93 of later installeer:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Op Linux, installeer eers libudev se koplêers (`apt install libudev-dev`, of `dnf install systemd-devel`): die venster lees gamepads daarmee.

Of redigeer 'n bladsy [in jou blaaier](https://azazel-labs.github.io/Ruin/playground/), met niks om te installeer nie. In 'n Rust-app is dit een reël:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Immediate mode**, soos Dear ImGui geskryf word. 'n Raam wat dieselfde UI bou, verander niks:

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

**Widgets wat bly staan** en jou data volg, met foute wat by kompilering gevang word:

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

## Sit dit in jou enjin

Vir Unreal, Unity, Godot, Bevy, macroquad en Lumina het [elke vrystelling](https://github.com/Azazel-Labs/Ruin/releases/latest) 'n inprop om af te laai: pak dit uit en loop sy `setup.bat` of `setup.sh` met jou speletjie se vouer. Dit installeer Rust as jy dit nodig het, bou uit die bronkode, en sit die inprop waar die enjin soek.

- **Rust:** een crate, `ruin`, met 'n venster, die GPU-renderer en elke manier van skryf agter 'n feature. Daarsonder kompileer dit glad geen GPU- of vensterkode nie.
- **Jou eie renderer:** lees Ruin se tekenlys of elke raam se verskil, en teken dit op jou manier.
- **C en C++:** koppel een biblioteek, roep dit een keer per raam, en teken wat dit teruggee met een shader, soos jy met Dear ImGui sou. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) word gegenereer en in CI nagegaan.
- **C# en Unity:** P/Invoke-bindings van die hele C-API, saam met die koplêer gegenereer en in CI getoets ([dokumentasie](../../docs/csharp.md)), en 'n Unity-komponent wat 'n bladsy wys ([voorbeeld](../../examples/unity/README.md)).
- **Lua:** 'n bladsy wat 'n gewone Lua-tabel wys, vir LuaJIT en LÖVE, oor die hele C-API ([dokumentasie](../../docs/lua.md)).
- **Swift:** 'n element van 'n bladsy as 'n waarde met alles daarop, oor die hele C-API ([dokumentasie](../../docs/swift.md)), en 'n [Apple Watch-app](../../examples/apple-watch/README.md).
- **Python:** vensters en beelde waarvan die waardes gewone lyste, dicts en dataclasses is, met decorators vir wat die bladsy roep ([dokumentasie](../../docs/python.md)).
- **Enige ander taal:** die C-API word in een JSON-lêer beskryf, gemaak om 'n omhulsel uit te genereer ([gids](../../docs/other-languages.md)).
- **Jou eie manier om dit te skryf:** om elke weergawe met die vorige te vergelyk, is openbaar in Rust en C, sodat 'n speletjie sy eie taal kan hê. Die voorbeeld is HTML en CSS gemeng met Lua ([gids](../../docs/front-ends.md)).
- **Godot 4:** 'n `RuinView`-node wat deur Godot se eie `RenderingDevice` geteken word, oor jou 3D-toneel, en `RuinPage`, dieselfde in C# ([voorbeeld](../../examples/godot/README.md)).
- **Bevy 0.20:** 'n `RuinPage`-komponent, geteken op Bevy se eie GPU-toestel, met klikke as Bevy-gebeure ([voorbeeld](../../examples/bevy/README.md)).
- **Unreal Engine 5:** 'n `URuinView` wat met [Ferreal](https://github.com/Azazel-Labs/Ferreal) in Rust geskryf is, deur Ruin se eie shader op Unreal se GPU geteken ([voorbeeld](../../examples/unreal/README.md)). 'n Inprop in net C++ gebruik eerder 'n voorafgeboude biblioteek, en het geen Rust nodig nie ([hoe](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** 'n bladsy oor die venster of een wat in 'n wêreld staan, deur 'n C++-enjin se eie Vulkan-renderer deur die C-API geteken, met sy shaders in Slang ([voorbeeld](../../examples/lumina/README.md)).
- **macroquad 0.4:** 'n `RuinPage` wat jy in jou speletjielus bywerk en teken, op rekenaars, in blaaiers en op fone ([voorbeeld](../../examples/macroquad/README.md)).
- **Oudio-inproppe:** 'n bladsy as die redigeerder van 'n VST3- of CLAP-inprop, in die musiekapp se eie venster, met knoppe wat aan die inprop se parameters gekoppel is ([voorbeeld](../../examples/audio-plugin/README.md)).
- **Ingebedde toestelle:** op Linux met X11 of Wayland maak die feature `window-software` 'n venster oop wat deur die CPU alleen geteken word, met geen wgpu in die bou nie. Dit het Rust se standaardbiblioteek nodig, so dis vir borde wat 'n bedryfstelsel loop, nie vir mikrobeheerders sonder een nie. 'n Canvas wat deur jou eie GPU-shader geteken word, het steeds 'n GPU nodig.
- **Linux sonder 'n werkskerm:** 'n installeerder, 'n kiosk of 'n beheerpaneel, sonder X11 of Wayland. Met die feature `linux-console-kms` gaan die bladsy reguit na die skerm (KMS), en Ruin lees self die sleutelbord, muis en raakskerm ([voorbeeld](../../examples/installer/README.md), [hoe](../../docs/guide.md#on-linux-without-a-desktop)). Enige ander plek, teken in geheue met `ruin::paint::cpu::Renderer` en kopieer die RGBA8-pixels na jou skerm.
- **Retro-handkonsoles met Linux:** 'n speletjielanseerder vir die soort wat Anbernic maak, deur die CPU reguit in die kern se framebuffer geteken en met die handkonsole se eie knoppies gespeel. 'n Virtuele masjien met hul verwerker speel dit elke nag, en dit het nog nie op 'n regte een geloop nie ([voorbeeld](../../examples/handheld/README.md)).
- **Linux-fone:** dieselfde venster op 'n foon met Phosh of Plasma Mobile, met daardie foon se voorkoms en sy eie sleutelbord. Dit loop elke nag op virtuele fone, en het nog nie op 'n regte een geloop nie ([voorbeeld](../../examples/linux-phone/README.md), [hoe](../../docs/guide.md#a-linux-phone-app)).
- **'n Terminaal:** dieselfde bladsy in teks, rande en blokkarakters geteken, met die muis, ook oor SSH, of in regte pixels waar die terminaal beelde wys ([voorbeeld](../../examples/terminal/README.md), [hoe](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** een bladsy agter al vyftien sleutels, met wat tussen hulle is versteek, en net wat verander het, gaan oor USB. Dit loop met 'n virtuele een wat Linux glo ingeprop is, en het nog nie op 'n regte een geloop nie ([voorbeeld](../../examples/streamdeck/README.md)).
- **Nintendo DS:** 'n xilofoon met 'n bladsy op elke skerm, met die stilus getik, met sy bladsye [vooraf gekompileer](../../examples/small/README.md) tot 239 KB. 'n Emulator speel dit elke nag, beeld en klank, en dit het nog nie op die konsole self geloop nie ([voorbeeld](../../examples/nds/README.md)).
- **Nintendo 3DS:** die hele Ruin, op die CPU geteken en deur die konsole se grafiese skyfie op albei skerms gesit, die boonste een met diepte. 'n Emulator speel dit elke nag, en dit het nog nie op die konsole self geloop nie ([voorbeeld](../../examples/3ds/README.md)).
- **PS Vita:** die hele Ruin, op die CPU geteken, met die prente wat gly en groei aan die konsole se grafiese skyfie oorgelaat. 'n Emulator speel dit elke nag, en dit het nog nie op die konsole self geloop nie ([voorbeeld](../../examples/vita/README.md)).
- **Sony PSP:** die hele Ruin op 'n konsole van 2004. 'n Emulator speel dit elke nag, en dit het nog nie op die konsole self geloop nie ([voorbeeld](../../examples/psp/README.md)).
- **Slimbrille:** die bladsy as lig oor wat jy sien, op Meta Ray-Ban Display (70 KB om af te laai) en die Even Realities G2, wat prente wys wat Ruin op die foon teken. Dit loop in Chrome teen die bril se grootte en in Even se simulator, en het nog nie op regtes geloop nie ([voorbeeld](../../examples/glasses/README.md)).
- **Playdate:** 'n konsole te klein vir die hele Ruin, so [die bladsy word vooraf gekompileer](../../examples/small/README.md), en Ruin se flexbox-uitleg en 'n klein tekenaar wys dit in 66 KB. Dit loop in Panic se simulator, en het nog nie op 'n Playdate geloop nie ([voorbeeld](../../examples/playdate/README.md)).
- **Game Boy Advance:** op dieselfde manier, in 91 KB, teen 60 rame per sekonde. 'n Emulator speel dit elke nag, en dit het nog nie op die konsole self geloop nie ([voorbeeld](../../examples/gba/README.md)).
- **Analogue Pocket:** op dieselfde manier, teen 320 by 240 in 16-bis-kleur, op openfpgaOS. 'n Emulator speel dit elke nag, en dit het nog nie op 'n regte Pocket geloop nie ([voorbeeld](../../examples/pocket/README.md)).
- **ESP32-C3:** 'n raakskerm op 'n skyfie met 400 KB geheue en geen bedryfstelsel nie, op dieselfde manier in omtrent 125 KB gemaak. Dit loop elke nag in Espressif se emulator, en het nog nie op 'n regte ESP32-C3 geloop nie ([voorbeeld](../../examples/esp32/README.md)).
- **ESP32:** dieselfde termostaat op 'n regte bord, die ESP32-2432S028R of "goedkoop geel skerm", sedert 29 Desember 2026. Sy hele raakskerm van 320 by 240 kan 61 keer per sekonde oorgeteken word, in 16-bis-kleur ([waarop dit geloop het, en wat gemeet is](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** op dieselfde manier, in minder as 64 KB, waarvan Ruin 29 is, op 'n inpropskerm met vier knoppies. 'n Emulator van sy skyfie loop dit by elke verandering, en dit het nog nie op 'n regte Pico geloop nie ([voorbeeld](../../examples/pico/README.md)).
- **Flipper Zero:** 'n dobbelsteenspel op 128 by 64 pixels wat aan of af is, op dieselfde manier in 72 KB gemaak. 'n Emulator speel dit elke nag, en dit het nog nie op 'n regte een geloop nie ([voorbeeld](../../examples/flipper/README.md)).
- **TI-89:** 'n periodieke tabel op 'n grafiese sakrekenaar van 1998, op dieselfde manier gemaak vir sy 68000 en sy 256 KB geheue. 'n Emulator speel dit elke nag, en dit het nog nie op 'n regte een geloop nie ([voorbeeld](../../examples/calculator/README.md)).
- **NumWorks:** watter punt jy in die eindeksamen nodig het, op 'n grafiese sakrekenaar met 'n kleurskerm, op dieselfde manier in 66 KB gemaak. NumWorks se eie simulator loop dit elke nag, en dit het nog nie op 'n regte een geloop nie ([voorbeeld](../../examples/numworks/README.md)).
- **Elektroniese papier:** 'n huispaneel op 'n skerm van 7,5 duim, op dieselfde manier gemaak vir 'n ESP32-C3 wat op 'n battery loop en tussen verversings slaap. Ruin teken met die paneel se paar ink-kleure en ververs net wat verander het. Dit loop in 'n simulator, en het nog nie op 'n regte paneel geloop nie ([voorbeeld](../../examples/epaper/README.md), [hoe](../../docs/guide.md#electronic-paper)).
- **E-lesers:** 'n lees-app vir die reMarkable en Kobo se nuweres, waarvan die bladsye in een verversing sonder 'n flits omblaai, en waarvan die knoppies eers in swart en wit antwoord. Dit loop op 'n geëmuleerde reMarkable 2 met sy maker se eie stelsel, en het nog nie op 'n regte een geloop nie. Vir die Kobo is dit nog net gekompileer, want dié het geen emulator nie ([voorbeeld](../../examples/ereader/README.md)).
- **Elektroniese papier wat beweeg:** 'n inkopielys vir die M5Stack PaperS3 wat onder 'n vinger rol en verder gly. Die program beheer self die kaal paneel, en elke kolletjie ink draai om waar dit ook al is, sonder om vir 'n verversing te wag. Dit loop op 'n gesimuleerde paneel, en het nog nie op 'n regte een geloop nie ([voorbeeld](../../examples/papers3/README.md)).
- **Pebble Time 2:** op dieselfde manier, 'n horlosie se app met aanraking in 57 KB. Dit loop in Pebble se emulator, en het nog nie op 'n horlosie geloop nie ([voorbeeld](../../examples/pebble/README.md)).
- **Apple Watch:** 'n bladsy in 'n SwiftUI-app, deur die CPU geteken, want Apple Watch gee apps geen Metal nie, en met die kroon gerol. Dit het in Apple se simulator geloop, maar nog nie op 'n horlosie nie ([voorbeeld](../../examples/apple-watch/README.md)).
- **Android TV en Google TV:** 'n app wat wys wat aan is en dit speel, met 'n afstandbeheer. Dit loop elke nag in Google se TV-emulator, en het nog nie op 'n regte TV geloop nie ([voorbeeld](../../examples/tv/README.md), [hoe](../../docs/guide.md#a-tv)).
- **Apple TV:** dieselfde app, met die afstandbeheer se knoppies, en met vee, piets en sirkels op sy raakoppervlak. Sy knoppies word elke nag in Apple se simulator gedruk, waar die CPU dit teken. Teken met 'n Apple TV se GPU en vee op 'n regte afstandbeheer moet nog probeer word ([voorbeeld](../../examples/tv/README.md#on-an-apple-tv)).
- **Platforms:** CI toets Ruin op Windows (x86-64 en ARM), macOS (Apple silicon en Intel), Linux (x86-64, 64-bis- en 32-bis-ARM, glibc en musl) en die web. Elke nag loop dit ook apps in die iPhone- en Apple TV-simulators en in Android se horlosie-, motor- en TV-emulators. Vir RISC-V Linux en FreeBSD gaan dit net na dat Ruin kompileer. Ruin kan 'n hele app teken op [Android](../../examples/android/README.md) en [die iPhone](../../examples/ios/README.md), in die foon se eie voorkoms, op ['n Wear OS-horlosie](../../examples/wear/README.md) en op ['n motor se eie skerm](../../examples/car/README.md). Die iPhone se app maak ook op die iPad oop, en in 'n venster op [Apple Vision Pro](../../docs/guide.md#an-ios-app). Dit het daar in Apple se simulator geloop, maar nog nie op 'n regte Vision Pro nie.
- **HarmonyOS:** 'n app van die stelsel se eie soort, met geen Android daarin nie: die bladsy reageer op aanraking en gebruik die foon se sleutelbord, sy lettertipe en emoji's en sy donker modus. Dit loop in 'n emulator van OpenHarmony, die oopbronstelsel onder HarmonyOS, en het nog nie op 'n Huawei-foon geloop nie ([voorbeeld](../../examples/harmony/README.md)).
- **Die web:** dieselfde renderer as WebAssembly, op WebGPU of WebGL 2, of op die CPU daarsonder ([speelgrond](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** 'n kasregister vir 'n markstalletjie op goedkoop fone met knoppies, waarvan die apps in 'n blaaier op 'n bediener loop wat vir die foon stuur wat om te teken. Ruin het die bladsy en die sleutels as WebAssembly, en die blaaier se eie teks en bokse wys dit, teen 240 by 320 en 128 by 160. Dit loop in Chrome wat soos die foon opgestel is, en het nog nie op Cloud Phone geloop nie ([voorbeeld](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md) stap jou deur hoe om Ruin in 'n enjin van jou eie te sit, en [`docs/input.md`](../../docs/input.md) deur hoe om sy toevoer te koppel.

In vyf enjins. Ruin teken die bladsy, en die speletjie doen die res:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, oor die Third Person-sjabloon</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, oor Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, oor die Third Person Shooter-demo</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, oor Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, met die bladsy wat in die wêreld staan, agter die planetarium wat dit volg</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
Weer <b>Lumina</b>, met 'n klein speletjie se HUD en pouse-kieslys</td></tr>
</table>

Die eerste vier demo's is hul makers se eie: elke voorbeeld se README sê wie s'n, onder watter lisensie, en hoe om die bladsy daaroor te sit.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Skeuomorfiese kontroles, van jou speletjie se meshes gemaak

'n Bladsy se kontroles hoef nie op die bladsy te wees nie. In [Cold Berth](../../examples/unreal/README.md#cold-berth), 'n Unreal-voorbeeld, is die winkel 'n hologram, en twee van sy kontroles is goed op die toonbank: 'n hefboom wat dit dowwer maak en 'n groot knoppie wat koop.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

Die hefboom en die knoppie is Unreal se eie meshes, met sy ligte en skaduwees op hulle. Hulle is ook 'n gewone skuiwer en 'n gewone knoppie in die winkel se HTML:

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

- **Ruin het die kontrole.** `appearance: host(...)` sê vir dit om niks daar te teken nie. Dit hou steeds die skuiwer se waarde en hanteer hover, druk, fokus, die muis en die gamepad, en roep die speletjie wanneer die knoppie gedruk word.
- **Unreal het die voorwerp.** Die hefboom swaai soos die skuiwer se waarde verander, en die muis kan die mesh self vat.
- **CSS het die gevoel.** Hoe vinnig die knoppie sak, en hoe dit gloei wanneer dit fokus het, gedruk word of te veel kos, is eie eienskappe met oorgange, wat Unreal lees soos hulle verander.

Die ligte teen die vlieënier se ruggraat af werk net so: hulle is meshes op die pak, verlig deur 'n bladsy wat lewe wys. [Hoe om jou eie te maak](../../examples/unreal/README.md#controls-the-game-draws) neem 'n komponent en 'n paar reëls C++, en [enige enjin](../../docs/engines.md#controls-the-engine-draws) kan dieselfde deur Ruin se API doen.

<a id="on-devices-large-and-small"></a>

## Op toestelle, groot en klein

Die kleintjies, die fone, die horlosies, 'n motor, 'n TV, 'n e-leser, 'n kopstuk en brille, elk in sy emulator of simulator opgeneem, of vir Meta se bril en Cloud Phone in Chrome teen hul grootte:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Retro-handkonsole met Linux</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Elektroniese papier</b></td>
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
<b>Linux-fone</b></td>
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
<b>Android TV en Google TV</b>, en dieselfde app loop op Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, waar die iPhone se voorbeeld oopmaak net soos dit is</td>
</tr>
</table>

En in 'n terminaal, eers in karakters, dan in die pixels wat sommige terminale kan wys. Die program kan op 'n ander masjien wees, oor SSH:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

En op Linux sonder enige werkskerm, waar die bladsy die hele skerm, die sleutelbord en die muis het:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Om 'n app van jou eie te begin:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitposts

Niemand het enige van hierdie nodig gehad nie. Elkeen begin steeds as 'n bladsy in HTML en CSS, en niks hier is 'n namaaksel nie.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>'n Baas wat jy in sy eie instellings klop</b>: jy is 'n muiswyser, en die reus is 'n voorkeurvenster met arms. Klim teen hom op, haal die merkie by <code>Armor</code> af en stel <code>Target</code> op <code>Itself</code>. Hy baklei terug deur te skud om te ontdoen, maar na drie van sy eie houe mag jy sy <code>Size</code> afsleep tot hy omtrent so groot soos jy is. Elke kontrole op hom werk, in Unreal Engine 5, en 'n bot speel. Dit was 'n prettige projek vir die lekkerte, en daar is niks om af te laai nie.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>'n Stoorkieslys waarteen jy jou toon kan stamp</b>: die kassetspeler, die kassette en die etiketmaker is webbladsye, en Unreal maak 'n soliede, verligte ding van elke knoppie, letter en spoel daarop. Hoe dik 'n knoppie is en hoe ver dit insak, is eie CSS-eienskappe, <code>--depth</code> en <code>--lift</code>, en om dit te druk, is gewoon <code>:active</code>. Tik ander CSS op sy kaart, en die knoppies verander terwyl jy tik. Ja, jy moet terugspoel (<a href="../../examples/unreal/README.md#magpie">die voorbeeld</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40 000 vuurvliegies, een kieslys</b>: die bladsy het knoppies, skuiwers en hover-style soos enige ander, en dit word nooit geteken nie, nie eens as 'n prent nie. Unreal vra vir Ruin waar sy letters en lyne is, en elke vuurvliegie vlieg na sy eie plek op een van hulle (<a href="../../examples/unreal/README.md#fireflies">die voorbeeld</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ probeer</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox op 'n TI-89</b>, 'n grafiese sakrekenaar van 1998. 'n Sleutel neem 1,2 sekondes. Die chemieklas duur langer.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Een bladsy agter vyftien knoppies</b>: party mense sien 'n Stream Deck. Ons het 'n baie klein skerm agter tralies gesien.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS in 3D, sonder 'n bril</b>: met 'n Nintendo 3DS se skuiwer op, staan wat jy gekies het voor die hawe.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Gladde blaai op elektroniese papier</b>, wat liewer sou wou stilbly. Die program stoot self elke kolletjie ink rond.</td></tr>
</table>

Die laaste vier het tot dusver net in emulators en simulators geloop, en op 'n virtuele Stream Deck wat Linux glo eg is. Het jy een van hulle? [Vertel ons hoe dit gegaan het](#tried-by-humans). En as jy al iets ergers verongeluk het, [wys ons op Discord](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## UI vir almal

'n Kieslys wat iemand nie kan lees, bereik of hoor nie, is 'n geslote deur. Hier is wat dit vandag oopmaak, elkeen met toetse daaragter, en wat nog nie.

- 🔊 **Skermlesers.** Elke bladsy sê wat daarop is: name, rolle, waardes, tabelle, en wat pas verander het. Toetse soek na dit alles in Chrome se eie toeganklikheidsboom, en kyk wat vir Unity, Unreal en Bevy gesê word. Orca, 'n regte skermleser, het al bladsye hardop gelees in Ruin se venster op Linux en in Chrome.
- ⌨️ **Geen muis nodig nie.** Tab, die pyltjiesleutels of 'n gamepad gaan van kontrole na kontrole, en spelers wat 'n skerm deel, het elk hul eie fokus.
- 🌍 **Jou spelers se tale.** `{{t('menu.start')}}` in 'n bladsy vra jou kode vir die woorde, en die bladsy verander van taal terwyl dit loop. Dieselfde bladsy gaan van regs na links, lyne kan regop staan, en teks kan krimp sodat 'n langer vertaling pas. [Hoe](../../docs/localization.md)
- 🎚️ **Die speler se eie instellings.** Iemand wat hul stelsel vir minder beweging of meer kontras gevra het, word gehoor, soos in 'n blaaier: `@media (prefers-reduced-motion: reduce)` werk in Ruin se venster en op die web. Die venster weet ook hoe groot hulle teks wil hê.
- 🔎 **'n Toets voor jy uitstuur.** `ruin check --access` vind kontroles sonder 'n naam, teks wat te dof is en knoppies wat te klein is.

**Nog nie daar nie:** skermlesers in macroquad, Lumina, oudio-inproppe en op konsoles, meervoude en datums in vertalings en Windows se kontrastemas.

**Nog nie probeer nie:** Orca is die enigste skermleser waarna ons al geluister het. Godot s'n word ook vertel wat op 'n bladsy is, maar geen toets lees een daar nie. As jy NVDA, Narrator, VoiceOver, TalkBack, 'n skakelaar of 'n brailleskerm gebruik, [sê hoe dit gegaan het](#tried-by-humans). Ons hoor liewer dat dit sleg is as om te raai dat dit goed is.

<a id="tried-by-humans"></a>

## Deur mense getoets

Toetse kan sê dat Ruin êrens werk, maar nie of dit daar enigsins goed is nie. So mense gee dit punte. Dit op een van hierdie plekke gebruik? Klik op die blou woorde daaronder en sê hoe dit gegaan het. 'n Plek se sterre maak sy resensies oop:

<table>
<tr>
<td rowspan="2"><b>🖥️ Rekenaars</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux sonder werkskerm<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Fone en tablette</b></td>
<td nowrap>Android-app<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone- of iPad-app<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux-foon<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS-app<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 Die web</b></td>
<td nowrap>Blaaier op 'n rekenaar<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Blaaier op 'n foon of tablet<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Speletjie-enjins</b></td>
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
<td nowrap>Jou eie enjin<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Ander tale</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua of LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# sonder 'n enjin<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 In ander programme</b></td>
<td nowrap>Oudio-inprop<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminaal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Oorlegger in OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 TV's</b></td>
<td nowrap>Android TV of Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 E-lesers</b></td>
<td nowrap>reMarkable of Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Horlosies en motors</b></td>
<td nowrap>Wear OS-horlosie<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive-motor<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Kopstukke</b></td>
<td nowrap>'n VR-kopstuk se blaaier<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Slimbrille</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Handkonsoles</b></td>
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
<td nowrap>Retro-handkonsole met Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Klein goedjies</b></td>
<td nowrap>Ingebedde Linux-toestel<br>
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
<td nowrap>Elektroniese papier<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (nog nie op 'n regte een nie) beteken dat Ruin daar nog net in 'n emulator, 'n simulator of 'n virtuele masjien geloop het, indien enigsins. Die eerste mens wat dit daar punte gee, verander dit.

Elke rekening tel een keer per plek, met sy nuutste punt, vir ses maande. Lees [wat mense gesê het](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), goed en sleg, of [dieselfde tabel in woorde](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## Vinnig, en gemeet

Hoe lank neem dit om 'n raam klaar te teken? In **CPU-modus** laat CI vir elke vrystelling al die tonele op een Linux-masjien loop. Ruin teken direk op die CPU. Dear ImGui, egui en RmlUi gebruik sagteware-grafikadrywers op daardie CPU. Die masjien se CPU kan tussen vrystellings verander.

Elke sel wys die nuutste mediaan in mikrosekondes en hoe lank dit geneem het in vergelyking met die vinnigste tyd in daardie ry. **1× is die vinnigste. 2× neem twee keer so lank.** Die vermenigvuldigers verander van groen na geel soos die gaping groei. Die lyn daaronder volg daardie biblioteek oor die vrystellings heen. Af is vinniger. 'n Strepie beteken daar is geen resultaat nie. **Nothing changed** (niks het verander nie) het geen vermenigvuldigers nie: Ruin soek na veranderings, vind geen nie en teken niks.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Kies **Version** in die [prestasiegeskiedenis](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) om 'n vrystelling op te soek, of **Hardware** om vrystellings op een opstelling te vergelyk. Kyk ook [hoe elke toneel gemeet word](../../bench/README.md#completed-rendering-and-the-software-fallback) en na die [CPU-tyd om 'n raam voor te berei](../../bench/README.md#frame-preparation).

**GPU-modus kom binnekort.** Ons het nog nie die [Linux-rekenaar vir prestasiemeting](../../bench/README.md#gpu-mode) gebou nie. Ons gaan die tyd om 'n raam by te werk en buite die skerm te teken apart meet van hoe lank jy wag om 'n verandering [op die skerm](../../bench/README.md#comparing-pages-on-screen) te sien.

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Webstandaarde

Blaaiermakers deel een stel toetse vir die web se standaarde, [web-platform-tests](https://github.com/web-platform-tests/wpt). Ruin loop die CSS-toetse daarvan wat geen JavaScript nodig het nie: elkeen is 'n bladsy wat pixel vir pixel dieselfde moet uitkom as 'n tweede bladsy wat met eenvoudiger CSS geskryf is. Op 1 Januarie 2027 het Ruin **16 166 van 21 317** geslaag, of 76%. Dis 827 van 933 vir flexbox, 395 van 487 vir agtergronde en 1 378 van 1 678 vir grid. Die toetse dek die hele CSS, en dus ook wat Ruin nie het nie, soos bladsybreuke.

Die [resultate vir elke deel van CSS](https://azazel-labs.github.io/Ruin/conform/#standards) kom van 'n nuwe lopie elke keer as `main` verander, en 'n nagtelike kontrole faal wanneer 'n toets wat geslaag het, dit nie meer doen nie.

Die [versoenbaarheidsverslag](https://azazel-labs.github.io/Ruin/conform/#compatibility) lys elke CSS-eienskap, selektor, at-reël en funksie wat die W3C definieer, of Ruin dit ondersteun, en of elke groot blaaier dit het.

<a id="learn-more"></a>

## Leer meer

- [Hoe om te begin](../../docs/start.md): van 'n leë vouer tot 'n venster met 'n UI wat werk, en watter manier om dit te skryf jy moet kies.
- [API-dokumentasie](https://docs.rs/ruin): elke Rust-tipe en -metode, met voorbeelde.
- [Al die dokumentasie](../../docs/README.md), volgens onderwerp.
- [Ruin gebruik](../../docs/guide.md): die Rust-API, immediate mode, widgets, databinding, effekte, inbedding vanuit C, en die ontwikkelgereedskap.
- [Ontwerp](../../docs/design.md): die plan, die deel van CSS en wat vandag van 'n blaaier verskil.
- [Enjins](../../docs/engines.md), [bladsye in 'n 3D-wêreld](../../docs/world.md), [toevoer](../../docs/input.md), [drade en take](../../docs/jobs.md), [die inspekteur](../../docs/inspector.md) en [lokalisering](../../docs/localization.md).
- [Veranderinglog](../../CHANGELOG.md).
- [Bydra](../../CONTRIBUTING.md), en ['n sekuriteitsprobleem privaat aanmeld](../../SECURITY.md).
- Vrae, idees of iets wat jy daarmee gemaak het: [kom sê hallo op Discord](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Lisensie

[MIT-0](../../LICENSE): gebruik dit vir enigiets, geen erkenning nodig nie. As jy Ruin tog in jou speletjie se erkennings wil noem, het die [perspakket](https://azazel-labs.github.io/Ruin/press/) die logo en reëls om in te plak.

Die ingeboude Inter-lettertipe is onder die SIL Open Font License ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), en so ook STIX Two Math, waarin formules geset word ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). Die uitlegtoetsbladsye is Taffy s'n, onder sy MIT-lisensie ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), en hul Ahem-lettertipe is in die openbare domein ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). [Notices.md](../../Notices.md) lys die res.
