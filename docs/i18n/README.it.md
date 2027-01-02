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
  <b>Italiano</b> ·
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

> Questa pagina è una traduzione automatica del [README inglese](../../README.md) del 2027-01-02. In caso di differenze vale l’inglese. Hai trovato un errore? [Segnalacelo](https://github.com/Azazel-Labs/Ruin/issues) o correggi questa pagina.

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

<h3 align="center">UI per giochi, app e gadget. GPU, CPU, tinyU. Ridisegnata solo dove è cambiata. Scrivila come sul web, come con imgui o (più o meno) come con Slate. Non deve per forza girare sul thread del gioco o su quello principale, la disegna la GPU, o la CPU se è tutto quello che hai, ed è veloce da matti.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Provalo nel browser</b></a> ·
  <a href="#how-it-works-by-a-button">Come funziona, il film</a> ·
  <a href="#see-it-in-action">Guardalo in azione</a> ·
  <a href="#write-it-your-way">Scrivila a modo tuo</a> ·
  <a href="#put-it-in-your-engine">Nel tuo motore</a> ·
  <a href="#ui-for-everybody">UI per tutti</a> ·
  <a href="#tried-by-humans">Provato da esseri umani</a> ·
  <a href="#fast-and-measured">Veloce</a> ·
  <a href="#web-standards">Standard del web</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Press kit</a>
</p>

**Ruin** è un sistema di UI per giochi e app. Scrivi HTML e CSS, oppure Rust in modalità immediata, oppure widget persistenti, o tutti e tre nella stessa pagina. Ruin impagina secondo le regole di CSS, disegna sulla GPU e poi fa solo il lavoro che un cambiamento richiede: passare sopra un pulsante ne ridisegna uno solo, un contatore ricompone una riga di testo, e un fotogramma in cui non cambia nulla costa una frazione di microsecondo.

Ti dice anche esattamente che cosa non sa fare. Ogni proprietà che ignora e ogni valore che non riesce a leggere è una diagnosi con una riga, una colonna e una correzione, così tu (o [il tuo agente di programmazione](../../llms.txt)) impari che cosa funziona perché te lo dicono, invece di tirare a indovinare.

<a id="who-and-why"></a>

## Chi e perché???

Ciao, sono [Nick](https://www.nickdarnell.com/), essere umano, e vorrei *rovinare* la tua UI. Lavoro nel settore dei videogiochi da circa 20 anni e scrivo software (con le mani). La maggior parte di quel tempo l’ho passata a scrivere UI, tantissima UI. Almeno dieci di quegli anni li ho passati a Epic Games, e buona parte a lavorare su Slate e a creare UMG. Guarda, se hai mai fatto un progetto complesso come un gioco, ti ritrovi con almeno due sistemi di UI. Unreal ha Slate + SlateIM + UMG, Canvas UI, Motion Graphics e una WebView. Sono un sacco di sistemi di UI diversi. Quasi tutti i giochi finiscono con quello che usano per la UI del gioco, più dear imgui per il debug o per la UI del loro editor. Per le app la storia è simile ma diversa: devono girare ovunque e sembrare native.

Per questo progetto ho costruito diversi prototipi e ho tenuto alcuni pezzi più piccoli, come [Glyphux](https://github.com/Azazel-Labs/Glyphux), ma alla fine ho deciso di usare HTML/CSS come base per lo stile. È estensibile e, diciamocelo, quasi nient’altro ha richiesto così tanto lavoro e dibattito umano per trovare un modo di comunicare visivamente tutte le informazioni del web. Qualsiasi altra cosa sarebbe solo una versione peggiore e più piena di opinioni.

Ma se avessi tenuto il progetto SOLO come una webview o una cosa tipo libRocket, sarebbe stato l’ennesimo motore di UI accanto al quale, prima o poi, serve un altro sistema di UI per tutto il resto.

Quindi eccoci qui. Proverò a costruire l’ultimo sistema di UI che ti servirà per il tuo gioco o la tua app. Ti serve una UI di debug? Ci penso io. Minimappe in 3D? Ci penso io. Una UI stilizzata e raffinata? Ci penso io. Molto portabile? Ci penso io. Veloce? Ci penso io. Che funzioni in tutte le lingue del mondo? Ci penso io. Vuoi buoni strumenti di debug integrati, riflettori di widget, debugger degli stili, registratori di timeline per analizzare i fotogrammi? Ci penso io. UI per dispositivi embedded? Lettori di ebook? VR? UI per l’auto? Ci penso io.

Dai, unisciti a me, *roviniamo* la UI per sempre.

Aspetta, ancora una: non sistemarlo nella UI, *Ruin* it.

**Le novità**, in immagini. Le tre più recenti, e [tutte le note di rilascio](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Perché Ruin

Un solo sistema di UI per l’HUD, i pannelli di debug, l’editor e l’app, su tutto ciò per cui pubblichi:

| | Dove gira |
|---|---|
| 🖥️ **Computer** | Windows, macOS e Linux, e [Linux senza alcun desktop](../../examples/installer/README.md), per totem e programmi di installazione |
| 📱 **Telefoni e tablet** | [Android](../../docs/guide.md#an-android-app) e [iOS](../../docs/guide.md#an-ios-app), con la tastiera, gli appunti, i font e la dimensione del testo del sistema, [HarmonyOS](../../examples/harmony/README.md), per ora con tutto tranne gli appunti, e i [telefoni su cui gira Linux stesso](../../examples/linux-phone/README.md), con Phosh o Plasma Mobile |
| 🌐 **Il web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), su WebGPU o WebGL 2, o sulla CPU se mancano, e [telefoni con i tasti](../../examples/cloud-phone/README.md) che ricevono le loro app dai server di Cloud Phone |
| 🎮 **Motori di gioco** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md) o [il tuo](../../docs/engines.md), da Rust o C |
| 📺 **Televisori** | [Android TV, Google TV](../../examples/tv/README.md) e [Apple TV](../../examples/tv/README.md#on-an-apple-tv), dal divano, con il telecomando |
| 📖 **E-reader** | [reMarkable e Kobo](../../examples/ereader/README.md), con il tocco, nei 16 grigi del loro inchiostro |
| ⌚ **Orologi e auto** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) e [Android Automotive](../../examples/car/README.md), con il tocco, la corona o la manopola dell’auto |
| 🥽 **Visori** | [VR nel browser](../../docs/guide.md#in-a-headset), con il controller, con la mano o girando la testa, e un’app per iPad in una finestra su [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), con gli occhi e un pizzico |
| 👓 **Occhiali smart** | [Meta Ray-Ban Display ed Even Realities G2](../../examples/glasses/README.md), in linee sottili di luce senza niente dietro, scorrendo e con un pizzico o un tocco |
| 🎹 **Plugin audio** | [VST3 e CLAP](../../examples/audio-plugin/README.md), nella finestra del programma musicale, con manopole legate ai parametri del plugin |
| 📟 **Terminali** | [In caratteri](../../examples/terminal/README.md), o in pixel veri dove il terminale mostra immagini, anche via SSH |
| 👾 **Console portatili** | [Nintendo DS](../../examples/nds/README.md), con una pagina su ogni schermo e un pennino, [Nintendo 3DS](../../examples/3ds/README.md), con vera profondità in quello superiore, [PS Vita](../../examples/vita/README.md), con il tocco e con i pulsanti, [PSP](../../examples/psp/README.md), e [quelle di Anbernic e altre con Linux](../../examples/handheld/README.md), con i loro pulsanti, senza desktop e senza GPU |
| 🎛️ **Stream Deck** | [Un’unica pagina dietro tutti i tasti](../../examples/streamdeck/README.md): ciò che mostra continua da un tasto all’altro, e via USB passa solo ciò che è cambiato |
| 🕹️ **Cose minuscole** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) e carta elettronica, [addormentata a batteria](../../examples/epaper/README.md) o [sotto un dito](../../examples/papers3/README.md): la pagina viene compilata in anticipo, e l’intero programma pesa da 46 a 240 KB |

Le app per telefono, i televisori, gli e-reader, gli orologi, le auto, i visori, gli occhiali smart, le console portatili, lo Stream Deck e le cose minuscole finora hanno girato solo in emulatori e simulatori, i telefoni con i tasti solo in un browser impostato come uno di loro, e nessuno ha ancora provato un gamepad vero o uno Steam Deck. Ne hai uno? [Raccontaci com’è andata](#tried-by-humans).

- ✍️ **Tre modi di scriverla, mescolati a piacere.** HTML e CSS per schermate e menu, modalità immediata per pannelli di debug e strumenti, e widget persistenti con una macro `ui!` controllata in compilazione per le app.
- 🔗 **Markup che chiama il tuo codice.** `{{money(gold)}}` mostra un valore, `{{if ready}}…{{/if}}` sceglie che cosa appare, e `on:activated="{{buy(item.id)}}"` chiama il tuo gestore, in Rust, C, C#, Lua, Python, Godot o uno script ([come](../../docs/binding.md)).
- 📐 **Layout secondo gli standard del web.** Flexbox, griglie, float, posizionamento e testo in linea, messi alla prova dai test che i produttori di browser condividono. Ruin supera più di tre quarti dei 21.317 test CSS che non richiedono JavaScript ([che cosa coprono](#web-standards)).
- ⚡ **Veloce, e veloce a ogni fotogramma.** Solo ciò che un cambiamento raggiunge viene ristilizzato, reimpaginato o ridipinto. Transizioni, keyframe e rotazioni 3D seguono l’orologio della GPU senza reimpaginare nulla. Un fotogramma in cui non cambia nulla richiede meno di un microsecondo.
- 🎮 **Fatto per i giochi.** La finestra di Ruin [legge i gamepad](../../docs/guide.md#gamepads-in-the-window), e le pagine mostrano [i pulsanti](../../docs/input.md#pictures-of-the-buttons) di quello che il giocatore ha in mano. A schermo diviso ogni giocatore ha il suo cursore di testo e la sua tastiera su schermo, e `ruin check --deck` trova i testi troppo piccoli per uno Steam Deck. Nel tuo motore, Ruin può usare il tuo sistema di job e il tuo renderer.
- 🛰️ **UI che sta nel mondo.** In [tutti i motori qui sopra tranne macroquad](../../docs/world.md), una pagina può stare sospesa nella scena 3D, disegnata direttamente nel suo fotogramma senza una texture di mezzo: nitida da qualsiasi distanza, curvata attorno a chi legge, con i suoi strati in rilievo e gli oggetti del gioco davanti. In Unreal la sua leva o il suo indicatore può essere [un oggetto vero di quel mondo](../../examples/unreal/README.md#controls-the-game-draws): [Cold Berth](../../examples/unreal/README.md#cold-berth) è un gioco senza nessun altro HUD.
- 🏠 **A casa su ogni sistema.** Un solo stile, `ruin:native`, assomiglia a Windows 11, macOS, GNOME, KDE, iOS o Android, a seconda di dove si trova, e segue la modalità scura dell’utente. Gli screen reader leggono la pagina nella finestra di Ruin sui computer, e anche sul web. Oppure ignora il sistema e dalle un aspetto che non somiglia a niente.
- 🔌 **La GPU non serve.** Il renderer CPU di Ruin disegna le stesse pagine e, come quello per GPU, ridisegna solo ciò che è cambiato. Compilato senza il codice GPU, va bene anche per dispositivi Linux embedded: totem, pannelli di controllo, piccole schede.
- 🌍 **Testo vero.** Testo composto a dovere, pagine da destra a sinistra con lo stesso foglio di stile, emoji a colori, matematica, testo MSDF che resta nitido a ogni scala, e testo che si restringe o cresce per stare nel suo riquadro in ogni lingua.
- ✨ **Le cose belle.** Sfocatura dello sfondo, filtri, trasformazioni e viste 3D, bordi con immagini, SVG, Lottie, gradienti, effetti GPU personalizzati scritti in Rust e impostati da CSS, pannelli agganciabili, tabelle virtualizzate da 100.000 righe, e drag and drop.
- 🔍 **Ispettore e debugger dei fotogrammi integrati.** Premi Ctrl+Maiusc+W in una finestra di Ruin, o dentro il tuo gioco in uno qualsiasi dei motori qui sopra, per scegliere un elemento e vedere i suoi stili, le sue animazioni e la riga di markup o di codice che l’ha creato. Registra i fotogrammi attorno a uno scatto e ripercorrili all’indietro per vedere quanto è costato ciascuno, oppure catturane uno e riproducilo disegno per disegno. Un piccolo pannello delle prestazioni mostra gli ultimi 120 fotogrammi e indica l’elemento dietro l’ultima ricostruzione, e `ruin capture` legge in seguito un fotogramma o una registrazione salvata ([come](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Come funziona, raccontato da un pulsante

<a href="https://azazel-labs.github.io/Ruin/film/#lang=it"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Guarda il film**](https://azazel-labs.github.io/Ruin/film/#lang=it): ventinove minuti su come un pulsante passa dal markup ai pixel, e un clic torna fino alla pagina. Non è un video. Ruin disegna ogni fotogramma mentre guardi, e il film, il narratore, i suoni e il lettore sono [un solo file HTML](../../examples/film/player) che non ne richiede altri.

<a id="see-it-in-action"></a>

## Guardalo in azione

In ogni clip qui sotto è Ruin che disegna: una pagina o un’app Rust usata come farebbe una persona, con puntatore, tasti e digitazione, e registrata fotogramma per fotogramma.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>Layout secondo le regole di CSS</b>: flex che va a capo, griglie e testo reimpaginati a ogni larghezza (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Griglie adattive</b>: media query, span e <code>order</code> portano una dashboard in tempo reale da quattro colonne a una, con le barre che si animano sulla GPU per tutto il tempo (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100.000 righe</b> in modalità immediata, costruite una schermata alla volta: ordina, ridimensiona le colonne, filtra e scegli (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>Un HUD di gioco che non sta mai fermo</b>: barre, tempi di ricarica, un radar con 2.400 punti, nemici e numeri dei danni, migliaia di elementi scritti dall’app a ogni fotogramma sulle vie veloci di Ruin, e un menu di pausa con le frecce o la croce direzionale, sopra un mondo che il gioco disegna da sé in un canvas, in una sola passata di shader (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14.400 animazioni insieme</b>: 4.800 tessere che girano, cambiano colore e sfumano con l’orologio della GPU, senza reimpaginare nulla nel frattempo (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ dal vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Campi e focus</b>: passare sopra, premere, scrivere, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ dal vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>Un menu di gioco</b>, con il mouse e con i tasti, come farebbe la croce direzionale di un gamepad (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ dal vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Drag and drop</b> senza codice: <code>draggable</code>, <code>dropzone</code> e <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ dal vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Tutti i controlli</b>, un solo foglio di stile di token (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>Da destra a sinistra</b> con lo stesso foglio di stile: le proprietà logiche (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) seguono <code>direction</code>, e il testo arabo viene composto e riordinato (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>CSS moderno, niente codice</b>: <code>:has(input:checked)</code> dà lo stile a ogni carta, al conteggio e al pulsante in base a ciò che è selezionato, ogni colore è <code>oklch()</code> o ricavato da uno con <code>color-mix()</code> e i colori relativi, e le regole sono annidate (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container query</b>: una carta di unità, tre layout, ciascuno scelto da <code>@container</code> in base alla larghezza del pannello in cui si trova e non a quella della finestra, e un ripiegamento attivato da <code>:has()</code> su una casella che fa scorrere la squadra con una transizione di <code>width</code>, con le carte che cambiano layout a metà strada (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Transizioni flex</b>: una selezione di eroi in sagome SVG in linea con bagliori <code>drop-shadow</code>, dove passare sopra fa una transizione di <code>flex-grow</code>, e ogni pannello scala il suo nome con unità <code>cqi</code> e mostra le sue statistiche con <code>@container</code> mentre si allarga, tutto a metà movimento; scegliere un eroe è un pulsante di opzione e <code>:has()</code>, niente codice (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Transizioni di layout</b>: ogni riga conserva il suo posto in ogni ordinamento come proprietà personalizzata e il suo <code>top</code> segue quello scelto; <code>top</code> ha una transizione, quindi la pagina viene reimpaginata a ogni fotogramma e le righe scivolano ai loro nuovi posti, con un pulsante di opzione e <code>:has()</code> e niente codice (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Navigazione con il gamepad</b>: <code>navkeys="dpad"</code> percorre un elenco di impostazioni con su e giù, passando per cursori, pulsanti di opzione e un menu a discesa, che usano sinistra e destra, e Invio aziona un interruttore; l’anteprima e l’aiuto rispondono con <code>:has()</code>, senza codice (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Tastiere a schermo diviso</b>: quattro giocatori cercano ciascuno nella propria scorta con il proprio gamepad e la propria tastiera su schermo, in QWERTY, AZERTY, una griglia dalla A alla Z e una griglia pensata per la croce direzionale, tutti insieme e senza tastiera di sistema; ogni tastiera resta nella vista del suo giocatore (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Posizionamento con ancore</b>: ogni tooltip e ogni menu è posto accanto al suo slot con <code>position-area</code> e si ribalta ai bordi con <code>position-try-fallbacks</code>, e un’etichetta segue la missione che indica mentre il registro scorre, nascosta da <code>position-visibility</code> quando la missione esce di vista, senza codice (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Testo che ci sta</b> in ogni lingua: <code>text-fit: shrink</code> rimpicciolisce ogni etichetta quanto basta per il suo pulsante, <code>text-fit: grow</code> rende il titolo grande quanto la sua larghezza, e <code>text-fit: shrink box</code>, solo di Ruin, manda di nuovo a capo il consiglio nella dimensione che sta nel suo riquadro (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ dal vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Modalità immediata</b>, scritta come ImGui (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ dal vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Widget persistenti</b> con la macro <code>ui!</code> e il binding dei dati (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ dal vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>Un editor di giochi</b> in modalità immediata: albero, menu a discesa, menu e un ispettore costruito <a href="../../docs/properties.md">da una struct</a> (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ dal vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Keyframe e transizioni</b> con l’orologio della GPU, nulla viene reimpaginato (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Le proprietà personalizzate registrate</b> (<code>@property</code>) hanno transizioni e animazioni, così l’angolo di un gradiente o l’avanzamento di un anello si muove con fluidità (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>Trasformazioni 3D</b> in prospettiva, con facce che si nascondono quando sono girate (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Prospettiva</b>: ogni copertina girata in 3D è disegnata direttamente attraverso la sua proiezione, così titoli e grafica restano nitidi a ogni profondità; dove si gira ciascuna dipende da dove sta rispetto a quella scelta, con <code>:has()</code> e i combinatori di fratelli, e ci scivola con una transizione di <code>transform</code> (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>Viste 3D</b>: il riquadro di un elemento riceve una sua telecamera, e poche righe di Rust ci disegnano anelli, archi, dischi e frecce a ogni fotogramma, proiettati con esattezza da qualsiasi angolo; i clic colpiscono la forma che hanno sotto, e i nominativi sono semplice markup fissato a punti della scena (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Sfere e capsule illuminate</b>: in una vista 3D, una sfera è il suo contorno esatto riempito con un gradiente che la ombreggia da una sola luce, riflesso compreso, e una capsula è ombreggiata di traverso come un’asta; una piccola app Rust ordina gli atomi e i legami della caffeina da dietro in avanti e li disegna a ogni fotogramma, e l’etichetta sopra l’atomo scelto è markup fissato a esso (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>Un’isola intera come un’unica mappa</b>: una vista 3D va dalla costa alle strade senza caricamenti in mezzo. Un’app Rust crea l’isola e la consegna come modelli che la GPU conserva, grossolani in lontananza e più fini da vicino; i nomi e le icone sono markup fissato al suolo, che si fanno spazio a vicenda, e il navigatore trova un’altra strada dopo una svolta sbagliata. Funziona con mouse, dita o gamepad (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Terreno da scavare</b>: terreno di voxel in una vista 3D, con la superficie trovata con marching cubes, quindi ha grotte e sporgenze e resta liscio. Scavare, costruire e levigare rifanno solo la parte che toccano (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Nomi del bottino che stanno fermi</b>: ogni nome è un pulsante che l’app crea quando cade un oggetto, posto sopra di esso in una vista 3D. Prende il posto libero più vicino e lo tiene mentre la telecamera segue l’eroe; raccogliere un oggetto non sposta nessun altro nome. Il posizionamento è un piccolo file a sé che puoi prendere in prestito (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>Una visual novel, battuta a macchina</b>: ogni lettera compare con un suo ritardo di animazione, quindi una riga che si sta scrivendo non costa altro che l’orologio, e i personaggi reagiscono quando la scrittura arriva alla parola che li fa reagire. Anche la storia è markup, in inglese, tedesco e arabo, con risposte da scegliere e due finali; una piccola app Rust la legge (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Linee nascoste, attenuate</b>: in una vista 3D, sfere e capsule piene nascondono le linee dietro di loro, e Ruin divide ogni linea, anello e orbita dove esce di vista e disegna quella parte più tenue, così il lato lontano del pianeta e le orbite che gli passano dietro si leggono ancora; i nomi delle lune sono testo posto in 3D (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Forme clip-path</b>: <code>polygon()</code>, <code>circle()</code> e <code>inset()</code> calcolati con esattezza per ogni pixel nello shader, nitidi a ogni dimensione, senza maschere; le dodici punte dell’emblema stanno su proprietà personalizzate registrate, quindi si trasforma da una forma all’altra con una transizione (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Pannelli agganciabili</b>: trascina una scheda sul bordo di un pannello per dividerlo, tra le sue schede per impilarla lì, o nel suo stesso pannello per farla fluttuare in una finestra che sposti e ridimensioni; la disposizione è un valore che l’app conserva e salva come una riga di testo (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>L’ispettore dei widget</b>: Ctrl+Maiusc+W in qualsiasi finestra di Ruin, o in quella di un gioco, tramite l’API C. Scegli un elemento per vedere il suo riquadro, dove è stato scritto, i suoi stili, la sua cascata e le sue animazioni, agganciato al bordo o fluttuante come una finestra che sposti e ridimensioni (<a href="../../docs/inspector.md">ispezione</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Conosce il tuo codice.</b> In una UI costruita in Rust o C, l’ispettore mostra la riga che ha costruito ogni widget. Punta sull’app e lui ti segue; fai clic su una riga per aprirla nel tuo editor, o filtra per una riga per trovare tutto ciò che ha costruito (<a href="../../docs/inspector.md#where-code-built-a-widget">righe di codice</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: una sola chiamata cambia lo stile di tutti i controlli, da un editor denso a un HUD di gioco sopra la scena (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ dal vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
Animazioni <b>Lottie</b>, come elemento (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ dal vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Filtri di sfondo</b>: sfocatura e saturazione che si animano (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Effetti scritti in Rust</b>, registrati per nome e impostati da CSS: <code>effect: lightning</code>, con proprietà personalizzate per colore, numero e portata che le transizioni ammorbidiscono (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ dal vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Metodi di fusione</b>: tutti e sedici i <code>mix-blend-mode</code> di CSS, da multiply a luminosity, sia su GPU sia su CPU (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ dal vivo</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Scrivila a modo tuo

È la prima volta? [Per iniziare](../../docs/start.md) ha un programma intero da copiare per ognuno di questi modi.

**HTML e CSS**, ricaricati dal vivo mentre modifichi, con CSS standard dove Ruin lo supporta:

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

Per vederla, salvala come `menu.html` e aprila con il comando `ruin`, che [Rust](https://rustup.rs) 1.93 o successivo installa:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Su Linux installa prima gli header di libudev (`apt install libudev-dev`, o `dnf install systemd-devel`): la finestra li usa per leggere i gamepad.

Oppure modifica una pagina [nel tuo browser](https://azazel-labs.github.io/Ruin/playground/), senza installare nulla. In un’app Rust, è una riga:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Modalità immediata**, scritta come Dear ImGui. Un fotogramma che costruisce la stessa UI non cambia nulla:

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

**Widget persistenti** che seguono i tuoi dati, con gli errori scoperti in compilazione:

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

## Nel tuo motore

Per Unreal, Unity, Godot, Bevy, macroquad e Lumina, [ogni versione](https://github.com/Azazel-Labs/Ruin/releases/latest) ha un plugin da scaricare: scompattalo e lancia il suo `setup.bat` o `setup.sh` con la cartella del tuo gioco. Installa Rust se ti serve, compila dai sorgenti e mette il plugin dove il motore lo cerca.

- **Rust:** un solo crate, `ruin`, con la finestra, il renderer GPU e ogni modo di scrivere dietro una feature. Senza di esse non compila alcun codice per GPU o finestre.
- **Il tuo renderer:** leggi la display list di Ruin o il delta di ogni fotogramma, e disegnalo a modo tuo.
- **C e C++:** collega una libreria, chiamala una volta per fotogramma e disegna quello che ti restituisce con un solo shader, come faresti con Dear ImGui. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) è generato e controllato in CI.
- **C# e Unity:** binding P/Invoke di tutta l’API C, generati con l’header e testati in CI ([documentazione](../../docs/csharp.md)), e un componente Unity che mostra una pagina ([esempio](../../examples/unity/README.md)).
- **Lua:** una pagina che mostra una semplice tabella Lua, per LuaJIT e LÖVE, su tutta l’API C ([documentazione](../../docs/lua.md)).
- **Swift:** un elemento di una pagina come un valore con tutto ciò che ha, sopra tutta l’API C ([documentazione](../../docs/swift.md)), e un’[app per Apple Watch](../../examples/apple-watch/README.md).
- **Python:** finestre e immagini i cui valori sono normali liste, dict e dataclass, con decoratori per ciò che la pagina chiama ([documentazione](../../docs/python.md)).
- **Qualsiasi altro linguaggio:** l’API C è descritta in un file JSON, fatto per generarne un wrapper ([guida](../../docs/other-languages.md)).
- **Un modo tutto tuo di scriverla:** il confronto di ogni versione con la precedente è pubblico in Rust e C, quindi un gioco può avere un linguaggio suo. L’esempio è HTML e CSS mescolati con Lua ([guida](../../docs/front-ends.md)).
- **Godot 4:** un nodo `RuinView` disegnato dal `RenderingDevice` di Godot, sopra la tua scena 3D, e `RuinPage`, lo stesso in C# ([esempio](../../examples/godot/README.md)).
- **Bevy 0.20:** un componente `RuinPage`, disegnato sul dispositivo GPU di Bevy, con i clic come eventi di Bevy ([esempio](../../examples/bevy/README.md)).
- **Unreal Engine 5:** una `URuinView` scritta in Rust con [Ferreal](https://github.com/Azazel-Labs/Ferreal), disegnata dallo shader di Ruin sulla GPU di Unreal ([esempio](../../examples/unreal/README.md)). Un plugin solo in C++ usa invece una libreria già compilata e non ha bisogno di Rust ([come](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** una pagina sopra la finestra o in piedi in un mondo, disegnata dal renderer Vulkan di un motore C++ tramite l’API C, con i suoi shader in Slang ([esempio](../../examples/lumina/README.md)).
- **macroquad 0.4:** una `RuinPage` che aggiorni e disegni nel ciclo del tuo gioco, su computer, nei browser e sui telefoni ([esempio](../../examples/macroquad/README.md)).
- **Plugin audio:** una pagina come editor di un plugin VST3 o CLAP, nella finestra del programma musicale, con manopole legate ai parametri del plugin ([esempio](../../examples/audio-plugin/README.md)).
- **Dispositivi embedded:** su Linux con X11 o Wayland, la feature `window-software` apre una finestra disegnata dalla sola CPU, senza wgpu nella build. Le serve la libreria standard di Rust, quindi è per schede con un sistema operativo, non per microcontrollori nudi. Un canvas disegnato da un tuo shader richiede comunque una GPU.
- **Linux senza desktop:** un programma di installazione, un totem o un pannello di controllo, senza X11 né Wayland. Con la feature `linux-console-kms` la pagina va direttamente sullo schermo (KMS), e Ruin legge da sé la tastiera, il mouse e il touchscreen ([esempio](../../examples/installer/README.md), [come](../../docs/guide.md#on-linux-without-a-desktop)). Altrove, disegna in memoria con `ruin::paint::cpu::Renderer` e copia i pixel RGBA8 sul tuo schermo.
- **Console portatili retrò con Linux:** un launcher di giochi per quelle di Anbernic e simili, disegnato dalla CPU direttamente nel framebuffer del kernel e comandato con i pulsanti della console. Una macchina virtuale con lo stesso processore ci gioca ogni notte, e non ha ancora girato su una vera ([esempio](../../examples/handheld/README.md)).
- **Telefoni con Linux:** la stessa finestra su un telefono con Phosh o Plasma Mobile, con l’aspetto di quel telefono e la sua tastiera. Gira ogni notte su telefoni virtuali, e non ha ancora girato su uno vero ([esempio](../../examples/linux-phone/README.md), [come](../../docs/guide.md#a-linux-phone-app)).
- **Un terminale:** la stessa pagina disegnata con testo, bordi e caratteri a blocchi, con il mouse, anche via SSH, o in pixel veri dove il terminale mostra immagini ([esempio](../../examples/terminal/README.md), [come](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** un’unica pagina dietro tutti e quindici i tasti, con ciò che sta fra loro nascosto, e via USB passa solo ciò che è cambiato. Gira con uno virtuale che Linux crede collegato, e non ha ancora girato su uno vero ([esempio](../../examples/streamdeck/README.md)).
- **Nintendo DS:** uno xilofono con una pagina su ogni schermo, suonato con il pennino, con le pagine [compilate in anticipo](../../examples/small/README.md) in 239 KB. Un emulatore lo suona ogni notte, con immagini e suono, e non ha ancora girato sulla console stessa ([esempio](../../examples/nds/README.md)).
- **Nintendo 3DS:** tutto Ruin, disegnato sulla CPU e portato su entrambi gli schermi dal chip grafico della console, quello superiore con la profondità. Un emulatore ci gioca ogni notte, e non ha ancora girato sulla console stessa ([esempio](../../examples/3ds/README.md)).
- **PS Vita:** tutto Ruin, disegnato sulla CPU, con le immagini che scorrono e crescono affidate al chip grafico della console. Un emulatore ci gioca ogni notte, e non ha ancora girato sulla console stessa ([esempio](../../examples/vita/README.md)).
- **Sony PSP:** tutto Ruin su una console del 2004. Un emulatore ci gioca ogni notte, e non ha ancora girato sulla console stessa ([esempio](../../examples/psp/README.md)).
- **Occhiali smart:** la pagina come luce sopra quello che vedi, su Meta Ray-Ban Display (70 KB da scaricare) e sugli Even Realities G2, che mostrano immagini disegnate da Ruin sul telefono. Gira in Chrome alle dimensioni degli occhiali e nel simulatore di Even, e non ha ancora girato su un paio vero ([esempio](../../examples/glasses/README.md)).
- **Playdate:** una console troppo piccola per tutto Ruin, quindi [la pagina viene compilata in anticipo](../../examples/small/README.md), e il layout flexbox di Ruin e un piccolo pittore la mostrano in 66 KB. Gira nel simulatore di Panic, e non ha ancora girato su un Playdate ([esempio](../../examples/playdate/README.md)).
- **Game Boy Advance:** allo stesso modo, in 91 KB, a 60 fotogrammi al secondo. Un emulatore ci gioca ogni notte, e non ha ancora girato sulla console stessa ([esempio](../../examples/gba/README.md)).
- **Analogue Pocket:** allo stesso modo, a 320 per 240 con colori a 16 bit, su openfpgaOS. Un emulatore ci gioca ogni notte, e non ha ancora girato su un Pocket vero ([esempio](../../examples/pocket/README.md)).
- **ESP32-C3:** un touchscreen su un chip con 400 KB di memoria e senza sistema operativo, fatto allo stesso modo in circa 125 KB. Gira ogni notte nell’emulatore di Espressif, e non ha ancora girato su un vero ESP32-C3 ([esempio](../../examples/esp32/README.md)).
- **ESP32:** lo stesso termostato su una scheda vera, la ESP32-2432S028R o "schermo giallo economico", dal 29 dicembre 2026. Tutto il suo touchscreen da 320 per 240 può essere ridisegnato 61 volte al secondo, con colori a 16 bit ([su che cosa ha girato, e che cosa è stato misurato](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** allo stesso modo, in meno di 64 KB, di cui 29 di Ruin, su uno schermo a innesto con quattro pulsanti. Un emulatore del suo chip lo esegue a ogni modifica, e non ha ancora girato su un vero Pico ([esempio](../../examples/pico/README.md)).
- **Flipper Zero:** un gioco di dadi su 128 per 64 pixel accesi o spenti, fatto allo stesso modo in 72 KB. Un emulatore ci gioca ogni notte, e non ha ancora girato su uno vero ([esempio](../../examples/flipper/README.md)).
- **TI-89:** una tavola periodica su una calcolatrice grafica del 1998, fatta allo stesso modo per il suo 68000 e i suoi 256 KB di memoria. Un emulatore la usa ogni notte, e non ha ancora girato su una vera ([esempio](../../examples/calculator/README.md)).
- **NumWorks:** che voto ti serve all’esame finale, su una calcolatrice grafica con schermo a colori, fatto allo stesso modo in 66 KB. Il simulatore di NumWorks stesso lo esegue ogni notte, e non ha ancora girato su una vera ([esempio](../../examples/numworks/README.md)).
- **Carta elettronica:** una dashboard per la casa su un pannello da 7,5 pollici, fatta allo stesso modo per un ESP32-C3 a batteria che dorme tra un aggiornamento e l’altro. Ruin disegna con i pochi inchiostri del pannello e aggiorna solo ciò che è cambiato. Gira in un simulatore, e non ha ancora girato su un pannello vero ([esempio](../../examples/epaper/README.md), [come](../../docs/guide.md#electronic-paper)).
- **E-reader:** un’app di lettura per il reMarkable e i Kobo più recenti, le cui pagine si girano in un solo aggiornamento senza lampeggiare, e i cui pulsanti rispondono prima in bianco e nero. Gira su un reMarkable 2 emulato con il sistema del suo produttore, e non ha ancora girato su uno vero. Per il Kobo è stata solo compilata, perché non ha un emulatore ([esempio](../../examples/ereader/README.md)).
- **Carta elettronica che si muove:** una lista della spesa per l’M5Stack PaperS3 che scorre sotto un dito e continua a scivolare. Il programma pilota da sé il pannello nudo, e ogni punto d’inchiostro si inverte ovunque si trovi, senza aspettare alcun aggiornamento. Gira su un pannello simulato, e non ha ancora girato su uno vero ([esempio](../../examples/papers3/README.md)).
- **Pebble Time 2:** allo stesso modo, un’app per orologio con tocco in 57 KB. Gira nell’emulatore di Pebble, e non ha ancora girato su un orologio ([esempio](../../examples/pebble/README.md)).
- **Apple Watch:** una pagina in un’app SwiftUI, disegnata dalla CPU, perché l’Apple Watch non dà Metal alle app, e fatta scorrere con la corona. Ha girato nel simulatore di Apple, ma non ancora su un orologio ([esempio](../../examples/apple-watch/README.md)).
- **Android TV e Google TV:** un’app che mostra cosa c’è da vedere e lo riproduce, con il telecomando. Gira ogni notte nell’emulatore TV di Google, e non ha ancora girato su un televisore vero ([esempio](../../examples/tv/README.md), [come](../../docs/guide.md#a-tv)).
- **Apple TV:** la stessa app, con i pulsanti del telecomando, e con scorrimenti, colpetti e cerchi sulla sua superficie touch. I suoi pulsanti vengono premuti ogni notte nel simulatore di Apple, dove la disegna la CPU. Restano da provare il disegno con la GPU di una Apple TV e gli scorrimenti su un telecomando vero ([esempio](../../examples/tv/README.md#on-an-apple-tv)).
- **Piattaforme:** la CI prova Ruin su Windows (x86-64 e ARM), macOS (chip Apple e Intel), Linux (x86-64, ARM a 64 e a 32 bit, glibc e musl) e sul web. Ogni notte fa anche girare delle app nei simulatori di iPhone e Apple TV e negli emulatori Android per orologi, auto e TV. Per Linux RISC-V e FreeBSD controlla soltanto che Ruin si compili. Ruin può disegnare un’intera app su [Android](../../examples/android/README.md) e [iPhone](../../examples/ios/README.md), con l’aspetto del telefono, su [un orologio Wear OS](../../examples/wear/README.md) e sullo [schermo di un’auto](../../examples/car/README.md). L’app per iPhone si apre anche su iPad e in una finestra su [Apple Vision Pro](../../docs/guide.md#an-ios-app). Lì ha girato nel simulatore di Apple, ma non ancora su un vero Vision Pro.
- **HarmonyOS:** un’app del tipo proprio del sistema, senza nulla di Android: la pagina risponde al tocco e usa la tastiera del telefono, il suo font, le sue emoji e la sua modalità scura. Gira in un emulatore di OpenHarmony, il sistema open source alla base di HarmonyOS, e non ha ancora girato su un telefono Huawei ([esempio](../../examples/harmony/README.md)).
- **Il web:** lo stesso renderer come WebAssembly, su WebGPU o WebGL 2, o sulla CPU se mancano ([playground](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** la cassa di una bancarella del mercato su telefoni economici con i tasti, le cui app girano in un browser su un server che manda al telefono cosa disegnare. Ruin ha la pagina e i tasti come WebAssembly, e a mostrarli sono il testo e i riquadri del browser stesso, a 240 per 320 e 128 per 160. Gira in Chrome impostato come il telefono, e non ha ancora girato su Cloud Phone ([esempio](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md) spiega passo per passo come mettere Ruin in un tuo motore, e [`docs/input.md`](../../docs/input.md) come collegarne l’input.

In cinque motori. Ruin disegna la pagina, e il gioco fa il resto:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, sopra il modello Third Person</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, sopra Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, sopra la demo Third Person Shooter</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, sopra Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, con la pagina in piedi nel mondo, dietro il planetario meccanico che segue</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
Ancora <b>Lumina</b>, con l’HUD e il menu di pausa di un piccolo gioco</td></tr>
</table>

Le prime quattro demo sono dei loro autori: il README di ogni esempio dice di chi, con quale licenza, e come metterci sopra la pagina.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Controlli scheumorfici, fatti con le mesh del tuo gioco

I controlli di una pagina non devono per forza stare sulla pagina. In [Cold Berth](../../examples/unreal/README.md#cold-berth), un esempio per Unreal, il negozio è un ologramma, e due dei suoi controlli sono oggetti sul bancone: una leva che ne abbassa la luce e un grosso pulsante per comprare.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

La leva e il pulsante sono mesh di Unreal, con le sue luci e le sue ombre. Sono anche un semplice cursore e un semplice pulsante nell’HTML del negozio:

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

- **Ruin ha il controllo.** `appearance: host(...)` gli dice di non dipingere nulla lì. Conserva comunque il valore del cursore, gestisce il passaggio sopra, la pressione, il focus, il mouse e il gamepad, e chiama il gioco quando il pulsante viene premuto.
- **Unreal ha l’oggetto.** La leva oscilla quando cambia il valore del cursore, e il mouse può afferrare la mesh stessa.
- **CSS ha la sensazione.** Quanto velocemente affonda il pulsante, e come brilla quando ha il focus, è premuto o costa troppo, sono proprietà personalizzate con transizioni, che Unreal legge mentre cambiano.

Le luci lungo la schiena del pilota funzionano allo stesso modo: sono mesh sulla tuta, illuminate da una pagina che mostra la salute. [Farne di tue](../../examples/unreal/README.md#controls-the-game-draws) richiede un componente e poche righe di C++, e [qualsiasi motore](../../docs/engines.md#controls-the-engine-draws) può fare lo stesso tramite l’API di Ruin.

<a id="on-devices-large-and-small"></a>

## Su dispositivi grandi e piccoli

Quelli piccoli, i telefoni, gli orologi, un’auto, un televisore, un e-reader, un visore e degli occhiali, ciascuno registrato nel suo emulatore o simulatore, o in Chrome alle loro dimensioni per gli occhiali di Meta e Cloud Phone:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Console portatile retrò con Linux</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Carta elettronica</b></td>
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
<b>Telefoni con Linux</b></td>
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
<b>Android TV e Google TV</b>, e la stessa app gira su Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, dove l’esempio per iPhone si apre così com’è</td>
</tr>
</table>

E in un terminale, prima in caratteri, poi nei pixel che alcuni terminali sanno mostrare. Il programma può stare su un’altra macchina, via SSH:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

E su Linux senza alcun desktop, dove la pagina ha tutto lo schermo, la tastiera e il mouse:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Per iniziare un’app tua:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitposts

Nessuno aveva bisogno di niente di tutto questo. Eppure ognuno parte da una pagina in HTML e CSS, e qui niente è un mock-up.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>Un boss che batti nelle sue stesse impostazioni</b>: sei un puntatore del mouse, e il gigante è una finestra delle preferenze con le braccia. Arrampicati, deseleziona <code>Armor</code> e imposta <code>Target</code> su <code>Itself</code>. Si difende scuotendosi per annullare, ma dopo tre dei suoi stessi pugni puoi trascinare la sua <code>Size</code> verso il basso finché non è più o meno come te. Tutti i suoi controlli funzionano, in Unreal Engine 5, e a giocare è un bot. Era un progetto fatto per divertimento, e non c’è niente da scaricare.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>Un menu di salvataggio su cui potresti sbattere l’alluce</b>: la piastra, le cassette e l’etichettatrice sono pagine web, e Unreal fa di ogni tasto, lettera e bobina un oggetto solido e illuminato. Quanto è spesso un tasto e quanto affonda sono proprietà personalizzate, <code>--depth</code> e <code>--lift</code>, e premerlo è semplicemente <code>:active</code>. Scrivi altro CSS sulla sua scheda, e i tasti cambiano mentre scrivi. Sì, devi riavvolgere (<a href="../../examples/unreal/README.md#magpie">l’esempio</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40.000 lucciole, un menu</b>: la pagina ha pulsanti, cursori e stili hover come tutte le altre, e non viene mai disegnata, nemmeno come immagine. Unreal chiede a Ruin dove sono le sue lettere e le sue linee, e ogni lucciola vola al suo posto su una di esse (<a href="../../examples/unreal/README.md#fireflies">l’esempio</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ dal vivo</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox su una TI-89</b>, una calcolatrice grafica del 1998. Un tasto richiede 1,2 secondi. L’ora di chimica dura di più.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Una pagina dietro quindici tasti</b>: alcuni vedono uno Stream Deck. Noi abbiamo visto un monitor piccolissimo dietro le sbarre.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS in 3D, senza occhiali</b>: con il cursore di un Nintendo 3DS alzato, quello che hai scelto sta davanti al porto.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Scorrimento fluido sulla carta elettronica</b>, che preferirebbe stare ferma. Il programma spinge da sé ogni punto d’inchiostro.</td></tr>
</table>

Gli ultimi quattro finora hanno girato solo in emulatori e simulatori, e su uno Stream Deck virtuale che Linux crede vero. Ne hai uno? [Raccontaci com’è andata](#tried-by-humans). E se hai rovinato qualcosa di peggio, [faccelo vedere su Discord](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## UI per tutti

Un menu che qualcuno non può leggere, raggiungere o sentire è una porta chiusa a chiave. Ecco cosa la apre oggi, ogni voce con i suoi test, e cosa non ancora.

- 🔊 **Screen reader.** Ogni pagina dice cosa contiene: nomi, ruoli, valori, tabelle e cosa è appena cambiato. I test cercano tutto questo nell’albero di accessibilità di Chrome stesso, e controllano cosa viene detto a Unity, Unreal e Bevy. Orca, uno screen reader vero, ha letto pagine ad alta voce nella finestra di Ruin su Linux e in Chrome.
- ⌨️ **Il mouse non serve.** Tab, i tasti freccia o un gamepad vanno da un controllo all’altro, e i giocatori che condividono uno schermo hanno ciascuno il proprio focus.
- 🌍 **Le lingue dei tuoi giocatori.** `{{t('menu.start')}}` in una pagina chiede le parole al tuo codice, e la pagina cambia lingua mentre gira. La stessa pagina va da destra a sinistra, le righe possono stare in verticale, e il testo può restringersi per far entrare una traduzione più lunga. [Come](../../docs/localization.md)
- 🎚️ **Le impostazioni del giocatore.** Chi ha chiesto al proprio sistema meno movimento o più contrasto viene ascoltato, come in un browser: `@media (prefers-reduced-motion: reduce)` funziona nella finestra di Ruin e sul web. La finestra sa anche in che dimensione vuole il testo.
- 🔎 **Un controllo prima di pubblicare.** `ruin check --access` trova i controlli senza nome, il testo troppo tenue e i pulsanti troppo piccoli.

**Non c’è ancora:** gli screen reader in macroquad, Lumina, nei plugin audio e sulle console, plurali e date nelle traduzioni e i temi a contrasto di Windows.

**Non ancora provato:** Orca è l’unico screen reader che abbiamo ascoltato. Anche a quello di Godot viene detto cosa c’è in una pagina, ma nessun test ne legge una lì. Se usi NVDA, l’Assistente vocale, VoiceOver, TalkBack, un sensore o un display braille, [dicci com’è andata](#tried-by-humans). Preferiamo sentire che va male piuttosto che immaginare che vada bene.

<a id="tried-by-humans"></a>

## Provato da esseri umani

I test possono dire che Ruin funziona da qualche parte, ma non se lì è davvero buono. Quindi lo valutano le persone. L’hai usato in uno di questi posti? Clicca sulle parole blu sotto e racconta com’è andata. Le stelle di un posto aprono le sue recensioni:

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
<td nowrap>Linux senza desktop<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Telefoni e tablet</b></td>
<td nowrap>App Android<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>App per iPhone o iPad<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Telefono con Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>App HarmonyOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 Il web</b></td>
<td nowrap>Browser su un computer<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Browser su un telefono o tablet<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Motori di gioco</b></td>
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
<td nowrap>Il tuo motore<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Altri linguaggi</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua o LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# senza un motore<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 Dentro altri programmi</b></td>
<td nowrap>Plugin audio<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminale<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Overlay in OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 Televisori</b></td>
<td nowrap>Android TV o Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 E-reader</b></td>
<td nowrap>reMarkable o Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Orologi e auto</b></td>
<td nowrap>Orologio Wear OS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Auto con Android Automotive<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Visori</b></td>
<td nowrap>Browser di un visore VR<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Occhiali smart</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Console portatili</b></td>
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
<td nowrap>Console retrò con Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Cose minuscole</b></td>
<td nowrap>Dispositivo Linux embedded<br>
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
<td nowrap>Carta elettronica<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (non ancora su uno vero) vuol dire che lì Ruin ha girato, semmai, solo in un emulatore, un simulatore o una macchina virtuale. La prima persona che lo valuta lì cambia le cose.

Ogni account conta una volta per posto, con la sua valutazione più recente, per sei mesi. Leggi [che cosa hanno detto le persone](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), nel bene e nel male, o [la stessa tabella a parole](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## Veloce e misurato

Quanto ci vuole per finire di disegnare un fotogramma? In **modalità CPU**, la CI esegue tutte le scene su una stessa macchina Linux a ogni versione. Ruin disegna direttamente sulla CPU. Dear ImGui, egui e RmlUi usano driver grafici software su quella CPU. La CPU del runner può cambiare da una versione all’altra.

Ogni cella mostra l’ultima mediana in microsecondi e quanto tempo ci è voluto rispetto al più veloce di quella riga. **1× è il più veloce. 2× richiede il doppio del tempo.** I moltiplicatori passano dal verde al giallo man mano che il divario cresce. La linea sotto segue quella libreria da una versione all’altra. Verso il basso è più veloce. Un trattino significa che non c’è un risultato. **Nothing changed** (nessuna modifica) non ha moltiplicatori: Ruin cerca modifiche, non ne trova e non disegna nulla.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Scegli **Version** nella [cronologia delle prestazioni](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) per cercare una versione, o **Hardware** per confrontare le versioni su una stessa configurazione. Vedi anche [come viene misurata ogni scena](../../bench/README.md#completed-rendering-and-the-software-fallback) e il [tempo di CPU per preparare un fotogramma](../../bench/README.md#frame-preparation).

**La modalità GPU arriva presto.** Non abbiamo ancora montato il [PC Linux per il profiling](../../bench/README.md#gpu-mode). Misureremo il tempo per aggiornare e disegnare un fotogramma fuori schermo separatamente da quanto aspetti prima di vedere un cambiamento [sullo schermo](../../bench/README.md#comparing-pages-on-screen).

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Standard del web

I produttori di browser condividono un’unica serie di test per gli standard del web, [web-platform-tests](https://github.com/web-platform-tests/wpt). Ruin ne esegue i test CSS che non richiedono JavaScript: ognuno è una pagina che deve venire uguale, pixel per pixel, a una seconda pagina scritta con CSS più semplice. Il 1º gennaio 2027 Ruin ne ha superati **16.166 su 21.317**, cioè il 76%. Sono 827 su 933 per flexbox, 395 su 487 per gli sfondi e 1.378 su 1.678 per le griglie. I test coprono tutto CSS, e quindi anche ciò che a Ruin manca, come le interruzioni di pagina.

I [risultati per ogni parte di CSS](https://azazel-labs.github.io/Ruin/conform/#standards) vengono da una nuova esecuzione ogni volta che `main` cambia, e un controllo notturno fallisce quando un test che passava non passa più.

Il [rapporto di compatibilità](https://azazel-labs.github.io/Ruin/conform/#compatibility) elenca ogni proprietà, selettore, regola @ e funzione CSS che il W3C definisce, se Ruin la supporta e se tutti i principali browser ce l’hanno.

<a id="learn-more"></a>

## Per saperne di più

- [Per iniziare](../../docs/start.md): da una cartella vuota a una finestra con una UI funzionante, e quale modo di scriverla scegliere.
- [Documentazione dell’API](https://docs.rs/ruin): ogni tipo e metodo Rust, con esempi.
- [Tutta la documentazione](../../docs/README.md), per argomento.
- [Usare Ruin](../../docs/guide.md): l’API Rust, la modalità immediata, i widget, il binding dei dati, gli effetti, l’integrazione da C e gli strumenti di sviluppo.
- [Progetto](../../docs/design.md): il piano, il sottoinsieme di CSS e che cosa oggi è diverso da un browser.
- [Motori](../../docs/engines.md), [pagine in un mondo 3D](../../docs/world.md), [input](../../docs/input.md), [thread e job](../../docs/jobs.md), [l’ispettore](../../docs/inspector.md) e [localizzazione](../../docs/localization.md).
- [Registro delle modifiche](../../CHANGELOG.md).
- [Contribuire](../../CONTRIBUTING.md), e [segnalare un problema di sicurezza](../../SECURITY.md) in privato.
- Domande, idee o qualcosa che ci hai fatto: [vieni a salutarci su Discord](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Licenza

[MIT-0](../../LICENSE): usalo per qualsiasi cosa, senza obbligo di attribuzione. Se vuoi comunque citare Ruin nei titoli di coda del tuo gioco, il [press kit](https://azazel-labs.github.io/Ruin/press/) ha il logo e delle righe da incollare.

Il font Inter integrato è sotto la SIL Open Font License ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), come STIX Two Math, con cui sono composte le formule ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). Le pagine di test del layout sono di Taffy, sotto la sua licenza MIT ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), e il loro font Ahem è di pubblico dominio ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). [Notices.md](../../Notices.md) elenca il resto.
