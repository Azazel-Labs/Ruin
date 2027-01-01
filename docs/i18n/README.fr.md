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
  <b>Français</b> ·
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
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> Cette page est une traduction automatique du [README anglais](../../README.md) du 2027-01-01. En cas de différence, c’est l’anglais qui fait foi. Une erreur ? [Signalez-la](https://github.com/Azazel-Labs/Ruin/issues) ou corrigez cette page.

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

<h3 align="center">Une UI pour les jeux, les applis et les gadgets. GPU, CPU, tinyU. Redessinée seulement là où elle a changé. Écris-la comme pour le web, comme avec imgui ou (à peu près) comme avec Slate. Elle n’a pas besoin de tourner sur le thread du jeu ni sur le thread principal, elle est dessinée par le GPU, ou par le CPU si c’est tout ce que tu as, et elle est sacrément rapide.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Essaie dans ton navigateur</b></a> ·
  <a href="#how-it-works-by-a-button">Comment ça marche, le film</a> ·
  <a href="#see-it-in-action">En action</a> ·
  <a href="#write-it-your-way">Écris-la à ta façon</a> ·
  <a href="#put-it-in-your-engine">Dans ton moteur</a> ·
  <a href="#ui-for-everybody">Une interface pour tout le monde</a> ·
  <a href="#tried-by-humans">Testé par des humains</a> ·
  <a href="#fast-and-measured">Rapide</a> ·
  <a href="#web-standards">Standards du web</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Kit de presse</a>
</p>

**Ruin** est un système d’UI pour les jeux et les applis. Tu écris du HTML et du CSS, ou du Rust en mode immédiat, ou des widgets persistants, ou les trois sur une même page. Ruin met la page en forme selon les règles de CSS, la dessine sur le GPU, puis ne fait plus que le travail qu’un changement demande : un survol repeint un bouton, un compteur recompose une ligne de texte, et une image où rien ne change coûte une fraction de microseconde.

Il te dit aussi exactement ce qu’il ne sait pas faire. Chaque propriété qu’il ignore et chaque valeur qu’il ne peut pas lire donne un diagnostic avec une ligne, une colonne et une correction. Tu apprends donc (toi ou [ton agent de code](../../llms.txt)) ce qui marche parce qu’on te le dit, pas en devinant.

<a id="who-and-why"></a>

## Qui et pourquoi ???

Salut, moi c’est [Nick](https://www.nickdarnell.com/), humain, et j’aimerais bien *ruiner* ton UI. Je suis dans le jeu vidéo depuis une vingtaine d’années, à écrire du logiciel (avec les mains). La plupart de ce temps, je l’ai passé à écrire de l’UI, beaucoup, beaucoup d’UI. J’ai passé au moins dix de ces années chez Epic Games, dont une bonne partie à travailler sur Slate et à créer UMG. Écoute, si tu as déjà fait un projet aussi complexe qu’un jeu, tu finis avec au moins deux systèmes d’UI. Unreal a Slate + SlateIM + UMG, Canvas UI, Motion Graphics et une WebView. Ça fait beaucoup de systèmes d’UI différents. La plupart des jeux finissent avec ce qu’ils utilisent pour l’UI du jeu, plus dear imgui pour le débogage ou pour l’UI de leur éditeur. Pour les applis, l’histoire est semblable mais différente : il faut que ça tourne partout, et que ça fasse natif.

Pour ce projet, j’ai construit plusieurs prototypes, et j’ai gardé quelques petits morceaux comme [Glyphux](https://github.com/Azazel-Labs/Glyphux), mais j’ai fini par décider de prendre HTML/CSS comme base pour le style. C’est extensible et, soyons honnêtes, presque rien d’autre n’a demandé autant de travail et de débats entre humains pour trouver comment communiquer visuellement toute l’information du web. Tout le reste ne serait qu’une version moins bonne et plus arbitraire.

Mais si je m’en tenais JUSTE à une webview ou à un truc du genre libRocket, ce serait encore un moteur d’UI à côté duquel il faut, tôt ou tard, un autre système d’UI pour le reste.

Bref, nous y voilà. Je vais essayer de construire le dernier système d’UI dont tu auras besoin pour ton jeu ou ton appli. Il te faut une UI de débogage ? Je m’en occupe. Des minicartes en 3D ? Je m’en occupe. Une belle UI stylisée ? Je m’en occupe. Très portable ? Je m’en occupe. Rapide ? Je m’en occupe. Qui marche dans toutes les langues du monde ? Je m’en occupe. Tu veux de bons outils de débogage intégrés, des inspecteurs de widgets, des débogueurs de styles, des enregistreurs de chronologie pour décortiquer les images ? Je m’en occupe. Une UI pour l’embarqué ? Une liseuse ? La VR ? Une voiture ? Je m’en occupe.

Viens, rejoins-moi, et *ruinons* l’UI pour toujours.

Attends, une dernière : ne corrige pas ça dans l’UI, *Ruin* it.

**Les nouveautés**, en images. Les trois plus récentes, et [toutes les notes de version](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Pourquoi Ruin

Un seul système d’UI pour le HUD, les panneaux de débogage, l’éditeur et l’appli, partout où tu publies :

| | Où ça tourne |
|---|---|
| 🖥️ **Ordinateurs** | Windows, macOS et Linux, et [Linux sans aucun bureau](../../examples/installer/README.md), pour les bornes et les programmes d’installation |
| 📱 **Téléphones et tablettes** | [Android](../../docs/guide.md#an-android-app) et [iOS](../../docs/guide.md#an-ios-app), avec le clavier, le presse-papiers, les polices et la taille de texte du système, [HarmonyOS](../../examples/harmony/README.md), avec tout sauf le presse-papiers pour l’instant, et les [téléphones qui tournent directement sous Linux](../../examples/linux-phone/README.md), avec Phosh ou Plasma Mobile |
| 🌐 **Le web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), sur WebGPU ou WebGL 2, ou sur le CPU sans eux, et [les téléphones à touches](../../examples/cloud-phone/README.md) qui reçoivent leurs applis des serveurs de Cloud Phone |
| 🎮 **Moteurs de jeu** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md), ou [le tien](../../docs/engines.md), depuis Rust ou C |
| 📺 **Téléviseurs** | [Android TV, Google TV](../../examples/tv/README.md) et [Apple TV](../../examples/tv/README.md#on-an-apple-tv), depuis le canapé, avec une télécommande |
| 📖 **Liseuses** | [reMarkable et Kobo](../../examples/ereader/README.md), au doigt, dans les 16 gris de leur encre |
| ⌚ **Montres et voitures** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) et [Android Automotive](../../examples/car/README.md), au doigt, à la couronne ou avec la molette de la voiture |
| 🥽 **Casques** | [La VR dans le navigateur](../../docs/guide.md#in-a-headset), à la manette, à la main ou en tournant la tête, et une appli iPad dans une fenêtre sur [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), avec les yeux et un pincement |
| 👓 **Lunettes connectées** | [Meta Ray-Ban Display et les Even Realities G2](../../examples/glasses/README.md), en fines lignes de lumière sans rien derrière, d’un glissement et d’un pincement ou d’une touche |
| 🎹 **Plug-ins audio** | [VST3 et CLAP](../../examples/audio-plugin/README.md), dans la fenêtre du logiciel de musique, avec des potentiomètres liés aux paramètres du plug-in |
| 📟 **Terminaux** | [En caractères](../../examples/terminal/README.md), ou en vrais pixels là où le terminal affiche des images, y compris par SSH |
| 👾 **Consoles portables** | [Nintendo DS](../../examples/nds/README.md), avec une page sur chaque écran et un stylet, [Nintendo 3DS](../../examples/3ds/README.md), avec une vraie profondeur sur l’écran du haut, [PS Vita](../../examples/vita/README.md), au doigt et aux boutons, [PSP](../../examples/psp/README.md), et [celles d’Anbernic et d’autres sous Linux](../../examples/handheld/README.md), avec leurs propres boutons, sans bureau ni GPU |
| 🎛️ **Stream Deck** | [Une seule page derrière toutes ses touches](../../examples/streamdeck/README.md) : ce qu’elle montre continue d’une touche à l’autre, et seul ce qui a changé passe par l’USB |
| 🕹️ **Tout petits appareils** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) et le papier électronique, [endormi sur batterie](../../examples/epaper/README.md) ou [sous le doigt](../../examples/papers3/README.md) : la page est compilée à l’avance, et tout le programme fait de 46 à 240 Ko |

Les applis de téléphone, les télés, les liseuses, les montres, les voitures, les casques, les lunettes connectées, les consoles portables, le Stream Deck et les tout petits appareils n’ont tourné pour l’instant que dans des émulateurs et des simulateurs, les téléphones à touches seulement dans un navigateur réglé comme l’un d’eux, et personne n’a encore essayé avec une vraie manette ou un vrai Steam Deck. Tu en as ? [Raconte-nous comment ça s’est passé](#tried-by-humans).

- ✍️ **Trois façons de l’écrire, à mélanger librement.** HTML et CSS pour les écrans et les menus, le mode immédiat pour les panneaux de débogage et les outils, et des widgets persistants avec une macro `ui!` vérifiée à la compilation pour les applis.
- 🔗 **Un balisage qui appelle ton code.** `{money(gold)}` affiche une valeur, `{if ready}…{/if}` choisit ce qui apparaît, et `on:activated="{buy(item.id)}"` appelle ton gestionnaire, en Rust, C, C#, Lua, Python, Godot ou dans un script ([comment](../../docs/binding.md)).
- 📐 **Une mise en page selon les standards du web.** Flexbox, grilles, flottants, positionnement et texte en ligne, soumis aux tests que partagent les fabricants de navigateurs. Ruin réussit près des trois quarts des 21 317 tests CSS qui se passent de JavaScript ([ce qu’ils couvrent](#web-standards)).
- ⚡ **Rapide, et rapide à chaque image.** Seul ce qu’un changement atteint est restylé, remis en page ou repeint. Les transitions, les keyframes et les retournements 3D suivent l’horloge du GPU sans rien remettre en page. Une image où rien ne change prend moins d’une microseconde.
- 🎮 **Fait pour les jeux.** La fenêtre de Ruin [lit les manettes](../../docs/guide.md#gamepads-in-the-window), et les pages montrent [les boutons](../../docs/input.md#pictures-of-the-buttons) de celle que le joueur a en main. En écran partagé, chacun a son curseur de texte et son clavier à l’écran, et `ruin check --deck` trouve les textes trop petits pour un Steam Deck. Dans ton moteur, Ruin peut utiliser ton système de jobs et ton moteur de rendu.
- 🛰️ **Une UI qui se tient dans le monde.** Dans [tous les moteurs ci-dessus sauf macroquad](../../docs/world.md), une page peut flotter dans la scène 3D, dessinée directement dans son image, sans texture entre les deux : nette à toute distance, courbée autour de qui la lit, ses calques en relief et les objets du jeu devant elle. Dans Unreal, son levier ou sa jauge peut être [un vrai objet du monde](../../examples/unreal/README.md#controls-the-game-draws) : [Cold Berth](../../examples/unreal/README.md#cold-berth) est un jeu sans autre HUD.
- 🏠 **Chez elle sur chaque système.** Un seul style, `ruin:native`, ressemble à Windows 11, macOS, GNOME, KDE, iOS ou Android, selon l’endroit où il se trouve, et suit le mode sombre de l’utilisateur. Les lecteurs d’écran lisent la page dans la fenêtre de Ruin sur ordinateur, et aussi sur le web. Ou ignore le système et donne-lui une allure unique.
- 🔌 **Pas besoin de GPU.** Le moteur de rendu CPU de Ruin dessine les mêmes pages et, comme celui du GPU, ne redessine que ce qui a changé. Compilé sans le code GPU, il convient aussi aux appareils Linux embarqués : bornes, panneaux de commande, petites cartes.
- 🌍 **Du vrai texte.** Du texte bien composé, des pages de droite à gauche avec la même feuille de style, des emojis en couleur, des maths, du texte MSDF qui reste net à toute échelle, et du texte qui rétrécit ou grandit pour tenir dans sa boîte dans chaque langue.
- ✨ **Les bonnes choses.** Flou d’arrière-plan, filtres, transformations et vues 3D, bordures en image, SVG, Lottie, dégradés, effets GPU sur mesure écrits en Rust et réglés en CSS, panneaux ancrables, tableaux virtualisés de 100 000 lignes, et glisser-déposer.
- 🔍 **Un inspecteur et un débogueur d’images intégrés.** Appuie sur Ctrl+Maj+W dans une fenêtre Ruin, ou dans ton jeu avec l’un des moteurs ci-dessus, pour choisir un élément et voir ses styles, ses animations et la ligne de balisage ou de code qui l’a créé. Enregistre les images autour d’un à-coup et remonte-les une à une pour voir ce que chacune a coûté, ou captures-en une et rejoue-la appel de dessin par appel de dessin. Un petit panneau de performances montre les 120 dernières images et nomme l’élément à l’origine de la dernière reconstruction, et `ruin capture` relit plus tard une image ou un enregistrement sauvegardé ([comment](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Comment ça marche, raconté par un bouton

<a href="https://azazel-labs.github.io/Ruin/film/#lang=fr"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Lire le film**](https://azazel-labs.github.io/Ruin/film/#lang=fr) : vingt-neuf minutes sur la façon dont un bouton passe du balisage aux pixels, et un clic revient jusqu’à la page. Ce n’est pas une vidéo. Ruin dessine chaque image pendant que tu regardes, et le film, son narrateur, ses sons et le lecteur tiennent dans [un seul fichier HTML](../../examples/film/player) qui n’en demande aucun autre.

<a id="see-it-in-action"></a>

## En action

Dans chaque clip ci-dessous, c’est Ruin qui dessine : une page ou une appli Rust utilisée comme le ferait quelqu’un, au pointeur, aux touches et au clavier, et enregistrée image par image.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>La mise en page selon les règles de CSS</b> : retours à la ligne flex, grilles et texte remis en page à chaque largeur (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Grilles adaptatives</b> : les media queries, les spans et <code>order</code> font passer un tableau de bord en direct de quatre colonnes à une, ses barres s’animant sur le GPU tout du long (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100 000 lignes</b> en mode immédiat, construites un écran à la fois : trier, redimensionner les colonnes, filtrer et choisir (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>Un HUD de jeu qui ne tient jamais en place</b> : barres, temps de recharge, un radar de 2 400 points, ennemis et nombres de dégâts, des milliers d’éléments écrits par l’appli à chaque image par les voies rapides de Ruin, et un menu pause aux flèches ou à la croix directionnelle, par-dessus un monde que le jeu dessine lui-même dans un canvas, en une passe de shader (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14 400 animations à la fois</b> : 4 800 tuiles qui tournent, changent de couleur et s’estompent au rythme du GPU, sans rien remettre en page pendant ce temps (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ en direct</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Champs et focus</b> : survoler, appuyer, taper, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ en direct</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>Un menu de jeu</b>, à la souris et aux touches, comme le ferait la croix d’une manette (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ en direct</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Glisser-déposer</b> sans code : <code>draggable</code>, <code>dropzone</code> et <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ en direct</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Tous les contrôles</b>, une seule feuille de style de tokens (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>De droite à gauche</b> avec la même feuille de style : les propriétés logiques (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) suivent <code>direction</code>, et le texte arabe est composé et réordonné (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>Du CSS moderne, sans code</b> : <code>:has(input:checked)</code> habille chaque carte, le compteur et le bouton selon ce qui est coché, chaque couleur est en <code>oklch()</code> ou dérivée d’une autre avec <code>color-mix()</code> et les couleurs relatives, et les règles sont imbriquées (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container queries</b> : une carte d’unité, trois mises en page, chacune choisie par <code>@container</code> selon la largeur du panneau qui la contient plutôt que celle de la fenêtre, et un repli déclenché par <code>:has()</code> sur une case à cocher, qui fait glisser l’effectif avec une transition de <code>width</code>, les cartes changeant de mise en page en plein mouvement (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Transitions flex</b> : un choix de héros en silhouettes SVG intégrées avec des halos <code>drop-shadow</code>, où le survol fait une transition de <code>flex-grow</code> ; chaque panneau met son nom à l’échelle avec des unités <code>cqi</code> et montre ses statistiques par <code>@container</code> en s’élargissant, le tout en plein mouvement ; choisir un héros, c’est un bouton radio et <code>:has()</code>, sans code (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Transitions de mise en page</b> : chaque ligne garde sa place dans chaque tri sous forme de propriété personnalisée et son <code>top</code> suit celui qui est choisi ; <code>top</code> a une transition, donc la page est remise en page à chaque image et les lignes glissent vers leur nouvelle place, avec un bouton radio et <code>:has()</code>, sans code (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Navigation à la manette</b> : <code>navkeys="dpad"</code> parcourt une liste de réglages avec haut et bas, en passant par des curseurs, des boutons radio et une liste déroulante qui prennent gauche et droite, et Entrée bascule un interrupteur ; l’aperçu et l’aide répondent par <code>:has()</code>, sans code (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Claviers en écran partagé</b> : quatre joueurs fouillent chacun leur propre réserve avec leur manette et leur clavier à l’écran, en QWERTY, en AZERTY, en grille de A à Z et en grille pensée pour la croix directionnelle, tous à la fois et sans clavier système ; chaque clavier reste dans la vue de son joueur (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Positionnement par ancre</b> : chaque infobulle et chaque menu se place contre sa case avec <code>position-area</code> et se retourne aux bords avec <code>position-try-fallbacks</code>, et une étiquette suit la quête qu’elle marque quand le journal défile, cachée par <code>position-visibility</code> dès que la quête sort du champ, sans code (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Du texte qui tient</b> dans chaque langue : <code>text-fit: shrink</code> rend chaque libellé juste assez petit pour son bouton, <code>text-fit: grow</code> donne au titre toute la largeur, et le <code>text-fit: shrink box</code> propre à Ruin remet l’astuce à la ligne à la taille qui tient dans sa boîte (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ en direct</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Le mode immédiat</b>, écrit comme ImGui (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ en direct</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Des widgets persistants</b> avec la macro <code>ui!</code> et la liaison de données (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ en direct</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>Un éditeur de jeu</b> en mode immédiat : arbre, listes déroulantes, menus, et un inspecteur construit <a href="../../docs/properties.md">à partir d’une struct</a> (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ en direct</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Keyframes et transitions</b> au rythme du GPU, rien n’est remis en page (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Les propriétés personnalisées déclarées</b> (<code>@property</code>) ont des transitions et des animations, donc l’angle d’un dégradé ou la progression d’un anneau bouge en douceur (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>Transformations 3D</b> en perspective, avec des faces qui se cachent quand elles sont tournées (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Perspective</b> : chaque jaquette tournée en 3D est dessinée directement à travers sa projection, donc les titres et les images restent nets à toute profondeur ; l’orientation de chacune vient de sa place par rapport à celle qui est choisie, par <code>:has()</code> et les combinateurs de voisins, et elles y glissent avec une transition de <code>transform</code> (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>Vues 3D</b> : la boîte d’un élément reçoit sa propre caméra, et quelques lignes de Rust y dessinent à chaque image des anneaux, des arcs, des disques et des flèches, projetés exactement sous n’importe quel angle ; les clics touchent la forme en dessous, et les indicatifs sont du simple balisage épinglé à des points de la scène (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Sphères et capsules éclairées</b> : dans une vue 3D, une sphère est son contour exact rempli d’un dégradé qui l’ombre depuis une seule lumière, reflet compris, et une capsule est ombrée en travers comme une tige ; une petite appli Rust trie les atomes et les liaisons de la caféine de l’arrière vers l’avant et les dessine à chaque image, et l’étiquette au-dessus de l’atome choisi est du balisage qui y est épinglé (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>Une île entière en une seule carte</b> : une vue 3D va de la côte jusqu’aux rues sans chargement entre les deux. Une appli Rust fabrique l’île et la remet sous forme de modèles que le GPU garde, grossiers au loin et plus fins de près ; les noms et les icônes sont du balisage épinglé au sol, qui se font de la place entre eux, et le GPS trouve un autre chemin après une erreur. Tout marche à la souris, au doigt ou à la manette (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Un sol à creuser</b> : un terrain de voxels dans une vue 3D, dont la surface est trouvée par marching cubes ; il a donc des grottes et des surplombs, et reste lisse. Creuser, bâtir et lisser ne refont que la partie touchée (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Des noms de butin qui ne bougent pas</b> : chaque nom est un bouton que l’appli crée quand un objet tombe, posé au-dessus de lui dans une vue 3D. Il prend la place libre la plus proche et la garde pendant que la caméra suit le héros ; ramasser un objet ne déplace aucun autre nom. Le placement est un petit fichier à part que tu peux emprunter (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>Un visual novel, tapé à l’écran</b> : chaque lettre apparaît à son propre délai d’animation, donc une ligne en train de s’écrire ne coûte que l’horloge, et les personnages réagissent quand la frappe atteint le mot qui les fait réagir. L’histoire aussi est du balisage, en anglais, en allemand et en arabe, avec des réponses à choisir et deux fins ; une petite appli Rust la lit (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Lignes cachées, estompées</b> : dans une vue 3D, les sphères et les capsules pleines cachent les lignes derrière elles, et Ruin coupe chaque ligne, anneau et orbite là où il disparaît et dessine cette partie en pâle, si bien que l’autre côté de la planète et les orbites qui passent derrière restent lisibles ; les noms des lunes sont du texte placé en 3D (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Formes clip-path</b> : <code>polygon()</code>, <code>circle()</code> et <code>inset()</code> calculés exactement pour chaque pixel dans le shader, nets à toute taille, sans masques ; les douze points de l’emblème sont des propriétés personnalisées déclarées, donc il passe d’une forme à l’autre par transition (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Panneaux ancrables</b> : fais glisser un onglet vers le bord d’un panneau pour le diviser, entre ses onglets pour l’y empiler, ou dans son propre panneau pour le faire flotter dans une fenêtre que tu déplaces et redimensionnes ; la disposition est une valeur que l’appli garde et enregistre en une ligne de texte (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>L’inspecteur de widgets</b> : Ctrl+Maj+W dans n’importe quelle fenêtre Ruin, ou dans celle d’un jeu par l’API C. Choisis un élément pour voir sa boîte, l’endroit où il a été écrit, ses styles, sa cascade et ses animations, ancré au bord ou flottant dans une fenêtre que tu déplaces et redimensionnes (<a href="../../docs/inspector.md">l’inspection</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Il connaît ton code.</b> Dans une UI faite en Rust ou en C, l’inspecteur montre la ligne qui a construit chaque widget. Pointe l’appli et il suit ; clique sur une ligne pour l’ouvrir dans ton éditeur, ou filtre par ligne pour trouver tout ce qu’elle a construit (<a href="../../docs/inspector.md#where-code-built-a-widget">les lignes de code</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b> : un seul appel change le style de tous les contrôles, d’un éditeur dense à un HUD de jeu par-dessus la scène (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ en direct</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
Les animations <b>Lottie</b>, sous forme d’élément (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ en direct</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Filtres d’arrière-plan</b> : un flou et une saturation qui s’animent (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Des effets écrits en Rust</b>, déclarés par leur nom et réglés en CSS : <code>effect: lightning</code>, avec des propriétés personnalisées pour la couleur, le nombre et la portée, que les transitions adoucissent (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ en direct</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Modes de fusion</b> : les seize <code>mix-blend-mode</code> de CSS, de multiply à luminosity, sur GPU comme sur CPU (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ en direct</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Écris-la à ta façon

Tu débutes ? [Premiers pas](../../docs/start.md) contient un programme entier à copier pour chacune de ces façons.

**HTML et CSS**, rechargés en direct pendant que tu écris, avec du CSS standard là où Ruin le prend en charge :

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

Pour la voir, enregistre-la sous le nom `menu.html` et ouvre-la avec la commande `ruin`, que [Rust](https://rustup.rs) 1.93 ou plus récent installe :

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Sous Linux, installe d’abord les en-têtes de libudev (`apt install libudev-dev`, ou `dnf install systemd-devel`) : la fenêtre s’en sert pour lire les manettes.

Ou modifie une page [dans ton navigateur](https://azazel-labs.github.io/Ruin/playground/), sans rien installer. Dans une appli Rust, c’est une ligne :

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Le mode immédiat**, écrit comme Dear ImGui. Une image qui construit la même UI ne change rien :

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

**Des widgets persistants** qui suivent tes données, avec les erreurs repérées à la compilation :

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

## Dans ton moteur

Pour Unreal, Unity, Godot, Bevy, macroquad et Lumina, [chaque version](https://github.com/Azazel-Labs/Ruin/releases/latest) propose un plug-in à télécharger : décompresse-le et lance son `setup.bat` ou `setup.sh` avec le dossier de ton jeu. Il installe Rust si tu en as besoin, compile depuis les sources et met le plug-in là où le moteur le cherche.

- **Rust :** une seule crate, `ruin`, avec la fenêtre, le moteur de rendu GPU et chaque façon d’écrire derrière une feature. Sans elles, aucun code GPU ni de fenêtrage n’est compilé.
- **Ton propre moteur de rendu :** lis la display list de Ruin ou le delta de chaque image, et dessine à ta façon.
- **C et C++ :** lie une bibliothèque, appelle-la une fois par image, et dessine ce qu’elle te rend avec un seul shader, comme avec Dear ImGui. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) est généré et vérifié en CI.
- **C# et Unity :** des liaisons P/Invoke de toute l’API C, générées avec l’en-tête et testées en CI ([docs](../../docs/csharp.md)), et un composant Unity qui affiche une page ([exemple](../../examples/unity/README.md)).
- **Lua :** une page qui montre une simple table Lua, pour LuaJIT et LÖVE, sur toute l’API C ([docs](../../docs/lua.md)).
- **Swift :** un élément d’une page sous forme de valeur, avec tout ce qu’il porte, par-dessus toute l’API C ([docs](../../docs/swift.md)), et une [appli Apple Watch](../../examples/apple-watch/README.md).
- **Python :** des fenêtres et des images dont les valeurs sont des listes, des dicts et des dataclasses ordinaires, avec des décorateurs pour ce que la page appelle ([docs](../../docs/python.md)).
- **N’importe quel autre langage :** l’API C est décrite dans un fichier JSON, fait pour en générer une surcouche ([guide](../../docs/other-languages.md)).
- **Une façon bien à toi de l’écrire :** la comparaison de chaque version avec la précédente est publique en Rust et en C, donc un jeu peut avoir son propre langage. L’exemple mélange du HTML et du CSS avec du Lua ([guide](../../docs/front-ends.md)).
- **Godot 4 :** un nœud `RuinView` dessiné par le `RenderingDevice` de Godot, par-dessus ta scène 3D, et `RuinPage`, la même chose en C# ([exemple](../../examples/godot/README.md)).
- **Bevy 0.20 :** un composant `RuinPage`, dessiné sur le périphérique GPU de Bevy, avec les clics en événements Bevy ([exemple](../../examples/bevy/README.md)).
- **Unreal Engine 5 :** une `URuinView` écrite en Rust avec [Ferreal](https://github.com/Azazel-Labs/Ferreal), dessinée par le shader de Ruin sur le GPU d’Unreal ([exemple](../../examples/unreal/README.md)). Un plug-in uniquement en C++ prend à la place une bibliothèque déjà compilée et n’a pas besoin de Rust ([comment faire](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1 :** une page par-dessus la fenêtre ou debout dans un monde, dessinée par le moteur de rendu Vulkan d’un moteur C++ à travers l’API C, avec ses shaders en Slang ([exemple](../../examples/lumina/README.md)).
- **macroquad 0.4 :** une `RuinPage` que tu mets à jour et dessines dans ta boucle de jeu, sur ordinateur, dans les navigateurs et sur téléphone ([exemple](../../examples/macroquad/README.md)).
- **Plug-ins audio :** une page comme éditeur d’un plug-in VST3 ou CLAP, dans la fenêtre du logiciel de musique, avec des potentiomètres liés aux paramètres du plug-in ([exemple](../../examples/audio-plugin/README.md)).
- **Appareils embarqués :** sous Linux avec X11 ou Wayland, la feature `window-software` ouvre une fenêtre dessinée par le CPU seul, sans wgpu dans la compilation. Il lui faut la bibliothèque standard de Rust : c’est donc pour les cartes qui font tourner un système d’exploitation, pas pour les microcontrôleurs nus. Un canvas dessiné par ton propre shader a toujours besoin d’un GPU.
- **Linux sans bureau :** un programme d’installation, une borne ou un panneau de commande, sans X11 ni Wayland. Avec la feature `linux-console-kms`, la page va directement à l’écran (KMS), et Ruin lit lui-même le clavier, la souris et l’écran tactile ([exemple](../../examples/installer/README.md), [comment](../../docs/guide.md#on-linux-without-a-desktop)). Partout ailleurs, dessine en mémoire avec `ruin::paint::cpu::Renderer` et copie les pixels RGBA8 vers ton écran.
- **Consoles portables rétro sous Linux :** un lanceur de jeux pour celles d’Anbernic et leurs semblables, dessiné par le CPU directement dans le framebuffer du noyau et piloté avec les boutons de la console. Une machine virtuelle dotée du même processeur y joue chaque nuit, et il n’a pas encore tourné sur une vraie ([exemple](../../examples/handheld/README.md)).
- **Téléphones sous Linux :** la même fenêtre sur un téléphone équipé de Phosh ou de Plasma Mobile, avec l’apparence de ce téléphone et son propre clavier. Elle tourne chaque nuit sur des téléphones virtuels, et n’a pas encore tourné sur un vrai ([exemple](../../examples/linux-phone/README.md), [comment](../../docs/guide.md#a-linux-phone-app)).
- **Un terminal :** la même page dessinée en texte, en bordures et en caractères de blocs, avec la souris, y compris par SSH, ou en vrais pixels là où le terminal affiche des images ([exemple](../../examples/terminal/README.md), [comment](../../docs/guide.md#in-a-terminal)).
- **Stream Deck :** une seule page derrière les quinze touches, ce qui tombe entre elles étant caché, et seul ce qui a changé passe par l’USB. Elle tourne avec un appareil virtuel que Linux croit branché, et pas encore sur un vrai ([exemple](../../examples/streamdeck/README.md)).
- **Nintendo DS :** un xylophone avec une page sur chaque écran, joué au stylet, dont les pages sont [compilées à l’avance](../../examples/small/README.md) en 239 Ko. Un émulateur y joue chaque nuit, avec l’image et le son, et ça n’a pas encore tourné sur la console elle-même ([exemple](../../examples/nds/README.md)).
- **Nintendo 3DS :** Ruin tout entier, dessiné sur le CPU et affiché sur les deux écrans par la puce graphique de la console, celui du haut en relief. Un émulateur y joue chaque nuit, et ça n’a pas encore tourné sur la console elle-même ([exemple](../../examples/3ds/README.md)).
- **PS Vita :** Ruin tout entier, dessiné sur le CPU, les images qui glissent et grandissent étant confiées à la puce graphique de la console. Un émulateur y joue chaque nuit, et ça n’a pas encore tourné sur la console elle-même ([exemple](../../examples/vita/README.md)).
- **Sony PSP :** Ruin tout entier sur une console de 2004. Un émulateur y joue chaque nuit, et ça n’a pas encore tourné sur la console elle-même ([exemple](../../examples/psp/README.md)).
- **Lunettes connectées :** la page comme de la lumière par-dessus ce que tu vois, sur Meta Ray-Ban Display (70 Ko à télécharger) et sur les Even Realities G2, qui montrent des images que Ruin dessine sur le téléphone. Ça tourne dans Chrome à la taille des lunettes et dans le simulateur d’Even, et pas encore sur de vraies ([exemple](../../examples/glasses/README.md)).
- **Playdate :** une console trop petite pour Ruin tout entier, alors [la page est compilée à l’avance](../../examples/small/README.md), et la mise en page flexbox de Ruin et un petit moteur de dessin l’affichent en 66 Ko. Ça tourne dans le simulateur de Panic, et pas encore sur une Playdate ([exemple](../../examples/playdate/README.md)).
- **Game Boy Advance :** de la même façon, en 91 Ko, à 60 images par seconde. Un émulateur y joue chaque nuit, et ça n’a pas encore tourné sur la console elle-même ([exemple](../../examples/gba/README.md)).
- **Analogue Pocket :** de la même façon, en 320 par 240 et en couleurs 16 bits, sur openfpgaOS. Un émulateur y joue chaque nuit, et ça n’a pas encore tourné sur une vraie Pocket ([exemple](../../examples/pocket/README.md)).
- **ESP32-C3 :** un écran tactile sur une puce avec 400 Ko de mémoire et sans système d’exploitation, fait de la même façon en 125 Ko environ. Ça tourne chaque nuit dans l’émulateur d’Espressif, et pas encore sur un vrai ESP32-C3 ([exemple](../../examples/esp32/README.md)).
- **ESP32 :** le même thermostat sur une vraie carte, l’ESP32-2432S028R ou « écran jaune pas cher », depuis le 29 décembre 2026. Tout son écran tactile de 320 par 240 peut être redessiné 61 fois par seconde, en couleurs 16 bits ([sur quoi ça a tourné, et ce qui a été mesuré](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico :** de la même façon, en moins de 64 Ko, dont 29 pour Ruin, sur un écran enfichable à quatre boutons. Un émulateur de sa puce le fait tourner à chaque changement, et il n’a pas encore tourné sur un vrai Pico ([exemple](../../examples/pico/README.md)).
- **Flipper Zero :** un jeu de dés sur 128 par 64 pixels allumés ou éteints, fait de la même façon en 72 Ko. Un émulateur y joue chaque nuit, et ça n’a pas encore tourné sur un vrai ([exemple](../../examples/flipper/README.md)).
- **TI-89 :** un tableau périodique sur une calculatrice graphique de 1998, fait de la même façon pour son 68000 et ses 256 Ko de mémoire. Un émulateur le fait tourner chaque nuit, et ça n’a pas encore tourné sur une vraie ([exemple](../../examples/calculator/README.md)).
- **NumWorks :** la note qu’il te faut à l’examen final, sur une calculatrice graphique à écran couleur, fait de la même façon en 66 Ko. Le simulateur de NumWorks le fait tourner chaque nuit, et ça n’a pas encore tourné sur une vraie ([exemple](../../examples/numworks/README.md)).
- **Papier électronique :** un tableau de bord pour la maison sur un panneau de 7,5 pouces, fait de la même façon pour un ESP32-C3 sur batterie qui dort entre deux rafraîchissements. Ruin dessine avec les quelques encres du panneau et ne rafraîchit que ce qui a changé. Ça tourne dans un simulateur, et pas encore sur un vrai panneau ([exemple](../../examples/epaper/README.md), [comment](../../docs/guide.md#electronic-paper)).
- **Liseuses :** une appli de lecture pour la reMarkable et les Kobo récentes, dont les pages se tournent en un seul rafraîchissement sans flash, et dont les boutons répondent d’abord en noir et blanc. Elle tourne sur une reMarkable 2 émulée avec le système de son fabricant, et pas encore sur une vraie. Pour la Kobo, elle a seulement été compilée, faute d’émulateur ([exemple](../../examples/ereader/README.md)).
- **Du papier électronique qui bouge :** une liste de courses pour le M5Stack PaperS3 qui défile sous le doigt et continue sur sa lancée. Le programme pilote lui-même le panneau nu, et chaque point d’encre fait demi-tour où qu’il soit, sans rafraîchissement à attendre. Ça tourne sur un panneau simulé, et pas encore sur un vrai ([exemple](../../examples/papers3/README.md)).
- **Pebble Time 2 :** de la même façon, une appli de montre tactile en 57 Ko. Elle tourne dans l’émulateur de Pebble, et pas encore sur une montre ([exemple](../../examples/pebble/README.md)).
- **Apple Watch :** une page dans une appli SwiftUI, dessinée par le CPU, car l’Apple Watch n’offre pas Metal aux applis, et défilée à la couronne. Elle a tourné dans le simulateur d’Apple, mais pas encore sur une montre ([exemple](../../examples/apple-watch/README.md)).
- **Android TV et Google TV :** une appli qui montre ce qu’il y a à voir et le lance, avec une télécommande. Elle tourne chaque nuit dans l’émulateur de télé de Google, et pas encore sur une vraie télé ([exemple](../../examples/tv/README.md), [comment](../../docs/guide.md#a-tv)).
- **Apple TV :** la même appli, avec les boutons de la télécommande, et avec des glissements, des balayages rapides et des cercles sur sa surface tactile. Ses boutons sont pressés chaque nuit dans le simulateur d’Apple, où c’est le CPU qui la dessine. Il reste à essayer le dessin avec le GPU d’une Apple TV et les glissements sur une vraie télécommande ([exemple](../../examples/tv/README.md#on-an-apple-tv)).
- **Plateformes :** la CI teste Ruin sur Windows (x86-64 et ARM), macOS (puces Apple et Intel), Linux (x86-64, ARM 64 bits et 32 bits, glibc et musl) et le web. Chaque nuit, elle fait aussi tourner des applis dans les simulateurs d’iPhone et d’Apple TV et dans les émulateurs Android de montre, de voiture et de télé. Pour Linux RISC-V et FreeBSD, elle vérifie seulement que Ruin compile. Ruin peut dessiner une appli entière sur [Android](../../examples/android/README.md) et [l’iPhone](../../examples/ios/README.md), avec l’allure du téléphone, sur [une montre Wear OS](../../examples/wear/README.md) et sur [l’écran d’une voiture](../../examples/car/README.md). L’appli iPhone s’ouvre aussi sur l’iPad et dans une fenêtre sur [Apple Vision Pro](../../docs/guide.md#an-ios-app). Elle y a tourné dans le simulateur d’Apple, mais pas encore sur un vrai Vision Pro.
- **HarmonyOS :** une appli du type propre au système, sans rien d’Android dedans : la page réagit au toucher et prend le clavier du téléphone, sa police, ses emojis et son mode sombre. Elle tourne dans un émulateur d’OpenHarmony, le système open source sur lequel repose HarmonyOS, et n’a pas encore tourné sur un téléphone Huawei ([exemple](../../examples/harmony/README.md)).
- **Le web :** le même moteur de rendu en WebAssembly, sur WebGPU ou WebGL 2, ou sur le CPU sans eux ([bac à sable](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone :** la caisse d’un étal de marché sur des téléphones à touches bon marché, dont les applis tournent dans un navigateur sur un serveur qui envoie au téléphone ce qu’il doit dessiner. Ruin a la page et les touches en WebAssembly, et le texte et les boîtes du navigateur lui-même l’affichent, en 240 par 320 et en 128 par 160. Ça tourne dans Chrome réglé comme le téléphone, et pas encore sur Cloud Phone ([exemple](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md) explique pas à pas comment mettre Ruin dans ton propre moteur, et [`docs/input.md`](../../docs/input.md) comment y brancher les entrées.

Dans cinq moteurs. Ruin dessine la page, et le jeu fait le reste :

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, par-dessus le modèle Third Person</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, par-dessus Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, par-dessus la démo Third Person Shooter</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, par-dessus Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, avec la page debout dans le monde, derrière le planétaire qu’elle suit</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
Encore <b>Lumina</b>, avec le HUD et le menu de pause d’un petit jeu</td></tr>
</table>

Les quatre premières démos sont celles de leurs auteurs : le README de chaque exemple dit de qui, sous quelle licence, et comment poser la page par-dessus.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Des contrôles skeuomorphes, faits avec les meshes de ton jeu

Les contrôles d’une page n’ont pas besoin d’être sur la page. Dans [Cold Berth](../../examples/unreal/README.md#cold-berth), un exemple Unreal, la boutique est un hologramme, et deux de ses contrôles sont des objets sur le comptoir : un levier qui l’atténue et un gros bouton pour acheter.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

Le levier et le bouton sont des meshes d’Unreal, avec ses lumières et ses ombres. Ce sont aussi un simple curseur et un simple bouton dans le HTML de la boutique :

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

- **Ruin a le contrôle.** `appearance: host(...)` lui dit de ne rien peindre à cet endroit. Il garde quand même la valeur du curseur, gère le survol, l’appui, le focus, la souris et la manette, et appelle le jeu quand on appuie sur le bouton.
- **Unreal a l’objet.** Le levier bascule quand la valeur du curseur change, et la souris peut saisir le mesh lui-même.
- **CSS a la sensation.** La vitesse à laquelle le bouton s’enfonce, et sa lueur quand il a le focus, qu’on appuie dessus ou qu’il coûte trop cher, sont des propriétés personnalisées avec des transitions, qu’Unreal lit à mesure qu’elles changent.

Les lumières le long du dos du pilote marchent de la même façon : ce sont des meshes sur la combinaison, éclairés par une page qui montre la santé. [Pour fabriquer les tiens](../../examples/unreal/README.md#controls-the-game-draws), il faut un composant et quelques lignes de C++, et [n’importe quel moteur](../../docs/engines.md#controls-the-engine-draws) peut faire de même avec l’API de Ruin.

<a id="on-devices-large-and-small"></a>

## Sur des appareils grands et petits

Les tout petits, les téléphones, les montres, une voiture, une télé, une liseuse, un casque et des lunettes, chacun enregistré dans son émulateur ou son simulateur, ou dans Chrome à leur taille pour les lunettes de Meta et Cloud Phone :

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Console portable rétro sous Linux</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Papier électronique</b></td>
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
<b>Téléphones sous Linux</b></td>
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
<b>Android TV et Google TV</b>, et la même appli tourne sur Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, où l’exemple iPhone s’ouvre tel quel</td>
</tr>
</table>

Et dans un terminal, d’abord en caractères, puis avec les pixels que certains terminaux savent afficher. Le programme peut être sur une autre machine, par SSH :

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

Et sous Linux sans aucun bureau, où la page a tout l’écran, le clavier et la souris :

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Pour commencer ta propre appli :

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitposts

Personne n’avait besoin de tout ça. Chacun commence quand même par une page en HTML et CSS, et rien ici n’est une maquette.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>Un boss qu’on bat dans ses propres réglages</b> : tu es un pointeur de souris, et le géant est une fenêtre de préférences avec des bras. Grimpe dessus, décoche <code>Armor</code> et mets <code>Target</code> sur <code>Itself</code>. Il se défend en se secouant pour annuler, mais après trois de ses propres coups de poing, tu peux faire glisser sa <code>Size</code> vers le bas jusqu’à ce qu’il fasse à peu près ta taille. Toutes ses commandes marchent, dans Unreal Engine 5, et c’est un bot qui joue. C’était un projet pour s’amuser, et il n’y a rien à télécharger.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>Un menu de sauvegarde où tu pourrais te cogner l’orteil</b> : la platine, les cassettes et l’étiqueteuse sont des pages web, et Unreal fait de chaque touche, lettre et bobine un objet solide et éclairé. L’épaisseur d’une touche et sa course sont des propriétés personnalisées, <code>--depth</code> et <code>--lift</code>, et l’enfoncer, c’est simplement <code>:active</code>. Tape un autre CSS sur sa carte, et les touches changent pendant que tu tapes. Oui, il faut rembobiner (<a href="../../examples/unreal/README.md#magpie">l’exemple</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40 000 lucioles, un menu</b> : la page a des boutons, des curseurs et des styles de survol comme n’importe quelle autre, et elle n’est jamais dessinée, pas même en image. Unreal demande à Ruin où sont ses lettres et ses lignes, et chaque luciole vole vers sa propre place sur l’une d’elles (<a href="../../examples/unreal/README.md#fireflies">l’exemple</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ en direct</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox sur une TI-89</b>, une calculatrice graphique de 1998. Une touche prend 1,2 seconde. Le cours de chimie dure plus longtemps.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Une page derrière quinze touches</b> : certains voient un Stream Deck. Nous, on a vu un tout petit écran derrière des barreaux.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>Du CSS en 3D, sans lunettes</b> : quand le curseur d’une Nintendo 3DS est en haut, ce que tu as choisi se tient devant le port.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Un défilement fluide sur du papier électronique</b>, qui préférerait ne pas bouger. Le programme pousse lui-même chaque point d’encre.</td></tr>
</table>

Les quatre derniers n’ont tourné pour l’instant que dans des émulateurs et des simulateurs, et sur un Stream Deck virtuel que Linux croit réel. Tu en as un ? [Raconte-nous comment ça s’est passé](#tried-by-humans). Et si tu as fait pire, [montre-le-nous sur Discord](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## Une interface pour tout le monde

Un menu que quelqu’un ne peut pas lire, atteindre ou entendre est une porte fermée à clé. Voici ce qui l’ouvre aujourd’hui, chaque point avec ses tests, et ce qui ne l’ouvre pas encore.

- 🔊 **Lecteurs d’écran.** Chaque page dit ce qu’elle contient : noms, rôles, valeurs, tableaux, et ce qui vient de changer. Des tests cherchent tout cela dans l’arbre d’accessibilité de Chrome lui-même, et vérifient ce qui est dit à Unity, Unreal et Bevy. Orca, un vrai lecteur d’écran, a lu des pages à voix haute dans la fenêtre de Ruin sous Linux et dans Chrome.
- ⌨️ **Pas besoin de souris.** Tab, les flèches ou une manette vont d’un contrôle à l’autre, et les joueurs qui partagent un écran ont chacun leur propre focus.
- 🌍 **Les langues de tes joueurs.** `{t('menu.start')}` dans une page demande les mots à ton code, et la page change de langue pendant qu’elle tourne. La même page va de droite à gauche, les lignes peuvent être verticales, et le texte peut rétrécir pour laisser entrer une traduction plus longue. [Comment](../../docs/localization.md)
- 🎚️ **Les réglages du joueur.** Celui qui a demandé à son système moins de mouvement ou plus de contraste est entendu, comme dans un navigateur : `@media (prefers-reduced-motion: reduce)` marche dans la fenêtre de Ruin et sur le web. La fenêtre connaît aussi la taille de texte qu’il veut.
- 🔎 **Une vérification avant de livrer.** `ruin check --access` trouve les contrôles sans nom, le texte trop pâle et les boutons trop petits.

**Pas encore là :** les lecteurs d’écran dans macroquad, Lumina, les plugins audio et sur consoles, les pluriels et les dates dans les traductions, les retours à la ligne entre les mots du thaï, du lao, du khmer et du birman, et les thèmes de contraste de Windows.

**Pas encore essayé :** Orca est le seul lecteur d’écran que nous ayons écouté. Celui de Godot reçoit aussi le contenu des pages, mais aucun test n’en lit une là-bas. Si tu utilises NVDA, Narrateur, VoiceOver, TalkBack, un contacteur ou une plage braille, [dis-nous comment ça s’est passé](#tried-by-humans). Nous préférons entendre que c’est mauvais plutôt que supposer que c’est bon.

<a id="tried-by-humans"></a>

## Testé par des humains

Les tests peuvent dire que Ruin marche quelque part, mais pas si c’est bien là-bas. Alors des gens le notent. Tu l’as utilisé à l’un de ces endroits ? Clique sur les mots bleus en dessous et raconte comment ça s’est passé. Les étoiles d’un endroit ouvrent ses avis :

<table>
<tr>
<td rowspan="2"><b>🖥️ Ordinateurs</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux sans bureau<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Téléphones et tablettes</b></td>
<td nowrap>Appli Android<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>Appli iPhone ou iPad<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Téléphone sous Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Appli HarmonyOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 Le web</b></td>
<td nowrap>Navigateur sur ordinateur<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Navigateur sur téléphone ou tablette<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Moteurs de jeu</b></td>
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
<td nowrap>Ton propre moteur<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Autres langages</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua ou LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# sans moteur<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 Dans d’autres logiciels</b></td>
<td nowrap>Plug-in audio<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Overlay dans OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 Téléviseurs</b></td>
<td nowrap>Android TV ou Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 Liseuses</b></td>
<td nowrap>reMarkable ou Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Montres et voitures</b></td>
<td nowrap>Montre Wear OS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Voiture Android Automotive<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Casques</b></td>
<td nowrap>Navigateur d’un casque VR<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Lunettes connectées</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Consoles portables</b></td>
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
<td nowrap>Console rétro sous Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Tout petits appareils</b></td>
<td nowrap>Appareil Linux embarqué<br>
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
<td nowrap>Papier électronique<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (pas encore sur un vrai) veut dire que Ruin n’y a tourné, au mieux, que dans un émulateur, un simulateur ou une machine virtuelle. La première personne qui l’y note change cela.

Chaque compte compte une fois par endroit, avec sa note la plus récente, pendant six mois. Lis [ce que les gens ont dit](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), en bien et en mal, ou [le même tableau en toutes lettres](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## Rapide, mesures à l’appui

Combien de temps faut-il pour finir de dessiner une image ? En **mode CPU**, la CI exécute toutes les scènes sur une même machine Linux à chaque version. Ruin et ThorVG dessinent directement sur le CPU. Dear ImGui, egui et RmlUi utilisent des pilotes graphiques logiciels sur ce CPU. ThorVG dessine une mise en page placée à la main. Le CPU du runner peut changer d’une version à l’autre.

Chaque case montre la dernière médiane en microsecondes et le temps mis par rapport au plus rapide de la ligne. **1× est le plus rapide. 2× prend deux fois plus de temps.** Les multiplicateurs passent du vert au jaune à mesure que l’écart grandit. La courbe en dessous suit cette bibliothèque au fil des versions. Plus bas, c’est plus rapide. Un tiret signifie qu’il n’y a pas de résultat.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Choisis **Version** dans l’[historique des performances](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) pour retrouver une version, ou **Hardware** pour comparer les versions sur une même configuration. Vois aussi [comment chaque scène est mesurée](../../bench/README.md#completed-rendering-and-the-software-fallback) et le [temps CPU pour préparer une image](../../bench/README.md#frame-preparation).

**Le mode GPU arrive bientôt.** Nous n’avons pas encore monté le [PC Linux de profilage](../../bench/README.md#gpu-mode). Nous mesurerons le temps nécessaire pour mettre à jour et dessiner une image hors écran séparément du temps que tu attends avant de voir un changement [à l’écran](../../bench/README.md#comparing-pages-on-screen).

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Standards du web

Les fabricants de navigateurs partagent une même suite de tests pour les standards du web, [web-platform-tests](https://github.com/web-platform-tests/wpt). Ruin exécute ses tests CSS qui se passent de JavaScript : chacun est une page qui doit donner le même résultat, au pixel près, qu’une seconde page écrite avec du CSS plus simple. Le 30 décembre 2026, Ruin en a réussi **15 735 sur 21 317**, soit 74 %. Cela fait 815 sur 933 pour flexbox, 394 sur 487 pour les arrière-plans et 1 350 sur 1 678 pour les grilles. Les tests couvrent tout CSS, donc aussi ce qui manque à Ruin, comme les sauts de page.

Les [résultats pour chaque partie de CSS](https://azazel-labs.github.io/Ruin/conform/#standards) viennent d’une nouvelle exécution chaque fois que `main` change, et une vérification nocturne échoue quand un test réussi ne l’est plus.

Le [rapport de compatibilité](https://azazel-labs.github.io/Ruin/conform/#compatibility) liste chaque propriété, sélecteur, règle @ et fonction CSS que définit le W3C, si Ruin les prend en charge, et si tous les grands navigateurs les ont.

<a id="learn-more"></a>

## Pour en savoir plus

- [Premiers pas](../../docs/start.md) : d’un dossier vide à une fenêtre avec une UI qui marche, et quelle façon de l’écrire choisir.
- [Docs de l’API](https://docs.rs/ruin) : chaque type et chaque méthode Rust, avec des exemples.
- [Toute la documentation](../../docs/README.md), par sujet.
- [Utiliser Ruin](../../docs/guide.md) : l’API Rust, le mode immédiat, les widgets, la liaison de données, les effets, l’intégration depuis C et les outils de développement.
- [Conception](../../docs/design.md) : le plan, le sous-ensemble de CSS et ce qui diffère aujourd’hui d’un navigateur.
- [Moteurs](../../docs/engines.md), [pages dans un monde 3D](../../docs/world.md), [entrées](../../docs/input.md), [threads et jobs](../../docs/jobs.md), [l’inspecteur](../../docs/inspector.md) et [localisation](../../docs/localization.md).
- [Journal des modifications](../../CHANGELOG.md).
- [Contribuer](../../CONTRIBUTING.md), et [signaler un problème de sécurité](../../SECURITY.md) en privé.
- Des questions, des idées ou quelque chose que tu as fait avec : [viens dire bonjour sur Discord](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Licence

[MIT-0](../../LICENSE) : utilise-le pour ce que tu veux, sans mention obligatoire. Si tu veux quand même citer Ruin au générique de ton jeu, le [kit de presse](https://azazel-labs.github.io/Ruin/press/) contient le logo et des lignes à coller.

La police Inter intégrée est sous la SIL Open Font License ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), tout comme STIX Two Math, qui sert aux formules ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). Les pages de test de mise en page viennent de Taffy, sous sa licence MIT ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), et leur police Ahem est dans le domaine public ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). [Notices.md](../../Notices.md) donne la liste du reste.
