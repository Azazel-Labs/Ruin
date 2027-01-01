<!-- From README.md 651c4805eb455521b33d26290919225569d222c0, 2027-01-01. Correct the words here freely; scripts/readme_languages.py keeps them when README.md changes. -->

<!-- languages -->
<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.zh-Hans.md">简体中文</a> ·
  <a href="README.zh-Hant.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <b>Español</b> ·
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
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> Esta página es una traducción automática del [README en inglés](../../README.md) del 2027-01-01. Si difieren, vale el inglés. ¿Ves un error? [Avísanos](https://github.com/Azazel-Labs/Ruin/issues) o corrige esta página.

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

<h3 align="center">UI para juegos, apps y aparatos. GPU, CPU, tinyU. Solo se redibuja donde algo cambió. Escríbela como en la web, como con imgui o (más o menos) como con Slate. No necesita correr en el hilo del juego ni en el principal, la dibuja la GPU, o la CPU si es todo lo que tienes, y es rapidísima.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Pruébalo en tu navegador</b></a> ·
  <a href="#how-it-works-by-a-button">Cómo funciona, la película</a> ·
  <a href="#see-it-in-action">Míralo en acción</a> ·
  <a href="#write-it-your-way">Escríbela a tu manera</a> ·
  <a href="#put-it-in-your-engine">En tu motor</a> ·
  <a href="#ui-for-everybody">UI para todos</a> ·
  <a href="#tried-by-humans">Probado por humanos</a> ·
  <a href="#fast-and-measured">Rápido</a> ·
  <a href="#web-standards">Estándares web</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Kit de prensa</a>
</p>

**Ruin** es un sistema de UI para juegos y apps. Escribes HTML y CSS, o Rust en modo inmediato, o widgets retenidos, o los tres en una misma página. Ruin acomoda la página según las reglas de CSS, la dibuja en la GPU y, después, solo hace el trabajo que cada cambio necesita: pasar el puntero repinta un botón, un contador recompone una línea de texto, y un cuadro sin cambios cuesta una fracción de microsegundo.

También te dice exactamente lo que no puede hacer. Cada propiedad que ignora y cada valor que no entiende es un diagnóstico con línea, columna y arreglo, así que tú (o [tu agente de código](../../llms.txt)) aprendes qué funciona porque te lo dicen, no adivinando.

<a id="who-and-why"></a>

## ¿¿¿Quién y por qué???

Hola, soy [Nick](https://www.nickdarnell.com/), humano, y me gustaría *arruinar* tu UI. Llevo unos 20 años en la industria de los videojuegos escribiendo software (con las manos). La mayor parte de ese tiempo la pasé escribiendo muchísima UI. Al menos una década fue en Epic Games, y buena parte de ella trabajando en Slate y creando UMG. Mira, si alguna vez hiciste un proyecto complejo como un juego, terminas con dos sistemas de UI o más. Unreal tiene Slate + SlateIM + UMG, Canvas UI, Motion Graphics y un WebView. Son un montón de sistemas de UI distintos. La mayoría de los juegos terminan con lo que usen para la UI del juego, más dear imgui para depurar o para la UI de su editor. Con las apps pasa algo parecido pero distinto: que corra en todas partes y que se sienta nativa.

Para este proyecto hice varios prototipos, y me quedé con algunas piezas más chicas como [Glyphux](https://github.com/Azazel-Labs/Glyphux), pero al final decidí usar HTML/CSS como base para los estilos. Es extensible y, seamos sinceros, casi nada ha recibido tanto esfuerzo y debate humano para encontrar cómo comunicar visualmente toda la información de la web. Cualquier otra cosa sería solo una versión peor y con más opiniones.

Pero si dejaba el diseño SOLO en un webview o algo tipo libRocket, sería otro motor de UI más, al que tarde o temprano hay que ponerle al lado otro sistema de UI para lo demás.

Así que aquí estamos. Voy a intentar construir el último sistema de UI que necesites para tu juego o app. ¿Necesitas una UI de depuración? Yo te cubro. ¿Minimapas en 3D? Yo te cubro. ¿Una UI estilizada y elegante? Yo te cubro. ¿Muy portable? Yo te cubro. ¿Rápida? Yo te cubro. ¿Que funcione en todos los idiomas del mundo? Yo te cubro. ¿Quieres buenas herramientas de depuración integradas, reflectores de widgets, depuradores de estilos, grabadores de línea de tiempo para depurar cuadros? Yo te cubro. ¿UI para dispositivos embebidos? ¿Lectores de libros? ¿VR? ¿UI para autos? Yo te cubro.

Ven, acompáñame, vamos a *arruinar* la UI para siempre.

Espera, una más: no lo arregles en la UI, *Ruin* it.

**Novedades**, en imágenes. Las tres más recientes, y [todas las notas de versión](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Por qué Ruin

Un solo sistema de UI para el HUD, los paneles de depuración, el editor y la app, en todo lo que publiques:

| | Dónde corre |
|---|---|
| 🖥️ **Computadoras** | Windows, macOS y Linux, y [Linux sin ningún escritorio](../../examples/installer/README.md), para kioscos e instaladores |
| 📱 **Teléfonos y tabletas** | [Android](../../docs/guide.md#an-android-app) y [iOS](../../docs/guide.md#an-ios-app), con el teclado, el portapapeles, las fuentes y el tamaño de texto del sistema, [HarmonyOS](../../examples/harmony/README.md), por ahora con todo menos el portapapeles, y [teléfonos que usan Linux directamente](../../examples/linux-phone/README.md), con Phosh o Plasma Mobile |
| 🌐 **La web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), sobre WebGPU o WebGL 2, o en la CPU si no los hay, y [teléfonos con botones](../../examples/cloud-phone/README.md) que reciben sus apps de los servidores de Cloud Phone |
| 🎮 **Motores de juego** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md) o [el tuyo](../../docs/engines.md), desde Rust o C |
| 📺 **Televisores** | [Android TV, Google TV](../../examples/tv/README.md) y [Apple TV](../../examples/tv/README.md#on-an-apple-tv), desde el sofá, con el control remoto |
| 📖 **Lectores electrónicos** | [reMarkable y Kobo](../../examples/ereader/README.md), con el dedo, en los 16 grises de su tinta |
| ⌚ **Relojes y autos** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) y [Android Automotive](../../examples/car/README.md), con el dedo, la corona o la perilla del auto |
| 🥽 **Visores** | [VR en el navegador](../../docs/guide.md#in-a-headset), con mando, con la mano o girando la cabeza, y una app de iPad en una ventana en [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), con los ojos y un pellizco |
| 👓 **Gafas inteligentes** | [Meta Ray-Ban Display y las Even Realities G2](../../examples/glasses/README.md), en líneas finas de luz sin nada detrás, deslizando y con un pellizco o un toque |
| 🎹 **Plugins de audio** | [VST3 y CLAP](../../examples/audio-plugin/README.md), en la ventana del programa de música, con perillas ligadas a los parámetros del plugin |
| 📟 **Terminales** | [En caracteres](../../examples/terminal/README.md), o en píxeles de verdad donde la terminal muestra imágenes, también por SSH |
| 👾 **Consolas portátiles** | [Nintendo DS](../../examples/nds/README.md), con una página en cada pantalla y un lápiz, [Nintendo 3DS](../../examples/3ds/README.md), con profundidad real en la de arriba, [PS Vita](../../examples/vita/README.md), con el dedo y con los botones, [PSP](../../examples/psp/README.md), y [las de Anbernic y otras con Linux](../../examples/handheld/README.md), con sus propios botones, sin escritorio y sin GPU |
| 🎛️ **Stream Deck** | [Una sola página detrás de todas sus teclas](../../examples/streamdeck/README.md): lo que muestra sigue de tecla en tecla, y por USB solo va lo que cambió |
| 🕹️ **Cosas diminutas** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) y papel electrónico, [dormido con batería](../../examples/epaper/README.md) o [bajo el dedo](../../examples/papers3/README.md): la página se compila por adelantado, y el programa completo pesa de 46 a 240 KB |

Las apps de teléfono, los televisores, los lectores electrónicos, los relojes, los autos, los visores, las gafas inteligentes, las consolas portátiles, el Stream Deck y las cosas diminutas solo han corrido en emuladores y simuladores hasta ahora, los teléfonos con botones solo en un navegador configurado como uno, y nadie ha probado todavía un gamepad real ni un Steam Deck. ¿Tienes uno? [Cuéntanos cómo te fue](#tried-by-humans).

- ✍️ **Tres maneras de escribirla, mezcladas como quieras.** HTML y CSS para pantallas y menús, modo inmediato para paneles de depuración y herramientas, y widgets retenidos con una macro `ui!` revisada al compilar para apps.
- 🔗 **Marcado que llama a tu código.** `{money(gold)}` muestra un valor, `{if ready}…{/if}` elige qué aparece, y `on:activated="{buy(item.id)}"` llama a tu manejador, en Rust, C, C#, Lua, Python, Godot o un script ([cómo](../../docs/binding.md)).
- 📐 **Diseño según los estándares de la web.** Flexbox, grid, floats, posicionamiento y texto en línea, medidos con las pruebas que comparten los fabricantes de navegadores. Ruin pasa casi tres cuartas partes de las 21,317 pruebas de CSS que no necesitan JavaScript ([qué cubren](#web-standards)).
- ⚡ **Rápido, y rápido en cada cuadro.** Solo lo que un cambio alcanza se vuelve a estilizar, acomodar o pintar. Las transiciones, los keyframes y los giros 3D corren con el reloj de la GPU sin volver a acomodar nada. Un cuadro sin cambios toma menos de un microsegundo.
- 🎮 **Hecho para juegos.** La ventana de Ruin [lee gamepads](../../docs/guide.md#gamepads-in-the-window), y las páginas muestran [los botones](../../docs/input.md#pictures-of-the-buttons) del que el jugador tiene en las manos. En pantalla dividida, cada jugador tiene su cursor de texto y su teclado en pantalla, y `ruin check --deck` encuentra texto demasiado chico para un Steam Deck. En tu motor, Ruin puede usar tu sistema de jobs y tu renderizador.
- 🛰️ **UI que está dentro del mundo.** En [todos los motores de arriba menos macroquad](../../docs/world.md), una página puede colgar en la escena 3D, dibujada directo en su cuadro sin una textura de por medio: nítida a cualquier distancia, curvada alrededor de quien la lee, con sus capas despegadas y las cosas del juego por delante. En Unreal, su palanca o su medidor puede ser [uno de verdad en ese mundo](../../examples/unreal/README.md#controls-the-game-draws): [Cold Berth](../../examples/unreal/README.md#cold-berth) es un juego sin otro HUD.
- 🏠 **En casa en cada sistema.** Un solo estilo, `ruin:native`, se ve como Windows 11, macOS, GNOME, KDE, iOS o Android, según dónde esté, y sigue el modo oscuro del usuario. Los lectores de pantalla leen la página en la ventana de Ruin en computadoras, y también en la web. O ignora el sistema y haz que no se parezca a nada más.
- 🔌 **No hace falta GPU.** El renderizador de CPU de Ruin dibuja las mismas páginas y, como el de GPU, solo redibuja lo que cambió. Compilado sin el código de GPU, también sirve para dispositivos Linux embebidos: kioscos, paneles de control, placas pequeñas.
- 🌍 **Texto de verdad.** Texto bien formado, páginas de derecha a izquierda con la misma hoja de estilos, emojis a color, matemáticas, texto MSDF que sigue nítido a cualquier escala, y texto que se achica o crece para caber en su caja en cada idioma.
- ✨ **Lo bueno.** Desenfoque de fondo, filtros, transformaciones y vistas 3D, bordes con imagen, SVG, Lottie, degradados, efectos de GPU propios escritos en Rust y puestos desde CSS, paneles acoplables, tablas virtualizadas de 100,000 filas, y arrastrar y soltar.
- 🔍 **Inspector y depurador de cuadros integrados.** Presiona Ctrl+Mayús+W en una ventana de Ruin, o dentro de tu juego en cualquiera de los motores de arriba, para elegir un elemento y ver sus estilos, sus animaciones y la línea de marcado o código que lo creó. Graba los cuadros alrededor de un tirón y recórrelos hacia atrás para ver cuánto costó cada uno, o captura uno y reprodúcelo dibujo por dibujo. Un pequeño panel de rendimiento muestra los últimos 120 cuadros y nombra el elemento detrás de la última reconstrucción, y `ruin capture` lee después un cuadro o una grabación guardada ([cómo](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Cómo funciona, contado por un botón

<a href="https://azazel-labs.github.io/Ruin/film/#lang=es"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Ver la película**](https://azazel-labs.github.io/Ruin/film/#lang=es): veintinueve minutos sobre cómo un botón pasa del marcado a los píxeles, y un clic vuelve hasta la página. No es un video. Ruin dibuja cada cuadro mientras miras, y la película, su narrador, sus sonidos y el reproductor son [un solo archivo HTML](../../examples/film/player) que no necesita ningún otro.

<a id="see-it-in-action"></a>

## Míralo en acción

En cada clip de abajo, Ruin se dibuja a sí mismo: una página o una app de Rust usada como lo haría una persona, con puntero, teclas y escritura, y grabada cuadro por cuadro.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>Diseño según las reglas de CSS</b>: saltos de flex, grids y texto acomodados otra vez en cada ancho (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Grids adaptables</b>: las media queries, los spans y <code>order</code> llevan un tablero en vivo de cuatro columnas a una, con sus barras animándose en la GPU todo el tiempo (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100,000 filas</b> en modo inmediato, construidas de a una pantalla: ordenar, ajustar columnas, filtrar y elegir (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>Un HUD de juego que nunca se queda quieto</b>: barras, tiempos de recarga, un radar de 2,400 puntos, enemigos y números de daño, miles de elementos que la app escribe en cada cuadro por los caminos rápidos de Ruin, y un menú de pausa con las flechas o la cruceta, sobre un mundo que el propio juego dibuja en un canvas, en una sola pasada de shader (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14,400 animaciones a la vez</b>: 4,800 mosaicos que giran, cambian de color y se desvanecen con el reloj de la GPU, sin volver a acomodar nada mientras tanto (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ en vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Campos y foco</b>: pasar el puntero, presionar, escribir, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ en vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>Un menú de juego</b>, con el mouse y con las teclas, como lo haría la cruceta de un gamepad (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ en vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Arrastrar y soltar</b> sin código: <code>draggable</code>, <code>dropzone</code> y <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ en vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Todos los controles</b>, una sola hoja de estilos de tokens (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>De derecha a izquierda</b> con la misma hoja de estilos: las propiedades lógicas (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) siguen a <code>direction</code>, y el texto árabe se forma y se reordena (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>CSS moderno, sin código</b>: <code>:has(input:checked)</code> da estilo a cada tarjeta, al contador y al botón según lo que esté marcado, cada color es <code>oklch()</code> o sale de uno con <code>color-mix()</code> y colores relativos, y las reglas se anidan (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container queries</b>: una tarjeta de unidad, tres diseños, cada uno elegido por <code>@container</code> según el ancho del panel donde está y no el de la ventana, y un pliegue activado por <code>:has()</code> en una casilla que desliza la plantilla con una transición de <code>width</code>, mientras las tarjetas cambian de diseño a medio camino (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Transiciones flex</b>: una selección de héroes con siluetas SVG en línea y brillos <code>drop-shadow</code>, donde pasar el puntero hace una transición de <code>flex-grow</code>, y cada panel escala su nombre con unidades <code>cqi</code> y muestra sus estadísticas con <code>@container</code> al ensancharse, todo a medio camino; elegir un héroe es un botón de radio y <code>:has()</code>, sin código (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Transiciones de diseño</b>: cada fila guarda su lugar en cada orden como propiedad personalizada y su <code>top</code> sigue al elegido; <code>top</code> tiene transición, así que la página se acomoda otra vez en cada cuadro y las filas se deslizan a su nuevo lugar, con un botón de radio y <code>:has()</code> y sin código (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Navegación con gamepad</b>: <code>navkeys="dpad"</code> recorre una lista de ajustes con arriba y abajo, pasando por deslizadores, botones de radio y un menú desplegable, que toman izquierda y derecha, y Enter cambia un interruptor; la vista previa y la ayuda responden con <code>:has()</code>, sin código (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Teclados en pantalla dividida</b>: cuatro jugadores buscan cada uno en su propio alijo con su gamepad y su teclado en pantalla, en QWERTY, AZERTY, una cuadrícula de la A a la Z y otra pensada para la cruceta, todos a la vez y sin teclado del sistema; cada teclado se queda dentro de la vista de su jugador (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Posicionamiento por ancla</b>: cada tooltip y cada menú se coloca junto a su casilla con <code>position-area</code> y se voltea en los bordes con <code>position-try-fallbacks</code>, y una etiqueta sigue a la misión que marca mientras el registro se desplaza, oculta por <code>position-visibility</code> cuando la misión sale de la vista, sin código (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Texto que cabe</b> en cualquier idioma: <code>text-fit: shrink</code> achica cada etiqueta lo justo para su botón, <code>text-fit: grow</code> hace el título tan grande como su ancho, y el <code>text-fit: shrink box</code> propio de Ruin vuelve a partir el consejo en el tamaño que cabe en su caja (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ en vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Modo inmediato</b>, escrito como ImGui (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ en vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Widgets retenidos</b> con la macro <code>ui!</code> y enlace de datos (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ en vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>Un editor de juegos</b> en modo inmediato: árbol, listas desplegables, menús y un inspector construido <a href="../../docs/properties.md">a partir de un struct</a> (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ en vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Keyframes y transiciones</b> con el reloj de la GPU, sin volver a acomodar nada (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Las propiedades personalizadas registradas</b> (<code>@property</code>) tienen transiciones y animaciones, así que el ángulo de un degradado o el avance de un anillo se mueve con suavidad (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>Transformaciones 3D</b> en perspectiva, con caras que se ocultan al darse vuelta (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Perspectiva</b>: cada portada girada en 3D se dibuja directo a través de su proyección, así que los títulos y el arte se ven nítidos a cualquier profundidad; hacia dónde gira cada una depende de su lugar junto a la elegida, con <code>:has()</code> y combinadores de hermanos, y se deslizan hasta ahí con una transición de <code>transform</code> (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>Vistas 3D</b>: la caja de un elemento recibe su propia cámara, y unas pocas líneas de Rust dibujan en ella anillos, arcos, discos y flechas en cada cuadro, proyectados con exactitud desde cualquier ángulo; los clics aciertan a la forma que tienen debajo, y los indicativos son simple marcado fijado a puntos de la escena (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Esferas y cápsulas iluminadas</b>: en una vista 3D, una esfera es su contorno exacto relleno con un degradado que la sombrea desde una luz, con brillo y todo, y una cápsula se sombrea a lo ancho como una varilla; una pequeña app de Rust ordena los átomos y enlaces de la cafeína de atrás hacia adelante y los dibuja en cada cuadro, y la etiqueta sobre el átomo elegido es marcado fijado a él (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>Una isla entera en un solo mapa</b>: una vista 3D va de la costa a las calles sin cargas de por medio. Una app de Rust crea la isla y la entrega como modelos que la GPU conserva, toscos a lo lejos y más finos de cerca; los nombres e íconos son marcado fijado al suelo, que se hacen lugar entre sí, y el navegador encuentra otro camino tras un giro equivocado. Funciona con mouse, dedos o gamepad (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Suelo que puedes cavar</b>: terreno de vóxeles en una vista 3D, con su superficie hallada por marching cubes, así que tiene cuevas y salientes y se mantiene liso. Cavar, construir y alisar rehacen solo la parte que tocan (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Nombres de botín que se quedan quietos</b>: cada nombre es un botón que la app crea cuando cae un objeto, puesto sobre él en una vista 3D. Toma el lugar libre más cercano y lo conserva mientras la cámara sigue al héroe; recoger un objeto no mueve ningún otro nombre. La colocación es un archivito aparte que puedes tomar prestado (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>Una novela visual, tecleada</b>: cada letra aparece con su propio retraso de animación, así que una línea que se escribe no cuesta más que el reloj, y los personajes reaccionan cuando el tecleo llega a la palabra que los hace reaccionar. La historia también es marcado, en inglés, alemán y árabe, con respuestas para elegir y dos finales; una pequeña app de Rust la lee (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Líneas ocultas, atenuadas</b>: en una vista 3D, las esferas y cápsulas rellenas tapan las líneas de atrás, y Ruin divide cada línea, anillo y órbita donde deja de verse y dibuja esa parte tenue, así que el lado lejano del planeta y las órbitas que pasan por detrás se siguen leyendo; los nombres de las lunas son texto puesto en 3D (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Formas con clip-path</b>: <code>polygon()</code>, <code>circle()</code> e <code>inset()</code> calculados con exactitud para cada píxel en el shader, nítidos a cualquier tamaño, sin máscaras; los doce puntos del emblema están en propiedades personalizadas registradas, así que se transforma de figura en figura por transición (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Paneles acoplables</b>: arrastra una pestaña al borde de un panel para dividirlo, entre sus pestañas para apilarla ahí, o a su propio panel para que flote en una ventana que mueves y redimensionas; la disposición es un valor que la app conserva y guarda como una línea de texto (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>El inspector de widgets</b>: Ctrl+Mayús+W en cualquier ventana de Ruin, o en la de un juego, mediante la API de C. Elige un elemento para ver su caja, dónde se escribió, sus estilos, su cascada y sus animaciones, acoplado al borde o flotando como una ventana que mueves y redimensionas (<a href="../../docs/inspector.md">inspección</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Conoce tu código.</b> En una UI hecha en Rust o C, el inspector muestra la línea que construyó cada widget. Apunta a la app y te sigue; haz clic en una línea para abrirla en tu editor, o filtra por una para encontrar todo lo que construyó (<a href="../../docs/inspector.md#where-code-built-a-widget">líneas de código</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: una llamada cambia el estilo de todos los controles, de un editor denso a un HUD de juego sobre la escena (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ en vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
Animaciones <b>Lottie</b>, como un elemento (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ en vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Filtros de fondo</b>: desenfoque y saturación que se animan (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Efectos escritos en Rust</b>, registrados por nombre y puestos desde CSS: <code>effect: lightning</code>, con propiedades personalizadas para color, cantidad y alcance que las transiciones suavizan (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ en vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Modos de fusión</b>: los dieciséis <code>mix-blend-mode</code> de CSS, de multiply a luminosity, tanto en GPU como en CPU (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ en vivo</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Escríbela a tu manera

¿Es tu primera vez? [Primeros pasos](../../docs/start.md) tiene un programa completo para copiar para cada una de estas formas.

**HTML y CSS**, que se recargan en vivo mientras editas, con CSS estándar donde Ruin lo admite:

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

Para verla, guárdala como `menu.html` y ábrela con el comando `ruin`, que [Rust](https://rustup.rs) 1.93 o posterior instala:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

En Linux, instala primero las cabeceras de libudev (`apt install libudev-dev`, o `dnf install systemd-devel`): la ventana las usa para leer gamepads.

O edita una página [en tu navegador](https://azazel-labs.github.io/Ruin/playground/), sin instalar nada. En una app de Rust, es una línea:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Modo inmediato**, escrito como Dear ImGui. Un cuadro que construye la misma UI no cambia nada:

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

**Widgets retenidos** que siguen a tus datos, con los errores atrapados al compilar:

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

## En tu motor

Para Unreal, Unity, Godot, Bevy, macroquad y Lumina, [cada versión](https://github.com/Azazel-Labs/Ruin/releases/latest) trae un plugin para descargar: descomprímelo y ejecuta su `setup.bat` o `setup.sh` con la carpeta de tu juego. Instala Rust si te hace falta, compila desde el código fuente y pone el plugin donde el motor lo busca.

- **Rust:** un solo crate, `ruin`, con la ventana, el renderizador de GPU y cada forma de escribir detrás de una feature. Sin ellas no compila nada de código de GPU ni de ventanas.
- **Tu propio renderizador:** lee la display list de Ruin o el delta de cada cuadro, y dibújalo a tu manera.
- **C y C++:** enlaza una biblioteca, llámala una vez por cuadro y dibuja lo que te devuelve con un solo shader, como harías con Dear ImGui. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) se genera y se revisa en CI.
- **C# y Unity:** bindings P/Invoke de toda la API de C, generados junto con la cabecera y probados en CI ([docs](../../docs/csharp.md)), y un componente de Unity que muestra una página ([ejemplo](../../examples/unity/README.md)).
- **Lua:** una página que muestra una simple tabla de Lua, para LuaJIT y LÖVE, sobre toda la API de C ([docs](../../docs/lua.md)).
- **Swift:** un elemento de una página como un valor que lleva todo lo suyo, sobre toda la API de C ([docs](../../docs/swift.md)), y una [app para Apple Watch](../../examples/apple-watch/README.md).
- **Python:** ventanas e imágenes cuyos valores son listas, dicts y dataclasses comunes, con decoradores para lo que la página llama ([docs](../../docs/python.md)).
- **Cualquier otro lenguaje:** la API de C está descrita en un archivo JSON, hecho para generar un envoltorio a partir de él ([guía](../../docs/other-languages.md)).
- **Tu propia manera de escribirla:** comparar cada versión con la anterior es público en Rust y C, así que un juego puede tener su propio lenguaje. El ejemplo es HTML y CSS mezclados con Lua ([guía](../../docs/front-ends.md)).
- **Godot 4:** un nodo `RuinView` dibujado por el propio `RenderingDevice` de Godot, sobre tu escena 3D, y `RuinPage`, lo mismo en C# ([ejemplo](../../examples/godot/README.md)).
- **Bevy 0.20:** un componente `RuinPage`, dibujado en el propio dispositivo de GPU de Bevy, con los clics como eventos de Bevy ([ejemplo](../../examples/bevy/README.md)).
- **Unreal Engine 5:** una `URuinView` escrita en Rust con [Ferreal](https://github.com/Azazel-Labs/Ferreal), dibujada por el propio shader de Ruin en la GPU de Unreal ([ejemplo](../../examples/unreal/README.md)). Un plugin solo en C++ usa en su lugar una biblioteca ya compilada y no necesita Rust ([cómo](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** una página sobre la ventana o de pie en un mundo, dibujada por el renderizador Vulkan de un motor en C++ mediante la API de C, con sus shaders en Slang ([ejemplo](../../examples/lumina/README.md)).
- **macroquad 0.4:** una `RuinPage` que actualizas y dibujas en el bucle de tu juego, en computadoras, navegadores y teléfonos ([ejemplo](../../examples/macroquad/README.md)).
- **Plugins de audio:** una página como editor de un plugin VST3 o CLAP, en la ventana del programa de música, con perillas ligadas a los parámetros del plugin ([ejemplo](../../examples/audio-plugin/README.md)).
- **Dispositivos embebidos:** en Linux con X11 o Wayland, la feature `window-software` abre una ventana dibujada solo por la CPU, sin wgpu en la compilación. Necesita la biblioteca estándar de Rust, así que es para placas con sistema operativo, no para microcontroladores sin él. Un canvas dibujado por tu propio shader sigue necesitando una GPU.
- **Linux sin escritorio:** un instalador, un kiosco o un panel de control, sin X11 ni Wayland. Con la feature `linux-console-kms` la página va directo a la pantalla (KMS), y Ruin lee por sí mismo el teclado, el mouse y la pantalla táctil ([ejemplo](../../examples/installer/README.md), [cómo](../../docs/guide.md#on-linux-without-a-desktop)). En cualquier otro lugar, dibuja en memoria con `ruin::paint::cpu::Renderer` y copia los píxeles RGBA8 a tu pantalla.
- **Consolas portátiles retro con Linux:** un lanzador de juegos para las de Anbernic y similares, que la CPU dibuja directo en el framebuffer del kernel y se maneja con los botones de la consola. Una máquina virtual con su mismo procesador lo juega cada noche, y todavía no ha corrido en una de verdad ([ejemplo](../../examples/handheld/README.md)).
- **Teléfonos con Linux:** la misma ventana en un teléfono con Phosh o Plasma Mobile, con el aspecto de ese teléfono y su propio teclado. Corre cada noche en teléfonos virtuales, y todavía no ha corrido en uno de verdad ([ejemplo](../../examples/linux-phone/README.md), [cómo](../../docs/guide.md#a-linux-phone-app)).
- **Una terminal:** la misma página dibujada con texto, bordes y caracteres de bloque, con el mouse, también por SSH, o en píxeles de verdad donde la terminal muestra imágenes ([ejemplo](../../examples/terminal/README.md), [cómo](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** una sola página detrás de las quince teclas, con lo que cae entre ellas oculto, y por USB solo va lo que cambió. Corre con uno virtual que Linux cree conectado, y todavía no ha corrido en uno de verdad ([ejemplo](../../examples/streamdeck/README.md)).
- **Nintendo DS:** un xilófono con una página en cada pantalla, que se toca con el lápiz, con sus páginas [compiladas por adelantado](../../examples/small/README.md) en 239 KB. Un emulador lo toca cada noche, con imagen y sonido, y todavía no ha corrido en la consola misma ([ejemplo](../../examples/nds/README.md)).
- **Nintendo 3DS:** Ruin completo, dibujado en la CPU y puesto en las dos pantallas por el chip gráfico de la consola, la de arriba con profundidad. Un emulador lo juega cada noche, y todavía no ha corrido en la consola misma ([ejemplo](../../examples/3ds/README.md)).
- **PS Vita:** Ruin completo, dibujado en la CPU, y las imágenes que se deslizan y crecen quedan a cargo del chip gráfico de la consola. Un emulador lo juega cada noche, y todavía no ha corrido en la consola misma ([ejemplo](../../examples/vita/README.md)).
- **Sony PSP:** Ruin completo en una consola de 2004. Un emulador lo juega cada noche, y todavía no ha corrido en la consola misma ([ejemplo](../../examples/psp/README.md)).
- **Gafas inteligentes:** la página como luz sobre lo que ves, en Meta Ray-Ban Display (70 KB de descarga) y en las Even Realities G2, que muestran imágenes que Ruin dibuja en el teléfono. Corre en Chrome al tamaño de las gafas y en el simulador de Even, y todavía no ha corrido en unas de verdad ([ejemplo](../../examples/glasses/README.md)).
- **Playdate:** una consola demasiado pequeña para todo Ruin, así que [la página se compila por adelantado](../../examples/small/README.md), y el diseño flexbox de Ruin y un pequeño pintor la muestran en 66 KB. Corre en el simulador de Panic, y todavía no ha corrido en una Playdate ([ejemplo](../../examples/playdate/README.md)).
- **Game Boy Advance:** de la misma manera, en 91 KB, a 60 cuadros por segundo. Un emulador lo juega cada noche, y todavía no ha corrido en la consola misma ([ejemplo](../../examples/gba/README.md)).
- **Analogue Pocket:** de la misma manera, a 320 por 240 en color de 16 bits, sobre openfpgaOS. Un emulador lo juega cada noche, y todavía no ha corrido en una Pocket de verdad ([ejemplo](../../examples/pocket/README.md)).
- **ESP32-C3:** una pantalla táctil en un chip con 400 KB de memoria y sin sistema operativo, hecho de la misma manera en unos 125 KB. Corre cada noche en el emulador de Espressif, y todavía no ha corrido en un ESP32-C3 real ([ejemplo](../../examples/esp32/README.md)).
- **ESP32:** el mismo termostato en una placa real, la ESP32-2432S028R o "pantalla amarilla barata", desde el 29 de diciembre de 2026. Toda su pantalla táctil de 320 por 240 puede dibujarse de nuevo 61 veces por segundo, en color de 16 bits ([en qué corrió y qué se midió](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** de la misma manera, en menos de 64 KB, de los que 29 son de Ruin, en una pantalla enchufable con cuatro botones. Un emulador de su chip lo corre con cada cambio, y todavía no ha corrido en un Pico de verdad ([ejemplo](../../examples/pico/README.md)).
- **Flipper Zero:** un juego de dados en 128 por 64 píxeles que están encendidos o apagados, hecho de la misma manera en 72 KB. Un emulador lo juega cada noche, y todavía no ha corrido en uno de verdad ([ejemplo](../../examples/flipper/README.md)).
- **TI-89:** una tabla periódica en una calculadora gráfica de 1998, hecha de la misma manera para su 68000 y sus 256 KB de memoria. Un emulador la usa cada noche, y todavía no ha corrido en una de verdad ([ejemplo](../../examples/calculator/README.md)).
- **NumWorks:** qué nota necesitas en el examen final, en una calculadora gráfica con pantalla a color, hecho de la misma manera en 66 KB. El propio simulador de NumWorks lo ejecuta cada noche, y todavía no ha corrido en una de verdad ([ejemplo](../../examples/numworks/README.md)).
- **Papel electrónico:** un tablero para el hogar en un panel de 7.5 pulgadas, hecho de la misma manera para un ESP32-C3 con batería que duerme entre actualizaciones. Ruin dibuja con las pocas tintas del panel y solo refresca lo que cambió. Corre en un simulador, y todavía no ha corrido en un panel real ([ejemplo](../../examples/epaper/README.md), [cómo](../../docs/guide.md#electronic-paper)).
- **Lectores electrónicos:** una app de lectura para el reMarkable y los Kobo más nuevos, cuyas páginas pasan en un solo refresco sin destello, y cuyos botones responden primero en blanco y negro. Corre en un reMarkable 2 emulado con el sistema de su fabricante, y todavía no ha corrido en uno de verdad. Para el Kobo solo se ha compilado, porque no tiene emulador ([ejemplo](../../examples/ereader/README.md)).
- **Papel electrónico que se mueve:** una lista de compras para el M5Stack PaperS3 que se desplaza bajo el dedo y sigue deslizándose. El programa maneja el panel directamente, y cada punto de tinta da la vuelta esté donde esté, sin esperar ningún refresco. Corre en un panel simulado, y todavía no ha corrido en uno real ([ejemplo](../../examples/papers3/README.md)).
- **Pebble Time 2:** de la misma manera, una app de reloj con pantalla táctil en 57 KB. Corre en el emulador de Pebble, y todavía no ha corrido en un reloj ([ejemplo](../../examples/pebble/README.md)).
- **Apple Watch:** una página en una app de SwiftUI, dibujada por la CPU, porque el Apple Watch no da Metal a las apps, y desplazada con la corona. Ha corrido en el simulador de Apple, pero todavía no en un reloj ([ejemplo](../../examples/apple-watch/README.md)).
- **Android TV y Google TV:** una app que muestra lo que hay para ver y lo reproduce, con un control remoto. Corre cada noche en el emulador de TV de Google, y todavía no ha corrido en un televisor de verdad ([ejemplo](../../examples/tv/README.md), [cómo](../../docs/guide.md#a-tv)).
- **Apple TV:** la misma app, con los botones del control remoto y con deslizamientos, toques rápidos de lado y círculos en su superficie táctil. Cada noche se pulsan sus botones en el simulador de Apple, donde la dibuja la CPU. Falta probar a dibujar con la GPU de un Apple TV y a deslizar en un control remoto de verdad ([ejemplo](../../examples/tv/README.md#on-an-apple-tv)).
- **Plataformas:** la CI prueba Ruin en Windows (x86-64 y ARM), macOS (chips de Apple e Intel), Linux (x86-64, ARM de 64 y 32 bits, glibc y musl) y la web. Cada noche también ejecuta apps en los simuladores de iPhone y Apple TV y en los emuladores de reloj, de auto y de TV de Android. Para Linux RISC-V y FreeBSD solo revisa que Ruin compile. Ruin puede dibujar una app completa en [Android](../../examples/android/README.md) y [el iPhone](../../examples/ios/README.md), con el aspecto del propio teléfono, en [un reloj Wear OS](../../examples/wear/README.md) y en [la pantalla de un auto](../../examples/car/README.md). La app de iPhone también se abre en el iPad y en una ventana en [Apple Vision Pro](../../docs/guide.md#an-ios-app). Ahí ha corrido en el simulador de Apple, pero todavía no en un Vision Pro real.
- **HarmonyOS:** una app del tipo propio del sistema, sin nada de Android: la página responde al tacto y usa el teclado del teléfono, su fuente, sus emojis y su modo oscuro. Corre en un emulador de OpenHarmony, el sistema de código abierto que hay debajo de HarmonyOS, y todavía no ha corrido en un teléfono Huawei ([ejemplo](../../examples/harmony/README.md)).
- **La web:** el mismo renderizador como WebAssembly, sobre WebGPU o WebGL 2, o en la CPU si no los hay ([área de pruebas](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** la caja de un puesto de mercado en teléfonos baratos con botones, cuyas apps corren en un navegador en un servidor que le envía al teléfono qué dibujar. Ruin tiene la página y las teclas como WebAssembly, y la muestran el texto y las cajas del propio navegador, a 240 por 320 y 128 por 160. Corre en Chrome configurado como el teléfono, y todavía no ha corrido en Cloud Phone ([ejemplo](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md) explica paso a paso cómo poner Ruin en un motor propio, y [`docs/input.md`](../../docs/input.md) cómo conectar su entrada.

En cinco motores. Ruin dibuja la página, y el juego hace el resto:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, sobre la plantilla Third Person</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, sobre Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, sobre la demo Third Person Shooter</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, sobre Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, con la página de pie en el mundo, detrás del planetario mecánico al que sigue</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
<b>Lumina</b> otra vez, con el HUD y el menú de pausa de un juego pequeño</td></tr>
</table>

Las primeras cuatro demos son de sus propios autores: el README de cada ejemplo dice de quién, con qué licencia y cómo poner la página encima.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Controles esqueuomórficos, hechos con las mallas de tu juego

Los controles de una página no tienen que estar en la página. En [Cold Berth](../../examples/unreal/README.md#cold-berth), un ejemplo de Unreal, la tienda es un holograma, y dos de sus controles son cosas sobre el mostrador: una palanca que lo atenúa y un botón grande para comprar.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

La palanca y el botón son mallas del propio Unreal, con sus luces y sombras. También son un simple deslizador y un simple botón en el HTML de la tienda:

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

- **Ruin tiene el control.** `appearance: host(...)` le dice que no pinte nada ahí. Aun así conserva el valor del deslizador, se encarga del puntero, la presión, el foco, el mouse y el gamepad, y llama al juego cuando se presiona el botón.
- **Unreal tiene el objeto.** La palanca se mueve cuando cambia el valor del deslizador, y el mouse puede agarrar la malla misma.
- **CSS tiene la sensación.** Qué tan rápido se hunde el botón, y cómo brilla cuando tiene el foco, se presiona o cuesta demasiado, son propiedades personalizadas con transiciones, que Unreal lee mientras cambian.

Las luces en la espalda del piloto funcionan igual: son mallas en el traje, iluminadas por una página que muestra la salud. [Hacer las tuyas](../../examples/unreal/README.md#controls-the-game-draws) requiere un componente y unas pocas líneas de C++, y [cualquier motor](../../docs/engines.md#controls-the-engine-draws) puede hacer lo mismo con la API de Ruin.

<a id="on-devices-large-and-small"></a>

## En dispositivos grandes y pequeños

Los pequeños, los teléfonos, los relojes, un auto, un televisor, un lector electrónico, un visor y unas gafas, cada uno grabado en su emulador o simulador, o en Chrome a su tamaño en el caso de las gafas de Meta y Cloud Phone:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Consola portátil retro con Linux</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Papel electrónico</b></td>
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
<b>Teléfonos con Linux</b></td>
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
<b>Android TV y Google TV</b>, y la misma app corre en Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, donde el ejemplo de iPhone se abre tal cual</td>
</tr>
</table>

Y en una terminal, primero en caracteres y luego en los píxeles que algunas terminales pueden mostrar. El programa puede estar en otra máquina, por SSH:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

Y en Linux sin ningún escritorio, donde la página tiene toda la pantalla, el teclado y el mouse:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Para empezar tu propia app:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitposts

Nadie necesitaba nada de esto. Aun así, cada uno empieza como una página en HTML y CSS, y nada de lo que hay aquí es una maqueta.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>Un jefe al que vences en su propia configuración</b>: eres un puntero de ratón, y el gigante es una ventana de preferencias con brazos. Trépalo, desmarca <code>Armor</code> y pon <code>Target</code> en <code>Itself</code>. Se defiende sacudiéndose para deshacer, pero después de tres de sus propios puñetazos puedes arrastrar su <code>Size</code> hacia abajo hasta que sea más o menos de tu tamaño. Todos sus controles funcionan, en Unreal Engine 5, y juega un bot. Fue un proyecto paralelo divertido, y no hay descarga.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>Un menú de guardado con el que te podrías golpear el dedo del pie</b>: la casetera, los casetes y la rotuladora son páginas web, y Unreal convierte cada tecla, letra y carrete en algo sólido e iluminado. El grosor de una tecla y cuánto se hunde son propiedades personalizadas, <code>--depth</code> y <code>--lift</code>, y pulsarla es simplemente <code>:active</code>. Escribe otro CSS en su tarjeta, y las teclas cambian mientras escribes. Sí, hay que rebobinar (<a href="../../examples/unreal/README.md#magpie">el ejemplo</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40,000 luciérnagas, un menú</b>: la página tiene botones, deslizadores y estilos de hover como cualquier otra, y nunca se dibuja, ni siquiera como imagen. Unreal le pregunta a Ruin dónde están sus letras y líneas, y cada luciérnaga vuela a su propio lugar en una de ellas (<a href="../../examples/unreal/README.md#fireflies">el ejemplo</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ en vivo</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox en una TI-89</b>, una calculadora gráfica de 1998. Una tecla tarda 1.2 segundos. La clase de química tarda más.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Una página detrás de quince teclas</b>: algunos ven un Stream Deck. Nosotros vimos un monitor muy pequeño tras las rejas.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS en 3D, sin gafas</b>: con el control deslizante de una Nintendo 3DS arriba, lo que elegiste está delante del puerto.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Desplazamiento suave en papel electrónico</b>, que preferiría quedarse quieto. El programa mueve él mismo cada punto de tinta.</td></tr>
</table>

Los últimos cuatro solo han corrido en emuladores y simuladores hasta ahora, y en un Stream Deck virtual que Linux cree que es real. ¿Tienes alguno? [Cuéntanos cómo te fue](#tried-by-humans). Y si has arruinado algo peor, [enséñanoslo en Discord](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## UI para todos

Un menú que alguien no puede leer, alcanzar u oír es una puerta cerrada. Esto es lo que la abre hoy, cada cosa con pruebas que la respaldan, y lo que todavía no.

- 🔊 **Lectores de pantalla.** Cada página dice lo que hay en ella: nombres, roles, valores, tablas y lo que acaba de cambiar. Las pruebas lo buscan todo en el propio árbol de accesibilidad de Chrome, y comprueban lo que se les dice a Unity, Unreal y Bevy. Orca, un lector de pantalla real, ha leído páginas en voz alta en la ventana de Ruin en Linux y en Chrome.
- ⌨️ **Sin necesidad de ratón.** Tab, las flechas o un gamepad van de control en control, y cada jugador que comparte pantalla tiene su propio foco.
- 🌍 **Los idiomas de tus jugadores.** `{t('menu.start')}` en una página le pide las palabras a tu código, y la página cambia de idioma mientras corre. La misma página va de derecha a izquierda, las líneas pueden ir en vertical, y el texto puede achicarse para que quepa una traducción más larga. [Cómo](../../docs/localization.md)
- 🎚️ **La configuración de cada jugador.** A quien le pidió a su sistema menos movimiento o más contraste se le hace caso, como en un navegador: `@media (prefers-reduced-motion: reduce)` funciona en la ventana de Ruin y en la web. La ventana también sabe de qué tamaño quiere el texto.
- 🔎 **Una revisión antes de publicar.** `ruin check --access` encuentra controles sin nombre, texto demasiado tenue y botones demasiado pequeños.

**Todavía no está:** lectores de pantalla en macroquad, Lumina, plugins de audio y en consolas, plurales y fechas en las traducciones, saltos de línea entre las palabras del tailandés, lao, jemer y birmano, y los temas de contraste de Windows.

**Todavía sin probar:** Orca es el único lector de pantalla que hemos escuchado. Al de Godot también se le dice lo que hay en una página, pero ninguna prueba lee una ahí. Si usas NVDA, Narrador, VoiceOver, TalkBack, un pulsador o una línea braille, [cuéntanos cómo te fue](#tried-by-humans). Preferimos oír que está mal a suponer que está bien.

<a id="tried-by-humans"></a>

## Probado por humanos

Las pruebas pueden decir que Ruin funciona en algún lugar, pero no si ahí es bueno. Por eso lo califica la gente. ¿Lo usaste en uno de estos lugares? Haz clic en las palabras azules que tiene debajo y cuenta cómo te fue. Las estrellas de un lugar abren sus reseñas:

<table>
<tr>
<td rowspan="2"><b>🖥️ Computadoras</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux sin escritorio<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Teléfonos y tabletas</b></td>
<td nowrap>App de Android<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>App de iPhone o iPad<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Teléfono con Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>App de HarmonyOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 La web</b></td>
<td nowrap>Navegador en una computadora<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Navegador en un teléfono o tableta<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Motores de juego</b></td>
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
<td nowrap>Tu propio motor<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Otros lenguajes</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua o LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# sin motor<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 Dentro de otros programas</b></td>
<td nowrap>Plugin de audio<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Overlay en OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 Televisores</b></td>
<td nowrap>Android TV o Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 Lectores electrónicos</b></td>
<td nowrap>reMarkable o Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Relojes y autos</b></td>
<td nowrap>Reloj con Wear OS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Auto con Android Automotive<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Visores</b></td>
<td nowrap>Navegador de un visor de VR<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Gafas inteligentes</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Consolas portátiles</b></td>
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
<td nowrap>Consola retro con Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Cosas diminutas</b></td>
<td nowrap>Dispositivo Linux embebido<br>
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
<td nowrap>Papel electrónico<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (todavía no en uno real) significa que Ruin ahí solo ha corrido, si acaso, en un emulador, un simulador o una máquina virtual. La primera persona que lo califique ahí cambia eso.

Cada cuenta vale una vez por lugar, con su calificación más reciente, durante seis meses. Lee [lo que dijo la gente](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), lo bueno y lo malo, o [la misma tabla en palabras](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## Rápido y medido

¿Cuánto se tarda en terminar de dibujar un cuadro? En **modo CPU**, la CI ejecuta todas las escenas en una misma máquina Linux en cada versión. Ruin y ThorVG dibujan directamente en la CPU. Dear ImGui, egui y RmlUi usan controladores gráficos por software en esa CPU. ThorVG dibuja un diseño colocado a mano. La CPU del runner puede cambiar de una versión a otra.

Cada celda muestra la mediana más reciente en microsegundos y cuánto tardó en comparación con el tiempo más rápido de esa fila. **1× es lo más rápido. 2× tarda el doble.** Los multiplicadores pasan del verde al amarillo a medida que crece la diferencia. La línea de abajo sigue a esa biblioteca a lo largo de las versiones. Hacia abajo es más rápido. Un guion significa que no hay resultado.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Elige **Version** en el [historial de rendimiento](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) para buscar una versión, o **Hardware** para comparar versiones en un mismo equipo. Mira también [cómo se mide cada escena](../../bench/README.md#completed-rendering-and-the-software-fallback) y el [tiempo de CPU para preparar un cuadro](../../bench/README.md#frame-preparation).

**El modo GPU llegará pronto.** Todavía no hemos montado el [PC con Linux para medir el rendimiento](../../bench/README.md#gpu-mode). Mediremos el tiempo de actualizar y dibujar un cuadro fuera de pantalla por separado de cuánto esperas hasta ver un cambio [en pantalla](../../bench/README.md#comparing-pages-on-screen).

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Estándares web

Los fabricantes de navegadores comparten un conjunto de pruebas para los estándares de la web, [web-platform-tests](https://github.com/web-platform-tests/wpt). Ruin ejecuta sus pruebas de CSS que no necesitan JavaScript: cada una es una página que debe salir igual, píxel por píxel, que una segunda página escrita con CSS más simple. El 30 de diciembre de 2026 Ruin pasó **15,735 de 21,317**, el 74%. Eso es 815 de 933 en flexbox, 394 de 487 en fondos y 1,350 de 1,678 en grid. Las pruebas cubren todo CSS, y por lo tanto también lo que a Ruin le falta, como los saltos de página.

Los [resultados de cada parte de CSS](https://azazel-labs.github.io/Ruin/conform/#standards) vienen de una nueva ejecución cada vez que cambia `main`, y una revisión nocturna falla cuando una prueba que pasaba deja de pasar.

El [informe de compatibilidad](https://azazel-labs.github.io/Ruin/conform/#compatibility) enumera cada propiedad, selector, regla @ y función de CSS que define el W3C, si Ruin la admite y si todos los navegadores principales la tienen.

<a id="learn-more"></a>

## Más información

- [Primeros pasos](../../docs/start.md): de una carpeta vacía a una ventana con una UI que funciona, y qué forma de escribirla elegir.
- [Docs de la API](https://docs.rs/ruin): cada tipo y método de Rust, con ejemplos.
- [Toda la documentación](../../docs/README.md), por tema.
- [Usar Ruin](../../docs/guide.md): la API de Rust, el modo inmediato, los widgets, el enlace de datos, los efectos, la integración desde C y las herramientas de desarrollo.
- [Diseño](../../docs/design.md): el plan, el subconjunto de CSS y qué es distinto de un navegador hoy.
- [Motores](../../docs/engines.md), [páginas en un mundo 3D](../../docs/world.md), [entrada](../../docs/input.md), [hilos y jobs](../../docs/jobs.md), [el inspector](../../docs/inspector.md) y [localización](../../docs/localization.md).
- [Registro de cambios](../../CHANGELOG.md).
- [Contribuir](../../CONTRIBUTING.md), y [reportar un problema de seguridad](../../SECURITY.md) en privado.
- Preguntas, ideas o algo que hiciste con esto: [ven a saludar en Discord](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Licencia

[MIT-0](../../LICENSE): úsalo para lo que quieras, sin necesidad de atribución. Si de todos modos quieres mencionar a Ruin en los créditos de tu juego, el [kit de prensa](https://azazel-labs.github.io/Ruin/press/) tiene el logo y líneas para pegar.

La fuente Inter incluida está bajo la SIL Open Font License ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), igual que STIX Two Math, con la que se componen las fórmulas ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). Las páginas de prueba de diseño son de Taffy, bajo su licencia MIT ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), y su fuente Ahem es de dominio público ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). [Notices.md](../../Notices.md) enumera el resto.
