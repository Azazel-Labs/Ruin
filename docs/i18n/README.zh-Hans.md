<!-- From README.md 503c83b0bde18bd3056d2f8469c286f1ddd030af, 2027-01-02. Correct the words here freely; scripts/readme_languages.py keeps them when README.md changes. -->

<!-- languages -->
<p align="center">
  <a href="../../README.md">English</a> ·
  <b>简体中文</b> ·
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
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> 本页由机器翻译自 2027-01-02 的[英文 README](../../README.md)。如有出入，以英文版为准。发现错误？[请告诉我们](https://github.com/Azazel-Labs/Ruin/issues)，或直接修改本页。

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

<h3 align="center">给游戏、应用和小玩意儿用的 UI。GPU、CPU、tinyU。只重画变了的地方。可以像写网页那样写，像 imgui 那样写，或者像 Slate（差不多）那样写。不必跑在游戏线程或主线程上，用 GPU 绘制，要是只有 CPU，那就用 CPU。快得飞起。</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>在浏览器里试试</b></a> ·
  <a href="#how-it-works-by-a-button">工作原理，拍成了电影</a> ·
  <a href="#see-it-in-action">看它动起来</a> ·
  <a href="#write-it-your-way">按你喜欢的方式写</a> ·
  <a href="#put-it-in-your-engine">放进你的引擎</a> ·
  <a href="#ui-for-everybody">人人可用的界面</a> ·
  <a href="#tried-by-humans">真人试过</a> ·
  <a href="#fast-and-measured">速度</a> ·
  <a href="#web-standards">Web 标准</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">媒体资料包</a>
</p>

**Ruin** 是给游戏和应用用的 UI 系统。你可以用 HTML 和 CSS 写，用立即模式的 Rust 写，用保留式控件写，也可以在同一个页面里三种都用。Ruin 按照 CSS 的规则排版页面，用 GPU 绘制，之后只做变化所需要的那点工作：鼠标悬停只重画一个按钮，计数器只重排一行文字，什么都没变的一帧只要零点几微秒。

它也会明确告诉你它做不到什么。每个被忽略的属性、每个读不懂的值，都会变成一条诊断，带着行号、列号和修改方法。所以你（或者[你的编程智能体](../../llms.txt)）不用猜，就能知道什么能用。

<a id="who-and-why"></a>

## 谁，又为什么???

大家好，我是 [Nick](https://www.nickdarnell.com/)，我是个人类，我想 *Ruin*（毁掉）你的 UI。我在游戏行业里写了 20 来年软件（手写的），其中大部分时间都在写数不清的 UI。我在 Epic Games 待了至少十年，那段时间有很大一部分花在开发 Slate 和创造 UMG 上。如果你做过像游戏这么复杂的项目，就会知道你最后至少会有两套甚至更多的 UI 系统。Unreal 有 Slate + SlateIM + UMG、Canvas UI、Motion Graphics，还有 WebView，那是好多套不同的 UI 系统。大多数游戏最后都是某个东西做游戏 UI，再加上 dear imgui 做调试或编辑器 UI。应用也差不多，只是有点不一样：到处都能跑，用起来像原生的。

我为这个项目做过好几个原型，其中一些小部件留了下来，比如 [Glyphux](https://github.com/Azazel-Labs/Glyphux)，但最后我决定用 HTML/CSS 作为样式的基础。它可以扩展，而且说实话，为了想出怎么用视觉把整个网络上的信息表达出来，人类在它身上投入的精力和讨论，几乎没有别的东西能比。换成别的，都只会是一个更糟、更固执己见的版本。

可是，如果我“只”把它做成 webview 或 libRocket 那样的东西，那我们不过是又多了一个 UI 引擎，而你迟早还得在它旁边再放一套 UI 系统来干别的活。

于是就有了现在这个：我要试着打造你的游戏或应用需要的最后一套 UI 系统。要调试 UI？包在我身上。3D 小地图？包在我身上。花哨的 UI 样式？包在我身上。要能到处移植？包在我身上。要快？包在我身上。要支持全世界的语言？包在我身上。想要强大的内置调试工具、控件反射器、样式调试器、能逐帧排查的时间线录制器？包在我身上。嵌入式设备的 UI？电子书阅读器？VR？车载 UI？包在我身上。

来吧，和我一起，让我们永远 *Ruin* UI。

等等，还有一件事。别在 UI 里修了，*Ruin* it.

**最新变化**，用图片来看。这里是最近三次，另有[全部发布说明](https://azazel-labs.github.io/Ruin/notes/)。

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## 为什么选 Ruin

HUD、调试面板、编辑器和应用共用一套 UI 系统，你在哪里发布，它就在哪里：

| | 能在哪里运行 |
|---|---|
| 🖥️ **电脑** | Windows、macOS 和 Linux，还有[完全没有桌面的 Linux](../../examples/installer/README.md)，适合自助终端和安装程序 |
| 📱 **手机和平板** | [Android](../../docs/guide.md#an-android-app) 和 [iOS](../../docs/guide.md#an-ios-app)，用系统自己的键盘、剪贴板、字体和文字大小；[HarmonyOS](../../examples/harmony/README.md)，目前只差剪贴板；还有[本身就运行 Linux 的手机](../../examples/linux-phone/README.md)，用 Phosh 或 Plasma Mobile |
| 🌐 **网页** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/)，用 WebGPU 或 WebGL 2，两者都没有时用 CPU；还有从 Cloud Phone 服务器获取应用的[按键手机](../../examples/cloud-phone/README.md) |
| 🎮 **游戏引擎** | [Unreal](../../examples/unreal/README.md)、[Unity](../../examples/unity/README.md)、[Godot](../../examples/godot/README.md)、[Bevy](../../examples/bevy/README.md)、[Lumina](../../examples/lumina/README.md)、[macroquad](../../examples/macroquad/README.md)，或者[你自己的引擎](../../docs/engines.md)，用 Rust 或 C 接入 |
| 📺 **电视** | [Android TV、Google TV](../../examples/tv/README.md) 和 [Apple TV](../../examples/tv/README.md#on-an-apple-tv)，坐在沙发上用遥控器操作 |
| 📖 **电子书阅读器** | [reMarkable 和 Kobo](../../examples/ereader/README.md)，触摸操作，用墨水的 16 级灰度显示 |
| ⌚ **手表和汽车** | [Wear OS](../../examples/wear/README.md)、[Apple Watch](../../examples/apple-watch/README.md) 和 [Android Automotive](../../examples/car/README.md)，用触摸、表冠或车上的旋钮操作 |
| 🥽 **头显** | [浏览器里的 VR](../../docs/guide.md#in-a-headset)，用手柄、双手或转头操作；[Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro)，iPad 应用放在窗口里，用眼睛和捏合手势操作 |
| 👓 **智能眼镜** | [Meta Ray-Ban Display 和 Even Realities G2](../../examples/glasses/README.md)，用背后空无一物的纤细光线显示，靠滑动加捏合或轻点操作 |
| 🎹 **音频插件** | [VST3 和 CLAP](../../examples/audio-plugin/README.md)，就在音乐软件自己的窗口里，旋钮和插件参数连在一起 |
| 📟 **终端** | [用文字](../../examples/terminal/README.md)，或者在能显示图片的终端里用真正的像素，通过 SSH 也行 |
| 👾 **掌机** | [Nintendo DS](../../examples/nds/README.md)，两块屏幕各显示一个页面，用触控笔操作；[Nintendo 3DS](../../examples/3ds/README.md)，上屏有真正的立体纵深；[PS Vita](../../examples/vita/README.md)，触摸和按键都行；[PSP](../../examples/psp/README.md)；还有 [Anbernic 等运行 Linux 的掌机](../../examples/handheld/README.md)。都能用机身按键操作，不需要桌面，也不需要 GPU |
| 🎛️ **Stream Deck** | [所有按键背后是同一个页面](../../examples/streamdeck/README.md)，画面从一个键延续到下一个键，只有变化的地方才通过 USB 发送 |
| 🕹️ **小不点** | [Playdate](../../examples/playdate/README.md)、[Game Boy Advance](../../examples/gba/README.md)、[Analogue Pocket](../../examples/pocket/README.md)、[ESP32](../../examples/esp32/README.md)、[Raspberry Pi Pico](../../examples/pico/README.md)、[Flipper Zero](../../examples/flipper/README.md)、[Pebble](../../examples/pebble/README.md)、[TI-89](../../examples/calculator/README.md)、[NumWorks](../../examples/numworks/README.md) 和电子纸，可以[靠电池休眠](../../examples/epaper/README.md)，也可以[跟着手指动](../../examples/papers3/README.md)。页面提前编译好，整个程序只有 46 到 240 KB |

手机应用、电视、电子书阅读器、手表、汽车、头显、智能眼镜、掌机、Stream Deck 和小不点们，目前都只在模拟器里跑过，按键手机只在设置成那种手机的浏览器里跑过，也还没有人试过真正的手柄或 Steam Deck。你有吗？[告诉我们效果怎么样](#tried-by-humans)。

- ✍️ **三种写法，随意混用。** 画面和菜单用 HTML 和 CSS，调试面板和工具用立即模式，应用用保留式控件，配上编译时检查的 `ui!` 宏。
- 🔗 **能调用你代码的标记。** `{{money(gold)}}` 显示一个值，`{{if ready}}…{{/if}}` 决定显示什么，`on:activated="{{buy(item.id)}}"` 调用你的处理函数，在 Rust、C、C#、Lua、Python、Godot 或脚本里都行（[怎么做](../../docs/binding.md)）。
- 📐 **按 Web 自己的标准排版。** 弹性盒、网格、浮动、定位和行内文字，都用浏览器厂商共用的测试来检查。在 21,317 个不需要 JavaScript 的 CSS 测试里，Ruin 通过了超过四分之三（[测些什么](#web-standards)）。
- ⚡ **快，每一帧都快。** 只有变化波及的地方才会重新计算样式、排版和绘制。过渡、关键帧和 3D 翻转跟着 GPU 的时钟走，完全不用重新排版。什么都没变的一帧用不了 1 微秒。
- 🎮 **为游戏而生。** Ruin 自己的窗口[能读取手柄](../../docs/guide.md#gamepads-in-the-window)，页面会显示玩家手里那个手柄的[按键](../../docs/input.md#pictures-of-the-buttons)。分屏时，每位玩家都有自己的文字光标和屏幕键盘；`ruin check --deck` 能找出在 Steam Deck 上太小的文字。在你的引擎里，它可以用你的任务系统和你的渲染器。
- 🛰️ **立在游戏世界里的 UI。** 在[上面除 macroquad 以外的所有引擎](../../docs/world.md)里，页面都可以挂在 3D 场景中：直接画进场景的那一帧，中间没有纹理，所以从多远看都清晰。它可以环绕着读它的人弯曲，图层可以悬浮，游戏里的东西可以挡在它前面。在 Unreal 里，拉杆或仪表可以是[那个世界里真正的物体](../../examples/unreal/README.md#controls-the-game-draws)。[Cold Berth](../../examples/unreal/README.md#cold-berth) 就是一个没有别的 HUD 的游戏。
- 🏠 **在哪儿都像自家人。** 一套样式 `ruin:native`，会根据运行环境呈现 Windows 11、macOS、GNOME、KDE、iOS 或 Android 的样子，并跟随用户的深色模式。在电脑上和网页上，屏幕阅读器都能读出 Ruin 窗口里的页面。当然，你也可以不管系统，做成世上独一无二的样子。
- 🔌 **不需要 GPU。** Ruin 的 CPU 渲染器画出同样的页面，而且和 GPU 渲染器一样，只重画变了的地方。去掉 GPU 代码来构建，它就适合嵌入式 Linux 设备：自助终端、控制面板、小型开发板。
- 🌍 **真正的文字。** 文字正确成形，同一份样式表就能做从右到左的页面，还有彩色表情、数学公式、任意缩放都清晰的 MSDF 文字，以及在任何语言里都会缩小或放大来贴合框的文字。
- ✨ **好东西都有。** 背景模糊、滤镜、3D 变换和 3D 视图、图片边框、SVG、Lottie、渐变、用 Rust 编写并在 CSS 里设置的自定义 GPU 特效、停靠面板、100,000 行的虚拟化表格、拖放。
- 🔍 **内置检查器和帧调试器。** 在 Ruin 的窗口里，或者在上面任何一个引擎的游戏里，按 Ctrl+Shift+W，选中一个元素，就能看到它的样式、动画，以及创建它的那一行标记或代码。你可以录下卡顿前后的那些帧，一帧一帧往回走，看每一帧花了多少；也可以截取一帧，逐个绘制地重放。一个小小的性能浮层会显示最近 120 帧，以及是哪个元素引起了最后一次重建；`ruin capture` 可以事后读取保存下来的帧或录制（[怎么做](../../docs/inspector.md)）。

<a id="how-it-works-by-a-button"></a>

## 工作原理，由一个按钮来讲

<a href="https://azazel-labs.github.io/Ruin/film/#lang=zh-Hans"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ 播放电影**](https://azazel-labs.github.io/Ruin/film/#lang=zh-Hans)： 29 分钟，讲一个按钮怎样从标记变成像素，一次点击又怎样回到页面。它不是视频：你看的时候，每一帧都是 Ruin 现画的。电影、解说、声音和播放器，全在[一个 HTML 文件](../../examples/film/player)里，不需要别的任何东西。

<a id="see-it-in-action"></a>

## 看它动起来

下面的每段动画都是 Ruin 自己画的：像用户一样，用指针、按键和打字来操作一个页面或 Rust 应用，再一帧一帧录下来。

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>按照 CSS 的规则排版</b>：弹性换行、网格和文字，每个宽度都重新排一次（<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>响应式网格</b>：媒体查询、跨列和 <code>order</code> 把一个实时仪表盘从四列变成一列，期间柱子一直在 GPU 上动（<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
立即模式下的 <b>100,000 行</b>，一次只构建一屏：排序、调整列宽、筛选、选择（<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>一刻不停的游戏 HUD</b>：血条、冷却、有 2,400 个光点的雷达、敌人和伤害数字。应用每一帧都通过 Ruin 的快速通道写入几千个元素；暂停菜单可以用方向键或十字键操作；下面的世界由游戏自己用一次着色器绘制画进 canvas（<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>、<a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14,400 个动画同时进行</b>：4,800 块方片跟着 GPU 的时钟旋转、变色、淡出，播放时没有任何东西需要重新排版（<a href="../../examples/stress.html"><code>stress.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ 在线体验</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>输入框和焦点</b>：悬停、按下、打字、Tab（<a href="../../examples/input.html"><code>input.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ 在线体验</a>）。</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>游戏菜单</b>，可以用鼠标，也可以像手柄的十字键那样用按键（<a href="../../examples/menu.html"><code>menu.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ 在线体验</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>拖放</b>，不用写代码：<code>draggable</code>、<code>dropzone</code>、<code>drop-action="move"</code>（<a href="../../examples/drag.html"><code>drag.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ 在线体验</a>）。</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>所有控件</b>，来自同一份用变量写成的样式表（<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>从右到左</b>，用的是同一份样式表：逻辑属性（<code>margin-inline</code>、<code>border-inline-start</code>、<code>border-start-end-radius</code>）跟随 <code>direction</code>，阿拉伯语文字会正确成形并重新排序（<a href="../../examples/directions.html"><code>directions.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>现代 CSS，不用写代码</b>：<code>:has(input:checked)</code> 根据勾选了什么来给卡片、计数和按钮设置样式。每种颜色要么是 <code>oklch()</code>，要么是用 <code>color-mix()</code> 和相对颜色从中得来的，而且规则可以嵌套（<a href="../../examples/loadout.html"><code>loadout.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>容器查询</b>：一种单位卡片，三种布局，由 <code>@container</code> 根据卡片所在面板的宽度来选，而不是窗口的宽度。复选框上的 <code>:has()</code> 会用 <code>width</code> 过渡把名单收起来，卡片在半路上就换了布局（<a href="../../examples/squad.html"><code>squad.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>弹性过渡</b>：选英雄的画面，用行内 SVG 剪影，靠 <code>drop-shadow</code> 发光。悬停时 <code>flex-grow</code> 会过渡，面板一边变宽，一边用 <code>cqi</code> 单位放大名字，并通过 <code>@container</code> 显示属性，全都发生在动画途中。选英雄靠的是单选按钮和 <code>:has()</code>，不用写代码（<a href="../../examples/heroes.html"><code>heroes.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>布局过渡</b>：每一行都把自己在各种排序里的名次存成自定义属性，<code>top</code> 跟随选中的排序。<code>top</code> 会过渡，所以页面每一帧都重新排版，各行滑到新的位置。只靠单选按钮和 <code>:has()</code>，不用写代码（<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>用手柄导航</b>：<code>navkeys="dpad"</code> 在设置列表里上下移动，一路经过会用到左右键的滑块、单选按钮和下拉框，Enter 切换开关。预览和帮助靠 <code>:has()</code> 作出反应，不用写代码（<a href="../../examples/settings.html"><code>settings.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>分屏键盘</b>：四位玩家用各自的手柄和屏幕键盘搜索自己的仓库：QWERTY、AZERTY、A 到 Z 的网格、为十字键排列的网格，大家同时使用，不用系统键盘。每个键盘都只待在自己玩家的画面里（<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>锚点定位</b>：每个提示和菜单都用 <code>position-area</code> 贴着自己的格子，到了边缘就用 <code>position-try-fallbacks</code> 翻到另一侧。滚动日志时，标签会跟着它标记的任务走，任务看不见了，就用 <code>position-visibility</code> 藏起来。不用写代码（<a href="../../examples/anchors.html"><code>anchors.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
在任何语言里都<b>放得下的文字</b>：<code>text-fit: shrink</code> 把标签缩小到刚好放进按钮，<code>text-fit: grow</code> 把标题放大到填满宽度，Ruin 自己的 <code>text-fit: shrink box</code> 则让提示按框能容纳的大小重新换行（<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ 在线体验</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>立即模式</b>，写法和 ImGui 一样（<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ 在线体验</a>）。</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>保留式控件</b>，用 <code>ui!</code> 宏和数据绑定（<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ 在线体验</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
用立即模式写的<b>游戏编辑器</b>：树、下拉框、菜单，还有一个<a href="../../docs/properties.md">由你的结构体</a>生成的检查器（<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ 在线体验</a>）。</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>关键帧和过渡</b>，跟着 GPU 的时钟走，没有任何东西需要重新排版（<a href="../../examples/animation.html"><code>animation.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>注册过的自定义属性</b>（<code>@property</code>）可以过渡，也可以做动画，所以渐变的角度或圆环的进度能平滑地移动（<a href="../../examples/property.html"><code>property.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>3D 变换</b>，带透视，背对你的面会隐藏（<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>透视</b>：每张在 3D 里转过去的封面都直接经过投影绘制，所以标题和图画在任何深度都清晰。每张朝哪边转，由 <code>:has()</code> 和兄弟组合器根据它相对于选中封面的位置来决定，再由 <code>transform</code> 过渡滑过去（<a href="../../examples/library.html"><code>library.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D 视图</b>：元素的框带着自己的摄像机，几行 Rust 每一帧在里面画出圆环、弧线、圆盘和箭头，从任何角度投影都精确。点击会选中下面的图形，呼号则是钉在场景中某个点上的普通标记（<a href="../../examples/radar.html"><code>radar.html</code></a>、<a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>受光的球体和胶囊</b>：在 3D 视图里，球体是一个精确的轮廓，用同一个光源算出的带阴影和高光的渐变填满；胶囊则像小棍一样横向着色。一个小小的 Rust 应用把咖啡因的原子和化学键从后往前排好，每一帧都画，选中原子上方的标签就是钉在那里的标记（<a href="../../examples/molecule.html"><code>molecule.html</code></a>、<a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>一张地图装下整座岛</b>：同一个 3D 视图，从海岸线一直到街道，中间没有加载画面。Rust 应用造出这座岛，把它作为由 GPU 保存的模型交出去，远处粗略，近处更细。名称和图标是钉在地面上的标记，会互相让位；走错路口时，导航会另找一条路线。可以用鼠标、手指或手柄操作（<a href="../../examples/city.html"><code>city.html</code></a>、<a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>能挖的地面</b>：3D 视图里的体素地形，表面用移动立方体算法求出，所以有洞穴和悬崖，而且依然平滑。挖、堆、抹平，都只重建碰到的那一部分（<a href="../../examples/voxels.html"><code>voxels.html</code></a>、<a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>老实待着的战利品标签</b>：每个名字都是一个按钮，物品掉落时由应用创建，放在 3D 视图里物品的上方。它会占住最近的空位，摄像机跟着英雄走时也不动。捡起一件物品，不会挪动任何别的名字。负责摆放的是一个独立的小文件，可以拿去用（<a href="../../examples/loot.html"><code>loot.html</code></a>、<a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>会打字的视觉小说</b>：每个字母都按自己的动画延迟出现，所以正在打字的一行除了时钟不花任何代价；当字母打到触发角色的那个词时，角色就会有反应。故事也是标记，有英语、德语和阿拉伯语，有可选的回答和两个结局。一个小小的 Rust 应用负责读它（<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>、<a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>隐藏线变淡</b>：在 3D 视图里，实心的球体和胶囊会挡住身后的线。Ruin 在线条、圆环和轨道消失的地方把它们切开，把那一段画得淡一些，所以行星的背面和从它身后经过的轨道仍然看得清。卫星的名字是放在 3D 里的文字（<a href="../../examples/orbits.html"><code>orbits.html</code></a>、<a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>clip-path 形状</b>：<code>polygon()</code>、<code>circle()</code> 和 <code>inset()</code>，由着色器逐像素精确计算，任何大小都清晰，不用遮罩。徽章的十二个顶点放在注册过的自定义属性里，用一次过渡让它们变形（<a href="../../examples/achievements.html"><code>achievements.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>停靠</b>：把标签页拖到面板边缘就能拆分，拖到标签之间就叠在一起，拖进自己的面板就变成可以移动和缩放的浮动窗口。布局是由你的应用保存的一个值，存下来只有一行文字（<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>控件检查器</b>：在任何 Ruin 窗口里按 Ctrl+Shift+W，通过 C API 也能用在你游戏的窗口里。选中一个元素，就能看到它的框、写在哪里、样式、层叠和动画。可以把它停靠在一边，也可以让它变成能移动和缩放的浮动窗口（<a href="../../docs/inspector.md">怎么检查</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>它认得你的代码。</b> 对用 Rust 或 C 构建的 UI，检查器会显示每个控件是由哪一行创建的。指向应用，它就跟着走；点击某一行，就在编辑器里打开它；按某一行筛选，就能找到它创建的所有东西（<a href="../../docs/inspector.md#where-code-built-a-widget">代码位置</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>：调用一次，就能给所有控件换一套样式，从紧凑的编辑器到叠在场景上的游戏 HUD（<code>set_flavor</code>，<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ 在线体验</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
<b>Lottie</b> 动画，当作元素来用（<a href="../../examples/loader.html"><code>loader.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ 在线体验</a>）。</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>背景滤镜</b>：带动画的模糊和饱和度（<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>用 Rust 写的特效</b>，按名字注册，在 CSS 里设置：<code>effect: lightning</code>。颜色、数量和范围都是自定义属性，由过渡平滑地改变（<a href="../../examples/effects.html"><code>effects.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ 在线体验</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>混合模式</b>：CSS 的全部十六种 <code>mix-blend-mode</code>，从 multiply 到 luminosity，GPU 和 CPU 上都一样（<a href="../../examples/blend.html"><code>blend.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ 在线体验</a>）。</td></tr>
</table>

<a id="write-it-your-way"></a>

## 按你喜欢的方式写

第一次来？[入门指南](../../docs/start.md)里，每一种写法都有一个可以直接复制的完整程序。

**HTML 和 CSS**，一边改一边自动重新加载，在 Ruin 支持的范围内使用 Web 标准的 CSS：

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

想看效果，就把它存成 `menu.html`，用 `ruin` 命令打开。用 [Rust](https://rustup.rs) 1.93 或更新的版本来安装这个命令：

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

在 Linux 上，先安装 libudev 头文件（`apt install libudev-dev` 或 `dnf install systemd-devel`）：窗口要用它来读取手柄。

或者什么都不装，直接[在浏览器里](https://azazel-labs.github.io/Ruin/playground/)修改页面。在 Rust 应用里，只要一行：

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**立即模式**，写法和 Dear ImGui 一样。构建出同样 UI 的一帧，什么都不会改变：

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

**保留式控件**，跟着你的数据走，写错了编译时就能发现：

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

## 放进你的引擎

对于 Unreal、Unity、Godot、Bevy、macroquad 和 Lumina，[每个版本](https://github.com/Azazel-Labs/Ruin/releases/latest)都有插件可以下载：解压后，用你游戏的文件夹作参数运行里面的 `setup.bat` 或 `setup.sh`。需要的话它会安装 Rust，从源码构建，再把插件放到引擎会去找的地方。

- **Rust：** 只有一个 crate，`ruin`，窗口、GPU 渲染器和每种写法各有自己的 feature。一个都不选，就完全不会编译 GPU 或窗口代码。
- **你自己的渲染器：** 读取 Ruin 的显示列表，或每一帧的变化，想怎么画就怎么画。
- **C 和 C++：** 链接一个库，每帧调用一次，用一个着色器把它返回的东西画出来，和 Dear ImGui 一样。[`ruin.h`](../../crates/ruin-capi/include/ruin.h) 是自动生成的，并在 CI 里检查。
- **C# 和 Unity：** 完整 C API 的 P/Invoke 绑定，和头文件一起生成，在 CI 里测试（[文档](../../docs/csharp.md)），还有一个显示页面的 Unity 组件（[示例](../../examples/unity/README.md)）。
- **Lua：** 页面显示普通的 Lua 表，支持 LuaJIT 和 LÖVE，可以使用完整的 C API（[文档](../../docs/lua.md)）。
- **Swift：** 页面里的一个元素就是一个值，它的一切都在里面，基于完整的 C API（[文档](../../docs/swift.md)），还有一个 [Apple Watch 应用](../../examples/apple-watch/README.md)。
- **Python：** 窗口和图片，值就是普通的列表、字典和数据类，页面要调用的东西加个装饰器就行（[文档](../../docs/python.md)）。
- **其他语言：** C API 用一个 JSON 文件描述，可以据此生成封装（[指南](../../docs/other-languages.md)）。
- **自创一种写法：** 把每次生成的内容和上一次对照的功能，在 Rust 和 C 里都是公开的，所以游戏可以有自己的语言。示例是把 HTML、CSS 和 Lua 混在一起写（[指南](../../docs/front-ends.md)）。
- **Godot 4：** 一个 `RuinView` 节点，由 Godot 自己的 `RenderingDevice` 画在你的 3D 场景之上；还有 `RuinPage`，在 C# 里做同样的事（[示例](../../examples/godot/README.md)）。
- **Bevy 0.20：** 一个 `RuinPage` 组件，用 Bevy 自己的 GPU 设备绘制，点击会成为 Bevy 的事件（[示例](../../examples/bevy/README.md)）。
- **Unreal Engine 5：** 一个 `URuinView`，借助 [Ferreal](https://github.com/Azazel-Labs/Ferreal) 用 Rust 编写，由 Ruin 自己的着色器在 Unreal 的 GPU 上绘制（[示例](../../examples/unreal/README.md)）。只用 C++ 的插件则改用预先编译好的库，不需要 Rust（[怎么做](../../docs/consoles.md#in-unreal-engine)）。
- **Lumina 0.1：** 页面可以盖在窗口上，也可以立在游戏世界里，由这个 C++ 引擎自己的 Vulkan 渲染器通过 C API 绘制，着色器用 Slang 写成（[示例](../../examples/lumina/README.md)）。
- **macroquad 0.4：** 一个 `RuinPage`，在你的游戏循环里更新和绘制，电脑、浏览器和手机上都能用（[示例](../../examples/macroquad/README.md)）。
- **音频插件：** 用页面当 VST3 或 CLAP 插件的编辑器，就在音乐软件自己的窗口里，旋钮和插件参数连在一起（[示例](../../examples/audio-plugin/README.md)）。
- **嵌入式设备：** 在有 X11 或 Wayland 的 Linux 上，`window-software` 这个 feature 会打开一个只用 CPU 绘制的窗口，构建里没有 wgpu。Ruin 需要 Rust 标准库，所以适合跑操作系统的板子，不适合裸机微控制器。用你自己的 GPU 着色器绘制的 canvas 仍然需要 GPU。
- **没有桌面的 Linux：** 安装程序、自助终端和控制面板，不需要 X11 或 Wayland。打开 `linux-console-kms` 这个 feature，页面直接输出到屏幕（KMS），键盘、鼠标和触摸屏由 Ruin 自己读取（[示例](../../examples/installer/README.md)、[怎么做](../../docs/guide.md#on-linux-without-a-desktop)）。在别的地方，用 `ruin::paint::cpu::Renderer` 画到内存里，再把 RGBA8 像素复制到你的屏幕。
- **Linux 复古掌机：** 一个面向 Anbernic 这类掌机的游戏启动器，由 CPU 直接画进内核的帧缓冲，用掌机自己的按键操作。每天晚上，一台装着同款处理器的虚拟机都会玩一遍；它还没有在真机上跑过（[示例](../../examples/handheld/README.md)）。
- **Linux 手机：** 同一个窗口，开在用 Phosh 或 Plasma Mobile 的手机上，外观随那部手机，用它自己的键盘。它每天晚上都在虚拟手机上运行，还没有在真机上跑过（[示例](../../examples/linux-phone/README.md)、[怎么做](../../docs/guide.md#a-linux-phone-app)）。
- **终端：** 同样的页面，用文字、边框和方块字符画出来，支持鼠标，通过 SSH 也能用。终端能显示图片的话，就用真正的像素（[示例](../../examples/terminal/README.md)、[怎么做](../../docs/guide.md#in-a-terminal)）。
- **Stream Deck：** 十五个按键背后是同一个页面，按键之间的部分被遮住，只有变化的地方才通过 USB 发送。它在一个让 Linux 以为已经插上的虚拟设备上运行，还没在真机上跑过（[示例](../../examples/streamdeck/README.md)）。
- **Nintendo DS：** 一架木琴，两块屏幕各有一个页面，用触控笔敲，页面[提前编译好](../../examples/small/README.md)，共 239 KB。每天晚上都有模拟器来演奏一遍，画面和声音都有，还没在真机上跑过（[示例](../../examples/nds/README.md)）。
- **Nintendo 3DS：** 完整的 Ruin，由 CPU 绘制，再由游戏机的图形芯片送上两块屏幕，上屏带立体纵深。每天晚上都有模拟器来玩一遍，还没在真机上跑过（[示例](../../examples/3ds/README.md)）。
- **PS Vita：** 完整的 Ruin，由 CPU 绘制，滑动和放大的图片则交给游戏机的图形芯片。每天晚上都有模拟器来玩一遍，还没在真机上跑过（[示例](../../examples/vita/README.md)）。
- **Sony PSP：** 完整的 Ruin，跑在一台 2004 年的游戏机上。每天晚上都有模拟器来玩一遍，还没在真机上跑过（[示例](../../examples/psp/README.md)）。
- **智能眼镜：** 页面化作光，叠在你眼前的景象上，支持 Meta Ray-Ban Display（下载 70 KB）和 Even Realities G2，后者显示的是 Ruin 在手机上画好的图片。它在眼镜尺寸的 Chrome 和 Even 的模拟器里能跑，还没在真正的眼镜上跑过（[示例](../../examples/glasses/README.md)）。
- **Playdate：** 这台游戏机太小，装不下整个 Ruin，所以[页面提前编译好](../../examples/small/README.md)，由 Ruin 的弹性盒布局和一个小小的绘制程序显示出来，一共 66 KB。它在 Panic 的模拟器里能跑，还没在真的 Playdate 上跑过（[示例](../../examples/playdate/README.md)）。
- **Game Boy Advance：** 同样的办法，91 KB，每秒 60 帧。每天晚上都有模拟器来玩一遍，还没在真机上跑过（[示例](../../examples/gba/README.md)）。
- **Analogue Pocket：** 同样的办法，320×240、16 位色，运行在 openfpgaOS 上。每天晚上都有模拟器来玩一遍，还没在真正的 Pocket 上跑过（[示例](../../examples/pocket/README.md)）。
- **ESP32-C3：** 一块触摸屏，接在只有 400 KB 内存、没有操作系统的芯片上，同样的办法，大约 125 KB。它每天晚上在乐鑫的模拟器里运行，还没在真正的 ESP32-C3 上跑过（[示例](../../examples/esp32/README.md)）。
- **ESP32：** 同一个温控器，从 2026 年 12 月 29 日起跑在一块真正的板子上：ESP32-2432S028R，也就是“廉价黄色显示屏”。它 320×240 的触摸屏，整屏每秒能重画 61 次，16 位色（[在什么上面跑的，测了什么](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)）。
- **Raspberry Pi Pico：** 同样的办法，不到 64 KB，其中 Ruin 占 29 KB，显示在一块插上去、带四个按键的屏幕上。每次改动都会在它芯片的模拟器里跑一遍，还没在真正的 Pico 上跑过（[示例](../../examples/pico/README.md)）。
- **Flipper Zero：** 一个骰子游戏，画在 128×64 个只有亮和灭的像素上，用同样的办法做成，72 KB。每天晚上都有模拟器来玩一遍，还没在真机上跑过（[示例](../../examples/flipper/README.md)）。
- **TI-89：** 一张元素周期表，显示在 1998 年的图形计算器上，用同样的办法为它的 68000 处理器和 256 KB 内存做成。每天晚上都有模拟器来玩一遍，还没在真机上跑过（[示例](../../examples/calculator/README.md)）。
- **NumWorks：** 期末考试要考多少分才够，在一台彩屏图形计算器上算给你看，用同样的办法做成，66 KB。每天晚上 NumWorks 自家的模拟器都会运行它，还没在真机上跑过（[示例](../../examples/numworks/README.md)）。
- **电子纸：** 7.5 英寸面板上的家庭仪表盘，用同样的办法做给一块靠电池供电、两次刷新之间会休眠的 ESP32-C3。Ruin 用面板仅有的几种墨色来画，只刷新变了的地方。它在模拟器里能跑，还没在真正的面板上跑过（[示例](../../examples/epaper/README.md)、[怎么做](../../docs/guide.md#electronic-paper)）。
- **电子书阅读器：** 给 reMarkable 和较新的 Kobo 做的阅读应用，翻页只刷新一次、不闪屏，按钮会先用黑白作出反应。它在装着厂商原版系统的 reMarkable 2 模拟环境里能跑，还没在真机上跑过。Kobo 没有模拟器，所以只编译过（[示例](../../examples/ereader/README.md)）。
- **会动的电子纸：** 给 M5Stack PaperS3 做的购物清单，跟着手指滚动，松手还会继续滑。程序自己驱动面板，所以每个墨点在哪儿都能当场掉头，不用等一次刷新。它在模拟的面板上能跑，还没在真机上跑过（[示例](../../examples/papers3/README.md)）。
- **Pebble Time 2：** 同样的办法，一个支持触摸的手表应用，57 KB。它在 Pebble 的模拟器里能跑，还没在手表上跑过（[示例](../../examples/pebble/README.md)）。
- **Apple Watch：** SwiftUI 应用里的一个页面，用 CPU 绘制，因为 Apple Watch 不向应用开放 Metal，用表冠滚动。它在 Apple 的模拟器里跑过，还没在手表上跑过（[示例](../../examples/apple-watch/README.md)）。
- **Android TV 和 Google TV：** 一个用遥控器操作的应用，列出能看的节目并播放。它每天晚上在 Google 的电视模拟器里运行，还没在真正的电视上跑过（[示例](../../examples/tv/README.md)，[做法](../../docs/guide.md#a-tv)）。
- **Apple TV：** 同一个应用，可以用遥控器的按键，也可以在它的触控面上滑动、轻扫和画圈。每天晚上都会在 Apple 的模拟器里按一遍按键，那里由 CPU 绘制。用 Apple TV 的 GPU 绘制，以及在真正的遥控器上滑动，都还没试过（[示例](../../examples/tv/README.md#on-an-apple-tv)）。
- **平台：** CI 在 Windows（x86-64 和 ARM）、macOS（Apple 芯片和 Intel）、Linux（x86-64、64 位和 32 位 ARM，glibc 和 musl）以及网页上测试 Ruin。每天夜里，它还会在 iPhone 和 Apple TV 模拟器以及 Android 的手表、汽车和电视模拟器里运行应用。在 RISC-V Linux 和 FreeBSD 上，只检查它能不能编译。Ruin 可以在 [Android](../../examples/android/README.md) 和 [iPhone](../../examples/ios/README.md) 上画出整个应用，样子就像手机自己的；在 [Wear OS 手表](../../examples/wear/README.md)和[汽车屏幕](../../examples/car/README.md)上也行。iPhone 应用在 iPad 上也能打开，在 [Apple Vision Pro](../../docs/guide.md#an-ios-app) 上则开在一个窗口里：那是在 Apple 的模拟器里跑的，还没在真机上跑过。
- **HarmonyOS：** 系统自己的原生应用，里面没有一点 Android：页面支持触摸，用手机的键盘、字体和表情符号，也跟随它的深色模式。它在 OpenHarmony（HarmonyOS 底层的开源系统）的模拟器里能跑，还没在华为手机上跑过（[示例](../../examples/harmony/README.md)）。
- **网页：** 同一个渲染器编译成 WebAssembly，用 WebGPU 或 WebGL 2，两者都没有时用 CPU（[演练场](https://azazel-labs.github.io/Ruin/playground/)）。
- **Cloud Phone：** 一个市场摊位的收银台，跑在便宜的按键手机上。这类手机的应用运行在服务器的浏览器里，再由服务器告诉手机该画什么。Ruin 以 WebAssembly 负责页面和按键，由浏览器自己的文字和方框来显示，尺寸是 240×320 和 128×160。它在设置成这种手机的 Chrome 里能跑，还没在 Cloud Phone 上跑过（[示例](../../examples/cloud-phone/README.md)）。

[`docs/engines.md`](../../docs/engines.md) 一步步讲怎么把 Ruin 放进你自己的引擎，[`docs/input.md`](../../docs/input.md) 讲怎么接上输入。

在五个引擎里，页面由 Ruin 画，其余的归游戏：

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>，叠在 Third Person 模板上</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>，叠在 Boat Attack 上</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>，叠在 Third Person Shooter 演示上</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>，叠在 Alien Cake Addict 上</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>，页面立在游戏世界里，就在它跟踪的太阳系仪后面</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
还是 <b>Lumina</b>，这次是一个小游戏的 HUD 和暂停菜单</td></tr>
</table>

前四个演示属于它们各自的作者。每个示例的 README 都写明了它是谁的、用什么许可证，以及怎样把页面叠上去。

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## 用你游戏里的网格做的拟物控件

页面的控件不一定要在页面上。在我们的 Unreal 示例 [Cold Berth](../../examples/unreal/README.md#cold-berth) 里，商店是一幅全息影像，它有两个控件是柜台上的实物：一根把影像调暗的拉杆，和一个用来购买的大按钮。

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

拉杆和按钮是 Unreal 自己的网格，有 Unreal 的光照和阴影。同时，它们在商店的 HTML 里就是一个普通的滑块和一个普通的按钮：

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

- **控件归 Ruin 管。** `appearance: host(...)` 告诉它，那里什么都不要画。滑块的值、悬停、按下、焦点、鼠标和手柄仍然由它负责，按钮被按下时也由它来调用游戏。
- **物体归 Unreal 管。** 滑块的值变了，拉杆就跟着摆动；鼠标也可以直接抓住网格本身。
- **手感归 CSS 管。** 按钮陷下去有多快，获得焦点、被按下或太贵时怎么发光，都是带过渡的自定义属性，Unreal 会在它们变化时读取。

飞行员脊背上的那排灯也是同样的道理：衣服上的网格，由显示生命值的页面点亮。[自己做一个](../../examples/unreal/README.md#controls-the-game-draws)只需要一个组件和几行 C++，而且[任何引擎](../../docs/engines.md#controls-the-engine-draws)都能用 Ruin 的 API 做到同样的事。

<a id="on-devices-large-and-small"></a>

## 在大大小小的设备上

小不点、手机、手表、汽车、电视、电子书阅读器、头显和眼镜，每一个都在自己的模拟器里录制，Meta 的眼镜和 Cloud Phone 则是在同样尺寸的 Chrome 里录制：

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux 复古掌机</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>电子纸</b></td>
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
<b>Linux 手机</b></td>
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
<b>Android TV 和 Google TV</b>，同一个应用也能在 Apple TV 上运行</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>，直接打开 iPhone 的示例，原封不动</td>
</tr>
</table>

在终端里也行，先是文字，然后是像素，有些终端能显示像素。程序可以在另一台机器上，通过 SSH 连接：

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

在完全没有桌面的 Linux 上也行，整块屏幕、键盘和鼠标都归页面所有：

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

开始做你自己的应用：

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## 整活专区

这些东西没有一样是谁需要的。不过每一个都是从 HTML 和 CSS 写的页面开始的，这里没有一张是假的效果图。

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>在自己的设置里被打败的 Boss</b>：你是一个鼠标指针，巨人是一扇长了胳膊的偏好设置窗口。爬上去，取消勾选 <code>Armor</code>，再把 <code>Target</code> 设成 <code>Itself</code>。它会用“摇一摇撤销”来反抗，不过挨了自己三拳之后，你就能把它的 <code>Size</code> 往下拖，直到它跟你差不多大。它身上的每个控件都真的能用，跑在 Unreal Engine 5 里，操作的是一个机器人。这是个做着玩的小项目，不提供下载。</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>能磕到脚趾头的存档菜单</b>：卡座、磁带和标签机都是网页，Unreal 把上面的每个按键、字母和带盘都变成了有光照的实体。按键有多厚、按下去有多深，是自定义属性 <code>--depth</code> 和 <code>--lift</code>，按下它就是普普通通的 <code>:active</code>。在它的卡片上输入别的 CSS，按键会边打字边变样。对，你还得倒带（<a href="../../examples/unreal/README.md#magpie">示例</a>）。</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>四万只萤火虫，一个菜单</b>：页面和别的一样有按钮、滑块和悬停样式，却从来不会被画出来，连图片都不是。Unreal 问 Ruin 它的字母和线条在哪里，每只萤火虫就飞到上面属于自己的位置（<a href="../../examples/unreal/README.md#fireflies">示例</a>，<a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ 在线体验</a>）。</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89 上的 Flexbox</b>，那是 1998 年的图形计算器。按一个键要 1.2 秒。化学课更久。</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>十五个按键后面的一个页面</b>：有人看到的是 Stream Deck。我们看到的是铁窗后面一台很小的显示器。</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>不戴眼镜的 3D CSS</b>：把 Nintendo 3DS 的滑杆推上去，你选中的东西就站在港口前面。</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>电子纸上的平滑滚动</b>，虽然纸更想待着不动。每一点墨水都是程序自己推着走的。</td></tr>
</table>

最后四个目前只在模拟器里跑过，还有一台被 Linux 当成真货的虚拟 Stream Deck。你有其中哪一样吗？[告诉我们效果怎么样](#tried-by-humans)。要是你搞砸过更离谱的东西，[来 Discord 给我们看看](https://discord.gg/utUp8xXV9e)。

<a id="ui-for-everybody"></a>

## 人人可用的界面

有人读不了、够不着或听不见的菜单，就是一扇锁着的门。下面写着今天能打开它的东西，每一样背后都有测试，也写着还打不开的地方。

- 🔊 **屏幕阅读器。** 每个页面都会说出上面有什么：名称、角色、值、表格，以及刚刚变了什么。测试会在 Chrome 自己的无障碍树里查找这一切，并检查 Unity、Unreal 和 Bevy 收到了什么。真正的屏幕阅读器 Orca 已经在 Linux 上 Ruin 的窗口里和 Chrome 里朗读过页面。
- ⌨️ **不需要鼠标。** Tab、方向键或手柄都能在控件之间移动，共用一块屏幕的玩家各有各的焦点。
- 🌍 **玩家的语言。** 页面里的 `{{t('menu.start')}}` 会向你的代码要文字，页面能在运行时切换语言。同一个页面可以从右到左，文字可以竖排，也可以缩小来装下更长的译文。[做法](../../docs/localization.md)
- 🎚️ **玩家自己的设置。** 有人让系统减少动态效果或提高对比度，这里和浏览器一样会照做：`@media (prefers-reduced-motion: reduce)` 在 Ruin 的窗口里和网页上都有效。窗口也知道他们想要多大的字。
- 🔎 **发布前检查一遍。** `ruin check --access` 会找出没有名称的控件、太淡的文字和太小的按钮。

**还没有的：** macroquad、Lumina、音频插件和主机上的屏幕阅读器支持，译文里的复数和日期，以及 Windows 的对比度主题。

**还没试过的：** 我们亲耳听过的屏幕阅读器只有 Orca。Godot 的阅读器也会收到页面内容，但那边还没有测试去读。如果你用 NVDA、讲述人、VoiceOver、TalkBack、切换控制或盲文点显器，[告诉我们效果怎么样](#tried-by-humans)。我们宁愿听到它不好用，也不想猜它好用。

<a id="tried-by-humans"></a>

## 真人试过

测试能告诉我们 Ruin 在某个地方能运行，却说不出它在那里到底好不好。所以由人来打分。你在下面某个地方用过它吗？点它下面的蓝字，说说效果怎么样。点某个地方的星星，就能看到它的评价：

<table>
<tr>
<td rowspan="2"><b>🖥️ 电脑</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>没有桌面的 Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 手机和平板</b></td>
<td nowrap>Android 应用<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone 或 iPad 应用<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux 手机<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS 应用<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 网页</b></td>
<td nowrap>电脑上的浏览器<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>手机或平板上的浏览器<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 游戏引擎</b></td>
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
<td rowspan="1"><b>🧩 其他语言</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua 或 LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>不用引擎的 C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 在其他程序里</b></td>
<td nowrap>音频插件<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>终端<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>OBS 里的叠加层<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 电视</b></td>
<td nowrap>Android TV 或 Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 电子书阅读器</b></td>
<td nowrap>reMarkable 或 Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ 手表和汽车</b></td>
<td nowrap>Wear OS 手表<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive 汽车<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 头显</b></td>
<td nowrap>VR 头显的浏览器<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 智能眼镜</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 掌机</b></td>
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
<td nowrap>Linux 复古掌机<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ 小不点</b></td>
<td nowrap>嵌入式 Linux 设备<br>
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
<td nowrap>电子纸<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet*（还没在真机上）的意思是，Ruin 在那里就算跑过，也只是在模拟器或虚拟机里。第一个在那里打分的人会改变这一点。

每个账号在每个地方只算一次评分，以最新的为准，有效期六个月。看看[大家都说了什么](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating)，好的坏的都有，或者看[用文字写的同一张表](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md)。

<a id="fast-and-measured"></a>

## 很快，而且有数据

画完一帧要多久？在 **CPU 模式**下，每次发布时 CI 都在同一台 Linux 机器上跑完所有场景。Ruin 直接在 CPU 上绘制。Dear ImGui、egui 和 RmlUi 在这颗 CPU 上使用软件图形驱动。不同版本之间，运行器的 CPU 可能会变。

每一格显示最新的中位数（微秒），以及它与该行最快时间相比用了多久。**1× 最快，2× 要花两倍的时间。** 差距越大，倍数的颜色就越从绿变黄。下面的线是这个库在各个版本中的走势，越低越快。短横线表示没有结果。**Nothing changed**（没有变化）这一行没有倍数：Ruin 检查有没有变化，发现没有，就什么也不画。

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

在[性能历史](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title)里选 **Version** 可以查某个版本，选 **Hardware** 可以在同一套配置上比较各个版本。另请参阅[每个场景怎么计时](../../bench/README.md#completed-rendering-and-the-software-fallback)和[准备一帧的 CPU 时间](../../bench/README.md#frame-preparation)。

**GPU 模式即将推出。** 我们还没有装好[用来做性能分析的 Linux 电脑](../../bench/README.md#gpu-mode)。我们会分别测量两件事：在屏幕外更新并画好一帧的时间，以及你要等多久才能[在屏幕上](../../bench/README.md#comparing-pages-on-screen)看到变化。

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Web 标准

浏览器厂商共用一套针对 Web 标准的测试，[web-platform-tests](https://github.com/web-platform-tests/wpt)。Ruin 会运行其中不需要 JavaScript 的 CSS 测试：每个测试都检查一个页面和另一个用更简单的 CSS 写成的页面，是不是每个像素都一样。2027 年 1 月 1 日，Ruin 通过了 **21,317 个中的 16,166 个**，也就是 76%：弹性盒 933 个中的 827 个，背景 487 个中的 395 个，网格 1,678 个中的 1,378 个。这些测试覆盖整个 CSS，包括分页这类 Ruin 没有的东西。

[按 CSS 领域分类的结果](https://azazel-labs.github.io/Ruin/conform/#standards)来自一次全新的运行，`main` 每次改动都会重新跑；如果原来通过的测试不再通过，每晚的检查就会失败。

[兼容性报告](https://azazel-labs.github.io/Ruin/conform/#compatibility)列出了 W3C 定义的每一个 CSS 属性、选择器、at 规则和函数，以及 Ruin 是否支持它、是否所有主流浏览器都支持它。

<a id="learn-more"></a>

## 了解更多

- [入门指南](../../docs/start.md)：从一个空文件夹，到一个 UI 能用的窗口，以及该选哪种写法。
- [API 文档](https://docs.rs/ruin)：每一个 Rust 类型和方法，都带示例。
- [全部文档](../../docs/README.md)，按主题排列。
- [使用 Ruin](../../docs/guide.md)： Rust API、立即模式、控件、数据绑定、特效、从 C 嵌入，以及开发者工具。
- [设计](../../docs/design.md)： 计划、支持的 CSS 范围，以及目前和浏览器有哪些不同。
- [引擎](../../docs/engines.md)、[3D 世界里的页面](../../docs/world.md)、[输入](../../docs/input.md)、[线程和任务](../../docs/jobs.md)、[检查器](../../docs/inspector.md)和[本地化](../../docs/localization.md)。
- [更新日志](../../CHANGELOG.md)。
- [参与贡献](../../CONTRIBUTING.md)，以及私下[报告安全问题](../../SECURITY.md)。
- 有问题、有想法，或者做出了什么东西？[来 Discord 打个招呼](https://discord.gg/utUp8xXV9e)。

<a id="license"></a>

## 许可证

[MIT-0](../../LICENSE)： 随便用在什么地方，不需要署名。如果你还是想在游戏的致谢名单里提到 Ruin，[媒体资料包](https://azazel-labs.github.io/Ruin/press/)里有标志和可以直接粘贴的文字。

内置的 Inter 字体使用 SIL Open Font License（[`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)），数学公式用的 STIX Two Math 也一样（[`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)）。布局测试页面来自 Taffy，使用 Taffy 的 MIT 许可证（[`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)）；它们用到的 Ahem 字体属于公有领域（[`conform/fonts/COPYING`](../../conform/fonts/COPYING)）。其余的列在 [Notices.md](../../Notices.md) 里。
