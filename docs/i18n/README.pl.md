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
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.it.md">Italiano</a> ·
  <b>Polski</b> ·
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

> Ta strona to tłumaczenie maszynowe [angielskiego README](../../README.md) z 2027-01-01. W razie różnic obowiązuje wersja angielska. Widzisz błąd? [Daj nam znać](https://github.com/Azazel-Labs/Ruin/issues) albo popraw tę stronę.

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

<h3 align="center">UI do gier, aplikacji i gadżetów. GPU, CPU, tinyU. Rysowane od nowa tylko tam, gdzie coś się zmieniło. Pisz jak w webie, jak w imgui albo (mniej więcej) jak w Slate. Nie musi działać na wątku gry ani na głównym, rysuje je GPU, albo CPU, jeśli nic innego nie masz, i jest piekielnie szybkie.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Wypróbuj w przeglądarce</b></a> ·
  <a href="#how-it-works-by-a-button">Jak to działa, film</a> ·
  <a href="#see-it-in-action">Zobacz w akcji</a> ·
  <a href="#write-it-your-way">Pisz po swojemu</a> ·
  <a href="#put-it-in-your-engine">W twoim silniku</a> ·
  <a href="#ui-for-everybody">UI dla każdego</a> ·
  <a href="#tried-by-humans">Sprawdzone przez ludzi</a> ·
  <a href="#fast-and-measured">Szybkie</a> ·
  <a href="#web-standards">Standardy webowe</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Materiały prasowe</a>
</p>

**Ruin** to system UI do gier i aplikacji. Piszesz HTML i CSS, albo Rust w trybie natychmiastowym, albo trwałe widżety, albo wszystko troje na jednej stronie. Ruin układa stronę według reguł CSS, rysuje ją na GPU, a potem robi już tylko to, czego wymaga zmiana: najechanie kursorem odmalowuje jeden przycisk, licznik składa na nowo jedną linię tekstu, a klatka bez zmian kosztuje ułamek mikrosekundy.

Mówi ci też dokładnie, czego nie potrafi. Każda właściwość, którą pomija, i każda wartość, której nie umie odczytać, to komunikat z linią, kolumną i poprawką, więc ty (albo [twój agent do kodu](../../llms.txt)) dowiadujesz się, co działa, zamiast zgadywać.

<a id="who-and-why"></a>

## Kto i dlaczego???

Cześć, jestem [Nick](https://www.nickdarnell.com/), człowiek, i chcę *zrujnować* twoje UI. Od jakichś 20 lat siedzę w branży gier i piszę oprogramowanie (rękami). Większość tego czasu zeszła mi na pisaniu UI, naprawdę mnóstwa UI. Co najmniej dekadę z tego spędziłem w Epic Games, a sporą jej część na pracy nad Slate i tworzeniu UMG. Słuchaj, jeśli kiedykolwiek robiłeś coś tak złożonego jak gra, kończysz z co najmniej dwoma systemami UI. Unreal ma Slate + SlateIM + UMG, Canvas UI, Motion Graphics i WebView. To strasznie dużo różnych systemów UI. Większość gier kończy z tym, czego używa do UI samej gry, plus dear imgui do debugowania albo do UI edytora. Z aplikacjami jest podobnie, ale inaczej: mają działać wszędzie i sprawiać wrażenie natywnych.

Na potrzeby tego projektu zbudowałem kilka prototypów i zachowałem parę mniejszych kawałków, jak [Glyphux](https://github.com/Azazel-Labs/Glyphux), ale w końcu uznałem, że podstawą stylów powinno być HTML/CSS. Da się to rozszerzać i, nie oszukujmy się, prawie nic innego nie pochłonęło tyle ludzkiej pracy i dyskusji, żeby znaleźć sposób na wizualne przekazanie wszystkich informacji w sieci. Cokolwiek innego byłoby tylko gorszą wersją z większą dawką czyichś upodobań.

Ale gdybym zostawił to TYLKO jako webview albo coś w stylu libRocket, byłby to po prostu kolejny silnik UI, obok którego prędzej czy później trzeba postawić drugi system UI do całej reszty.

No i oto jesteśmy. Spróbuję zbudować ostatni system UI, jakiego będziesz potrzebować do swojej gry czy aplikacji. Potrzebujesz UI do debugowania? Masz to jak w banku. Minimapy w 3D? Masz to jak w banku. Wymyślne, stylizowane UI? Masz to jak w banku. Bardzo przenośne? Masz to jak w banku. Szybkie? Masz to jak w banku. Działające we wszystkich językach świata? Masz to jak w banku. Chcesz porządnych wbudowanych narzędzi do debugowania, podglądu widżetów, debugera stylów, nagrywania osi czasu do badania klatek? Masz to jak w banku. UI do urządzeń wbudowanych? Czytnik e-booków? VR? UI do samochodu? Masz to jak w banku.

Chodź, dołącz do mnie, *zrujnujmy* UI na zawsze.

Czekaj, jeszcze jedno: nie naprawiaj tego w UI, *Ruin* it.

**Co nowego**, w obrazkach. Trzy najnowsze i [wszystkie informacje o wydaniach](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Dlaczego Ruin

Jeden system UI do HUD-u, paneli debugowania, edytora i aplikacji, na wszystkim, na co wydajesz:

| | Gdzie działa |
|---|---|
| 🖥️ **Komputery** | Windows, macOS i Linux, a także [Linux bez żadnego pulpitu](../../examples/installer/README.md), do kiosków i instalatorów |
| 📱 **Telefony i tablety** | [Android](../../docs/guide.md#an-android-app) i [iOS](../../docs/guide.md#an-ios-app), z systemową klawiaturą, schowkiem, czcionkami i rozmiarem tekstu, [HarmonyOS](../../examples/harmony/README.md), na razie ze wszystkim oprócz schowka, oraz [telefony, na których działa sam Linux](../../examples/linux-phone/README.md), z Phosh lub Plasma Mobile |
| 🌐 **Web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), na WebGPU lub WebGL 2, a bez nich na CPU, oraz [telefony z klawiszami](../../examples/cloud-phone/README.md), które dostają aplikacje z serwerów Cloud Phone |
| 🎮 **Silniki gier** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md) albo [twój własny](../../docs/engines.md), z Rusta lub C |
| 📺 **Telewizory** | [Android TV, Google TV](../../examples/tv/README.md) i [Apple TV](../../examples/tv/README.md#on-an-apple-tv), z kanapy, pilotem |
| 📖 **Czytniki e-booków** | [reMarkable i Kobo](../../examples/ereader/README.md), dotykiem, w 16 odcieniach szarości ich atramentu |
| ⌚ **Zegarki i samochody** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) i [Android Automotive](../../examples/car/README.md), dotykiem, koronką albo pokrętłem samochodu |
| 🥽 **Gogle** | [VR w przeglądarce](../../docs/guide.md#in-a-headset), kontrolerem, dłonią albo obrotem głowy, oraz aplikacja z iPada w oknie na [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), wzrokiem i szczypnięciem |
| 👓 **Inteligentne okulary** | [Meta Ray-Ban Display i Even Realities G2](../../examples/glasses/README.md), cienkimi liniami światła, za którymi nic nie ma, przesunięciem i uszczypnięciem albo stuknięciem |
| 🎹 **Wtyczki audio** | [VST3 i CLAP](../../examples/audio-plugin/README.md), w oknie samego programu muzycznego, z pokrętłami powiązanymi z parametrami wtyczki |
| 📟 **Terminale** | [W znakach](../../examples/terminal/README.md) albo w prawdziwych pikselach, gdy terminal pokazuje obrazy, także przez SSH |
| 👾 **Przenośne konsole** | [Nintendo DS](../../examples/nds/README.md), ze stroną na każdym ekranie i rysikiem, [Nintendo 3DS](../../examples/3ds/README.md), z prawdziwą głębią na górnym, [PS Vita](../../examples/vita/README.md), dotykiem i przyciskami, [PSP](../../examples/psp/README.md) oraz [te od Anbernic i inne z Linuksem](../../examples/handheld/README.md), za pomocą ich własnych przycisków, bez pulpitu i bez GPU |
| 🎛️ **Stream Deck** | [Jedna strona za wszystkimi klawiszami](../../examples/streamdeck/README.md): obraz przechodzi z klawisza na klawisz, a przez USB idzie tylko to, co się zmieniło |
| 🕹️ **Maleństwa** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) i papier elektroniczny, [uśpiony na baterii](../../examples/epaper/README.md) albo [pod palcem](../../examples/papers3/README.md): strona jest kompilowana z wyprzedzeniem, a cały program ma od 46 do 240 KB |

Aplikacje na telefony, telewizory, czytniki e-booków, zegarki, samochody, gogle, inteligentne okulary, przenośne konsole, Stream Deck i maleństwa działały na razie tylko w emulatorach i symulatorach, telefony z klawiszami tylko w przeglądarce ustawionej jak taki telefon, a prawdziwego gamepada ani Steam Decka nikt jeszcze nie wypróbował. Masz coś takiego? [Opowiedz nam, jak poszło](#tried-by-humans).

- ✍️ **Trzy sposoby pisania, dowolnie mieszane.** HTML i CSS do ekranów i menu, tryb natychmiastowy do paneli debugowania i narzędzi, a trwałe widżety z makrem `ui!` sprawdzanym przy kompilacji do aplikacji.
- 🔗 **Znaczniki, które wywołują twój kod.** `{money(gold)}` pokazuje wartość, `{if ready}…{/if}` wybiera, co się pojawi, a `on:activated="{buy(item.id)}"` wywołuje twój handler, w Ruście, C, C#, Lua, Python, Godocie albo skrypcie ([jak](../../docs/binding.md)).
- 📐 **Układ według standardów samego webu.** Flexbox, grid, elementy pływające, pozycjonowanie i tekst w linii, sprawdzane testami, które współdzielą twórcy przeglądarek. Ruin przechodzi prawie trzy czwarte z 21 317 testów CSS, które nie wymagają JavaScriptu ([co obejmują](#web-standards)).
- ⚡ **Szybko, i to w każdej klatce.** Od nowa stylowane, układane i malowane jest tylko to, do czego zmiana dociera. Przejścia, klatki kluczowe i obroty 3D biegną według zegara GPU, a niczego nie trzeba układać od nowa. Klatka bez zmian zajmuje mniej niż mikrosekundę.
- 🎮 **Zrobione do gier.** Okno samego Ruina [czyta gamepady](../../docs/guide.md#gamepads-in-the-window), a strony pokazują [przyciski](../../docs/input.md#pictures-of-the-buttons) tego, który gracz trzyma w rękach. Na podzielonym ekranie każdy gracz ma własny kursor tekstowy i własną klawiaturę ekranową, a `ruin check --deck` znajduje tekst za mały na Steam Decka. W twoim silniku Ruin może używać twojego systemu zadań i twojego renderera.
- 🛰️ **UI, które stoi w świecie.** W [każdym z powyższych silników poza macroquad](../../docs/world.md) strona może wisieć w scenie 3D, rysowana prosto do jej klatki, bez tekstury po drodze: ostra z każdej odległości, wygięta wokół czytającego, z odstającymi warstwami i rzeczami z gry przed sobą. W Unrealu jej dźwignia czy wskaźnik może być [prawdziwym przedmiotem w tym świecie](../../examples/unreal/README.md#controls-the-game-draws): [Cold Berth](../../examples/unreal/README.md#cold-berth) to gra bez żadnego innego HUD-u.
- 🏠 **U siebie na każdym systemie.** Jeden styl, `ruin:native`, wygląda jak Windows 11, macOS, GNOME, KDE, iOS albo Android, zależnie od tego, gdzie jest, i podąża za trybem ciemnym użytkownika. Czytniki ekranu czytają stronę w oknie Ruina na komputerach, a także w sieci. Albo zignoruj system i spraw, żeby wyglądało jak nic innego.
- 🔌 **GPU niepotrzebne.** Renderer CPU w Ruinie rysuje te same strony i, tak jak ten na GPU, rysuje od nowa tylko to, co się zmieniło. Zbudowany bez kodu GPU pasuje też do wbudowanych urządzeń z Linuksem: kiosków, paneli sterowania, małych płytek.
- 🌍 **Prawdziwy tekst.** Porządnie składany tekst, strony od prawej do lewej z tego samego arkusza stylów, kolorowe emoji, matematyka, tekst MSDF ostry w każdej skali oraz tekst, który kurczy się albo rośnie, żeby zmieścić się w swoim polu w każdym języku.
- ✨ **Same dobre rzeczy.** Rozmycie tła, filtry, przekształcenia i widoki 3D, obramowania z obrazków, SVG, Lottie, gradienty, własne efekty GPU pisane w Ruście i ustawiane z CSS, dokowanie, wirtualizowane tabele po 100 000 wierszy oraz przeciągnij i upuść.
- 🔍 **Wbudowany inspektor i debuger klatek.** Naciśnij Ctrl+Shift+W w oknie Ruina albo w swojej grze w dowolnym z powyższych silników, żeby wybrać element i zobaczyć jego style, animacje oraz linię znaczników lub kodu, która go stworzyła. Nagraj klatki wokół przycięcia i cofaj się po nich, żeby zobaczyć, ile kosztowała każda, albo przechwyć jedną i odtwórz ją rysowanie po rysowaniu. Mała nakładka wydajności pokazuje ostatnie 120 klatek i nazywa element, który stoi za ostatnią przebudową, a `ruin capture` odczytuje później zapisaną klatkę lub nagranie ([jak](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Jak to działa, opowiada przycisk

<a href="https://azazel-labs.github.io/Ruin/film/#lang=pl"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Odtwórz film**](https://azazel-labs.github.io/Ruin/film/#lang=pl): dwadzieścia dziewięć minut o tym, jak przycisk przechodzi drogę od znaczników do pikseli, a kliknięcie wraca do strony. To nie jest wideo. Ruin rysuje każdą klatkę, gdy oglądasz, a film, jego narrator, dźwięki i odtwarzacz to [jeden plik HTML](../../examples/film/player), który nie potrzebuje żadnego innego.

<a id="see-it-in-action"></a>

## Zobacz w akcji

W każdym klipie poniżej rysuje sam Ruin: strona albo aplikacja w Ruście używana tak, jak używałby jej człowiek, wskaźnikiem, klawiszami i pisaniem, nagrana klatka po klatce.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>Układ według reguł CSS</b>: zawijanie flex, siatki i tekst układane od nowa przy każdej szerokości (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Responsywne siatki</b>: media queries, rozpiętości i <code>order</code> przenoszą żywy pulpit z czterech kolumn do jednej, a jego słupki przez cały czas animuje GPU (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100 000 wierszy</b> w trybie natychmiastowym, budowanych po jednym ekranie naraz: sortowanie, szerokość kolumn, filtrowanie i wybieranie (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>HUD gry, który nigdy nie stoi w miejscu</b>: paski, czasy odnowienia, radar z 2400 punktami, wrogowie i liczby obrażeń, tysiące elementów zapisywanych przez aplikację w każdej klatce szybkimi ścieżkami Ruina, oraz menu pauzy na strzałki albo krzyżak, nad światem, który gra rysuje sama na canvasie, w jednym przebiegu shadera (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14 400 animacji naraz</b>: 4800 kafelków obraca się, zmienia kolor i blednie według zegara GPU, a w tym czasie nic nie jest układane od nowa (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ na żywo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Pola i fokus</b>: najedź, naciśnij, pisz, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ na żywo</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>Menu gry</b>, myszą i klawiszami, tak jak zrobiłby to krzyżak gamepada (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ na żywo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Przeciągnij i upuść</b> bez kodu: <code>draggable</code>, <code>dropzone</code> i <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ na żywo</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Wszystkie kontrolki</b>, jeden arkusz stylów z tokenami (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>Od prawej do lewej</b> z tego samego arkusza stylów: właściwości logiczne (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) podążają za <code>direction</code>, a tekst arabski jest składany i przestawiany (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>Nowoczesny CSS, bez kodu</b>: <code>:has(input:checked)</code> styluje każdą kartę, licznik i przycisk według tego, co jest zaznaczone, każdy kolor to <code>oklch()</code> albo powstaje z niego przez <code>color-mix()</code> i kolory względne, a reguły są zagnieżdżone (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container queries</b>: jedna karta jednostki, trzy układy, każdy wybierany przez <code>@container</code> według szerokości panelu, w którym leży, a nie okna, oraz składanie włączane przez <code>:has()</code> na polu wyboru, które przesuwa skład drużyny przejściem <code>width</code>, a karty zmieniają układ w połowie drogi (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Przejścia flex</b>: wybór bohatera z sylwetek w osadzonym SVG z poświatą <code>drop-shadow</code>, gdzie najechanie uruchamia przejście <code>flex-grow</code>, a każdy panel skaluje swoje imię w jednostkach <code>cqi</code> i poszerzając się, pokazuje statystyki przez <code>@container</code>, wszystko w ruchu; wybór bohatera to przycisk opcji i <code>:has()</code>, bez kodu (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Przejścia układu</b>: każdy wiersz trzyma swoje miejsce w każdym sortowaniu jako właściwość własną, a jego <code>top</code> podąża za wybranym; <code>top</code> ma przejście, więc strona układa się od nowa w każdej klatce, a wiersze suną na nowe miejsca, z przyciskiem opcji i <code>:has()</code>, bez kodu (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Nawigacja gamepadem</b>: <code>navkeys="dpad"</code> chodzi po liście ustawień w górę i w dół, przez suwaki, przyciski opcji i listę rozwijaną, które reagują na lewo i prawo, a Enter przełącza przełącznik; podgląd i pomoc odpowiadają przez <code>:has()</code>, bez kodu (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Klawiatury na podzielonym ekranie</b>: czworo graczy przeszukuje każdy własną skrytkę własnym gamepadem i własną klawiaturą ekranową, w układzie QWERTY, AZERTY, w siatce od A do Z i w siatce ułożonej pod krzyżak, wszyscy naraz i bez klawiatury systemowej; każda klawiatura zostaje w widoku swojego gracza (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Pozycjonowanie względem kotwic</b>: każda podpowiedź i każde menu jest ustawione przy swoim polu przez <code>position-area</code> i odwraca się przy krawędziach dzięki <code>position-try-fallbacks</code>, a etykieta podąża za zadaniem, które oznacza, gdy dziennik się przewija, i jest ukrywana przez <code>position-visibility</code>, gdy zadanie znika z widoku, bez kodu (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Tekst, który się mieści</b>, w każdym języku: <code>text-fit: shrink</code> zmniejsza każdą etykietę akurat tyle, by weszła na przycisk, <code>text-fit: grow</code> powiększa tytuł na całą szerokość, a własne <code>text-fit: shrink box</code> Ruina zawija poradę od nowa w rozmiarze, który mieści się w jej polu (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ na żywo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Tryb natychmiastowy</b>, pisany jak w ImGui (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ na żywo</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Trwałe widżety</b> z makrem <code>ui!</code> i wiązaniem danych (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ na żywo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>Edytor gier</b> w trybie natychmiastowym: drzewo, listy rozwijane, menu i inspektor zbudowany <a href="../../docs/properties.md">ze struktury</a> (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ na żywo</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Klatki kluczowe i przejścia</b> według zegara GPU, nic nie jest układane od nowa (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Zarejestrowane właściwości własne</b> (<code>@property</code>) mają przejścia i animacje, więc kąt gradientu czy postęp pierścienia zmienia się płynnie (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>Przekształcenia 3D</b> w perspektywie, ze ściankami, które znikają, gdy są odwrócone (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Perspektywa</b>: każda okładka obrócona w 3D jest rysowana prosto przez swoją projekcję, więc tytuły i grafika są ostre na każdej głębokości; to, dokąd się obraca, wynika z jej miejsca obok wybranej, przez <code>:has()</code> i kombinatory rodzeństwa, a suną tam przejściem <code>transform</code> (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>Widoki 3D</b>: pole elementu dostaje własną kamerę, a kilka linii Rusta rysuje w nim w każdej klatce pierścienie, łuki, dyski i strzałki, rzutowane dokładnie pod dowolnym kątem; kliknięcia trafiają w kształt pod sobą, a znaki wywoławcze to zwykłe znaczniki przypięte do punktów sceny (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Oświetlone kule i kapsuły</b>: w widoku 3D kula to jej dokładny obrys wypełniony gradientem, który cieniuje ją od jednego światła, razem z odblaskiem, a kapsuła jest cieniowana w poprzek jak pręt; mała aplikacja w Ruście sortuje atomy i wiązania kofeiny od tyłu do przodu i rysuje je w każdej klatce, a etykieta nad wybranym atomem to przypięte do niego znaczniki (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>Cała wyspa jako jedna mapa</b>: jeden widok 3D prowadzi od wybrzeża po ulice, bez ładowania po drodze. Aplikacja w Ruście tworzy wyspę i przekazuje ją jako modele, które GPU przechowuje, zgrubne w oddali i dokładniejsze z bliska; nazwy i ikony to znaczniki przypięte do ziemi, które robią sobie nawzajem miejsce, a nawigacja po złym skręcie znajduje inną drogę. Działa z myszą, palcami i gamepadem (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Ziemia, w której można kopać</b>: teren z wokseli w widoku 3D, z powierzchnią wyznaczaną metodą marching cubes, więc ma jaskinie i nawisy, a pozostaje gładki. Kopanie, budowanie i wygładzanie przerabia tylko tę część, której dotyka (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Nazwy łupów, które stoją w miejscu</b>: każda nazwa to przycisk, który aplikacja tworzy, gdy przedmiot wypada, ustawiony nad nim w widoku 3D. Zajmuje najbliższe wolne miejsce i trzyma je, gdy kamera podąża za bohaterem; podniesienie przedmiotu nie przesuwa żadnej innej nazwy. Rozmieszczanie to mały osobny plik, który możesz sobie pożyczyć (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>Powieść wizualna, wystukiwana na ekranie</b>: każda litera pojawia się z własnym opóźnieniem animacji, więc pisana właśnie linia nie kosztuje nic poza zegarem, a postacie reagują, gdy pisanie dochodzi do słowa, które je do tego skłania. Fabuła to też znaczniki, po angielsku, niemiecku i arabsku, z odpowiedziami do wyboru i dwoma zakończeniami; czyta ją mała aplikacja w Ruście (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Ukryte linie, przygaszone</b>: w widoku 3D wypełnione kule i kapsuły zasłaniają linie za sobą, a Ruin dzieli każdą linię, pierścień i orbitę tam, gdzie znika z oczu, i rysuje tę część blado, więc drugą stronę planety i orbity biegnące za nią wciąż widać; nazwy księżyców to tekst ustawiony w 3D (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Kształty clip-path</b>: <code>polygon()</code>, <code>circle()</code> i <code>inset()</code> wyliczane w shaderze dokładnie dla każdego piksela, ostre w każdym rozmiarze, bez masek; dwanaście wierzchołków emblematu leży na zarejestrowanych właściwościach własnych, więc zmienia się on z kształtu w kształt przejściem (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Dokowanie</b>: przeciągnij kartę na krawędź panelu, żeby go podzielić, między jego karty, żeby ją tam dołożyć, albo na jej własny panel, żeby unosiła się w oknie, które przesuwasz i skalujesz; układ to wartość, którą aplikacja przechowuje i zapisuje jako jedną linię tekstu (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>Inspektor widżetów</b>: Ctrl+Shift+W w każdym oknie Ruina albo, przez API C, w oknie gry. Wybierz element, żeby zobaczyć jego pole, miejsce, w którym został napisany, jego style, kaskadę i animacje, zadokowany przy krawędzi albo unoszący się jako okno, które przesuwasz i skalujesz (<a href="../../docs/inspector.md">inspekcja</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Zna twój kod.</b> W UI zbudowanym w Ruście lub C inspektor pokazuje linię, która zbudowała każdy widżet. Wskaż coś w aplikacji, a on podąży za tobą; kliknij linię, żeby otworzyć ją w edytorze, albo filtruj po niej, żeby znaleźć wszystko, co zbudowała (<a href="../../docs/inspector.md#where-code-built-a-widget">miejsca w kodzie</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: jedno wywołanie zmienia styl wszystkich kontrolek, od gęstego edytora po HUD gry nad sceną (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ na żywo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
Animacje <b>Lottie</b>, jako element (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ na żywo</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Filtry tła</b>: rozmycie i nasycenie, które się animują (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Efekty pisane w Ruście</b>, rejestrowane pod nazwą i ustawiane z CSS: <code>effect: lightning</code>, z właściwościami własnymi na kolor, liczbę i zasięg, które przejścia zmieniają płynnie (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ na żywo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Tryby mieszania</b>: wszystkie szesnaście wartości <code>mix-blend-mode</code> z CSS, od multiply po luminosity, tak samo na GPU i na CPU (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ na żywo</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Pisz po swojemu

Pierwszy raz tutaj? [Pierwsze kroki](../../docs/start.md) mają cały program do skopiowania dla każdego z tych sposobów.

**HTML i CSS**, przeładowywane na żywo podczas edycji, ze standardowym CSS tam, gdzie Ruin je obsługuje:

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

Żeby to zobaczyć, zapisz stronę jako `menu.html` i otwórz ją poleceniem `ruin`, które instaluje [Rust](https://rustup.rs) 1.93 lub nowszy:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Na Linuksie najpierw zainstaluj nagłówki libudev (`apt install libudev-dev` albo `dnf install systemd-devel`): dzięki nim okno czyta gamepady.

Albo edytuj stronę [w przeglądarce](https://azazel-labs.github.io/Ruin/playground/), bez instalowania czegokolwiek. W aplikacji w Ruście to jedna linia:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Tryb natychmiastowy**, pisany jak w Dear ImGui. Klatka, która buduje to samo UI, niczego nie zmienia:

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

**Trwałe widżety**, które podążają za twoimi danymi, z błędami wychwytywanymi przy kompilacji:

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

## W twoim silniku

Dla Unreala, Unity, Godota, Bevy, macroquada i Luminy [każde wydanie](https://github.com/Azazel-Labs/Ruin/releases/latest) ma wtyczkę do pobrania: rozpakuj ją i uruchom jej `setup.bat` lub `setup.sh` z folderem swojej gry. Zainstaluje Rusta, jeśli go potrzebujesz, zbuduje wszystko ze źródeł i umieści wtyczkę tam, gdzie szuka jej silnik.

- **Rust:** jeden crate, `ruin`, z oknem, rendererem GPU i każdym sposobem pisania za osobnym feature. Bez nich nie kompiluje żadnego kodu GPU ani okien.
- **Twój własny renderer:** czytaj display listę Ruina albo deltę każdej klatki i rysuj po swojemu.
- **C i C++:** podłącz jedną bibliotekę, wywołuj ją raz na klatkę i rysuj to, co zwraca, jednym shaderem, jak przy Dear ImGui. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) jest generowany i sprawdzany w CI.
- **C# i Unity:** wiązania P/Invoke całego API C, generowane razem z nagłówkiem i testowane w CI ([dokumentacja](../../docs/csharp.md)), oraz komponent Unity, który pokazuje stronę ([przykład](../../examples/unity/README.md)).
- **Lua:** strona, która pokazuje zwykłą tablicę Lua, dla LuaJIT i LÖVE, na całym API C ([dokumentacja](../../docs/lua.md)).
- **Swift:** element strony jako wartość ze wszystkim, co do niego należy, na całym API C ([dokumentacja](../../docs/swift.md)), oraz [aplikacja na Apple Watch](../../examples/apple-watch/README.md).
- **Python:** okna i obrazy, których wartościami są zwykłe listy, słowniki i dataclasses, z dekoratorami dla tego, co wywołuje strona ([dokumentacja](../../docs/python.md)).
- **Każdy inny język:** API C jest opisane w jednym pliku JSON, przygotowanym do generowania z niego nakładki ([przewodnik](../../docs/other-languages.md)).
- **Twój własny sposób pisania:** porównywanie każdej wersji z poprzednią jest publiczne w Ruście i C, więc gra może mieć własny język. Przykład to HTML i CSS wymieszane z Lua ([poradnik](../../docs/front-ends.md)).
- **Godot 4:** węzeł `RuinView` rysowany przez własny `RenderingDevice` Godota, nad twoją sceną 3D, oraz `RuinPage`, to samo w C# ([przykład](../../examples/godot/README.md)).
- **Bevy 0.20:** komponent `RuinPage`, rysowany na urządzeniu GPU samego Bevy, z kliknięciami jako zdarzeniami Bevy ([przykład](../../examples/bevy/README.md)).
- **Unreal Engine 5:** `URuinView` napisany w Ruście z [Ferreal](https://github.com/Azazel-Labs/Ferreal), rysowany własnym shaderem Ruina na GPU Unreala ([przykład](../../examples/unreal/README.md)). Wtyczka w samym C++ bierze zamiast tego gotową bibliotekę i nie potrzebuje Rusta ([jak](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** strona nad oknem albo stojąca w świecie, rysowana przez renderer Vulkan silnika w C++ przez API C, z shaderami w Slangu ([przykład](../../examples/lumina/README.md)).
- **macroquad 0.4:** `RuinPage`, którą aktualizujesz i rysujesz w pętli gry, na komputerach, w przeglądarkach i na telefonach ([przykład](../../examples/macroquad/README.md)).
- **Wtyczki audio:** strona jako edytor wtyczki VST3 lub CLAP, w oknie samego programu muzycznego, z pokrętłami powiązanymi z parametrami wtyczki ([przykład](../../examples/audio-plugin/README.md)).
- **Urządzenia wbudowane:** na Linuksie z X11 lub Waylandem feature `window-software` otwiera okno rysowane przez sam CPU, bez wgpu w kompilacji. Potrzebuje standardowej biblioteki Rusta, więc jest dla płytek z systemem operacyjnym, a nie dla gołych mikrokontrolerów. Canvas rysowany twoim własnym shaderem nadal potrzebuje GPU.
- **Linux bez pulpitu:** instalator, kiosk albo panel sterowania, bez X11 i Waylanda. Z feature `linux-console-kms` strona trafia prosto na ekran (KMS), a Ruin sam czyta klawiaturę, mysz i ekran dotykowy ([przykład](../../examples/installer/README.md), [jak](../../docs/guide.md#on-linux-without-a-desktop)). Gdziekolwiek indziej rysuj do pamięci przez `ruin::paint::cpu::Renderer` i kopiuj piksele RGBA8 na swój ekran.
- **Przenośne konsole retro z Linuksem:** launcher gier dla konsol takich jak Anbernic, rysowany przez CPU prosto do bufora ramki jądra i obsługiwany przyciskami konsoli. Maszyna wirtualna z takim samym procesorem gra na nim co noc, a na prawdziwej konsoli jeszcze nie działał ([przykład](../../examples/handheld/README.md)).
- **Telefony z Linuksem:** to samo okno na telefonie z Phosh lub Plasma Mobile, w wyglądzie tego telefonu i z jego klawiaturą. Co noc działa na wirtualnych telefonach, a na prawdziwym jeszcze nie działało ([przykład](../../examples/linux-phone/README.md), [jak](../../docs/guide.md#a-linux-phone-app)).
- **Terminal:** ta sama strona narysowana tekstem, ramkami i znakami blokowymi, z myszą, także przez SSH, albo w prawdziwych pikselach, gdy terminal pokazuje obrazy ([przykład](../../examples/terminal/README.md), [jak](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** jedna strona za wszystkimi piętnastoma klawiszami, z ukrytym tym, co wypada między nimi, a przez USB idzie tylko to, co się zmieniło. Działa z wirtualnym, o którym Linux myśli, że jest podłączony, a na prawdziwym jeszcze nie działała ([przykład](../../examples/streamdeck/README.md)).
- **Nintendo DS:** ksylofon ze stroną na każdym ekranie, stukany rysikiem, ze stronami [skompilowanymi z wyprzedzeniem](../../examples/small/README.md) w 239 KB. Co noc gra na nim emulator, z obrazem i dźwiękiem, a na samej konsoli jeszcze nie działał ([przykład](../../examples/nds/README.md)).
- **Nintendo 3DS:** cały Ruin, rysowany na CPU i wyświetlany na obu ekranach przez układ graficzny konsoli, na górnym z głębią. Co noc gra w to emulator, a na samej konsoli jeszcze nie działało ([przykład](../../examples/3ds/README.md)).
- **PS Vita:** cały Ruin, rysowany na CPU, a obrazy, które się przesuwają i rosną, bierze na siebie układ graficzny konsoli. Co noc gra w to emulator, a na samej konsoli jeszcze nie działało ([przykład](../../examples/vita/README.md)).
- **Sony PSP:** cały Ruin na konsoli z 2004 roku. Co noc gra w to emulator, a na samej konsoli jeszcze nie działało ([przykład](../../examples/psp/README.md)).
- **Inteligentne okulary:** strona jako światło na tle tego, co widzisz, na Meta Ray-Ban Display (70 KB do pobrania) i Even Realities G2, które pokazują obrazy rysowane przez Ruina na telefonie. Działa w Chrome w rozmiarze okularów i w symulatorze Even, a na prawdziwych jeszcze nie działało ([przykład](../../examples/glasses/README.md)).
- **Playdate:** konsola za mała na całego Ruina, więc [strona jest kompilowana z wyprzedzeniem](../../examples/small/README.md), a układ flexbox Ruina i mały program rysujący pokazują ją w 66 KB. Działa w symulatorze firmy Panic, a na Playdate jeszcze nie działała ([przykład](../../examples/playdate/README.md)).
- **Game Boy Advance:** tak samo, w 91 KB, przy 60 klatkach na sekundę. Co noc gra w to emulator, a na samej konsoli jeszcze nie działało ([przykład](../../examples/gba/README.md)).
- **Analogue Pocket:** tak samo, w 320 na 240 i 16-bitowym kolorze, na openfpgaOS. Co noc gra w to emulator, a na prawdziwym Pockecie jeszcze nie działało ([przykład](../../examples/pocket/README.md)).
- **ESP32-C3:** ekran dotykowy na układzie z 400 KB pamięci i bez systemu operacyjnego, zrobiony tak samo w około 125 KB. Co noc działa w emulatorze Espressifa, a na prawdziwym ESP32-C3 jeszcze nie działał ([przykład](../../examples/esp32/README.md)).
- **ESP32:** ten sam termostat na prawdziwej płytce, ESP32-2432S028R, czyli „tanim żółtym wyświetlaczu”, od 29 grudnia 2026. Cały jego ekran dotykowy 320 na 240 można rysować od nowa 61 razy na sekundę, w 16-bitowym kolorze ([na czym działał i co zmierzono](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** tak samo, w niecałych 64 KB, z czego 29 to Ruin, na nakładanym ekranie z czterema przyciskami. Emulator jego układu uruchamia go przy każdej zmianie, a na prawdziwym Pico jeszcze nie działał ([przykład](../../examples/pico/README.md)).
- **Flipper Zero:** gra w kości na 128 na 64 pikselach, które są włączone albo wyłączone, zrobiona tak samo w 72 KB. Co noc gra w nią emulator, a na prawdziwym jeszcze nie działała ([przykład](../../examples/flipper/README.md)).
- **TI-89:** układ okresowy na kalkulatorze graficznym z 1998 roku, zrobiony tak samo dla jego procesora 68000 i 256 KB pamięci. Co noc uruchamia go emulator, a na prawdziwym jeszcze nie działał ([przykład](../../examples/calculator/README.md)).
- **NumWorks:** jaka ocena jest ci potrzebna na egzaminie końcowym, na kalkulatorze graficznym z kolorowym ekranem, zrobione tak samo w 66 KB. Co noc uruchamia to symulator samego NumWorks, a na prawdziwym jeszcze nie działało ([przykład](../../examples/numworks/README.md)).
- **Papier elektroniczny:** domowy pulpit na panelu 7,5 cala, zrobiony tak samo dla zasilanego baterią ESP32-C3, który śpi między odświeżeniami. Ruin rysuje kilkoma tuszami panelu i odświeża tylko to, co się zmieniło. Działa w symulatorze, a na prawdziwym panelu jeszcze nie działał ([przykład](../../examples/epaper/README.md), [jak](../../docs/guide.md#electronic-paper)).
- **Czytniki e-booków:** aplikacja do czytania na reMarkable i nowsze Kobo, w której strony przewracają się w jednym odświeżeniu bez mignięcia, a przyciski odpowiadają najpierw czernią i bielą. Działa na emulowanym reMarkable 2 z systemem jego producenta, a na prawdziwym jeszcze nie działała. Na Kobo została tylko skompilowana, bo nie ma on emulatora ([przykład](../../examples/ereader/README.md)).
- **Papier elektroniczny, który się rusza:** lista zakupów dla M5Stack PaperS3, która przewija się pod palcem i sunie dalej. Program sam steruje gołym panelem, a każda kropka tuszu zawraca, gdziekolwiek akurat jest, bez czekania na odświeżenie. Działa na symulowanym panelu, a na prawdziwym jeszcze nie działała ([przykład](../../examples/papers3/README.md)).
- **Pebble Time 2:** tak samo, aplikacja na zegarek z dotykiem w 57 KB. Działa w emulatorze Pebble, a na zegarku jeszcze nie działała ([przykład](../../examples/pebble/README.md)).
- **Apple Watch:** strona w aplikacji SwiftUI, rysowana przez CPU, bo Apple Watch nie daje aplikacjom Metala, i przewijana koronką. Działała w symulatorze Apple, ale jeszcze nie na zegarku ([przykład](../../examples/apple-watch/README.md)).
- **Android TV i Google TV:** aplikacja, która pokazuje, co można obejrzeć, i to odtwarza, sterowana pilotem. Co noc działa w emulatorze telewizora od Google, a na prawdziwym telewizorze jeszcze nie działała ([przykład](../../examples/tv/README.md), [jak](../../docs/guide.md#a-tv)).
- **Apple TV:** ta sama aplikacja, z przyciskami pilota oraz z przesunięciami, szybkimi machnięciami i kółkami na jego powierzchni dotykowej. Co noc jego przyciski są naciskane w symulatorze Apple, gdzie aplikację rysuje CPU. Rysowanie na GPU Apple TV i przesuwanie palcem po prawdziwym pilocie trzeba jeszcze wypróbować ([przykład](../../examples/tv/README.md#on-an-apple-tv)).
- **Platformy:** CI testuje Ruina na Windowsie (x86-64 i ARM), macOS (układy Apple i Intel), Linuksie (x86-64, 64- i 32-bitowy ARM, glibc i musl) oraz w przeglądarce. Co noc uruchamia też aplikacje w symulatorach iPhone’a i Apple TV oraz w emulatorach zegarka, samochodu i telewizora z Androidem. Dla Linuksa RISC-V i FreeBSD sprawdza tylko, że Ruin się kompiluje. Ruin może narysować całą aplikację na [Androidzie](../../examples/android/README.md) i [iPhonie](../../examples/ios/README.md), w wyglądzie samego telefonu, na [zegarku z Wear OS](../../examples/wear/README.md) i na [ekranie samochodu](../../examples/car/README.md). Aplikacja z iPhone’a otwiera się też na iPadzie i w oknie na [Apple Vision Pro](../../docs/guide.md#an-ios-app). Działała tam w symulatorze Apple, ale jeszcze nie na prawdziwym Vision Pro.
- **HarmonyOS:** aplikacja we własnym formacie systemu, bez Androida w środku: strona reaguje na dotyk i korzysta z klawiatury telefonu, jego czcionki, emoji i trybu ciemnego. Działa w emulatorze OpenHarmony, otwartego systemu, na którym opiera się HarmonyOS, a na telefonie Huawei jeszcze nie działała ([przykład](../../examples/harmony/README.md)).
- **Web:** ten sam renderer jako WebAssembly, na WebGPU lub WebGL 2, a bez nich na CPU ([plac zabaw](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** kasa na straganie na tanie telefony z klawiszami, których aplikacje działają w przeglądarce na serwerze, a ten wysyła telefonowi, co ma narysować. Ruin ma stronę i klawisze jako WebAssembly, a pokazują je tekst i ramki samej przeglądarki, w 240 na 320 i 128 na 160. Działa w Chrome ustawionym jak ten telefon, a na Cloud Phone jeszcze nie działała ([przykład](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md) prowadzi krok po kroku przez wstawienie Ruina do własnego silnika, a [`docs/input.md`](../../docs/input.md) przez podłączenie wejścia.

W pięciu silnikach. Ruin rysuje stronę, a resztą zajmuje się gra:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, nad szablonem Third Person</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, nad Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, nad demem Third Person Shooter</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, nad Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, ze stroną stojącą w świecie, za mechanicznym planetarium, za którym podąża</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
Znowu <b>Lumina</b>, z HUD-em i menu pauzy małej gry</td></tr>
</table>

Pierwsze cztery dema są dziełem swoich twórców: README każdego przykładu mówi czyim, na jakiej licencji i jak położyć na nim stronę.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Skeuomorficzne kontrolki z siatek twojej gry

Kontrolki strony nie muszą być na stronie. W [Cold Berth](../../examples/unreal/README.md#cold-berth), przykładzie dla Unreala, sklep jest hologramem, a dwie z jego kontrolek to rzeczy na ladzie: dźwignia, która go przyciemnia, i duży przycisk, który kupuje.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

Dźwignia i przycisk to siatki samego Unreala, z jego światłami i cieniami. Są też zwykłym suwakiem i zwykłym przyciskiem w HTML sklepu:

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

- **Ruin ma kontrolkę.** `appearance: host(...)` mówi mu, żeby nic tam nie malował. Nadal pilnuje wartości suwaka, obsługuje najechanie, naciśnięcie, fokus, mysz i gamepad, i wywołuje grę po naciśnięciu przycisku.
- **Unreal ma przedmiot.** Dźwignia wychyla się, gdy zmienia się wartość suwaka, a myszą można chwycić samą siatkę.
- **CSS ma wyczucie.** To, jak szybko przycisk się zapada i jak świeci, gdy ma fokus, jest naciśnięty albo kosztuje za dużo, to właściwości własne z przejściami, które Unreal odczytuje na bieżąco.

Światła wzdłuż pleców pilota działają tak samo: to siatki na skafandrze, podświetlane przez stronę, która pokazuje zdrowie. [Zrobienie własnych](../../examples/unreal/README.md#controls-the-game-draws) wymaga jednego komponentu i kilku linii C++, a [każdy silnik](../../docs/engines.md#controls-the-engine-draws) może zrobić to samo przez API Ruina.

<a id="on-devices-large-and-small"></a>

## Na dużych i małych urządzeniach

Te małe, telefony, zegarki, samochód, telewizor, czytnik, gogle i okulary, każde nagrane w swoim emulatorze lub symulatorze, a okulary Mety i Cloud Phone w Chrome w ich rozmiarze:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Przenośna konsola retro z Linuksem</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Papier elektroniczny</b></td>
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
<b>Telefony z Linuksem</b></td>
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
<b>Android TV i Google TV</b>, a ta sama aplikacja działa na Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, gdzie przykład z iPhone’a otwiera się bez zmian</td>
</tr>
</table>

I w terminalu, najpierw w znakach, potem w pikselach, które część terminali potrafi pokazać. Program może być na innym komputerze, przez SSH:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

I na Linuksie bez żadnego pulpitu, gdzie strona ma dla siebie cały ekran, klawiaturę i mysz:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Żeby zacząć własną aplikację:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitposty

Nikt nie potrzebował żadnego z nich. Każdy i tak zaczyna się jako strona w HTML i CSS, i nic tutaj nie jest makietą.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>Boss, którego pokonujesz w jego własnych ustawieniach</b>: jesteś wskaźnikiem myszy, a olbrzym to okno preferencji z rękami. Wdrap się na niego, odznacz <code>Armor</code> i ustaw <code>Target</code> na <code>Itself</code>. Broni się potrząsaniem, które cofa zmiany, ale po trzech własnych ciosach możesz przeciągnąć jego <code>Size</code> w dół, aż będzie mniej więcej twojego wzrostu. Każda kontrolka na nim działa, w Unreal Engine 5, a gra bot. To był projekt dla zabawy i nie ma nic do pobrania.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>Menu zapisu, o które można uderzyć się w palec u nogi</b>: magnetofon, kasety i drukarka etykiet to strony internetowe, a Unreal robi z każdego klawisza, litery i szpulki na nich solidną, oświetloną rzecz. To, jak gruby jest klawisz i jak głęboko się zapada, to właściwości niestandardowe, <code>--depth</code> i <code>--lift</code>, a wciśnięcie go to zwykłe <code>:active</code>. Wpisz inny CSS na jego karcie, a klawisze zmieniają się w trakcie pisania. Tak, trzeba przewinąć (<a href="../../examples/unreal/README.md#magpie">przykład</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40 000 świetlików, jedno menu</b>: strona ma przyciski, suwaki i style hover jak każda inna i nigdy nie jest rysowana, nawet jako obraz. Unreal pyta Ruina, gdzie są jej litery i linie, a każdy świetlik leci na swoje miejsce na jednej z nich (<a href="../../examples/unreal/README.md#fireflies">przykład</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ na żywo</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox na TI-89</b>, kalkulatorze graficznym z 1998 roku. Jeden klawisz zajmuje 1,2 sekundy. Lekcja chemii trwa dłużej.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Jedna strona za piętnastoma klawiszami</b>: niektórzy widzą Stream Decka. My zobaczyliśmy bardzo mały monitor za kratami.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS w 3D, bez okularów</b>: gdy suwak Nintendo 3DS jest w górze, to, co wybierzesz, stoi przed portem.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Płynne przewijanie na papierze elektronicznym</b>, który wolałby stać w miejscu. Program sam przepycha każdą kropkę atramentu.</td></tr>
</table>

Ostatnie cztery działały na razie tylko w emulatorach i symulatorach oraz na wirtualnym Stream Decku, który Linux uważa za prawdziwy. Masz któreś z nich? [Opowiedz nam, jak poszło](#tried-by-humans). A jeśli udało ci się zepsuć coś gorszego, [pokaż nam na Discordzie](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## UI dla każdego

Menu, którego ktoś nie może przeczytać, dosięgnąć albo usłyszeć, to zamknięte drzwi. Oto co otwiera je dzisiaj, każda rzecz poparta testami, i co jeszcze nie.

- 🔊 **Czytniki ekranu.** Każda strona mówi, co na niej jest: nazwy, role, wartości, tabele i to, co się właśnie zmieniło. Testy szukają tego wszystkiego w drzewie dostępności samego Chrome i sprawdzają, co słyszą Unity, Unreal i Bevy. Orca, prawdziwy czytnik ekranu, czytał strony na głos w oknie Ruina na Linuksie i w Chrome.
- ⌨️ **Mysz niepotrzebna.** Tab, strzałki albo gamepad przechodzą od kontrolki do kontrolki, a gracze przy jednym ekranie mają każdy własny fokus.
- 🌍 **Języki twoich graczy.** `{t('menu.start')}` na stronie pyta twój kod o słowa, a strona zmienia język w trakcie działania. Ta sama strona idzie od prawej do lewej, wiersze mogą stać pionowo, a tekst może się skurczyć, żeby zmieściło się dłuższe tłumaczenie. [Jak](../../docs/localization.md)
- 🎚️ **Własne ustawienia gracza.** Kto poprosił swój system o mniej ruchu albo większy kontrast, zostaje wysłuchany, jak w przeglądarce: `@media (prefers-reduced-motion: reduce)` działa w oknie Ruina i w sieci. Okno zna też rozmiar tekstu, jakiego gracz chce.
- 🔎 **Kontrola przed wydaniem.** `ruin check --access` znajduje kontrolki bez nazwy, zbyt blady tekst i zbyt małe przyciski.

**Jeszcze tego nie ma:** czytników ekranu w macroquad, Luminie, wtyczkach audio i na konsolach, liczby mnogiej i dat w tłumaczeniach, łamania wierszy między słowami w języku tajskim, laotańskim, khmerskim i birmańskim oraz motywów kontrastowych Windows.

**Jeszcze niewypróbowane:** Orca to jedyny czytnik ekranu, którego słuchaliśmy. Czytnik w Godocie też dowiaduje się, co jest na stronie, ale żaden test jej tam nie czyta. Jeśli używasz NVDA, Narratora, VoiceOver, TalkBack, przełącznika albo monitora brajlowskiego, [powiedz, jak poszło](#tried-by-humans). Wolimy usłyszeć, że jest źle, niż zgadywać, że jest dobrze.

<a id="tried-by-humans"></a>

## Sprawdzone przez ludzi

Testy mogą powiedzieć, że Ruin gdzieś działa, ale nie, czy jest tam dobry. Dlatego oceniają go ludzie. Używasz go w którymś z tych miejsc? Kliknij niebieskie słowa pod nim i powiedz, jak poszło. Gwiazdki miejsca otwierają jego opinie:

<table>
<tr>
<td rowspan="2"><b>🖥️ Komputery</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux bez pulpitu<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Telefony i tablety</b></td>
<td nowrap>Aplikacja na Androida<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>Aplikacja na iPhone’a lub iPada<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Telefon z Linuksem<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Aplikacja na HarmonyOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 Web</b></td>
<td nowrap>Przeglądarka na komputerze<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Przeglądarka na telefonie lub tablecie<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Silniki gier</b></td>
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
<td nowrap>Twój własny silnik<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Inne języki</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua lub LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# bez silnika<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 W innych programach</b></td>
<td nowrap>Wtyczka audio<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Nakładka w OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 Telewizory</b></td>
<td nowrap>Android TV lub Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 Czytniki e-booków</b></td>
<td nowrap>reMarkable lub Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Zegarki i samochody</b></td>
<td nowrap>Zegarek z Wear OS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Samochód z Android Automotive<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Gogle</b></td>
<td nowrap>Przeglądarka w goglach VR<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Inteligentne okulary</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Przenośne konsole</b></td>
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
<td nowrap>Konsola retro z Linuksem<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Maleństwa</b></td>
<td nowrap>Wbudowane urządzenie z Linuksem<br>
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
<td nowrap>Papier elektroniczny<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (jeszcze nie na prawdziwym) znaczy, że Ruin działał tam co najwyżej w emulatorze, symulatorze lub maszynie wirtualnej. Pierwsza osoba, która go tam oceni, to zmieni.

Każde konto liczy się raz na miejsce, z najnowszą oceną, przez sześć miesięcy. Przeczytaj, [co powiedzieli ludzie](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), dobrego i złego, albo [tę samą tabelę słowami](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## Szybkie i zmierzone

Ile trwa narysowanie klatki do końca? W **trybie CPU** CI przy każdym wydaniu uruchamia wszystkie sceny na jednej maszynie z Linuksem. Ruin i ThorVG rysują bezpośrednio na CPU. Dear ImGui, egui i RmlUi używają na tym CPU programowych sterowników graficznych. ThorVG rysuje układ rozmieszczony ręcznie. CPU runnera może się zmieniać między wydaniami.

Każda komórka pokazuje najnowszą medianę w mikrosekundach i to, ile trwało rysowanie w porównaniu z najszybszym czasem w tym wierszu. **1× to najszybszy wynik. 2× trwa dwa razy dłużej.** Mnożniki przechodzą od zieleni do żółci, im większa różnica. Linia poniżej śledzi daną bibliotekę w kolejnych wydaniach. W dół znaczy szybciej. Kreska oznacza brak wyniku.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Wybierz **Version** w [historii wydajności](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title), żeby znaleźć konkretne wydanie, albo **Hardware**, żeby porównać wydania na jednej konfiguracji. Zobacz też, [jak mierzona jest każda scena](../../bench/README.md#completed-rendering-and-the-software-fallback), i [czas CPU potrzebny na przygotowanie klatki](../../bench/README.md#frame-preparation).

**Tryb GPU już wkrótce.** Nie zbudowaliśmy jeszcze [PC z Linuksem do profilowania](../../bench/README.md#gpu-mode). Czas aktualizacji i narysowania klatki poza ekranem zmierzymy osobno, a osobno to, jak długo czekasz, aż zobaczysz zmianę [na ekranie](../../bench/README.md#comparing-pages-on-screen).

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Standardy webowe

Twórcy przeglądarek mają wspólny zestaw testów standardów webu, [web-platform-tests](https://github.com/web-platform-tests/wpt). Ruin uruchamia z niego testy CSS, które nie wymagają JavaScriptu: każdy to strona, która musi wyjść piksel w piksel tak samo jak druga strona, napisana prostszym CSS. 30 grudnia 2026 Ruin przeszedł **15 735 z 21 317**, czyli 74%. To 815 z 933 dla flexboxa, 394 z 487 dla teł i 1350 z 1678 dla gridu. Testy obejmują cały CSS, więc także to, czego Ruinowi brakuje, jak podziały stron.

[Wyniki dla każdej części CSS](https://azazel-labs.github.io/Ruin/conform/#standards) pochodzą z nowego przebiegu przy każdej zmianie w `main`, a nocne sprawdzenie zgłasza błąd, gdy test, który przechodził, przestaje przechodzić.

[Raport zgodności](https://azazel-labs.github.io/Ruin/conform/#compatibility) wymienia każdą właściwość, selektor, regułę @ i funkcję CSS, które definiuje W3C, czy Ruin je obsługuje i czy ma je każda duża przeglądarka.

<a id="learn-more"></a>

## Dowiedz się więcej

- [Pierwsze kroki](../../docs/start.md): od pustego folderu do okna z działającym UI, i który sposób pisania wybrać.
- [Dokumentacja API](https://docs.rs/ruin): każdy typ i każda metoda Rusta, z przykładami.
- [Cała dokumentacja](../../docs/README.md), według tematów.
- [Korzystanie z Ruina](../../docs/guide.md): API Rusta, tryb natychmiastowy, widżety, wiązanie danych, efekty, osadzanie z C i narzędzia deweloperskie.
- [Projekt](../../docs/design.md): plan, podzbiór CSS i to, co dziś różni się od przeglądarki.
- [Silniki](../../docs/engines.md), [strony w świecie 3D](../../docs/world.md), [wejście](../../docs/input.md), [wątki i zadania](../../docs/jobs.md), [inspektor](../../docs/inspector.md) i [lokalizacja](../../docs/localization.md).
- [Lista zmian](../../CHANGELOG.md).
- [Współtworzenie](../../CONTRIBUTING.md) i prywatne [zgłaszanie problemów z bezpieczeństwem](../../SECURITY.md).
- Pytania, pomysły albo coś, co udało ci się z tym zrobić: [wpadnij się przywitać na Discordzie](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Licencja

[MIT-0](../../LICENSE): używaj do czego chcesz, bez podawania autorstwa. Jeśli mimo to chcesz wspomnieć o Ruinie w napisach końcowych swojej gry, [materiały prasowe](https://azazel-labs.github.io/Ruin/press/) mają logo i gotowe linijki do wklejenia.

Wbudowana czcionka Inter jest na licencji SIL Open Font License ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), tak jak STIX Two Math, którą składane są wzory ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). Strony do testów układu pochodzą z Taffy, na jego licencji MIT ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), a ich czcionka Ahem jest w domenie publicznej ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). Resztę wymienia [Notices.md](../../Notices.md).
