<!-- From README.md 503c83b0bde18bd3056d2f8469c286f1ddd030af, 2027-01-02. Correct the words here freely; scripts/readme_languages.py keeps them when README.md changes. -->

<!-- languages -->
<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.zh-Hans.md">简体中文</a> ·
  <b>繁體中文</b> ·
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
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> 本頁由機器翻譯自 2027-01-02 的[英文 README](../../README.md)。如有出入，以英文版為準。發現錯誤？[請告訴我們](https://github.com/Azazel-Labs/Ruin/issues)，或直接修改本頁。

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

<h3 align="center">給遊戲、應用程式和小玩意用的 UI。GPU、CPU、tinyU。只重畫有變動的地方。可以像寫網頁那樣寫，像 imgui 那樣寫，或者像 Slate（差不多）那樣寫。不必跑在遊戲執行緒或主執行緒上，用 GPU 繪製，要是只有 CPU，那就用 CPU。快得不得了。</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>在瀏覽器裡試試</b></a> ·
  <a href="#how-it-works-by-a-button">運作原理，拍成了電影</a> ·
  <a href="#see-it-in-action">看它動起來</a> ·
  <a href="#write-it-your-way">用你喜歡的方式寫</a> ·
  <a href="#put-it-in-your-engine">放進你的引擎</a> ·
  <a href="#ui-for-everybody">人人可用的介面</a> ·
  <a href="#tried-by-humans">真人試過</a> ·
  <a href="#fast-and-measured">速度</a> ·
  <a href="#web-standards">Web 標準</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">媒體資料包</a>
</p>

**Ruin** 是給遊戲和應用程式用的 UI 系統。你可以用 HTML 和 CSS 寫，用即時模式的 Rust 寫，用保留式元件寫，也可以在同一個頁面裡三種都用。Ruin 依照 CSS 的規則排版頁面，用 GPU 繪製，之後只做變動所需要的那點工作：滑鼠停在按鈕上，只重畫那一個按鈕；計數器變了，只重排那一行文字；什麼都沒變的一幀，只要零點幾微秒。

它也會明確告訴你它做不到什麼。每個被忽略的屬性、每個讀不懂的值，都會變成一則診斷，附上行號、欄號和修正方法。所以你（或[你的程式代理](../../llms.txt)）不用猜，就能知道什麼能用。

<a id="who-and-why"></a>

## 是誰，又為什麼???

大家好，我是 [Nick](https://www.nickdarnell.com/)，我是人類，我想 *Ruin*（毀掉）你的 UI。我在遊戲業寫了 20 年左右的軟體（手寫的），其中大部分時間都在寫多到數不清的 UI。我在 Epic Games 待了至少十年，那段時間有很大一部分花在開發 Slate 和創造 UMG 上。如果你做過像遊戲這麼複雜的專案，就會知道你最後至少會有兩套甚至更多的 UI 系統。Unreal 有 Slate + SlateIM + UMG、Canvas UI、Motion Graphics，還有 WebView，那是好多套不同的 UI 系統。大多數遊戲最後都是用某個東西做遊戲 UI，再加上 dear imgui 做除錯或編輯器 UI。應用程式也差不多，只是有點不一樣：到處都能跑，用起來像原生的。

我為這個專案做過好幾個原型，其中一些小零件留了下來，像是 [Glyphux](https://github.com/Azazel-Labs/Glyphux)，但最後我決定用 HTML/CSS 當作樣式的基礎。它可以擴充，而且老實說，為了想出怎麼用視覺把整個網路上的資訊表達出來，人類在它身上投入的心力和討論，幾乎沒有別的東西比得上。換成別的，都只會是一個更糟、更固執己見的版本。

可是，如果我「只」把它做成 webview 或 libRocket 那樣的東西，那我們不過是又多了一個 UI 引擎，而你遲早還得在它旁邊再放一套 UI 系統來做別的事。

於是就有了現在這個：我要試著打造你的遊戲或應用程式需要的最後一套 UI 系統。要除錯 UI？包在我身上。3D 小地圖？包在我身上。華麗的 UI 樣式？包在我身上。要能到處移植？包在我身上。要快？包在我身上。要支援全世界的語言？包在我身上。想要強大的內建除錯工具、元件反射器、樣式除錯器、能逐幀追查的時間軸錄製器？包在我身上。嵌入式裝置的 UI？電子書閱讀器？VR？車用 UI？包在我身上。

來吧，跟我一起，讓我們永遠 *Ruin* UI。

等等，還有一件事。別在 UI 裡修了，*Ruin* it.

**最新變化**，用圖片來看。這裡是最近三次，另有[全部發布說明](https://azazel-labs.github.io/Ruin/notes/)。

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## 為什麼選 Ruin

HUD、除錯面板、編輯器和應用程式共用一套 UI 系統，你在哪裡推出，它就在哪裡：

| | 能在哪裡執行 |
|---|---|
| 🖥️ **電腦** | Windows、macOS 和 Linux，還有[完全沒有桌面的 Linux](../../examples/installer/README.md)，適合自助機台和安裝程式 |
| 📱 **手機和平板** | [Android](../../docs/guide.md#an-android-app) 和 [iOS](../../docs/guide.md#an-ios-app)，用系統自己的鍵盤、剪貼簿、字型和文字大小；[HarmonyOS](../../examples/harmony/README.md)，目前只差剪貼簿；還有[本身就執行 Linux 的手機](../../examples/linux-phone/README.md)，用 Phosh 或 Plasma Mobile |
| 🌐 **網頁** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/)，用 WebGPU 或 WebGL 2，兩者都沒有時用 CPU；還有從 Cloud Phone 伺服器取得應用程式的[按鍵手機](../../examples/cloud-phone/README.md) |
| 🎮 **遊戲引擎** | [Unreal](../../examples/unreal/README.md)、[Unity](../../examples/unity/README.md)、[Godot](../../examples/godot/README.md)、[Bevy](../../examples/bevy/README.md)、[Lumina](../../examples/lumina/README.md)、[macroquad](../../examples/macroquad/README.md)，或是[你自己的引擎](../../docs/engines.md)，從 Rust 或 C 都行 |
| 📺 **電視** | [Android TV、Google TV](../../examples/tv/README.md) 和 [Apple TV](../../examples/tv/README.md#on-an-apple-tv)，坐在沙發上用遙控器操作 |
| 📖 **電子書閱讀器** | [reMarkable 和 Kobo](../../examples/ereader/README.md)，觸控操作，用墨水的 16 階灰度顯示 |
| ⌚ **手錶和汽車** | [Wear OS](../../examples/wear/README.md)、[Apple Watch](../../examples/apple-watch/README.md) 和 [Android Automotive](../../examples/car/README.md)，用觸控、錶冠或車上的旋鈕操作 |
| 🥽 **頭戴裝置** | [瀏覽器裡的 VR](../../docs/guide.md#in-a-headset)，用控制器、雙手或轉頭操作；[Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro)，iPad 應用程式放在視窗裡，用眼睛和捏合手勢操作 |
| 👓 **智慧眼鏡** | [Meta Ray-Ban Display 和 Even Realities G2](../../examples/glasses/README.md)，用背後空無一物的纖細光線顯示，靠滑動加捏合或輕點操作 |
| 🎹 **音訊外掛** | [VST3 和 CLAP](../../examples/audio-plugin/README.md)，就在音樂軟體自己的視窗裡，旋鈕和外掛參數連在一起 |
| 📟 **終端機** | [用文字](../../examples/terminal/README.md)，或者在能顯示圖片的終端機裡用真正的像素，透過 SSH 也行 |
| 👾 **掌機** | [Nintendo DS](../../examples/nds/README.md)，兩個螢幕各顯示一個頁面，用觸控筆操作；[Nintendo 3DS](../../examples/3ds/README.md)，上螢幕有真正的立體縱深；[PS Vita](../../examples/vita/README.md)，觸控和按鍵都行；[PSP](../../examples/psp/README.md)；還有 [Anbernic 等執行 Linux 的掌機](../../examples/handheld/README.md)。都能用機身按鍵操作，不需要桌面，也不需要 GPU |
| 🎛️ **Stream Deck** | [所有按鍵背後是同一個頁面](../../examples/streamdeck/README.md)，畫面從一個鍵延續到下一個鍵，只有變化的地方才透過 USB 傳送 |
| 🕹️ **小不點** | [Playdate](../../examples/playdate/README.md)、[Game Boy Advance](../../examples/gba/README.md)、[Analogue Pocket](../../examples/pocket/README.md)、[ESP32](../../examples/esp32/README.md)、[Raspberry Pi Pico](../../examples/pico/README.md)、[Flipper Zero](../../examples/flipper/README.md)、[Pebble](../../examples/pebble/README.md)、[TI-89](../../examples/calculator/README.md)、[NumWorks](../../examples/numworks/README.md) 和電子紙，可以[靠電池休眠](../../examples/epaper/README.md)，也可以[跟著手指動](../../examples/papers3/README.md)。頁面事先編譯好，整個程式只有 46 到 240 KB |

手機應用程式、電視、電子書閱讀器、手錶、汽車、頭戴裝置、智慧眼鏡、掌機、Stream Deck 和小不點們，目前都只在模擬器裡跑過，按鍵手機只在設定成那種手機的瀏覽器裡跑過，也還沒有人試過真正的遊戲手把或 Steam Deck。你有嗎？[告訴我們效果怎麼樣](#tried-by-humans)。

- ✍️ **三種寫法，隨意混用。** 畫面和選單用 HTML 和 CSS，除錯面板和工具用即時模式，應用程式用保留式元件，搭配編譯時檢查的 `ui!` 巨集。
- 🔗 **能呼叫你程式碼的標記。** `{{money(gold)}}` 顯示一個值，`{{if ready}}…{{/if}}` 決定顯示什麼，`on:activated="{{buy(item.id)}}"` 呼叫你的處理函式，在 Rust、C、C#、Lua、Python、Godot 或腳本裡都行（[怎麼做](../../docs/binding.md)）。
- 📐 **照 Web 自己的標準排版。** 彈性盒、格線、浮動、定位和行內文字，都用瀏覽器廠商共用的測試來檢查。在 21,317 個不需要 JavaScript 的 CSS 測試裡，Ruin 通過了超過四分之三（[測些什麼](#web-standards)）。
- ⚡ **快，每一幀都快。** 只有變動波及的地方才會重新計算樣式、排版和繪製。轉場、關鍵影格和 3D 翻轉跟著 GPU 的時鐘走，完全不用重新排版。什麼都沒變的一幀用不到 1 微秒。
- 🎮 **為遊戲而生。** Ruin 自己的視窗[能讀取遊戲手把](../../docs/guide.md#gamepads-in-the-window)，頁面會顯示玩家手上那支手把的[按鍵](../../docs/input.md#pictures-of-the-buttons)。分割畫面時，每位玩家都有自己的文字游標和螢幕鍵盤；`ruin check --deck` 能找出在 Steam Deck 上太小的文字。在你的引擎裡，它可以用你的工作系統和你的算繪器。
- 🛰️ **立在遊戲世界裡的 UI。** 在[上面除了 macroquad 以外的所有引擎](../../docs/world.md)裡，頁面都可以掛在 3D 場景中：直接畫進場景的那一幀，中間沒有紋理，所以從多遠看都清晰。它可以環繞著讀它的人彎曲，圖層可以懸浮，遊戲裡的東西可以擋在它前面。在 Unreal 裡，拉桿或儀表可以是[那個世界裡真正的物體](../../examples/unreal/README.md#controls-the-game-draws)。[Cold Berth](../../examples/unreal/README.md#cold-berth) 就是一款沒有其他 HUD 的遊戲。
- 🏠 **在哪裡都像自家人。** 一套樣式 `ruin:native`，會依執行環境呈現 Windows 11、macOS、GNOME、KDE、iOS 或 Android 的樣子，並跟隨使用者的深色模式。在電腦上和網頁上，螢幕閱讀器都能讀出 Ruin 視窗裡的頁面。當然，你也可以不管系統，做成世上獨一無二的樣子。
- 🔌 **不需要 GPU。** Ruin 的 CPU 算繪器畫出同樣的頁面，而且和 GPU 算繪器一樣，只重畫有變動的地方。拿掉 GPU 程式碼來建置，它就適合嵌入式 Linux 裝置：自助機台、控制面板、小型開發板。
- 🌍 **真正的文字。** 文字正確成形，同一份樣式表就能做由右至左的頁面，還有彩色表情符號、數學式、任何縮放都清晰的 MSDF 文字，以及在任何語言裡都會縮小或放大來貼合方框的文字。
- ✨ **好東西都有。** 背景模糊、濾鏡、3D 變形和 3D 檢視、圖片邊框、SVG、Lottie、漸層、用 Rust 撰寫並在 CSS 裡設定的自訂 GPU 特效、停駐面板、100,000 列的虛擬化表格、拖放。
- 🔍 **內建檢查器和影格除錯器。** 在 Ruin 的視窗裡，或在上面任何一個引擎的遊戲裡，按 Ctrl+Shift+W，選取一個元素，就能看到它的樣式、動畫，以及建立它的那一行標記或程式碼。你可以錄下卡頓前後的那些影格，一格一格往回走，看每一格花了多少；也可以擷取一格，逐次繪製地重播。一個小小的效能浮層會顯示最近 120 幀，以及是哪個元素引起了最後一次重建；`ruin capture` 可以事後讀取存下來的影格或錄影（[怎麼做](../../docs/inspector.md)）。

<a id="how-it-works-by-a-button"></a>

## 運作原理，由一個按鈕來講

<a href="https://azazel-labs.github.io/Ruin/film/#lang=zh-Hant"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ 播放電影**](https://azazel-labs.github.io/Ruin/film/#lang=zh-Hant)： 29 分鐘，講一個按鈕怎樣從標記變成像素，一次點擊又怎樣回到頁面。它不是影片：你看的時候，每一格都是 Ruin 現畫的。電影、旁白、聲音和播放器，全在[一個 HTML 檔案](../../examples/film/player)裡，不需要其他任何東西。

<a id="see-it-in-action"></a>

## 看它動起來

下面的每段動畫都是 Ruin 自己畫的：像使用者一樣，用指標、按鍵和打字來操作一個頁面或 Rust 應用程式，再一格一格錄下來。

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>照 CSS 的規則排版</b>：彈性換行、格線和文字，每個寬度都重新排一次（<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>響應式格線</b>：媒體查詢、跨欄和 <code>order</code> 把一個即時儀表板從四欄變成一欄，期間長條一直在 GPU 上動（<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
即時模式下的 <b>100,000 列</b>，一次只建立一個畫面：排序、調整欄寬、篩選、選取（<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>一刻不停的遊戲 HUD</b>：血條、冷卻時間、有 2,400 個光點的雷達、敵人和傷害數字。應用程式每一幀都透過 Ruin 的快速通道寫入幾千個元素；暫停選單可以用方向鍵或十字鍵操作；下面的世界由遊戲自己用一次著色器繪製畫進 canvas（<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>、<a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14,400 個動畫同時進行</b>：4,800 塊方塊跟著 GPU 的時鐘旋轉、變色、淡出，播放時沒有任何東西需要重新排版（<a href="../../examples/stress.html"><code>stress.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ 線上體驗</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>輸入欄位和焦點</b>：停留、按下、打字、Tab（<a href="../../examples/input.html"><code>input.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ 線上體驗</a>）。</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>遊戲選單</b>，可以用滑鼠，也可以像手把的十字鍵那樣用按鍵（<a href="../../examples/menu.html"><code>menu.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ 線上體驗</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>拖放</b>，不用寫程式：<code>draggable</code>、<code>dropzone</code>、<code>drop-action="move"</code>（<a href="../../examples/drag.html"><code>drag.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ 線上體驗</a>）。</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>所有控制項</b>，來自同一份用變數寫成的樣式表（<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>由右至左</b>，用的是同一份樣式表：邏輯屬性（<code>margin-inline</code>、<code>border-inline-start</code>、<code>border-start-end-radius</code>）跟隨 <code>direction</code>，阿拉伯文會正確成形並重新排序（<a href="../../examples/directions.html"><code>directions.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>現代 CSS，不用寫程式</b>：<code>:has(input:checked)</code> 根據勾選了什麼來設定卡片、計數和按鈕的樣式。每種顏色要嘛是 <code>oklch()</code>，要嘛是用 <code>color-mix()</code> 和相對顏色從中得來的，而且規則可以巢狀（<a href="../../examples/loadout.html"><code>loadout.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>容器查詢</b>：一種單位卡片，三種版面，由 <code>@container</code> 根據卡片所在面板的寬度來選，而不是視窗的寬度。核取方塊上的 <code>:has()</code> 會用 <code>width</code> 轉場把名單收起來，卡片在半路上就換了版面（<a href="../../examples/squad.html"><code>squad.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>彈性轉場</b>：選英雄的畫面，用行內 SVG 剪影，靠 <code>drop-shadow</code> 發光。滑鼠停上去時 <code>flex-grow</code> 會轉場，面板一邊變寬，一邊用 <code>cqi</code> 單位放大名字，並透過 <code>@container</code> 顯示數值，全都發生在動畫途中。選英雄靠的是選項按鈕和 <code>:has()</code>，不用寫程式（<a href="../../examples/heroes.html"><code>heroes.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>版面轉場</b>：每一列都把自己在各種排序裡的名次存成自訂屬性，<code>top</code> 跟隨選取的排序。<code>top</code> 會轉場，所以頁面每一幀都重新排版，各列滑到新的位置。只靠選項按鈕和 <code>:has()</code>，不用寫程式（<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>用手把導覽</b>：<code>navkeys="dpad"</code> 在設定清單裡上下移動，一路經過會用到左右鍵的滑桿、選項按鈕和下拉選單，Enter 切換開關。預覽和說明靠 <code>:has()</code> 作出反應，不用寫程式（<a href="../../examples/settings.html"><code>settings.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>分割畫面鍵盤</b>：四位玩家用各自的手把和螢幕鍵盤搜尋自己的倉庫：QWERTY、AZERTY、A 到 Z 的格子、為十字鍵排列的格子，大家同時使用，不用系統鍵盤。每個鍵盤都只待在自己玩家的畫面裡（<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>錨點定位</b>：每個提示和選單都用 <code>position-area</code> 貼著自己的格子，到了邊緣就用 <code>position-try-fallbacks</code> 翻到另一側。捲動日誌時，標籤會跟著它標記的任務走，任務看不見了，就用 <code>position-visibility</code> 藏起來。不用寫程式（<a href="../../examples/anchors.html"><code>anchors.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
在任何語言裡都<b>放得下的文字</b>：<code>text-fit: shrink</code> 把標籤縮小到剛好放進按鈕，<code>text-fit: grow</code> 把標題放大到填滿寬度，Ruin 自己的 <code>text-fit: shrink box</code> 則讓提示依方框能容納的大小重新換行（<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ 線上體驗</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>即時模式</b>，寫法和 ImGui 一樣（<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ 線上體驗</a>）。</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>保留式元件</b>，用 <code>ui!</code> 巨集和資料繫結（<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ 線上體驗</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
用即時模式寫的<b>遊戲編輯器</b>：樹狀清單、下拉選單、選單，還有一個<a href="../../docs/properties.md">由你的結構</a>產生的檢查器（<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ 線上體驗</a>）。</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>關鍵影格和轉場</b>，跟著 GPU 的時鐘走，沒有任何東西需要重新排版（<a href="../../examples/animation.html"><code>animation.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>註冊過的自訂屬性</b>（<code>@property</code>）可以轉場，也可以做動畫，所以漸層的角度或圓環的進度能平滑地移動（<a href="../../examples/property.html"><code>property.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>3D 變形</b>，帶透視，背對你的面會隱藏（<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>透視</b>：每張在 3D 裡轉過去的封面都直接經過投影繪製，所以標題和圖畫在任何深度都清晰。每張朝哪邊轉，由 <code>:has()</code> 和同層組合器根據它相對於選取封面的位置來決定，再由 <code>transform</code> 轉場滑過去（<a href="../../examples/library.html"><code>library.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D 檢視</b>：元素的方框帶著自己的攝影機，幾行 Rust 每一幀在裡面畫出圓環、弧線、圓盤和箭頭，從任何角度投影都精確。點擊會選取下面的圖形，呼號則是釘在場景中某個點上的一般標記（<a href="../../examples/radar.html"><code>radar.html</code></a>、<a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>受光的球體和膠囊</b>：在 3D 檢視裡，球體是一個精確的輪廓，用同一個光源算出的帶陰影和亮點的漸層填滿；膠囊則像小棍子一樣橫向上色。一個小小的 Rust 應用程式把咖啡因的原子和化學鍵由後往前排好，每一幀都畫，選取原子上方的標籤就是釘在那裡的標記（<a href="../../examples/molecule.html"><code>molecule.html</code></a>、<a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>一張地圖裝下整座島</b>：同一個 3D 檢視，從海岸線一直到街道，中間沒有載入畫面。Rust 應用程式造出這座島，把它當作由 GPU 保存的模型交出去，遠處粗略，近處更細。名稱和圖示是釘在地面上的標記，會互相讓位；轉錯彎時，導航會另找一條路線。可以用滑鼠、手指或手把操作（<a href="../../examples/city.html"><code>city.html</code></a>、<a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>能挖的地面</b>：3D 檢視裡的體素地形，表面用移動立方體演算法求出，所以有洞穴和懸崖，而且依然平滑。挖、堆、抹平，都只重建碰到的那一部分（<a href="../../examples/voxels.html"><code>voxels.html</code></a>、<a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>乖乖待著的戰利品標籤</b>：每個名字都是一個按鈕，物品掉落時由應用程式建立，放在 3D 檢視裡物品的上方。它會佔住最近的空位，攝影機跟著英雄走時也不動。撿起一件物品，不會挪動任何其他名字。負責擺放的是一個獨立的小檔案，可以拿去用（<a href="../../examples/loot.html"><code>loot.html</code></a>、<a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>會打字的視覺小說</b>：每個字母都依自己的動畫延遲出現，所以正在打字的一行除了時鐘不花任何代價；當字母打到觸發角色的那個詞時，角色就會有反應。故事也是標記，有英文、德文和阿拉伯文，有可選的回答和兩個結局。一個小小的 Rust 應用程式負責讀它（<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>、<a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>隱藏線變淡</b>：在 3D 檢視裡，實心的球體和膠囊會擋住身後的線。Ruin 在線條、圓環和軌道消失的地方把它們切開，把那一段畫得淡一些，所以行星的背面和從它身後經過的軌道仍然看得清楚。衛星的名字是放在 3D 裡的文字（<a href="../../examples/orbits.html"><code>orbits.html</code></a>、<a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>clip-path 形狀</b>：<code>polygon()</code>、<code>circle()</code> 和 <code>inset()</code>，由著色器逐像素精確計算，任何大小都清晰，不用遮罩。徽章的十二個頂點放在註冊過的自訂屬性裡，用一次轉場讓它們變形（<a href="../../examples/achievements.html"><code>achievements.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>停駐</b>：把分頁拖到面板邊緣就能分割，拖到分頁之間就疊在一起，拖進自己的面板就變成可以移動和縮放的浮動視窗。版面是由你的應用程式保存的一個值，存下來只有一行文字（<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>元件檢查器</b>：在任何 Ruin 視窗裡按 Ctrl+Shift+W，透過 C API 也能用在你遊戲的視窗裡。選取一個元素，就能看到它的方框、寫在哪裡、樣式、串接和動畫。可以把它停駐在一邊，也可以讓它變成能移動和縮放的浮動視窗（<a href="../../docs/inspector.md">怎麼檢查</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>它認得你的程式碼。</b> 對用 Rust 或 C 建立的 UI，檢查器會顯示每個元件是由哪一行建立的。指向應用程式，它就跟著走；點某一行，就在編輯器裡打開它；用某一行篩選，就能找到它建立的所有東西（<a href="../../docs/inspector.md#where-code-built-a-widget">程式碼位置</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>：呼叫一次，就能給所有控制項換一套樣式，從緊湊的編輯器到疊在場景上的遊戲 HUD（<code>set_flavor</code>，<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ 線上體驗</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
<b>Lottie</b> 動畫，當作元素來用（<a href="../../examples/loader.html"><code>loader.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ 線上體驗</a>）。</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>背景濾鏡</b>：帶動畫的模糊和飽和度（<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>用 Rust 寫的特效</b>，用名字註冊，在 CSS 裡設定：<code>effect: lightning</code>。顏色、數量和範圍都是自訂屬性，由轉場平滑地改變（<a href="../../examples/effects.html"><code>effects.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ 線上體驗</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>混合模式</b>：CSS 的全部十六種 <code>mix-blend-mode</code>，從 multiply 到 luminosity，GPU 和 CPU 上都一樣（<a href="../../examples/blend.html"><code>blend.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ 線上體驗</a>）。</td></tr>
</table>

<a id="write-it-your-way"></a>

## 用你喜歡的方式寫

第一次來？[入門指南](../../docs/start.md)裡，每一種寫法都有一個可以直接複製的完整程式。

**HTML 和 CSS**，一邊改一邊自動重新載入，在 Ruin 支援的範圍內使用 Web 標準的 CSS：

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

想看效果，就把它存成 `menu.html`，用 `ruin` 指令打開。用 [Rust](https://rustup.rs) 1.93 或更新的版本來安裝這個指令：

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

在 Linux 上，先安裝 libudev 標頭檔（`apt install libudev-dev` 或 `dnf install systemd-devel`）：視窗要用它來讀取遊戲手把。

或者什麼都不裝，直接[在瀏覽器裡](https://azazel-labs.github.io/Ruin/playground/)修改頁面。在 Rust 應用程式裡，只要一行：

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**即時模式**，寫法和 Dear ImGui 一樣。建立出同樣 UI 的一幀，什麼都不會改變：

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

**保留式元件**，跟著你的資料走，寫錯了編譯時就能發現：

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

## 放進你的引擎

對於 Unreal、Unity、Godot、Bevy、macroquad 和 Lumina，[每個版本](https://github.com/Azazel-Labs/Ruin/releases/latest)都有外掛可以下載：解壓縮後，用你遊戲的資料夾當參數執行裡面的 `setup.bat` 或 `setup.sh`。需要的話它會安裝 Rust，從原始碼建置，再把外掛放到引擎會去找的地方。

- **Rust：** 只有一個 crate，`ruin`，視窗、GPU 算繪器和每種寫法各有自己的 feature。一個都不選，就完全不會編譯 GPU 或視窗的程式碼。
- **你自己的算繪器：** 讀取 Ruin 的顯示清單，或每一幀的變動，想怎麼畫就怎麼畫。
- **C 和 C++：** 連結一個函式庫，每幀呼叫一次，用一個著色器把它傳回的東西畫出來，和 Dear ImGui 一樣。[`ruin.h`](../../crates/ruin-capi/include/ruin.h) 是自動產生的，並在 CI 裡檢查。
- **C# 和 Unity：** 完整 C API 的 P/Invoke 繫結，和標頭檔一起產生，在 CI 裡測試（[文件](../../docs/csharp.md)），還有一個顯示頁面的 Unity 元件（[範例](../../examples/unity/README.md)）。
- **Lua：** 頁面顯示一般的 Lua 表格，支援 LuaJIT 和 LÖVE，可以使用完整的 C API（[文件](../../docs/lua.md)）。
- **Swift：** 頁面裡的一個元素就是一個值，它的一切都在裡面，以完整的 C API 為基礎（[文件](../../docs/swift.md)），還有一個 [Apple Watch 應用程式](../../examples/apple-watch/README.md)。
- **Python：** 視窗和圖片，值就是一般的 list、dict 和 dataclass，頁面要呼叫的東西加個裝飾器就行（[文件](../../docs/python.md)）。
- **其他語言：** C API 用一個 JSON 檔案描述，可以據此產生包裝函式（[指南](../../docs/other-languages.md)）。
- **自創一種寫法：** 把每次產生的內容和上一次對照的功能，在 Rust 和 C 裡都是公開的，所以遊戲可以有自己的語言。範例是把 HTML、CSS 和 Lua 混在一起寫（[指南](../../docs/front-ends.md)）。
- **Godot 4：** 一個 `RuinView` 節點，由 Godot 自己的 `RenderingDevice` 畫在你的 3D 場景之上；還有 `RuinPage`，在 C# 裡做同樣的事（[範例](../../examples/godot/README.md)）。
- **Bevy 0.20：** 一個 `RuinPage` 元件，用 Bevy 自己的 GPU 裝置繪製，點擊會成為 Bevy 的事件（[範例](../../examples/bevy/README.md)）。
- **Unreal Engine 5：** 一個 `URuinView`，藉助 [Ferreal](https://github.com/Azazel-Labs/Ferreal) 用 Rust 撰寫，由 Ruin 自己的著色器在 Unreal 的 GPU 上繪製（[範例](../../examples/unreal/README.md)）。只用 C++ 的外掛則改用事先編譯好的函式庫，不需要 Rust（[怎麼做](../../docs/consoles.md#in-unreal-engine)）。
- **Lumina 0.1：** 頁面可以蓋在視窗上，也可以立在遊戲世界裡，由這個 C++ 引擎自己的 Vulkan 算繪器透過 C API 繪製，著色器用 Slang 寫成（[範例](../../examples/lumina/README.md)）。
- **macroquad 0.4：** 一個 `RuinPage`，在你的遊戲迴圈裡更新和繪製，電腦、瀏覽器和手機上都能用（[範例](../../examples/macroquad/README.md)）。
- **音訊外掛：** 用頁面當 VST3 或 CLAP 外掛的編輯器，就在音樂軟體自己的視窗裡，旋鈕和外掛參數連在一起（[範例](../../examples/audio-plugin/README.md)）。
- **嵌入式裝置：** 在有 X11 或 Wayland 的 Linux 上，`window-software` 這個 feature 會打開一個只用 CPU 繪製的視窗，建置裡沒有 wgpu。Ruin 需要 Rust 標準函式庫，所以適合跑作業系統的板子，不適合裸機微控制器。用你自己的 GPU 著色器繪製的 canvas 仍然需要 GPU。
- **沒有桌面的 Linux：** 安裝程式、自助機台和控制面板，不需要 X11 或 Wayland。打開 `linux-console-kms` 這個 feature，頁面直接輸出到螢幕（KMS），鍵盤、滑鼠和觸控螢幕由 Ruin 自己讀取（[範例](../../examples/installer/README.md)、[怎麼做](../../docs/guide.md#on-linux-without-a-desktop)）。在其他地方，用 `ruin::paint::cpu::Renderer` 畫到記憶體裡，再把 RGBA8 像素複製到你的螢幕。
- **Linux 復古掌機：** 一個給 Anbernic 這類掌機用的遊戲啟動器，由 CPU 直接畫進核心的影格緩衝區，用掌機自己的按鍵操作。每天晚上，一台裝著同款處理器的虛擬機器都會玩一遍；它還沒有在真機上跑過（[範例](../../examples/handheld/README.md)）。
- **Linux 手機：** 同一個視窗，開在用 Phosh 或 Plasma Mobile 的手機上，外觀隨那支手機，用它自己的鍵盤。它每天晚上都在虛擬手機上執行，還沒有在真機上跑過（[範例](../../examples/linux-phone/README.md)、[怎麼做](../../docs/guide.md#a-linux-phone-app)）。
- **終端機：** 同樣的頁面，用文字、邊框和方塊字元畫出來，支援滑鼠，透過 SSH 也能用。終端機能顯示圖片的話，就用真正的像素（[範例](../../examples/terminal/README.md)、[怎麼做](../../docs/guide.md#in-a-terminal)）。
- **Stream Deck：** 十五個按鍵背後是同一個頁面，按鍵之間的部分被遮住，只有變化的地方才透過 USB 傳送。它在一個讓 Linux 以為已經插上的虛擬裝置上執行，還沒在真機上跑過（[範例](../../examples/streamdeck/README.md)）。
- **Nintendo DS：** 一架木琴，兩個螢幕各有一個頁面，用觸控筆敲，頁面[事先編譯好](../../examples/small/README.md)，共 239 KB。每天晚上都有模擬器來演奏一遍，畫面和聲音都有，還沒在實機上跑過（[範例](../../examples/nds/README.md)）。
- **Nintendo 3DS：** 完整的 Ruin，由 CPU 繪製，再由遊戲機的圖形晶片送上兩個螢幕，上螢幕帶立體縱深。每天晚上都有模擬器來玩一遍，還沒在實機上跑過（[範例](../../examples/3ds/README.md)）。
- **PS Vita：** 完整的 Ruin，由 CPU 繪製，滑動和放大的圖片則交給遊戲機的圖形晶片。每天晚上都有模擬器來玩一遍，還沒在實機上跑過（[範例](../../examples/vita/README.md)）。
- **Sony PSP：** 完整的 Ruin，跑在一台 2004 年的遊戲機上。每天晚上都有模擬器來玩一遍，還沒在實機上跑過（[範例](../../examples/psp/README.md)）。
- **智慧眼鏡：** 頁面化作光，疊在你眼前的景象上，支援 Meta Ray-Ban Display（下載 70 KB）和 Even Realities G2，後者顯示的是 Ruin 在手機上畫好的圖片。它在眼鏡尺寸的 Chrome 和 Even 的模擬器裡能跑，還沒在真正的眼鏡上跑過（[範例](../../examples/glasses/README.md)）。
- **Playdate：** 這台遊戲機太小，裝不下整個 Ruin，所以[頁面事先編譯好](../../examples/small/README.md)，由 Ruin 的彈性盒版面和一個小小的繪製程式顯示出來，一共 66 KB。它在 Panic 的模擬器裡能跑，還沒在真的 Playdate 上跑過（[範例](../../examples/playdate/README.md)）。
- **Game Boy Advance：** 同樣的辦法，91 KB，每秒 60 幀。每天晚上都有模擬器來玩一遍，還沒在實機上跑過（[範例](../../examples/gba/README.md)）。
- **Analogue Pocket：** 同樣的辦法，320×240、16 位元色，執行在 openfpgaOS 上。每天晚上都有模擬器來玩一遍，還沒在真正的 Pocket 上跑過（[範例](../../examples/pocket/README.md)）。
- **ESP32-C3：** 一塊觸控螢幕，接在只有 400 KB 記憶體、沒有作業系統的晶片上，同樣的辦法，大約 125 KB。它每天晚上在樂鑫的模擬器裡執行，還沒在真正的 ESP32-C3 上跑過（[範例](../../examples/esp32/README.md)）。
- **ESP32：** 同一個溫控器，從 2026 年 12 月 29 日起跑在一塊真正的板子上：ESP32-2432S028R，也就是「廉價黃色顯示器」。它 320×240 的觸控螢幕，整個畫面每秒能重畫 61 次，16 位元色彩（[在什麼上面跑的，測了什麼](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)）。
- **Raspberry Pi Pico：** 同樣的辦法，不到 64 KB，其中 Ruin 占 29 KB，顯示在一塊插上去、帶四個按鍵的螢幕上。每次改動都會在它晶片的模擬器裡跑一遍，還沒在真正的 Pico 上跑過（[範例](../../examples/pico/README.md)）。
- **Flipper Zero：** 一個骰子遊戲，畫在 128×64 個只有亮和滅的像素上，用同樣的辦法做成，72 KB。每天晚上都有模擬器來玩一遍，還沒在實機上跑過（[範例](../../examples/flipper/README.md)）。
- **TI-89：** 一張元素週期表，顯示在 1998 年的繪圖計算機上，用同樣的辦法為它的 68000 處理器和 256 KB 記憶體做成。每天晚上都有模擬器來玩一遍，還沒在實機上跑過（[範例](../../examples/calculator/README.md)）。
- **NumWorks：** 期末考要考幾分才夠，在一台彩色螢幕的繪圖計算機上算給你看，用同樣的辦法做成，66 KB。每天晚上 NumWorks 自家的模擬器都會執行它，還沒在實機上跑過（[範例](../../examples/numworks/README.md)）。
- **電子紙：** 7.5 吋面板上的家庭儀表板，用同樣的辦法做給一塊靠電池供電、兩次刷新之間會休眠的 ESP32-C3。Ruin 用面板僅有的幾種墨色來畫，只刷新有變動的地方。它在模擬器裡能跑，還沒在真正的面板上跑過（[範例](../../examples/epaper/README.md)、[怎麼做](../../docs/guide.md#electronic-paper)）。
- **電子書閱讀器：** 給 reMarkable 和較新的 Kobo 做的閱讀應用程式，翻頁只刷新一次、不閃爍，按鈕會先用黑白作出反應。它在裝著廠商原版系統的 reMarkable 2 模擬環境裡能跑，還沒在實機上跑過。Kobo 沒有模擬器，所以只編譯過（[範例](../../examples/ereader/README.md)）。
- **會動的電子紙：** 給 M5Stack PaperS3 做的購物清單，跟著手指捲動，放手還會繼續滑。程式自己驅動面板，所以每個墨點在哪裡都能當場掉頭，不用等一次刷新。它在模擬的面板上能跑，還沒在實機上跑過（[範例](../../examples/papers3/README.md)）。
- **Pebble Time 2：** 同樣的辦法，一個支援觸控的手錶應用程式，57 KB。它在 Pebble 的模擬器裡能跑，還沒在手錶上跑過（[範例](../../examples/pebble/README.md)）。
- **Apple Watch：** SwiftUI 應用程式裡的一個頁面，用 CPU 繪製，因為 Apple Watch 不向應用程式開放 Metal，用錶冠捲動。它在 Apple 的模擬器裡跑過，還沒在手錶上跑過（[範例](../../examples/apple-watch/README.md)）。
- **Android TV 和 Google TV：** 一個用遙控器操作的應用程式，列出能看的節目並播放。它每天晚上在 Google 的電視模擬器裡執行，還沒在真正的電視上跑過（[範例](../../examples/tv/README.md)，[做法](../../docs/guide.md#a-tv)）。
- **Apple TV：** 同一個應用程式，可以用遙控器的按鍵，也可以在它的觸控面上滑動、輕掃和畫圈。每天晚上都會在 Apple 的模擬器裡按一遍按鍵，那裡由 CPU 繪製。用 Apple TV 的 GPU 繪製，以及在真正的遙控器上滑動，都還沒試過（[範例](../../examples/tv/README.md#on-an-apple-tv)）。
- **平台：** CI 在 Windows（x86-64 和 ARM）、macOS（Apple 晶片和 Intel）、Linux（x86-64、64 位元和 32 位元 ARM，glibc 和 musl）以及網頁上測試 Ruin。每天夜裡，它還會在 iPhone 和 Apple TV 模擬器以及 Android 的手錶、汽車和電視模擬器裡執行應用程式。在 RISC-V Linux 和 FreeBSD 上，只檢查它能不能編譯。Ruin 可以在 [Android](../../examples/android/README.md) 和 [iPhone](../../examples/ios/README.md) 上畫出整個應用程式，樣子就像手機自己的；在 [Wear OS 手錶](../../examples/wear/README.md)和[汽車螢幕](../../examples/car/README.md)上也行。iPhone 應用程式在 iPad 上也能打開，在 [Apple Vision Pro](../../docs/guide.md#an-ios-app) 上則開在一個視窗裡：那是在 Apple 的模擬器裡跑的，還沒在實機上跑過。
- **HarmonyOS：** 系統自己的原生應用程式，裡面沒有一點 Android：頁面支援觸控，用手機的鍵盤、字型和表情符號，也跟隨它的深色模式。它在 OpenHarmony（HarmonyOS 底層的開源系統）的模擬器裡能跑，還沒在華為手機上跑過（[範例](../../examples/harmony/README.md)）。
- **網頁：** 同一個算繪器編譯成 WebAssembly，用 WebGPU 或 WebGL 2，兩者都沒有時用 CPU（[遊樂場](https://azazel-labs.github.io/Ruin/playground/)）。
- **Cloud Phone：** 一個市場攤位的收銀台，跑在便宜的按鍵手機上。這類手機的應用程式執行在伺服器的瀏覽器裡，再由伺服器告訴手機該畫什麼。Ruin 以 WebAssembly 負責頁面和按鍵，由瀏覽器自己的文字和方框來顯示，尺寸是 240×320 和 128×160。它在設定成這種手機的 Chrome 裡能跑，還沒在 Cloud Phone 上跑過（[範例](../../examples/cloud-phone/README.md)）。

[`docs/engines.md`](../../docs/engines.md) 一步步講怎麼把 Ruin 放進你自己的引擎，[`docs/input.md`](../../docs/input.md) 講怎麼接上輸入。

在五個引擎裡，頁面由 Ruin 畫，其餘的歸遊戲：

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>，疊在 Third Person 範本上</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>，疊在 Boat Attack 上</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>，疊在 Third Person Shooter 示範上</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>，疊在 Alien Cake Addict 上</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>，頁面立在遊戲世界裡，就在它追蹤的太陽系儀後面</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
還是 <b>Lumina</b>，這次是一個小遊戲的 HUD 和暫停選單</td></tr>
</table>

前四個示範屬於它們各自的作者。每個範例的 README 都寫明了它是誰的、用什麼授權，以及怎樣把頁面疊上去。

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## 用你遊戲裡的網格做的擬物控制項

頁面的控制項不一定要在頁面上。在我們的 Unreal 範例 [Cold Berth](../../examples/unreal/README.md#cold-berth) 裡，商店是一幅全像投影，它有兩個控制項是櫃檯上的實物：一根把影像調暗的拉桿，和一個用來購買的大按鈕。

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

拉桿和按鈕是 Unreal 自己的網格，有 Unreal 的光照和陰影。同時，它們在商店的 HTML 裡就是一個普通的滑桿和一個普通的按鈕：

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

- **控制項歸 Ruin 管。** `appearance: host(...)` 告訴它，那裡什麼都不要畫。滑桿的值、停留、按下、焦點、滑鼠和手把仍然由它負責，按鈕被按下時也由它來呼叫遊戲。
- **物體歸 Unreal 管。** 滑桿的值變了，拉桿就跟著擺動；滑鼠也可以直接抓住網格本身。
- **手感歸 CSS 管。** 按鈕陷下去有多快，取得焦點、被按下或太貴時怎麼發光，都是帶轉場的自訂屬性，Unreal 會在它們變動時讀取。

飛行員脊背上的那排燈也是同樣的道理：衣服上的網格，由顯示生命值的頁面點亮。[自己做一個](../../examples/unreal/README.md#controls-the-game-draws)只需要一個元件和幾行 C++，而且[任何引擎](../../docs/engines.md#controls-the-engine-draws)都能用 Ruin 的 API 做到同樣的事。

<a id="on-devices-large-and-small"></a>

## 在大大小小的裝置上

小不點、手機、手錶、汽車、電視、電子書閱讀器、頭戴裝置和眼鏡，每一個都在自己的模擬器裡錄製，Meta 的眼鏡和 Cloud Phone 則是在同樣尺寸的 Chrome 裡錄製：

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux 復古掌機</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>電子紙</b></td>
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
<b>Linux 手機</b></td>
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
<b>Android TV 和 Google TV</b>，同一個應用程式也能在 Apple TV 上執行</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>，直接打開 iPhone 的範例，原封不動</td>
</tr>
</table>

在終端機裡也行，先是文字，然後是像素，有些終端機能顯示像素。程式可以在另一台機器上，透過 SSH 連線：

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

在完全沒有桌面的 Linux 上也行，整個螢幕、鍵盤和滑鼠都歸頁面所有：

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

開始做你自己的應用程式：

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## 惡搞專區

這些東西沒有一樣是誰需要的。不過每一個都是從 HTML 和 CSS 寫的頁面開始的，這裡沒有一張是假的示意圖。

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>在自己的設定裡被打敗的魔王</b>：你是一個滑鼠游標，巨人是一扇長了手臂的偏好設定視窗。爬上去，取消勾選 <code>Armor</code>，再把 <code>Target</code> 設成 <code>Itself</code>。它會用「搖一搖復原」來反抗，不過挨了自己三拳之後，你就能把它的 <code>Size</code> 往下拖，直到它跟你差不多大。它身上的每個控制項都真的能用，跑在 Unreal Engine 5 裡，操作的是一個機器人。這是個做著玩的小專案，不提供下載。</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>能踢到腳趾頭的存檔選單</b>：卡座、錄音帶和標籤機都是網頁，Unreal 把上面的每個按鍵、字母和帶盤都變成了有光照的實體。按鍵有多厚、按下去有多深，是自訂屬性 <code>--depth</code> 和 <code>--lift</code>，按下它就是普普通通的 <code>:active</code>。在它的卡片上輸入別的 CSS，按鍵會邊打字邊變樣。對，你還得倒帶（<a href="../../examples/unreal/README.md#magpie">範例</a>）。</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>四萬隻螢火蟲，一個選單</b>：頁面和別的一樣有按鈕、滑桿和懸停樣式，卻從來不會被畫出來，連圖片都不是。Unreal 問 Ruin 它的字母和線條在哪裡，每隻螢火蟲就飛到上面屬於自己的位置（<a href="../../examples/unreal/README.md#fireflies">範例</a>，<a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ 線上體驗</a>）。</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89 上的 Flexbox</b>，那是 1998 年的繪圖計算機。按一個鍵要 1.2 秒。化學課更久。</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>十五個按鍵後面的一個頁面</b>：有人看到的是 Stream Deck。我們看到的是鐵窗後面一台很小的螢幕。</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>不戴眼鏡的 3D CSS</b>：把 Nintendo 3DS 的滑桿推上去，你選中的東西就站在港口前面。</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>電子紙上的平滑捲動</b>，雖然紙更想待著不動。每一點墨水都是程式自己推著走的。</td></tr>
</table>

最後四個目前只在模擬器裡跑過，還有一台被 Linux 當成真貨的虛擬 Stream Deck。你有其中哪一樣嗎？[告訴我們效果怎麼樣](#tried-by-humans)。要是你搞砸過更離譜的東西，[來 Discord 給我們看看](https://discord.gg/utUp8xXV9e)。

<a id="ui-for-everybody"></a>

## 人人可用的介面

有人讀不了、搆不著或聽不見的選單，就是一扇鎖著的門。下面寫著今天能打開它的東西，每一樣背後都有測試，也寫著還打不開的地方。

- 🔊 **螢幕閱讀器。** 每個頁面都會說出上面有什麼：名稱、角色、值、表格，以及剛剛變了什麼。測試會在 Chrome 自己的無障礙樹裡尋找這一切，並檢查 Unity、Unreal 和 Bevy 收到了什麼。真正的螢幕閱讀器 Orca 已經在 Linux 上 Ruin 的視窗裡和 Chrome 裡朗讀過頁面。
- ⌨️ **不需要滑鼠。** Tab、方向鍵或遊戲手把都能在控制項之間移動，共用一個螢幕的玩家各有各的焦點。
- 🌍 **玩家的語言。** 頁面裡的 `{{t('menu.start')}}` 會向你的程式碼要文字，頁面能在執行時切換語言。同一個頁面可以由右至左，文字可以直排，也可以縮小來裝下更長的譯文。[做法](../../docs/localization.md)
- 🎚️ **玩家自己的設定。** 有人讓系統減少動態效果或提高對比度，這裡和瀏覽器一樣會照做：`@media (prefers-reduced-motion: reduce)` 在 Ruin 的視窗裡和網頁上都有效。視窗也知道他們想要多大的字。
- 🔎 **發布前檢查一遍。** `ruin check --access` 會找出沒有名稱的控制項、太淡的文字和太小的按鈕。

**還沒有的：** macroquad、Lumina、音訊外掛和主機上的螢幕閱讀器支援，譯文裡的複數和日期，以及 Windows 的對比度佈景主題。

**還沒試過的：** 我們親耳聽過的螢幕閱讀器只有 Orca。Godot 的閱讀器也會收到頁面內容，但那邊還沒有測試去讀。如果你用 NVDA、朗讀程式、VoiceOver、TalkBack、切換控制或點字顯示器，[告訴我們效果怎麼樣](#tried-by-humans)。我們寧願聽到它不好用，也不想猜它好用。

<a id="tried-by-humans"></a>

## 真人試過

測試能告訴我們 Ruin 在某個地方能執行，卻說不出它在那裡到底好不好。所以由人來評分。你在下面某個地方用過它嗎？點它下面的藍字，說說效果怎麼樣。點某個地方的星星，就能看到它的評價：

<table>
<tr>
<td rowspan="2"><b>🖥️ 電腦</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>沒有桌面的 Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 手機和平板</b></td>
<td nowrap>Android 應用程式<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone 或 iPad 應用程式<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux 手機<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS 應用程式<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 網頁</b></td>
<td nowrap>電腦上的瀏覽器<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>手機或平板上的瀏覽器<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 遊戲引擎</b></td>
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
<td nowrap>你自己的引擎<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 其他語言</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua 或 LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>不用引擎的 C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 在其他程式裡</b></td>
<td nowrap>音訊外掛<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>終端機<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>OBS 裡的覆疊畫面<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 電視</b></td>
<td nowrap>Android TV 或 Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 電子書閱讀器</b></td>
<td nowrap>reMarkable 或 Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ 手錶和汽車</b></td>
<td nowrap>Wear OS 手錶<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive 汽車<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 頭戴裝置</b></td>
<td nowrap>VR 頭戴裝置的瀏覽器<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 智慧眼鏡</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 掌機</b></td>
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
<td nowrap>Linux 復古掌機<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ 小不點</b></td>
<td nowrap>嵌入式 Linux 裝置<br>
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
<td nowrap>電子紙<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet*（還沒在實機上）的意思是，Ruin 在那裡就算跑過，也只是在模擬器或虛擬機器裡。第一個在那裡評分的人會改變這一點。

每個帳號在每個地方只算一次評分，以最新的為準，有效期六個月。看看[大家都說了什麼](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating)，好的壞的都有，或者看[用文字寫的同一張表](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md)。

<a id="fast-and-measured"></a>

## 很快，而且有數據

畫完一幀要多久？在 **CPU 模式**下，每次發行時 CI 都在同一台 Linux 機器上跑完所有場景。Ruin 直接在 CPU 上繪製。Dear ImGui、egui 和 RmlUi 在這顆 CPU 上使用軟體圖形驅動程式。不同版本之間，執行器的 CPU 可能會變。

每一格顯示最新的中位數（微秒），以及它與該列最快時間相比用了多久。**1× 最快，2× 要花兩倍的時間。** 差距越大，倍數的顏色就越從綠變黃。下面的線是這個函式庫在各個版本中的走勢，越低越快。短橫線表示沒有結果。**Nothing changed**（沒有變化）這一列沒有倍數：Ruin 檢查有沒有變化，發現沒有，就什麼也不畫。

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

在[效能紀錄](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title)裡選 **Version** 可以查某個版本，選 **Hardware** 可以在同一套配置上比較各個版本。另請參閱[每個場景怎麼計時](../../bench/README.md#completed-rendering-and-the-software-fallback)和[準備一幀的 CPU 時間](../../bench/README.md#frame-preparation)。

**GPU 模式即將推出。** 我們還沒有裝好[用來做效能分析的 Linux 電腦](../../bench/README.md#gpu-mode)。我們會分別測量兩件事：在螢幕外更新並畫好一幀的時間，以及你要等多久才能[在螢幕上](../../bench/README.md#comparing-pages-on-screen)看到變化。

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Web 標準

瀏覽器廠商共用一套針對 Web 標準的測試，[web-platform-tests](https://github.com/web-platform-tests/wpt)。Ruin 會執行其中不需要 JavaScript 的 CSS 測試：每個測試都檢查一個頁面和另一個用更簡單的 CSS 寫成的頁面，是不是每個像素都一樣。2027 年 1 月 1 日，Ruin 通過了 **21,317 個中的 16,166 個**，也就是 76%：彈性盒 933 個中的 827 個，背景 487 個中的 395 個，格線 1,678 個中的 1,378 個。這些測試涵蓋整個 CSS，包括分頁這類 Ruin 沒有的東西。

[依 CSS 領域分類的結果](https://azazel-labs.github.io/Ruin/conform/#standards)來自一次全新的執行，`main` 每次變動都會重新跑；如果原本通過的測試不再通過，每晚的檢查就會失敗。

[相容性報告](https://azazel-labs.github.io/Ruin/conform/#compatibility)列出了 W3C 定義的每一個 CSS 屬性、選擇器、at 規則和函式，以及 Ruin 是否支援它、是否所有主流瀏覽器都支援它。

<a id="learn-more"></a>

## 了解更多

- [入門指南](../../docs/start.md)：從一個空資料夾，到一個 UI 能用的視窗，以及該選哪種寫法。
- [API 文件](https://docs.rs/ruin)：每一個 Rust 型別和方法，都附範例。
- [全部文件](../../docs/README.md)，按主題排列。
- [使用 Ruin](../../docs/guide.md)： Rust API、即時模式、元件、資料繫結、特效、從 C 嵌入，以及開發者工具。
- [設計](../../docs/design.md)： 計畫、支援的 CSS 範圍，以及目前和瀏覽器有哪些不同。
- [引擎](../../docs/engines.md)、[3D 世界裡的頁面](../../docs/world.md)、[輸入](../../docs/input.md)、[執行緒和工作](../../docs/jobs.md)、[檢查器](../../docs/inspector.md)和[在地化](../../docs/localization.md)。
- [更新日誌](../../CHANGELOG.md)。
- [參與貢獻](../../CONTRIBUTING.md)，以及私下[回報安全性問題](../../SECURITY.md)。
- 有問題、有想法，或者做出了什麼東西？[來 Discord 打個招呼](https://discord.gg/utUp8xXV9e)。

<a id="license"></a>

## 授權

[MIT-0](../../LICENSE)： 隨便用在什麼地方，不需要標示出處。如果你還是想在遊戲的致謝名單裡提到 Ruin，[媒體資料包](https://azazel-labs.github.io/Ruin/press/)裡有標誌和可以直接貼上的文字。

內建的 Inter 字型採用 SIL Open Font License（[`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)），數學式用的 STIX Two Math 也一樣（[`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)）。版面測試頁面來自 Taffy，採用 Taffy 的 MIT 授權（[`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)）；它們用到的 Ahem 字型屬於公眾領域（[`conform/fonts/COPYING`](../../conform/fonts/COPYING)）。其餘的列在 [Notices.md](../../Notices.md) 裡。
