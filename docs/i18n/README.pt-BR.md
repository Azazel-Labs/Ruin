<!-- From README.md 651c4805eb455521b33d26290919225569d222c0, 2027-01-01. Correct the words here freely; scripts/readme_languages.py keeps them when README.md changes. -->

<!-- languages -->
<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.zh-Hans.md">简体中文</a> ·
  <a href="README.zh-Hant.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.es.md">Español</a> ·
  <b>Português (Brasil)</b> ·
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

> Esta página é uma tradução automática do [README em inglês](../../README.md) de 2027-01-01. Se houver diferença, vale o inglês. Achou um erro? [Avise a gente](https://github.com/Azazel-Labs/Ruin/issues) ou corrija esta página.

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

<h3 align="center">UI para jogos, apps e aparelhos. GPU, CPU, tinyU. Redesenhada só onde mudou. Escreva como na web, como com imgui ou (mais ou menos) como com Slate. Não precisa rodar na thread do jogo nem na principal, é desenhada pela GPU, ou pela CPU se for tudo o que você tem, e é rápida pra caramba.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Experimente no navegador</b></a> ·
  <a href="#how-it-works-by-a-button">Como funciona, o filme</a> ·
  <a href="#see-it-in-action">Veja em ação</a> ·
  <a href="#write-it-your-way">Escreva do seu jeito</a> ·
  <a href="#put-it-in-your-engine">Na sua engine</a> ·
  <a href="#ui-for-everybody">UI para todo mundo</a> ·
  <a href="#tried-by-humans">Testado por humanos</a> ·
  <a href="#fast-and-measured">Rápido</a> ·
  <a href="#web-standards">Padrões da web</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Kit de imprensa</a>
</p>

**Ruin** é um sistema de UI para jogos e apps. Você escreve HTML e CSS, ou Rust em modo imediato, ou widgets retidos, ou os três em uma mesma página. O Ruin monta o layout da página pelas regras do CSS, desenha na GPU e, depois disso, só faz o trabalho que uma mudança exige: passar o mouse repinta um botão, um contador recompõe uma linha de texto, e um quadro parado custa uma fração de microssegundo.

Ele também diz exatamente o que não consegue fazer. Cada propriedade que ignora e cada valor que não consegue ler vira um diagnóstico com linha, coluna e correção, então você (ou [seu agente de código](../../llms.txt)) aprende o que funciona porque alguém contou, e não por adivinhação.

<a id="who-and-why"></a>

## Quem e por quê???

Oi, eu sou o [Nick](https://www.nickdarnell.com/), humano, e gostaria de *arruinar* a sua UI. Estou na indústria de jogos há uns 20 anos, escrevendo software (com as mãos). A maior parte desse tempo foi escrevendo UI, muita, muita UI. Passei pelo menos uma década na Epic Games, e boa parte dela trabalhando no Slate e criando o UMG. Olha, se você já fez um projeto complexo como um jogo, acaba com pelo menos dois sistemas de UI. A Unreal tem Slate + SlateIM + UMG, Canvas UI, Motion Graphics e uma WebView. É sistema de UI que não acaba mais. A maioria dos jogos termina com o que usa na UI do jogo, mais o dear imgui para depuração ou para a UI do editor. Com apps a história é parecida, mas diferente: tem que rodar em todo lugar e parecer nativo.

Para este projeto fiz vários protótipos, e guardei alguns pedaços menores, como o [Glyphux](https://github.com/Azazel-Labs/Glyphux), mas no fim decidi usar HTML/CSS como base do estilo. É extensível e, convenhamos, quase nada recebeu tanto esforço e debate humano para chegar a um jeito de comunicar visualmente toda a informação da web. Qualquer outra coisa seria só uma versão pior e com mais opinião.

Mas, se eu deixasse o projeto SÓ numa webview ou em algo tipo libRocket, seria só mais uma engine de UI que, uma hora ou outra, precisa de outro sistema de UI do lado para o resto.

Então, aqui estamos. Vou tentar construir o último sistema de UI de que você vai precisar no seu jogo ou app. Precisa de uma UI de depuração? Deixa comigo. Minimapas em 3D? Deixa comigo. Uma UI estilosa e caprichada? Deixa comigo. Bem portável? Deixa comigo. Rápida? Deixa comigo. Que funcione em todas as línguas do mundo? Deixa comigo. Quer boas ferramentas de depuração embutidas, refletores de widgets, depuradores de estilo, gravadores de linha do tempo para depurar quadros? Deixa comigo. UI para dispositivos embarcados? Leitor de e-books? VR? UI de carro? Deixa comigo.

Vem, junte-se a mim, vamos *arruinar* a UI para sempre.

Espera, só mais uma: não conserte na UI, *Ruin* it.

**Novidades**, em imagens. As três mais recentes, e [todas as notas de versão](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Por que Ruin

Um único sistema de UI para o HUD, os painéis de depuração, o editor e o app, em tudo para o que você publica:

| | Onde roda |
|---|---|
| 🖥️ **Computadores** | Windows, macOS e Linux, e [Linux sem nenhum desktop](../../examples/installer/README.md), para quiosques e instaladores |
| 📱 **Celulares e tablets** | [Android](../../docs/guide.md#an-android-app) e [iOS](../../docs/guide.md#an-ios-app), com o teclado, a área de transferência, as fontes e o tamanho de texto do sistema, [HarmonyOS](../../examples/harmony/README.md), com tudo menos a área de transferência por enquanto, e [celulares que rodam o próprio Linux](../../examples/linux-phone/README.md), com Phosh ou Plasma Mobile |
| 🌐 **A web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), em WebGPU ou WebGL 2, ou na CPU sem eles, e [celulares com botões](../../examples/cloud-phone/README.md) que recebem os apps dos servidores do Cloud Phone |
| 🎮 **Engines de jogos** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md) ou [a sua](../../docs/engines.md), a partir de Rust ou C |
| 📺 **TVs** | [Android TV, Google TV](../../examples/tv/README.md) e [Apple TV](../../examples/tv/README.md#on-an-apple-tv), do sofá, com controle remoto |
| 📖 **Leitores de e-book** | [reMarkable e Kobo](../../examples/ereader/README.md), por toque, nos 16 tons de cinza da tinta deles |
| ⌚ **Relógios e carros** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) e [Android Automotive](../../examples/car/README.md), por toque, coroa ou pelo botão giratório do carro |
| 🥽 **Headsets** | [VR no navegador](../../docs/guide.md#in-a-headset), com controle, com a mão ou virando a cabeça, e um app de iPad em uma janela no [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), com os olhos e uma pinça dos dedos |
| 👓 **Óculos inteligentes** | [Meta Ray-Ban Display e os Even Realities G2](../../examples/glasses/README.md), em linhas finas de luz sem nada atrás, deslizando e com uma pinça ou um toque |
| 🎹 **Plugins de áudio** | [VST3 e CLAP](../../examples/audio-plugin/README.md), na janela do programa de música, com knobs ligados aos parâmetros do plugin |
| 📟 **Terminais** | [Em caracteres](../../examples/terminal/README.md), ou em pixels de verdade onde o terminal mostra imagens, também por SSH |
| 👾 **Consoles portáteis** | [Nintendo DS](../../examples/nds/README.md), com uma página em cada tela e uma caneta, [Nintendo 3DS](../../examples/3ds/README.md), com profundidade de verdade na de cima, [PS Vita](../../examples/vita/README.md), por toque e por botão, [PSP](../../examples/psp/README.md), e [os da Anbernic e outros que rodam Linux](../../examples/handheld/README.md), pelos próprios botões, sem desktop e sem GPU |
| 🎛️ **Stream Deck** | [Uma única página por trás de todas as teclas](../../examples/streamdeck/README.md): o que ela mostra continua de tecla em tecla, e só o que mudou vai pelo USB |
| 🕹️ **Coisinhas minúsculas** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) e papel eletrônico, [dormindo na bateria](../../examples/epaper/README.md) ou [debaixo do dedo](../../examples/papers3/README.md): a página é compilada antes, e o programa inteiro tem de 46 a 240 KB |

Os apps de celular, TVs, leitores de e-book, relógios, carros, headsets, óculos inteligentes, consoles portáteis, o Stream Deck e coisinhas minúsculas só rodaram em emuladores e simuladores até agora, os celulares com botões só em um navegador configurado como um deles, e ninguém testou ainda um gamepad de verdade nem um Steam Deck. Tem um? [Conte para a gente como foi](#tried-by-humans).

- ✍️ **Três jeitos de escrever, misturados à vontade.** HTML e CSS para telas e menus, modo imediato para painéis de depuração e ferramentas, e widgets retidos com uma macro `ui!` verificada na compilação para apps.
- 🔗 **Marcação que chama o seu código.** `{money(gold)}` mostra um valor, `{if ready}…{/if}` escolhe o que aparece, e `on:activated="{buy(item.id)}"` chama o seu handler, em Rust, C, C#, Lua, Python, Godot ou um script ([como](../../docs/binding.md)).
- 📐 **Layout pelos padrões da própria web.** Flexbox, grid, floats, posicionamento e texto em linha, conferidos com os testes que os fabricantes de navegadores compartilham. O Ruin passa em quase três quartos dos 21.317 testes de CSS que não precisam de JavaScript ([o que eles cobrem](#web-standards)).
- ⚡ **Rápido, e rápido em todo quadro.** Só o que uma mudança alcança é reestilizado, reposicionado ou repintado. Transições, keyframes e giros 3D rodam no relógio da GPU sem refazer o layout de nada. Um quadro parado leva menos de um microssegundo.
- 🎮 **Feito para jogos.** A janela do próprio Ruin [lê gamepads](../../docs/guide.md#gamepads-in-the-window), e as páginas mostram [os botões](../../docs/input.md#pictures-of-the-buttons) do que está nas mãos do jogador. Em tela dividida, cada jogador tem seu cursor de texto e seu teclado na tela, e `ruin check --deck` encontra textos pequenos demais para um Steam Deck. Na sua engine, o Ruin pode usar o seu sistema de jobs e o seu renderizador.
- 🛰️ **UI que fica dentro do mundo.** Em [todas as engines acima, menos macroquad](../../docs/world.md), uma página pode ficar pendurada na cena 3D, desenhada direto no quadro dela, sem textura no meio: nítida a qualquer distância, curvada em volta de quem lê, com as camadas descoladas dela e as coisas do jogo na frente. Na Unreal, a alavanca ou o medidor dela pode ser [um de verdade ali](../../examples/unreal/README.md#controls-the-game-draws): [Cold Berth](../../examples/unreal/README.md#cold-berth) é um jogo sem nenhum outro HUD.
- 🏠 **Em casa em todo sistema.** Um único estilo, `ruin:native`, fica com a cara do Windows 11, macOS, GNOME, KDE, iOS ou Android, dependendo de onde estiver, e segue o modo escuro do usuário. Leitores de tela leem a página na janela do Ruin em computadores, e também na web. Ou ignore o sistema e faça algo que não se pareça com mais nada.
- 🔌 **Não precisa de GPU.** O renderizador de CPU do Ruin desenha as mesmas páginas e, como o da GPU, só redesenha o que mudou. Compilado sem o código de GPU, também serve para dispositivos Linux embarcados: quiosques, painéis de controle, placas pequenas.
- 🌍 **Texto de verdade.** Texto bem composto, páginas da direita para a esquerda com a mesma folha de estilo, emojis coloridos, matemática, texto MSDF que continua nítido em qualquer escala, e texto que encolhe ou cresce para caber na caixa em qualquer língua.
- ✨ **A parte boa.** Desfoque de fundo, filtros, transformações e vistas 3D, bordas com imagem, SVG, Lottie, gradientes, efeitos de GPU próprios escritos em Rust e definidos no CSS, painéis encaixáveis, tabelas virtualizadas de 100.000 linhas, e arrastar e soltar.
- 🔍 **Inspetor e depurador de quadros embutidos.** Aperte Ctrl+Shift+W em uma janela do Ruin, ou dentro do seu jogo em qualquer uma das engines acima, para escolher um elemento e ver seus estilos, suas animações e a linha de marcação ou código que o criou. Grave os quadros em torno de uma travada e volte por eles para ver quanto cada um custou, ou capture um e reproduza desenho por desenho. Um pequeno painel de desempenho mostra os últimos 120 quadros e diz qual elemento causou a última reconstrução, e `ruin capture` lê depois um quadro ou uma gravação salva ([como](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Como funciona, contado por um botão

<a href="https://azazel-labs.github.io/Ruin/film/#lang=pt-BR"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Assista ao filme**](https://azazel-labs.github.io/Ruin/film/#lang=pt-BR): vinte e nove minutos sobre como um botão vai da marcação aos pixels, e como um clique volta até a página. Não é um vídeo. O Ruin desenha cada quadro enquanto você assiste, e o filme, o narrador, os sons e o player são [um único arquivo HTML](../../examples/film/player) que não precisa de nenhum outro.

<a id="see-it-in-action"></a>

## Veja em ação

Em cada clipe abaixo é o Ruin que desenha: uma página ou um app em Rust usado como uma pessoa usaria, com ponteiro, teclas e digitação, e gravado quadro a quadro.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>Layout pelas regras do CSS</b>: quebras de flex, grids e texto refeitos em cada largura (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Grids responsivos</b>: media queries, spans e <code>order</code> levam um painel ao vivo de quatro colunas para uma, com as barras animando na GPU o tempo todo (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100.000 linhas</b> em modo imediato, construídas uma tela por vez: ordenar, ajustar colunas, filtrar e escolher (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>Um HUD de jogo que nunca fica parado</b>: barras, tempos de recarga, um radar com 2.400 pontos, inimigos e números de dano, milhares de elementos escritos pelo app a cada quadro pelos caminhos rápidos do Ruin, e um menu de pausa pelas setas ou pelo direcional, sobre um mundo que o próprio jogo desenha em um canvas, em uma passada de shader (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14.400 animações ao mesmo tempo</b>: 4.800 blocos girando, mudando de cor e sumindo no relógio da GPU, sem refazer o layout de nada enquanto tocam (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ ao vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Campos e foco</b>: passar o mouse, apertar, digitar, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ ao vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>Um menu de jogo</b>, com o mouse e com as teclas, como faria o direcional de um gamepad (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ ao vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Arrastar e soltar</b> sem código: <code>draggable</code>, <code>dropzone</code> e <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ ao vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Todos os controles</b>, uma folha de estilo de tokens (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>Da direita para a esquerda</b> com a mesma folha de estilo: as propriedades lógicas (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) seguem <code>direction</code>, e o texto árabe é composto e reordenado (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>CSS moderno, sem código</b>: <code>:has(input:checked)</code> dá estilo a cada carta, ao contador e ao botão conforme o que está marcado, toda cor é <code>oklch()</code> ou feita a partir de uma com <code>color-mix()</code> e cores relativas, e as regras são aninhadas (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container queries</b>: uma carta de unidade, três layouts, cada um escolhido por <code>@container</code> pela largura do painel onde ela está, e não pela da janela, e uma dobra acionada por <code>:has()</code> em uma caixa de seleção que desliza a lista com uma transição de <code>width</code>, com as cartas mudando de layout no meio do caminho (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Transições flex</b>: uma seleção de heróis em silhuetas SVG embutidas com brilhos <code>drop-shadow</code>, em que passar o mouse faz uma transição de <code>flex-grow</code>, e cada painel escala seu nome com unidades <code>cqi</code> e mostra seus atributos por <code>@container</code> conforme alarga, tudo no meio do caminho; escolher um herói é um botão de opção e <code>:has()</code>, sem código (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Transições de layout</b>: cada linha guarda seu lugar em cada ordenação como uma propriedade personalizada e o <code>top</code> segue a escolhida; <code>top</code> tem transição, então o layout da página é refeito a cada quadro e as linhas deslizam para os novos lugares, com um botão de opção e <code>:has()</code> e sem código (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Navegação por gamepad</b>: <code>navkeys="dpad"</code> percorre uma lista de opções com cima e baixo, passando por controles deslizantes, botões de opção e uma lista suspensa, que usam esquerda e direita, e Enter liga ou desliga uma chave; a prévia e a ajuda respondem por <code>:has()</code>, sem código (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Teclados em tela dividida</b>: quatro jogadores vasculham cada um o seu próprio baú com seu gamepad e seu teclado na tela, em QWERTY, AZERTY, uma grade de A a Z e uma grade pensada para o direcional, todos ao mesmo tempo e sem teclado do sistema; cada teclado fica dentro da vista do seu jogador (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Posicionamento por âncora</b>: cada dica e cada menu é colocado junto ao seu espaço com <code>position-area</code> e vira nas bordas com <code>position-try-fallbacks</code>, e uma etiqueta segue a missão que ela marca enquanto o diário rola, escondida por <code>position-visibility</code> quando a missão sai de vista, sem código (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Texto que cabe</b> em qualquer língua: <code>text-fit: shrink</code> deixa cada rótulo pequeno o bastante para o seu botão, <code>text-fit: grow</code> deixa o título do tamanho da sua largura, e o <code>text-fit: shrink box</code>, do próprio Ruin, quebra a dica de novo no tamanho que cabe na caixa (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ ao vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Modo imediato</b>, escrito como no ImGui (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ ao vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Widgets retidos</b> com a macro <code>ui!</code> e vínculo de dados (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ ao vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>Um editor de jogos</b> em modo imediato: árvore, listas suspensas, menus e um inspetor montado <a href="../../docs/properties.md">a partir de uma struct</a> (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ ao vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Keyframes e transições</b> no relógio da GPU, sem refazer o layout de nada (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Propriedades personalizadas registradas</b> (<code>@property</code>) têm transições e animações, então o ângulo de um gradiente ou o progresso de um anel se move com suavidade (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>Transformações 3D</b> em perspectiva, com faces que somem quando viradas para o outro lado (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Perspectiva</b>: cada capa girada em 3D é desenhada direto pela sua projeção, então títulos e arte ficam nítidos em qualquer profundidade; para onde cada uma vira vem da posição dela ao lado da escolhida, com <code>:has()</code> e combinadores de irmãos, e elas deslizam até lá com uma transição de <code>transform</code> (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>Vistas 3D</b>: a caixa de um elemento ganha uma câmera própria, e poucas linhas de Rust desenham nela anéis, arcos, discos e setas a cada quadro, projetados com exatidão em qualquer ângulo; os cliques acertam a forma que está embaixo deles, e os indicativos são simples marcação presa a pontos da cena (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Esferas e cápsulas iluminadas</b>: em uma vista 3D, uma esfera é o seu contorno exato preenchido com um gradiente que a sombreia a partir de uma luz, com brilho e tudo, e uma cápsula é sombreada na largura como uma haste; um pequeno app em Rust ordena os átomos e as ligações da cafeína de trás para a frente e os desenha a cada quadro, e o rótulo sobre o átomo escolhido é marcação presa a ele (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>Uma ilha inteira em um só mapa</b>: uma vista 3D vai da costa às ruas sem carregamento no meio. Um app em Rust cria a ilha e a entrega como modelos que a GPU guarda, grosseiros ao longe e mais finos de perto; os nomes e ícones são marcação presa ao chão, que abrem espaço uns para os outros, e o GPS acha outro caminho depois de uma curva errada. Funciona com mouse, dedos ou gamepad (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Chão que dá para cavar</b>: terreno de voxels em uma vista 3D, com a superfície encontrada por marching cubes, então tem cavernas e saliências e continua liso. Cavar, construir e alisar refazem só a parte que tocam (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Nomes de itens que ficam parados</b>: cada nome é um botão que o app cria quando um item cai, colocado sobre ele em uma vista 3D. Ele pega o lugar livre mais próximo e o mantém enquanto a câmera segue o herói; pegar um item não move nenhum outro nome. O posicionamento é um arquivinho separado que você pode pegar emprestado (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>Uma visual novel, datilografada</b>: cada letra aparece no seu próprio atraso de animação, então uma linha sendo digitada não custa nada além do relógio, e o elenco reage quando a digitação chega à palavra que o faz reagir. A história também é marcação, em inglês, alemão e árabe, com respostas para escolher e dois finais; um pequeno app em Rust a lê (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Linhas ocultas, esmaecidas</b>: em uma vista 3D, esferas e cápsulas preenchidas escondem as linhas atrás delas, e o Ruin divide cada linha, anel e órbita onde ela sai de vista e desenha essa parte mais fraca, então o lado de trás do planeta e as órbitas que passam por ali ainda dão para ler; os nomes das luas são texto posicionado em 3D (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Formas com clip-path</b>: <code>polygon()</code>, <code>circle()</code> e <code>inset()</code> calculados com exatidão para cada pixel no shader, nítidos em qualquer tamanho, sem máscaras; as doze pontas do emblema estão em propriedades personalizadas registradas, então ele se transforma de forma em forma por transição (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Painéis encaixáveis</b>: arraste uma aba até a borda de um painel para dividi-lo, entre as abas dele para empilhá-la ali, ou para o próprio painel dela para que flutue em uma janela que você move e redimensiona; o arranjo é um valor que o app guarda e salva como uma linha de texto (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>O inspetor de widgets</b>: Ctrl+Shift+W em qualquer janela do Ruin, ou na de um jogo, pela API C. Escolha um elemento para ver a caixa dele, onde foi escrito, seus estilos, sua cascata e suas animações, encaixado na borda ou flutuando como uma janela que você move e redimensiona (<a href="../../docs/inspector.md">inspeção</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Ele conhece o seu código.</b> Em uma UI feita em Rust ou C, o inspetor mostra a linha que construiu cada widget. Aponte para o app e ele acompanha; clique em uma linha para abri-la no seu editor, ou filtre por uma para achar tudo o que ela construiu (<a href="../../docs/inspector.md#where-code-built-a-widget">linhas do código</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: uma chamada muda o estilo de todos os controles, de um editor denso a um HUD de jogo sobre a cena (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ ao vivo</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
Animações <b>Lottie</b>, como um elemento (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ ao vivo</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Filtros de fundo</b>: desfoque e saturação que se animam (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Efeitos escritos em Rust</b>, registrados pelo nome e definidos no CSS: <code>effect: lightning</code>, com propriedades personalizadas para cor, quantidade e alcance que as transições suavizam (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ ao vivo</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Modos de mistura</b>: todos os dezesseis <code>mix-blend-mode</code> do CSS, de multiply a luminosity, tanto na GPU quanto na CPU (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ ao vivo</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Escreva do seu jeito

Chegou agora? [Primeiros passos](../../docs/start.md) tem um programa inteiro para copiar para cada um destes jeitos.

**HTML e CSS**, recarregados ao vivo enquanto você edita, com CSS padrão da web onde o Ruin oferece suporte:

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

Para ver, salve como `menu.html` e abra com o comando `ruin`, que o [Rust](https://rustup.rs) 1.93 ou mais novo instala:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

No Linux, instale antes os cabeçalhos da libudev (`apt install libudev-dev`, ou `dnf install systemd-devel`): a janela lê gamepads com ela.

Ou edite uma página [no seu navegador](https://azazel-labs.github.io/Ruin/playground/), sem instalar nada. Em um app Rust, é uma linha:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Modo imediato**, escrito como no Dear ImGui. Um quadro que constrói a mesma UI não muda nada:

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

**Widgets retidos** que seguem os seus dados, com os erros pegos na compilação:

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

## Na sua engine

Para Unreal, Unity, Godot, Bevy, macroquad e Lumina, [cada versão](https://github.com/Azazel-Labs/Ruin/releases/latest) tem um plugin para baixar: descompacte e rode o `setup.bat` ou o `setup.sh` dele com a pasta do seu jogo. Ele instala o Rust se você precisar, compila a partir do código-fonte e coloca o plugin onde a engine procura.

- **Rust:** um só crate, `ruin`, com a janela, o renderizador de GPU e cada jeito de escrever atrás de uma feature. Sem elas, não compila nenhum código de GPU nem de janelas.
- **Seu próprio renderizador:** leia a display list do Ruin ou o delta de cada quadro, e desenhe do seu jeito.
- **C e C++:** vincule uma biblioteca, chame-a uma vez por quadro e desenhe o que ela devolve com um shader, como faria com o Dear ImGui. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) é gerado e verificado na CI.
- **C# e Unity:** bindings P/Invoke de toda a API C, gerados junto com o cabeçalho e testados na CI ([docs](../../docs/csharp.md)), e um componente Unity que mostra uma página ([exemplo](../../examples/unity/README.md)).
- **Lua:** uma página que mostra uma simples tabela Lua, para LuaJIT e LÖVE, sobre toda a API C ([docs](../../docs/lua.md)).
- **Swift:** um elemento da página como um valor com tudo o que é dele, sobre toda a API C ([docs](../../docs/swift.md)), e um [app para Apple Watch](../../examples/apple-watch/README.md).
- **Python:** janelas e imagens cujos valores são listas, dicts e dataclasses comuns, com decoradores para o que a página chama ([docs](../../docs/python.md)).
- **Qualquer outra linguagem:** a API C está descrita em um arquivo JSON, feito para gerar um wrapper a partir dele ([guia](../../docs/other-languages.md)).
- **Um jeito só seu de escrever:** a comparação de cada versão com a anterior é pública em Rust e C, então um jogo pode ter uma linguagem própria. O exemplo é HTML e CSS misturados com Lua ([guia](../../docs/front-ends.md)).
- **Godot 4:** um nó `RuinView` desenhado pelo próprio `RenderingDevice` da Godot, sobre a sua cena 3D, e `RuinPage`, o mesmo em C# ([exemplo](../../examples/godot/README.md)).
- **Bevy 0.20:** um componente `RuinPage`, desenhado no próprio dispositivo de GPU da Bevy, com cliques como eventos da Bevy ([exemplo](../../examples/bevy/README.md)).
- **Unreal Engine 5:** uma `URuinView` escrita em Rust com [Ferreal](https://github.com/Azazel-Labs/Ferreal), desenhada pelo próprio shader do Ruin na GPU da Unreal ([exemplo](../../examples/unreal/README.md)). Um plugin só em C++ usa no lugar uma biblioteca já compilada e não precisa de Rust ([como](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** uma página sobre a janela ou de pé em um mundo, desenhada pelo renderizador Vulkan de uma engine em C++ pela API C, com seus shaders em Slang ([exemplo](../../examples/lumina/README.md)).
- **macroquad 0.4:** uma `RuinPage` que você atualiza e desenha no loop do seu jogo, em computadores, navegadores e celulares ([exemplo](../../examples/macroquad/README.md)).
- **Plugins de áudio:** uma página como o editor de um plugin VST3 ou CLAP, na janela do programa de música, com knobs ligados aos parâmetros do plugin ([exemplo](../../examples/audio-plugin/README.md)).
- **Dispositivos embarcados:** no Linux com X11 ou Wayland, a feature `window-software` abre uma janela desenhada só pela CPU, sem wgpu na compilação. Ela precisa da biblioteca padrão do Rust, então serve para placas que rodam um sistema operacional, não para microcontroladores puros. Um canvas desenhado pelo seu próprio shader ainda precisa de GPU.
- **Linux sem desktop:** um instalador, um quiosque ou um painel de controle, sem X11 nem Wayland. Com a feature `linux-console-kms`, a página vai direto para a tela (KMS), e o próprio Ruin lê o teclado, o mouse e a tela sensível ao toque ([exemplo](../../examples/installer/README.md), [como](../../docs/guide.md#on-linux-without-a-desktop)). Em qualquer outro lugar, desenhe na memória com `ruin::paint::cpu::Renderer` e copie os pixels RGBA8 para a sua tela.
- **Portáteis retrô com Linux:** um lançador de jogos para os da Anbernic e parecidos, desenhado pela CPU direto no framebuffer do kernel e controlado pelos botões do aparelho. Uma máquina virtual com o mesmo processador joga nele toda noite, e ele ainda não rodou em um de verdade ([exemplo](../../examples/handheld/README.md)).
- **Celulares com Linux:** a mesma janela em um celular com Phosh ou Plasma Mobile, com o visual desse celular e o teclado dele. Roda toda noite em celulares virtuais e ainda não rodou em um de verdade ([exemplo](../../examples/linux-phone/README.md), [como](../../docs/guide.md#a-linux-phone-app)).
- **Um terminal:** a mesma página desenhada em texto, bordas e caracteres de bloco, com o mouse, também por SSH, ou em pixels de verdade onde o terminal mostra imagens ([exemplo](../../examples/terminal/README.md), [como](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** uma única página por trás das quinze teclas, com o que fica entre elas escondido, e só o que mudou vai pelo USB. Roda com um virtual que o Linux acredita estar conectado, e ainda não rodou em um de verdade ([exemplo](../../examples/streamdeck/README.md)).
- **Nintendo DS:** um xilofone com uma página em cada tela, tocado com a caneta, com as páginas [compiladas antes](../../examples/small/README.md) em 239 KB. Um emulador toca toda noite, com imagem e som, e ainda não rodou no console de verdade ([exemplo](../../examples/nds/README.md)).
- **Nintendo 3DS:** o Ruin inteiro, desenhado na CPU e colocado nas duas telas pelo chip gráfico do console, a de cima com profundidade. Um emulador joga toda noite, e ainda não rodou no console de verdade ([exemplo](../../examples/3ds/README.md)).
- **PS Vita:** o Ruin inteiro, desenhado na CPU, com as imagens que deslizam e crescem por conta do chip gráfico do console. Um emulador joga toda noite, e ainda não rodou no console de verdade ([exemplo](../../examples/vita/README.md)).
- **Sony PSP:** o Ruin inteiro em um console de 2004. Um emulador joga toda noite, e ainda não rodou no console de verdade ([exemplo](../../examples/psp/README.md)).
- **Óculos inteligentes:** a página como luz sobre o que você vê, no Meta Ray-Ban Display (70 KB para baixar) e nos Even Realities G2, que mostram imagens que o Ruin desenha no celular. Roda no Chrome no tamanho dos óculos e no simulador da Even, e ainda não rodou em óculos de verdade ([exemplo](../../examples/glasses/README.md)).
- **Playdate:** um console pequeno demais para o Ruin inteiro, então [a página é compilada antes](../../examples/small/README.md), e o layout flexbox do Ruin e um pequeno pintor a mostram em 66 KB. Roda no simulador da Panic, e ainda não rodou em um Playdate ([exemplo](../../examples/playdate/README.md)).
- **Game Boy Advance:** do mesmo jeito, em 91 KB, a 60 quadros por segundo. Um emulador joga toda noite, e ainda não rodou no console de verdade ([exemplo](../../examples/gba/README.md)).
- **Analogue Pocket:** do mesmo jeito, em 320 por 240 com cores de 16 bits, no openfpgaOS. Um emulador joga toda noite, e ainda não rodou em um Pocket de verdade ([exemplo](../../examples/pocket/README.md)).
- **ESP32-C3:** uma tela sensível ao toque em um chip com 400 KB de memória e sem sistema operacional, feito do mesmo jeito em uns 125 KB. Roda toda noite no emulador da Espressif, e ainda não rodou em um ESP32-C3 de verdade ([exemplo](../../examples/esp32/README.md)).
- **ESP32:** o mesmo termostato em uma placa de verdade, a ESP32-2432S028R ou "tela amarela barata", desde 29 de dezembro de 2026. Toda a tela sensível ao toque, de 320 por 240, pode ser redesenhada 61 vezes por segundo, em cores de 16 bits ([em que rodou e o que foi medido](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** do mesmo jeito, em menos de 64 KB, dos quais 29 são do Ruin, em uma tela de encaixar com quatro botões. Um emulador do chip roda o programa a cada mudança, e ele ainda não rodou em um Pico de verdade ([exemplo](../../examples/pico/README.md)).
- **Flipper Zero:** um jogo de dados em 128 por 64 pixels que ficam acesos ou apagados, feito do mesmo jeito em 72 KB. Um emulador joga toda noite, e ainda não rodou em um de verdade ([exemplo](../../examples/flipper/README.md)).
- **TI-89:** uma tabela periódica em uma calculadora gráfica de 1998, feita do mesmo jeito para o 68000 e os 256 KB de memória dela. Um emulador a usa toda noite, e ainda não rodou em uma de verdade ([exemplo](../../examples/calculator/README.md)).
- **NumWorks:** que nota você precisa tirar na prova final, em uma calculadora gráfica com tela colorida, feito do mesmo jeito em 66 KB. O próprio simulador da NumWorks roda toda noite, e ainda não rodou em uma de verdade ([exemplo](../../examples/numworks/README.md)).
- **Papel eletrônico:** um painel da casa em uma tela de 7,5 polegadas, feito do mesmo jeito para um ESP32-C3 a bateria que dorme entre as atualizações. O Ruin desenha com as poucas tintas da tela e só atualiza o que mudou. Roda em um simulador, e ainda não rodou em uma tela de verdade ([exemplo](../../examples/epaper/README.md), [como](../../docs/guide.md#electronic-paper)).
- **Leitores de e-book:** um app de leitura para o reMarkable e os Kobo mais novos, com páginas que viram em uma única atualização sem piscar, e botões que respondem primeiro em preto e branco. Roda em um reMarkable 2 emulado com o sistema do fabricante, e ainda não rodou em um de verdade. Para o Kobo ele só foi compilado, porque não existe emulador ([exemplo](../../examples/ereader/README.md)).
- **Papel eletrônico que se mexe:** uma lista de compras para o M5Stack PaperS3 que rola debaixo do dedo e continua deslizando. O programa controla o painel diretamente, e cada ponto de tinta dá meia-volta onde estiver, sem esperar por uma atualização. Roda em um painel simulado, e ainda não rodou em um de verdade ([exemplo](../../examples/papers3/README.md)).
- **Pebble Time 2:** do mesmo jeito, um app de relógio com toque em 57 KB. Roda no emulador do Pebble, e ainda não rodou em um relógio ([exemplo](../../examples/pebble/README.md)).
- **Apple Watch:** uma página em um app SwiftUI, desenhada pela CPU, já que o Apple Watch não dá Metal aos apps, e rolada pela coroa. Rodou no simulador da Apple, mas ainda não em um relógio ([exemplo](../../examples/apple-watch/README.md)).
- **Android TV e Google TV:** um app que mostra o que tem para ver e reproduz, com controle remoto. Roda toda noite no emulador de TV do Google, e ainda não rodou em uma TV de verdade ([exemplo](../../examples/tv/README.md), [como](../../docs/guide.md#a-tv)).
- **Apple TV:** o mesmo app, com os botões do controle remoto e com deslizes, deslizes rápidos e círculos na superfície de toque dele. Toda noite os botões são apertados no simulador da Apple, onde a CPU desenha o app. Ainda falta testar o desenho com a GPU de uma Apple TV e os deslizes em um controle de verdade ([exemplo](../../examples/tv/README.md#on-an-apple-tv)).
- **Plataformas:** a CI testa o Ruin no Windows (x86-64 e ARM), macOS (chips da Apple e Intel), Linux (x86-64, ARM de 64 e de 32 bits, glibc e musl) e na web. Toda noite, ela também roda apps nos simuladores de iPhone e de Apple TV e nos emuladores de relógio, de carro e de TV do Android. Para Linux RISC-V e FreeBSD, ela verifica só que o Ruin compila. O Ruin pode desenhar um app inteiro no [Android](../../examples/android/README.md) e no [iPhone](../../examples/ios/README.md), com a cara do próprio celular, em [um relógio Wear OS](../../examples/wear/README.md) e na [tela de um carro](../../examples/car/README.md). O app de iPhone também abre no iPad e em uma janela no [Apple Vision Pro](../../docs/guide.md#an-ios-app). Lá, ele rodou no simulador da Apple, mas ainda não em um Vision Pro de verdade.
- **HarmonyOS:** um app do tipo próprio do sistema, sem nada de Android: a página responde ao toque e usa o teclado do celular, a fonte, os emojis e o modo escuro dele. Roda em um emulador do OpenHarmony, o sistema de código aberto por baixo do HarmonyOS, e ainda não rodou em um celular da Huawei ([exemplo](../../examples/harmony/README.md)).
- **A web:** o mesmo renderizador como WebAssembly, em WebGPU ou WebGL 2, ou na CPU sem eles ([playground](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** o caixa de uma barraca de feira em celulares baratos com botões, cujos apps rodam em um navegador em um servidor que manda para o celular o que desenhar. O Ruin tem a página e as teclas em WebAssembly, e quem mostra são o texto e as caixas do próprio navegador, em 240 por 320 e 128 por 160. Roda no Chrome configurado como o celular, e ainda não rodou no Cloud Phone ([exemplo](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md) mostra passo a passo como colocar o Ruin na sua própria engine, e [`docs/input.md`](../../docs/input.md), como ligar a entrada dela.

Em cinco engines. O Ruin desenha a página, e o jogo faz o resto:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, sobre o modelo Third Person</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, sobre o Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, sobre a demo Third Person Shooter</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, sobre o Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, com a página de pé no mundo, atrás do planetário mecânico que ela acompanha</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
<b>Lumina</b> de novo, com o HUD e o menu de pausa de um jogo pequeno</td></tr>
</table>

As quatro primeiras demos são dos seus próprios criadores: o README de cada exemplo diz de quem, sob qual licença e como colocar a página por cima.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Controles esqueumórficos, feitos com as malhas do seu jogo

Os controles de uma página não precisam estar na página. Em [Cold Berth](../../examples/unreal/README.md#cold-berth), um exemplo na Unreal, a loja é um holograma, e dois dos seus controles são coisas no balcão: uma alavanca que diminui a luz dela e um botão grande que compra.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

A alavanca e o botão são malhas da própria Unreal, com as luzes e sombras dela. Eles também são um simples controle deslizante e um simples botão no HTML da loja:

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

- **O Ruin tem o controle.** `appearance: host(...)` diz a ele para não pintar nada ali. Ele ainda guarda o valor do controle deslizante, cuida do mouse por cima, do aperto, do foco, do mouse e do gamepad, e chama o jogo quando o botão é apertado.
- **A Unreal tem o objeto.** A alavanca balança quando o valor do controle deslizante muda, e o mouse pode agarrar a própria malha.
- **O CSS tem a sensação.** A velocidade com que o botão afunda, e como ele brilha quando está em foco, apertado ou caro demais, são propriedades personalizadas com transições, que a Unreal lê enquanto mudam.

As luzes nas costas do piloto funcionam do mesmo jeito: são malhas no traje, iluminadas por uma página que mostra a vida. [Fazer as suas](../../examples/unreal/README.md#controls-the-game-draws) leva um componente e poucas linhas de C++, e [qualquer engine](../../docs/engines.md#controls-the-engine-draws) pode fazer o mesmo pela API do Ruin.

<a id="on-devices-large-and-small"></a>

## Em aparelhos grandes e pequenos

Os pequenos, os celulares, os relógios, um carro, uma TV, um leitor de e-book, um headset e óculos, cada um gravado no seu emulador ou simulador, ou no Chrome no tamanho deles, no caso dos óculos da Meta e do Cloud Phone:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Portátil retrô com Linux</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Papel eletrônico</b></td>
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
<b>Celulares com Linux</b></td>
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
<b>Android TV e Google TV</b>, e o mesmo app roda na Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, onde o exemplo do iPhone abre do jeito que está</td>
</tr>
</table>

E em um terminal, primeiro em caracteres, depois nos pixels que alguns terminais conseguem mostrar. O programa pode estar em outra máquina, por SSH:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

E no Linux sem nenhum desktop, onde a página fica com a tela inteira, o teclado e o mouse:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Para começar um app seu:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitposts

Ninguém precisava de nada disso. Mesmo assim, cada um começa como uma página em HTML e CSS, e nada aqui é montagem.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>Um chefão que você vence nas configurações dele</b>: você é um ponteiro de mouse, e o gigante é uma janela de preferências com braços. Escale, desmarque <code>Armor</code> e coloque <code>Target</code> em <code>Itself</code>. Ele se defende sacudindo para desfazer, mas depois de três dos próprios socos você pode arrastar o <code>Size</code> dele para baixo até ficar mais ou menos do seu tamanho. Todos os controles dele funcionam, na Unreal Engine 5, e quem joga é um bot. Foi um projeto paralelo divertido, e não tem download.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>Um menu de salvar em que você poderia dar uma topada</b>: o toca-fitas, as fitas e a rotuladora são páginas web, e a Unreal faz de cada tecla, letra e carretel uma coisa sólida e iluminada. A espessura de uma tecla e o quanto ela afunda são propriedades personalizadas, <code>--depth</code> e <code>--lift</code>, e apertar é simplesmente <code>:active</code>. Digite outro CSS no cartão, e as teclas mudam enquanto você digita. Sim, você tem que rebobinar (<a href="../../examples/unreal/README.md#magpie">o exemplo</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40.000 vaga-lumes, um menu</b>: a página tem botões, controles deslizantes e estilos de hover como qualquer outra, e nunca é desenhada, nem como imagem. A Unreal pergunta ao Ruin onde estão as letras e linhas dela, e cada vaga-lume voa para o seu lugar em uma delas (<a href="../../examples/unreal/README.md#fireflies">o exemplo</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ ao vivo</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox em uma TI-89</b>, uma calculadora gráfica de 1998. Uma tecla leva 1,2 segundo. A aula de química leva mais.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Uma página atrás de quinze teclas</b>: tem gente que vê um Stream Deck. A gente viu um monitor muito pequeno atrás das grades.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS em 3D, sem óculos</b>: com o controle deslizante de um Nintendo 3DS para cima, o que você escolheu fica na frente do porto.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Rolagem suave em papel eletrônico</b>, que preferia ficar parado. O programa empurra sozinho cada ponto de tinta.</td></tr>
</table>

Os últimos quatro só rodaram em emuladores e simuladores até agora, e em um Stream Deck virtual que o Linux acredita ser real. Tem algum deles? [Conte para a gente como foi](#tried-by-humans). E se você já arruinou algo pior, [mostre no Discord](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## UI para todo mundo

Um menu que alguém não consegue ler, alcançar ou ouvir é uma porta trancada. Veja o que a abre hoje, cada coisa com testes por trás, e o que ainda não.

- 🔊 **Leitores de tela.** Toda página diz o que tem nela: nomes, papéis, valores, tabelas e o que acabou de mudar. Os testes procuram tudo isso na própria árvore de acessibilidade do Chrome, e conferem o que é dito à Unity, à Unreal e ao Bevy. O Orca, um leitor de tela de verdade, já leu páginas em voz alta na janela do Ruin no Linux e no Chrome.
- ⌨️ **Não precisa de mouse.** Tab, as setas ou um gamepad vão de controle em controle, e quem divide a tela tem cada um o seu próprio foco.
- 🌍 **As línguas dos seus jogadores.** `{t('menu.start')}` em uma página pede as palavras ao seu código, e a página muda de língua enquanto roda. A mesma página vai da direita para a esquerda, as linhas podem ficar na vertical, e o texto pode encolher para caber uma tradução mais longa. [Como](../../docs/localization.md)
- 🎚️ **As configurações do jogador.** Quem pediu ao sistema menos movimento ou mais contraste é ouvido, como em um navegador: `@media (prefers-reduced-motion: reduce)` funciona na janela do Ruin e na web. A janela também sabe em que tamanho a pessoa quer o texto.
- 🔎 **Uma conferida antes de lançar.** `ruin check --access` encontra controles sem nome, texto apagado demais e botões pequenos demais.

**Ainda não tem:** leitores de tela no macroquad, no Lumina, em plugins de áudio e em consoles, plurais e datas nas traduções, quebras de linha entre as palavras do tailandês, lao, khmer e birmanês, e os temas de contraste do Windows.

**Ainda não testado:** o Orca é o único leitor de tela que a gente ouviu. O do Godot também recebe o que tem em uma página, mas nenhum teste lê uma lá. Se você usa NVDA, Narrador, VoiceOver, TalkBack, um acionador ou uma linha braille, [conte como foi](#tried-by-humans). Preferimos ouvir que está ruim a supor que está bom.

<a id="tried-by-humans"></a>

## Testado por humanos

Os testes podem dizer que o Ruin funciona em algum lugar, mas não se ele é bom ali. Então as pessoas dão nota. Usou em um destes lugares? Clique nas palavras azuis embaixo dele e diga como foi. As estrelas de um lugar abrem as avaliações dele:

<table>
<tr>
<td rowspan="2"><b>🖥️ Computadores</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux sem desktop<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Celulares e tablets</b></td>
<td nowrap>App Android<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>App de iPhone ou iPad<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Celular com Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>App HarmonyOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 A web</b></td>
<td nowrap>Navegador em um computador<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Navegador em um celular ou tablet<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Engines de jogos</b></td>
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
<td nowrap>Sua própria engine<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Outras linguagens</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua ou LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# sem engine<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 Dentro de outros programas</b></td>
<td nowrap>Plugin de áudio<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Overlay no OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 TVs</b></td>
<td nowrap>Android TV ou Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 Leitores de e-book</b></td>
<td nowrap>reMarkable ou Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Relógios e carros</b></td>
<td nowrap>Relógio com Wear OS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Carro com Android Automotive<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Headsets</b></td>
<td nowrap>Navegador de um headset de VR<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Óculos inteligentes</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Consoles portáteis</b></td>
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
<td nowrap>Portátil retrô com Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Coisinhas minúsculas</b></td>
<td nowrap>Dispositivo Linux embarcado<br>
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
<td nowrap>Papel eletrônico<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (ainda não em um de verdade) quer dizer que ali o Ruin só rodou, se tanto, em um emulador, um simulador ou uma máquina virtual. A primeira pessoa a dar nota ali muda isso.

Cada conta vale uma vez por lugar, com a nota mais recente, por seis meses. Leia [o que as pessoas disseram](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), de bom e de ruim, ou [a mesma tabela em palavras](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## Rápido e medido

Quanto tempo leva para terminar de desenhar um quadro? No **modo CPU**, a CI roda todas as cenas em uma mesma máquina Linux a cada versão. O Ruin e o ThorVG desenham direto na CPU. O Dear ImGui, o egui e o RmlUi usam drivers gráficos por software nessa CPU. O ThorVG desenha um layout posicionado à mão. A CPU do runner pode mudar de uma versão para outra.

Cada célula mostra a mediana mais recente em microssegundos e quanto tempo levou em comparação com o tempo mais rápido daquela linha. **1× é o mais rápido. 2× leva o dobro do tempo.** Os multiplicadores vão do verde ao amarelo conforme a diferença cresce. A linha abaixo acompanha aquela biblioteca ao longo das versões. Para baixo é mais rápido. Um traço significa que não há resultado.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Escolha **Version** no [histórico de desempenho](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) para consultar uma versão, ou **Hardware** para comparar versões em uma mesma configuração. Veja também [como cada cena é medida](../../bench/README.md#completed-rendering-and-the-software-fallback) e o [tempo de CPU para preparar um quadro](../../bench/README.md#frame-preparation).

**O modo GPU chega em breve.** Ainda não montamos o [PC Linux de profiling](../../bench/README.md#gpu-mode). Vamos medir o tempo para atualizar e desenhar um quadro fora da tela separadamente de quanto você espera até ver uma mudança [na tela](../../bench/README.md#comparing-pages-on-screen).

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Padrões da web

Os fabricantes de navegadores compartilham um conjunto de testes para os padrões da web, o [web-platform-tests](https://github.com/web-platform-tests/wpt). O Ruin roda os testes de CSS dele que não precisam de JavaScript: cada um é uma página que tem de sair igual, pixel por pixel, a uma segunda página escrita com CSS mais simples. Em 30 de dezembro de 2026, o Ruin passou em **15.735 de 21.317**, ou 74%. São 815 de 933 em flexbox, 394 de 487 em fundos e 1.350 de 1.678 em grid. Os testes cobrem todo o CSS, e portanto também o que falta no Ruin, como quebras de página.

Os [resultados de cada parte do CSS](https://azazel-labs.github.io/Ruin/conform/#standards) vêm de uma nova execução a cada mudança na `main`, e uma verificação noturna falha quando um teste que passava deixa de passar.

O [relatório de compatibilidade](https://azazel-labs.github.io/Ruin/conform/#compatibility) lista cada propriedade, seletor, regra @ e função de CSS que o W3C define, se o Ruin oferece suporte e se todos os grandes navegadores têm.

<a id="learn-more"></a>

## Saiba mais

- [Primeiros passos](../../docs/start.md): de uma pasta vazia a uma janela com uma UI que funciona, e qual jeito de escrevê-la escolher.
- [Docs da API](https://docs.rs/ruin): cada tipo e método do Rust, com exemplos.
- [Toda a documentação](../../docs/README.md), por assunto.
- [Usando o Ruin](../../docs/guide.md): a API Rust, modo imediato, widgets, vínculo de dados, efeitos, integração a partir de C e as ferramentas de desenvolvimento.
- [Projeto](../../docs/design.md): o plano, o subconjunto de CSS e o que hoje é diferente de um navegador.
- [Engines](../../docs/engines.md), [páginas em um mundo 3D](../../docs/world.md), [entrada](../../docs/input.md), [threads e jobs](../../docs/jobs.md), [o inspetor](../../docs/inspector.md) e [localização](../../docs/localization.md).
- [Registro de mudanças](../../CHANGELOG.md).
- [Contribuindo](../../CONTRIBUTING.md), e [relatar um problema de segurança](../../SECURITY.md) em particular.
- Perguntas, ideias ou algo que você fez com ele: [venha dar um oi no Discord](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Licença

[MIT-0](../../LICENSE): use para o que quiser, sem precisar dar crédito. Se mesmo assim quiser citar o Ruin nos créditos do seu jogo, o [kit de imprensa](https://azazel-labs.github.io/Ruin/press/) tem o logo e frases para colar.

A fonte Inter embutida está sob a SIL Open Font License ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), assim como a STIX Two Math, usada nas fórmulas ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). As páginas de teste de layout são do Taffy, sob a licença MIT dele ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), e a fonte Ahem delas está em domínio público ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). O [Notices.md](../../Notices.md) lista o resto.
