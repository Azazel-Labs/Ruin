<!-- From README.md 503c83b0bde18bd3056d2f8469c286f1ddd030af, 2027-01-02. Correct the words here freely; scripts/readme_languages.py keeps them when README.md changes. -->

<!-- languages -->
<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.zh-Hans.md">简体中文</a> ·
  <a href="README.zh-Hant.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>한국어</b> ·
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

> 이 페이지는 2027-01-02 자 [영어 README](../../README.md)를 기계 번역한 것입니다. 내용이 다르면 영어판이 맞습니다. 틀린 곳을 찾으셨나요? [알려 주시거나](https://github.com/Azazel-Labs/Ruin/issues) 이 페이지를 직접 고쳐 주세요.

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

<h3 align="center">게임, 앱, 기기를 위한 UI. GPU, CPU, tinyU. 바뀐 곳만 다시 그립니다. 웹처럼, imgui처럼, 아니면 Slate(비슷하게)처럼 쓰세요. 게임 스레드나 메인 스레드에서 돌 필요가 없고, GPU가 그리고, CPU밖에 없다면 CPU가 그립니다. 끝내주게 빠릅니다.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>브라우저에서 써 보기</b></a> ·
  <a href="#how-it-works-by-a-button">작동 원리, 영화로</a> ·
  <a href="#see-it-in-action">실제로 보기</a> ·
  <a href="#write-it-your-way">원하는 방식으로 쓰기</a> ·
  <a href="#put-it-in-your-engine">내 엔진에 넣기</a> ·
  <a href="#ui-for-everybody">모두를 위한 UI</a> ·
  <a href="#tried-by-humans">사람이 써 봤습니다</a> ·
  <a href="#fast-and-measured">속도</a> ·
  <a href="#web-standards">웹 표준</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">프레스 키트</a>
</p>

**Ruin**은 게임과 앱을 위한 UI 시스템입니다. HTML과 CSS로 쓰거나, 즉시 모드(immediate mode) Rust로 쓰거나, 유지형 위젯으로 쓰거나, 한 페이지에서 셋을 다 쓸 수 있습니다. Ruin은 CSS 규칙대로 페이지를 배치하고 GPU로 그린 뒤, 그다음부터는 바뀐 것에 필요한 일만 합니다. 마우스를 올리면 버튼 하나만 다시 칠하고, 숫자가 바뀌면 글 한 줄만 다시 짜고, 아무것도 바뀌지 않은 프레임은 1마이크로초의 몇 분의 일밖에 들지 않습니다.

무엇을 못 하는지도 정확히 알려 줍니다. 무시하는 속성과 읽지 못하는 값은 하나하나 줄, 열, 고치는 법이 붙은 진단이 됩니다. 그래서 여러분은(또는 [여러분의 코딩 에이전트](../../llms.txt)는) 짐작하지 않고도 무엇이 되는지 알 수 있습니다.

<a id="who-and-why"></a>

## 누가, 왜???

안녕하세요, [Nick](https://www.nickdarnell.com/)입니다. 인간이고요, 여러분의 UI를 *Ruin*(망치고) 싶습니다. 게임 업계에서 20년쯤 (손으로) 소프트웨어를 만들어 왔습니다. 그 시간의 대부분은 UI를, 정말 엄청나게 많은 UI를 만드는 데 썼습니다. 적어도 10년은 Epic Games에 있었고, 그중 상당한 시간은 Slate를 개발하고 UMG를 만드는 데 보냈습니다. 게임처럼 복잡한 프로젝트를 해 봤다면 결국 UI 시스템이 최소 두 개 이상이 된다는 걸 아실 겁니다. Unreal에는 Slate + SlateIM + UMG, Canvas UI, Motion Graphics, 그리고 WebView가 있습니다. 서로 다른 UI 시스템이 참 많죠. 대부분의 게임은 게임 UI에 쓰는 무언가와, 디버깅이나 에디터 UI에 쓰는 dear imgui로 끝납니다. 앱도 비슷하지만 조금 다릅니다. 어디서나 돌아가게, 네이티브처럼 느껴지게.

이 프로젝트를 위해 프로토타입을 여러 개 만들었고 [Glyphux](https://github.com/Azazel-Labs/Glyphux) 같은 작은 조각은 남겨 두었지만, 결국 스타일의 바탕으로 HTML/CSS를 쓰기로 했습니다. 확장할 수 있고, 솔직히 말해 웹의 모든 정보를 시각적으로 전달할 방법을 찾으려고 이만큼 많은 사람의 노력과 토론이 들어간 것은 거의 없습니다. 다른 무엇을 만들어도 더 못하고 더 고집스러운 버전이 될 뿐입니다.

하지만 webview나 libRocket 같은 것으로'만' 두었다면, 결국 다른 용도를 위해 또 다른 UI 시스템을 옆에 둬야 하는 UI 엔진이 하나 더 늘었을 뿐일 겁니다.

그래서 여기까지 왔습니다. 여러분의 게임이나 앱에 필요한 마지막 UI 시스템을 만들어 보려고 합니다. 디버깅 UI가 필요하다고요? 맡겨 두세요. 3D 미니맵은요? 맡겨 두세요. 멋지게 꾸민 UI는요? 맡겨 두세요. 어디로든 옮길 수 있어야 한다고요? 맡겨 두세요. 빨라야죠? 맡겨 두세요. 전 세계 모든 언어로요? 맡겨 두세요. 강력한 내장 디버깅 도구, 위젯 리플렉터, 스타일 디버거, 프레임을 파헤칠 타임라인 녹화기를 원하세요? 맡겨 두세요. 임베디드 기기 UI는요? 전자책 리더는요? VR은요? 자동차 UI는요? 맡겨 두세요.

자, 함께해요. UI를 영원히 *Ruin* 합시다.

잠깐, 하나 더요. UI에서 고치지 마세요, *Ruin* it.

**새 소식**을 그림으로. 가장 최근 세 가지이고, [모든 릴리스 노트](https://azazel-labs.github.io/Ruin/notes/)도 있습니다.

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## 왜 Ruin인가

HUD, 디버그 패널, 에디터, 앱을 위한 UI 시스템 하나로, 출시하는 모든 곳에서:

| | 돌아가는 곳 |
|---|---|
| 🖥️ **컴퓨터** | Windows, macOS, Linux, 그리고 키오스크와 설치 프로그램을 위한 [데스크톱이 아예 없는 Linux](../../examples/installer/README.md) |
| 📱 **휴대폰과 태블릿** | [Android](../../docs/guide.md#an-android-app)와 [iOS](../../docs/guide.md#an-ios-app). 시스템의 키보드, 클립보드, 글꼴, 글자 크기를 그대로 씁니다. [HarmonyOS](../../examples/harmony/README.md)에서는 아직 클립보드만 빼고 다 됩니다. Phosh나 Plasma Mobile을 쓰는, [Linux가 직접 도는 휴대폰](../../examples/linux-phone/README.md)에서도 돌아갑니다 |
| 🌐 **웹** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/). WebGPU나 WebGL 2로, 둘 다 없으면 CPU로. 그리고 Cloud Phone 서버에서 앱을 받는 [버튼식 휴대폰](../../examples/cloud-phone/README.md) |
| 🎮 **게임 엔진** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md), 또는 [직접 만든 엔진](../../docs/engines.md). Rust나 C로 |
| 📺 **TV** | [Android TV, Google TV](../../examples/tv/README.md)와 [Apple TV](../../examples/tv/README.md#on-an-apple-tv). 소파에서 리모컨으로 |
| 📖 **전자책 단말기** | [reMarkable과 Kobo](../../examples/ereader/README.md). 터치로, 잉크가 내는 16단계 회색으로 |
| ⌚ **시계와 자동차** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md), [Android Automotive](../../examples/car/README.md). 터치, 용두, 자동차의 다이얼로 |
| 🥽 **헤드셋** | [브라우저의 VR](../../docs/guide.md#in-a-headset)은 컨트롤러, 손, 고개 돌리기로, [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro)에서는 창 안의 iPad 앱을 눈과 손가락 집기로 |
| 👓 **스마트 안경** | [Meta Ray-Ban Display와 Even Realities G2](../../examples/glasses/README.md). 뒤에 아무것도 없는 가느다란 빛줄기로, 쓸어 넘기고 손가락을 맞대거나 톡 쳐서 |
| 🎹 **오디오 플러그인** | [VST3와 CLAP](../../examples/audio-plugin/README.md). 음악 프로그램의 창 안에서, 플러그인 매개변수와 연결된 노브로 |
| 📟 **터미널** | [글자로](../../examples/terminal/README.md), 또는 이미지를 보여 주는 터미널이라면 진짜 픽셀로, SSH로도 |
| 👾 **휴대용 게임기** | [Nintendo DS](../../examples/nds/README.md)는 화면마다 페이지를 하나씩 띄우고 스타일러스로 조작하며, [Nintendo 3DS](../../examples/3ds/README.md)는 위쪽 화면을 진짜 입체로 보여 줍니다. [PS Vita](../../examples/vita/README.md)는 터치로도 버튼으로도, 그리고 [PSP](../../examples/psp/README.md)와 [Anbernic을 비롯해 Linux로 돌아가는 기기](../../examples/handheld/README.md)까지. 기기의 버튼으로 조작하고, 데스크톱도 GPU도 필요 없습니다 |
| 🎛️ **Stream Deck** | [모든 키 뒤에 있는 한 장의 페이지](../../examples/streamdeck/README.md). 그림이 키에서 키로 이어지고, 바뀐 곳만 USB로 보냅니다 |
| 🕹️ **아주 작은 것들** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md), 그리고 [배터리로 잠자는](../../examples/epaper/README.md) 또는 [손가락 아래에서 움직이는](../../examples/papers3/README.md) 전자종이. 페이지를 미리 컴파일하며 프로그램 전체가 46~240 KB입니다 |

휴대폰 앱, TV, 전자책 단말기, 시계, 자동차, 헤드셋, 스마트 안경, 휴대용 게임기, Stream Deck, 아주 작은 것들은 지금까지 에뮬레이터와 시뮬레이터에서만 돌려 봤고, 버튼식 휴대폰은 그처럼 설정한 브라우저에서만 돌려 봤습니다. 진짜 게임패드나 Steam Deck은 아직 아무도 써 보지 않았습니다. 갖고 계신가요? [어땠는지 알려 주세요](#tried-by-humans).

- ✍️ **쓰는 방법은 세 가지, 마음대로 섞으세요.** 화면과 메뉴에는 HTML과 CSS, 디버그 패널과 도구에는 즉시 모드, 앱에는 컴파일할 때 검사되는 `ui!` 매크로와 유지형 위젯.
- 🔗 **코드를 부르는 마크업.** `{{money(gold)}}`는 값을 보여 주고, `{{if ready}}…{{/if}}`는 무엇이 나타날지 고르고, `on:activated="{{buy(item.id)}}"`는 핸들러를 부릅니다. Rust, C, C#, Lua, Python, Godot, 스크립트 어디서든요([방법](../../docs/binding.md)).
- 📐 **웹 표준 그대로의 레이아웃.** 플렉스박스, 그리드, 플로트, 위치 지정, 인라인 텍스트를 브라우저 제조사들이 함께 쓰는 테스트로 확인합니다. Ruin은 JavaScript가 필요 없는 CSS 테스트 21,317개 가운데 4분의 3 넘게 통과합니다([무엇을 다루나](#web-standards)).
- ⚡ **빠릅니다. 매 프레임 빠릅니다.** 바뀐 것이 닿는 곳만 스타일, 레이아웃, 칠하기를 다시 합니다. 트랜지션, 키프레임, 3D 뒤집기는 GPU의 시계로 돌아가고 레이아웃을 다시 하지 않습니다. 아무것도 바뀌지 않은 프레임은 1마이크로초도 걸리지 않습니다.
- 🎮 **게임을 위해 만들었습니다.** Ruin의 창은 [게임패드를 읽고](../../docs/guide.md#gamepads-in-the-window), 페이지는 플레이어가 쥐고 있는 패드의 [버튼](../../docs/input.md#pictures-of-the-buttons)을 보여 줍니다. 화면을 나눠 쓰면 플레이어마다 텍스트 커서와 화면 키보드를 따로 받고, `ruin check --deck`은 Steam Deck에서 너무 작은 글자를 찾아냅니다. 여러분의 엔진에서는 여러분의 작업 시스템과 렌더러를 쓸 수 있습니다.
- 🛰️ **세계 안에 서 있는 UI.** [macroquad를 뺀 위의 모든 엔진](../../docs/world.md)에서 페이지를 3D 장면 안에 걸 수 있습니다. 중간에 텍스처 없이 장면의 프레임에 바로 그려서 어느 거리에서나 선명하고, 읽는 사람을 감싸며 휘고, 레이어가 떠 있고, 게임 속 물체가 앞을 지나갈 수 있습니다. Unreal에서는 레버나 계기를 [그 세계의 진짜 물체](../../examples/unreal/README.md#controls-the-game-draws)로 만들 수 있습니다. [Cold Berth](../../examples/unreal/README.md#cold-berth)는 다른 HUD가 하나도 없는 게임입니다.
- 🏠 **어느 시스템에서나 제 집처럼.** `ruin:native` 스타일 하나가 돌아가는 곳에 따라 Windows 11, macOS, GNOME, KDE, iOS, Android처럼 보이고 사용자의 다크 모드를 따릅니다. 컴퓨터에서도 웹에서도 화면 낭독기가 Ruin 창의 페이지를 읽습니다. 아니면 시스템은 잊고 세상 어디에도 없는 모습으로 만드세요.
- 🔌 **GPU가 없어도 됩니다.** Ruin의 CPU 렌더러는 같은 페이지를 그리고, GPU 렌더러처럼 바뀐 것만 다시 그립니다. GPU 코드 없이 빌드하면 임베디드 Linux 기기에도 알맞습니다. 키오스크, 제어 패널, 작은 보드 같은 곳이요.
- 🌍 **제대로 된 텍스트.** 글자를 올바르게 조합하고, 같은 스타일시트로 오른쪽에서 왼쪽으로 쓰는 페이지를 만들고, 컬러 이모지, 수식, 어떤 배율에서도 선명한 MSDF 텍스트, 그리고 어느 언어에서나 상자에 맞게 줄거나 커지는 텍스트까지.
- ✨ **좋은 건 다 있습니다.** 배경 흐림, 필터, 3D 변형과 3D 뷰, 이미지 테두리, SVG, Lottie, 그라디언트, Rust로 쓰고 CSS로 설정하는 나만의 GPU 효과, 도킹, 100,000행짜리 가상화 표, 끌어서 놓기.
- 🔍 **검사기와 프레임 디버거 내장.** Ruin 창에서, 또는 위의 어느 엔진이든 게임 안에서 Ctrl+Shift+W를 눌러 요소를 고르면 스타일, 애니메이션, 그것을 만든 마크업이나 코드의 줄이 보입니다. 끊긴 순간 앞뒤의 프레임을 녹화해 하나씩 거슬러 가며 각각 얼마나 들었는지 보거나, 한 프레임을 붙잡아 그리기 하나하나를 재생할 수 있습니다. 작은 성능 표시는 최근 120프레임과 마지막 재구성을 일으킨 요소의 이름을 보여 주고, `ruin capture`는 저장한 프레임이나 녹화를 나중에 읽습니다([방법](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## 작동 원리, 버튼이 들려주는

<a href="https://azazel-labs.github.io/Ruin/film/#lang=ko"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ 영화 재생**](https://azazel-labs.github.io/Ruin/film/#lang=ko): 버튼이 마크업에서 픽셀이 되고, 클릭이 다시 페이지로 돌아가는 29분짜리 이야기입니다. 동영상이 아닙니다. 보는 동안 Ruin이 모든 프레임을 그립니다. 영화도, 해설자도, 소리도, 플레이어도 다른 파일이 필요 없는 [HTML 파일 하나](../../examples/film/player)입니다.

<a id="see-it-in-action"></a>

## 실제로 보기

아래의 모든 클립은 Ruin이 스스로 그린 것입니다. 페이지나 Rust 앱을 사용자처럼 포인터와 키와 타자로 조작하고 한 프레임씩 녹화했습니다.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>CSS 규칙대로의 레이아웃</b>: 플렉스 줄바꿈, 그리드, 텍스트를 너비가 바뀔 때마다 다시 배치합니다(<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>반응형 그리드</b>: 미디어 쿼리, 스팬, <code>order</code>로 살아 움직이는 대시보드가 네 열에서 한 열이 되고, 그동안에도 막대는 GPU에서 계속 움직입니다(<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
즉시 모드의 <b>100,000행</b>. 한 화면씩 만듭니다. 정렬하고, 열 너비를 바꾸고, 거르고, 고르세요(<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>한순간도 가만있지 않는 게임 HUD</b>: 막대, 재사용 대기시간, 점 2,400개가 뜬 레이더, 적과 피해 숫자. 앱이 매 프레임 Ruin의 빠른 경로로 수천 개의 요소를 쓰고, 화살표 키나 방향 패드로 움직이는 일시정지 메뉴가 있으며, 그 아래의 세계는 게임이 셰이더 패스 한 번으로 canvas에 직접 그립니다(<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>애니메이션 14,400개를 한꺼번에</b>: 타일 4,800개가 GPU의 시계에 맞춰 돌고, 색이 바뀌고, 흐려집니다. 재생하는 동안 다시 배치하는 것은 없습니다(<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ 라이브</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>입력란과 포커스</b>: 올리고, 누르고, 치고, Tab(<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ 라이브</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>게임 메뉴</b>. 마우스로, 그리고 게임패드의 방향 패드처럼 키로(<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ 라이브</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
코드 없는 <b>끌어서 놓기</b>: <code>draggable</code>, <code>dropzone</code>, <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ 라이브</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>모든 컨트롤</b>, 토큰으로 된 스타일시트 하나로(<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
같은 스타일시트로 <b>오른쪽에서 왼쪽으로</b>: 논리 속성(<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>)이 <code>direction</code>을 따르고, 아랍어 텍스트를 올바르게 조합하고 순서를 바꿉니다(<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>최신 CSS, 코드 없이</b>: <code>:has(input:checked)</code>가 무엇이 선택됐는지에 따라 카드, 개수, 버튼을 꾸밉니다. 모든 색은 <code>oklch()</code>이거나 <code>color-mix()</code>와 상대 색으로 거기서 만든 것이고, 규칙은 중첩됩니다(<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>컨테이너 쿼리</b>: 유닛 카드 하나에 레이아웃 셋. 창이 아니라 카드가 놓인 패널의 너비를 보고 <code>@container</code>가 고릅니다. 체크박스에 건 <code>:has()</code>로 접으면 명단이 <code>width</code> 트랜지션으로 미끄러지고, 카드는 가는 도중에 레이아웃을 바꿉니다(<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>플렉스 트랜지션</b>: <code>drop-shadow</code>로 빛나는 인라인 SVG 실루엣으로 된 영웅 선택 화면. 마우스를 올리면 <code>flex-grow</code>가 트랜지션되고, 패널은 넓어지면서 <code>cqi</code> 단위로 이름을 키우고 <code>@container</code>로 능력치를 보여 줍니다. 전부 움직이는 도중에요. 영웅을 고르는 것은 라디오 버튼과 <code>:has()</code> 이고 코드는 없습니다(<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>레이아웃 트랜지션</b>: 행마다 정렬별 자기 자리를 사용자 지정 속성으로 갖고 있고, <code>top</code>이 선택된 정렬을 따릅니다. <code>top</code>이 트랜지션되므로 페이지는 매 프레임 다시 배치되고 행들이 새 자리로 미끄러집니다. 라디오 버튼과 <code>:has()</code>로, 코드 없이(<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>패드로 이동하기</b>: <code>navkeys="dpad"</code>는 설정 목록을 위아래로 다니며 좌우를 쓰는 슬라이더, 라디오 버튼, 드롭다운을 지나가고, Enter는 스위치를 바꿉니다. 미리보기와 도움말은 <code>:has()</code>로 응답하고 코드는 없습니다(<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>화면 분할 키보드</b>: 네 사람이 각자의 패드와 화면 키보드로 자기 보관함을 검색합니다. QWERTY, AZERTY, A부터 Z까지의 격자, 방향 패드에 맞춘 격자를 시스템 키보드 없이 모두 동시에 씁니다. 키보드는 저마다 주인의 화면 안에 머뭅니다(<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>앵커 위치 지정</b>: 모든 툴팁과 메뉴는 <code>position-area</code>로 자기 칸 옆에 놓이고, 가장자리에서는 <code>position-try-fallbacks</code>로 뒤집힙니다. 로그를 스크롤하면 꼬리표가 표시한 퀘스트를 따라가고, 퀘스트가 보이지 않으면 <code>position-visibility</code>로 숨습니다. 코드는 없습니다(<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
어느 언어에서나 <b>딱 맞는 텍스트</b>: <code>text-fit: shrink</code>는 라벨을 버튼에 맞을 만큼만 줄이고, <code>text-fit: grow</code>는 제목을 너비에 꽉 차게 키우고, Ruin만의 <code>text-fit: shrink box</code>는 도움말을 상자에 맞는 크기로 다시 줄바꿈합니다(<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ 라이브</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
ImGui처럼 쓰는 <b>즉시 모드</b>(<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ 라이브</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<code>ui!</code> 매크로와 데이터 바인딩을 쓰는 <b>유지형 위젯</b>(<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ 라이브</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
즉시 모드로 만든 <b>게임 에디터</b>: 트리, 드롭다운, 메뉴, 그리고 <a href="../../docs/properties.md">구조체로</a> 만든 속성 검사기(<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ 라이브</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
GPU의 시계로 도는 <b>키프레임과 트랜지션</b>. 다시 배치하는 것은 없습니다(<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>등록된 사용자 지정 속성</b>(<code>@property</code>)은 트랜지션과 애니메이션이 되므로 그라디언트의 각도나 고리의 진행이 매끄럽게 움직입니다(<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
원근감 있는 <b>3D 변형</b>. 돌아선 면은 숨습니다(<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>원근</b>: 3D로 돌린 표지는 모두 투영을 거쳐 바로 그리므로 제목과 그림이 어느 깊이에서나 선명합니다. 어디로 돌지는 선택된 표지 옆의 어느 자리에 있느냐에 따라 <code>:has()</code>와 형제 결합자로 정해지고, <code>transform</code> 트랜지션으로 그리로 미끄러집니다(<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D 뷰</b>: 요소의 상자가 자기 카메라를 갖고, Rust 몇 줄이 매 프레임 그 안에 고리, 호, 원반, 화살표를 어느 각도에서나 정확하게 투영해 그립니다. 클릭하면 그 아래의 도형이 선택되고, 호출 부호는 장면의 점에 꽂아 둔 평범한 마크업입니다(<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>빛을 받은 구와 캡슐</b>: 3D 뷰에서 구는 정확한 윤곽선을 하나의 빛에서 온 음영과 하이라이트가 담긴 그라디언트로 채운 것이고, 캡슐은 막대처럼 가로로 음영이 집니다. 작은 Rust 앱이 카페인의 원자와 결합을 뒤에서 앞으로 정렬해 매 프레임 그리고, 고른 원자 위의 라벨은 거기에 꽂아 둔 마크업입니다(<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>섬 전체를 지도 하나로</b>: 3D 뷰 하나가 중간 로딩 없이 해안에서 거리까지 이어집니다. Rust 앱이 섬을 만들어 GPU가 보관하는 모델로 넘기는데, 먼 곳은 거칠고 가까운 곳은 더 세밀합니다. 이름과 아이콘은 땅에 꽂아 둔 마크업으로 서로 자리를 내주고, 내비게이션은 길을 잘못 들면 다른 길을 찾습니다. 마우스, 손가락, 게임패드로 조작합니다(<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>팔 수 있는 땅</b>: 3D 뷰 속의 복셀 지형. 마칭 큐브로 표면을 구하므로 동굴과 돌출부가 있으면서도 매끄럽습니다. 파기, 쌓기, 다듬기는 손댄 부분만 다시 만듭니다(<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>가만히 있는 전리품 이름표</b>: 이름은 아이템이 떨어질 때 앱이 만들어 3D 뷰에서 그 위에 놓는 버튼입니다. 가장 가까운 빈자리를 잡고, 카메라가 영웅을 따라가도 그 자리를 지킵니다. 아이템을 주워도 다른 이름은 움직이지 않습니다. 배치하는 코드는 가져다 쓸 수 있는 작은 별도 파일입니다(<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>글자가 찍히는 비주얼 노벨</b>: 글자마다 자기 애니메이션 지연에 맞춰 나타나므로 찍히는 중인 줄에 드는 비용은 시계뿐이고, 등장인물은 글자가 자기를 움직이는 단어에 닿으면 반응합니다. 이야기도 마크업이며 영어, 독일어, 아랍어로 되어 있고, 고를 수 있는 대답과 두 가지 결말이 있습니다. 작은 Rust 앱이 읽습니다(<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>가려진 선은 흐리게</b>: 3D 뷰에서 채워진 구와 캡슐은 뒤의 선을 가립니다. Ruin은 선, 고리, 궤도를 시야에서 사라지는 곳에서 나누고 그 부분을 흐리게 그리므로 행성의 반대편과 그 뒤로 지나가는 궤도도 읽힙니다. 위성의 이름은 3D에 놓은 텍스트입니다(<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>clip-path 도형</b>: <code>polygon()</code>, <code>circle()</code>, <code>inset()</code>을 셰이더가 픽셀마다 정확히 계산하므로 어떤 크기에서나 선명하고 마스크가 없습니다. 엠블럼의 꼭짓점 열두 개는 등록된 사용자 지정 속성에 있어서 트랜지션으로 모양이 바뀝니다(<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>도킹</b>: 탭을 패널 가장자리로 끌면 나뉘고, 탭 사이로 끌면 거기에 쌓이고, 자기 패널 안으로 끌면 옮기고 크기를 바꿀 수 있는 창으로 뜹니다. 배치는 앱이 갖고 있는 값이고 텍스트 한 줄로 저장됩니다(<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>위젯 검사기</b>: 어느 Ruin 창에서나 Ctrl+Shift+W, C API를 쓰면 게임의 창에서도 됩니다. 요소를 고르면 상자, 쓰인 위치, 스타일, 캐스케이드, 애니메이션이 보입니다. 가장자리에 붙여 두거나 옮기고 크기를 바꿀 수 있는 창으로 띄우세요(<a href="../../docs/inspector.md">검사하기</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>여러분의 코드를 압니다.</b> Rust나 C로 만든 UI에서 검사기는 위젯마다 그것을 만든 줄을 보여 줍니다. 앱을 가리키면 따라오고, 줄을 클릭하면 편집기에서 열리고, 줄로 거르면 그 줄이 만든 것이 모두 나옵니다(<a href="../../docs/inspector.md#where-code-built-a-widget">코드 위치</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: 호출 한 번으로 모든 컨트롤의 스타일이 바뀝니다. 빽빽한 에디터에서 장면 위의 게임 HUD까지(<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ 라이브</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
요소로 쓰는 <b>Lottie</b> 애니메이션(<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ 라이브</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>배경 필터</b>: 움직이는 흐림과 채도(<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Rust로 쓴 효과</b>. 이름으로 등록하고 CSS에서 설정합니다: <code>effect: lightning</code>. 색, 개수, 범위는 사용자 지정 속성이고 트랜지션이 부드럽게 이어 줍니다(<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ 라이브</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>혼합 모드</b>: CSS의 <code>mix-blend-mode</code> 열여섯 가지 전부, multiply부터 luminosity까지, GPU와 CPU에서 똑같이(<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ 라이브</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## 원하는 방식으로 쓰기

처음이신가요? [시작하기](../../docs/start.md)에 이 방식마다 그대로 복사할 수 있는 완전한 프로그램이 있습니다.

**HTML과 CSS**. 고치는 대로 바로 다시 불러오고, Ruin이 지원하는 범위에서 웹 표준 CSS를 씁니다:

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

보려면 `menu.html`로 저장하고 `ruin` 명령으로 여세요. 명령은 [Rust](https://rustup.rs) 1.93 이상으로 설치합니다:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Linux에서는 먼저 libudev 헤더를 설치하세요(`apt install libudev-dev` 또는 `dnf install systemd-devel`). 창이 게임패드를 읽는 데 씁니다.

아무것도 설치하지 않고 [브라우저에서](https://azazel-labs.github.io/Ruin/playground/) 페이지를 고칠 수도 있습니다. Rust 앱에서는 한 줄이면 됩니다:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**즉시 모드**. Dear ImGui처럼 씁니다. 같은 UI를 만드는 프레임은 아무것도 바꾸지 않습니다:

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

**유지형 위젯**. 데이터를 따라가고, 실수는 컴파일할 때 잡힙니다:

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

## 내 엔진에 넣기

Unreal, Unity, Godot, Bevy, macroquad, Lumina용으로는 [릴리스마다](https://github.com/Azazel-Labs/Ruin/releases/latest) 내려받을 수 있는 플러그인이 있습니다. 압축을 풀고 게임 폴더를 지정해 `setup.bat`이나 `setup.sh`를 실행하세요. 필요하면 Rust를 설치하고, 소스에서 빌드한 뒤, 엔진이 찾는 곳에 플러그인을 넣어 줍니다.

- **Rust:** 크레이트는 `ruin` 하나. 창, GPU 렌더러, 쓰는 방식마다 feature로 켭니다. 켜지 않으면 GPU나 창 코드는 전혀 컴파일되지 않습니다.
- **직접 만든 렌더러:** Ruin의 디스플레이 리스트나 프레임마다의 변경분을 읽어 원하는 대로 그리세요.
- **C와 C++:** 라이브러리 하나를 링크하고, 프레임마다 한 번 부르고, 돌려준 것을 셰이더 하나로 그립니다. Dear ImGui와 같습니다. [`ruin.h`](../../crates/ruin-capi/include/ruin.h)는 생성된 것이고 CI에서 확인합니다.
- **C#과 Unity:** C API 전체의 P/Invoke 바인딩. 헤더와 함께 생성하고 CI에서 테스트합니다([문서](../../docs/csharp.md)). 페이지를 보여 주는 Unity 컴포넌트도 있습니다([예제](../../examples/unity/README.md)).
- **Lua:** 평범한 Lua 테이블을 보여 주는 페이지. LuaJIT과 LÖVE용이며 C API 전체를 씁니다([문서](../../docs/lua.md)).
- **Swift:** 페이지의 요소를 그 요소의 모든 것이 담긴 값 하나로 다룹니다. C API 전체 위에 만들었습니다([문서](../../docs/swift.md)). [Apple Watch 앱](../../examples/apple-watch/README.md)도 있습니다.
- **Python:** 창과 이미지. 값은 평범한 리스트, 딕셔너리, 데이터클래스이고, 페이지가 부르는 것에는 데코레이터를 씁니다([문서](../../docs/python.md)).
- **그 밖의 언어:** C API를 JSON 파일 하나에 기술해 두어 거기서 래퍼를 생성할 수 있습니다([안내](../../docs/other-languages.md)).
- **나만의 작성 방식:** 새로 만든 내용을 지난번 것과 맞춰 보는 기능이 Rust와 C에 공개되어 있어서, 게임이 자기만의 언어를 가질 수 있습니다. 예제는 HTML과 CSS를 Lua와 섞은 것입니다([가이드](../../docs/front-ends.md)).
- **Godot 4:** Godot의 `RenderingDevice`가 3D 장면 위에 그리는 `RuinView` 노드, 그리고 C#에서 같은 일을 하는 `RuinPage` ([예제](../../examples/godot/README.md)).
- **Bevy 0.20:** Bevy의 GPU 장치에서 그리는 `RuinPage` 컴포넌트. 클릭은 Bevy 이벤트로 옵니다([예제](../../examples/bevy/README.md)).
- **Unreal Engine 5:** [Ferreal](https://github.com/Azazel-Labs/Ferreal)로 Rust로 쓴 `URuinView`. Unreal의 GPU에서 Ruin의 셰이더가 그립니다([예제](../../examples/unreal/README.md)). C++만으로 된 플러그인은 대신 미리 빌드한 라이브러리를 쓰며 Rust가 필요 없습니다([방법](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** 창 위에 겹치거나 세계 안에 서 있는 페이지. C++ 엔진의 Vulkan 렌더러가 C API로 그리고, 셰이더는 Slang으로 되어 있습니다([예제](../../examples/lumina/README.md)).
- **macroquad 0.4:** 게임 루프에서 갱신하고 그리는 `RuinPage`. 컴퓨터, 브라우저, 휴대폰에서 돌아갑니다([예제](../../examples/macroquad/README.md)).
- **오디오 플러그인:** VST3나 CLAP 플러그인의 편집 화면이 되는 페이지. 음악 프로그램의 창 안에서, 플러그인 매개변수와 연결된 노브로([예제](../../examples/audio-plugin/README.md)).
- **임베디드 기기:** X11이나 Wayland가 있는 Linux에서 `window-software` feature는 CPU만으로 그리는 창을 엽니다. 빌드에 wgpu가 들어가지 않습니다. Rust 표준 라이브러리가 필요하므로 운영체제가 도는 보드용이고, 베어메탈 마이크로컨트롤러용은 아닙니다. 직접 쓴 GPU 셰이더로 그리는 canvas에는 여전히 GPU가 필요합니다.
- **데스크톱 없는 Linux:** 설치 프로그램, 키오스크, 제어 패널을 X11이나 Wayland 없이. `linux-console-kms` feature를 쓰면 페이지가 화면에 바로 나가고(KMS), 키보드, 마우스, 터치스크린은 Ruin이 직접 읽습니다([예제](../../examples/installer/README.md), [방법](../../docs/guide.md#on-linux-without-a-desktop)). 그 밖의 곳에서는 `ruin::paint::cpu::Renderer`로 메모리에 그리고 RGBA8 픽셀을 화면으로 복사하세요.
- **Linux 레트로 휴대용 게임기:** Anbernic 같은 기기를 위한 게임 런처입니다. CPU가 커널의 프레임버퍼에 바로 그리고, 기기의 버튼으로 조작합니다. 같은 프로세서를 갖춘 가상 머신이 매일 밤 플레이하지만, 실제 기기에서는 아직 돌려 보지 못했습니다([예제](../../examples/handheld/README.md)).
- **Linux 휴대폰:** Phosh나 Plasma Mobile을 쓰는 휴대폰에서 같은 창을, 그 휴대폰의 모양과 키보드로 띄웁니다. 매일 밤 가상 휴대폰에서 돌리지만, 실제 휴대폰에서는 아직 돌려 보지 못했습니다([예제](../../examples/linux-phone/README.md), [방법](../../docs/guide.md#a-linux-phone-app)).
- **터미널:** 같은 페이지를 글자, 테두리, 블록 문자로 그립니다. 마우스가 되고 SSH로도 됩니다. 이미지를 보여 주는 터미널이라면 진짜 픽셀로([예제](../../examples/terminal/README.md), [방법](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** 열다섯 개의 키 뒤에 한 장의 페이지가 있고, 키 사이는 가려집니다. 바뀐 곳만 USB로 보냅니다. Linux가 연결되어 있다고 믿는 가상 기기에서 돌아가고, 실제 기기에서는 아직 돌려 보지 않았습니다([예제](../../examples/streamdeck/README.md)).
- **Nintendo DS:** 화면마다 페이지가 하나씩 있고 스타일러스로 두드리는 실로폰. 페이지를 [미리 컴파일](../../examples/small/README.md)해 239 KB입니다. 매일 밤 에뮬레이터가 그림과 소리까지 연주하고, 실제 게임기에서는 아직 돌려 보지 않았습니다([예제](../../examples/nds/README.md)).
- **Nintendo 3DS:** Ruin 전체가 돌아갑니다. CPU로 그리고, 게임기의 그래픽 칩이 두 화면에 띄우며, 위쪽 화면은 입체입니다. 매일 밤 에뮬레이터가 플레이하고, 실제 게임기에서는 아직 돌려 보지 않았습니다([예제](../../examples/3ds/README.md)).
- **PS Vita:** Ruin 전체가 돌아갑니다. CPU로 그리고, 미끄러지거나 커지는 그림은 게임기의 그래픽 칩에 맡깁니다. 매일 밤 에뮬레이터가 플레이하고, 실제 게임기에서는 아직 돌려 보지 않았습니다([예제](../../examples/vita/README.md)).
- **Sony PSP:** 2004년에 나온 게임기에서 Ruin 전체가 돌아갑니다. 매일 밤 에뮬레이터가 플레이하고, 실제 게임기에서는 아직 돌려 보지 않았습니다([예제](../../examples/psp/README.md)).
- **스마트 안경:** 눈앞의 풍경 위에 빛으로 뜨는 페이지. Meta Ray-Ban Display(다운로드 70 KB)와, Ruin이 휴대폰에서 그린 그림을 보여 주는 Even Realities G2에서. 안경 크기로 맞춘 Chrome과 Even의 시뮬레이터에서 돌아가고, 실제 안경에서는 아직 돌려 보지 않았습니다([예제](../../examples/glasses/README.md)).
- **Playdate:** Ruin을 통째로 담기에는 너무 작은 게임기라서 [페이지를 미리 컴파일하고](../../examples/small/README.md), Ruin의 플렉스박스 레이아웃과 작은 그리기 코드가 66 KB로 보여 줍니다. Panic의 시뮬레이터에서 돌아가고, Playdate에서는 아직 돌려 보지 않았습니다([예제](../../examples/playdate/README.md)).
- **Game Boy Advance:** 같은 방식으로 91 KB, 초당 60프레임. 매일 밤 에뮬레이터가 플레이하고, 실제 게임기에서는 아직 돌려 보지 않았습니다([예제](../../examples/gba/README.md)).
- **Analogue Pocket:** 같은 방식으로, 320×240에 16비트 컬러, openfpgaOS 위에서. 매일 밤 에뮬레이터가 플레이하고, 실제 Pocket에서는 아직 돌려 보지 않았습니다([예제](../../examples/pocket/README.md)).
- **ESP32-C3:** 메모리 400 KB에 운영체제도 없는 칩의 터치스크린. 같은 방식으로 약 125 KB입니다. 매일 밤 Espressif의 에뮬레이터에서 돌고, 실제 ESP32-C3에서는 아직 돌려 보지 않았습니다([예제](../../examples/esp32/README.md)).
- **ESP32:** 같은 온도 조절기가 2026년 12월 29일부터 실제 보드에서 돌아갑니다. ESP32-2432S028R, 이른바 "값싼 노란 디스플레이"입니다. 320×240 터치스크린 전체를 16비트 색으로 1초에 61번 새로 그릴 수 있습니다([무엇에서 돌렸고 무엇을 쟀는지](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** 같은 방식으로, 64 KB도 안 되는 크기로(그중 Ruin이 29 KB), 버튼 네 개가 달린 끼우는 화면에. 바뀔 때마다 칩의 에뮬레이터에서 돌려 보지만, 진짜 Pico에서는 아직 돌려 보지 않았습니다([예제](../../examples/pico/README.md)).
- **Flipper Zero:** 켜지거나 꺼지기만 하는 128×64 픽셀의 주사위 게임. 같은 방식으로 72 KB입니다. 매일 밤 에뮬레이터가 플레이하고, 실제 기기에서는 아직 돌려 보지 않았습니다([예제](../../examples/flipper/README.md)).
- **TI-89:** 1998년에 나온 그래프 계산기에 띄운 주기율표. 68000 프로세서와 256 KB 메모리에 맞춰 같은 방식으로 만들었습니다. 매일 밤 에뮬레이터가 돌려 보고, 실제 계산기에서는 아직 돌려 보지 않았습니다([예제](../../examples/calculator/README.md)).
- **NumWorks:** 컬러 화면 그래프 계산기에서 기말고사에 몇 점이 필요한지 알려 줍니다. 같은 방식으로 66 KB입니다. 매일 밤 NumWorks의 자체 시뮬레이터가 돌려 보고, 실제 계산기에서는 아직 돌려 보지 않았습니다([예제](../../examples/numworks/README.md)).
- **전자종이:** 7.5인치 패널의 집안 대시보드. 새로 고치는 사이에 잠자는 배터리 구동 ESP32-C3를 위해 같은 방식으로 만들었습니다. Ruin은 패널의 몇 안 되는 잉크로 그리고 바뀐 것만 새로 고칩니다. 시뮬레이터에서 돌아가고, 실제 패널에서는 아직 돌려 보지 않았습니다([예제](../../examples/epaper/README.md), [방법](../../docs/guide.md#electronic-paper)).
- **전자책 단말기:** reMarkable과 Kobo 신형을 위한 독서 앱. 페이지는 번쩍임 없이 한 번의 새로 고침으로 넘어가고, 버튼은 먼저 흑백으로 반응합니다. 제조사의 시스템을 그대로 올린 reMarkable 2 에뮬레이션에서 돌아가고, 실제 기기에서는 아직 돌려 보지 않았습니다. Kobo는 에뮬레이터가 없어서 컴파일만 해 봤습니다([예제](../../examples/ereader/README.md)).
- **움직이는 전자종이:** 손가락 아래에서 스크롤되고 그대로 미끄러져 가는 M5Stack PaperS3용 장보기 목록. 프로그램이 패널을 직접 다루므로 잉크 점 하나하나가 새로 고침을 기다리지 않고 어디서든 바로 방향을 바꿉니다. 시뮬레이션한 패널에서 돌아가고, 실물에서는 아직 돌려 보지 않았습니다([예제](../../examples/papers3/README.md)).
- **Pebble Time 2:** 같은 방식으로, 터치가 되는 시계 앱을 57 KB로. Pebble의 에뮬레이터에서 돌아가고, 시계에서는 아직 돌려 보지 않았습니다([예제](../../examples/pebble/README.md)).
- **Apple Watch:** SwiftUI 앱 안의 페이지. Apple Watch는 앱에 Metal을 주지 않으므로 CPU로 그리고, 용두로 스크롤합니다. Apple의 시뮬레이터에서는 돌려 봤지만 시계에서는 아직입니다([예제](../../examples/apple-watch/README.md)).
- **Android TV와 Google TV:** 볼거리를 보여 주고 틀어 주는 리모컨용 앱. 매일 밤 Google의 TV 에뮬레이터에서 돌고, 실제 TV에서는 아직 돌려 보지 않았습니다([예제](../../examples/tv/README.md), [방법](../../docs/guide.md#a-tv)).
- **Apple TV:** 같은 앱을 리모컨의 버튼으로, 또 터치 표면에서 쓸고 튕기고 원을 그려서 씁니다. 매일 밤 Apple의 시뮬레이터에서 버튼을 눌러 보고, 거기서는 CPU가 그립니다. Apple TV의 GPU로 그리는 것과 실제 리모컨에서 쓸어 넘기는 것은 아직 해 보지 않았습니다([예제](../../examples/tv/README.md#on-an-apple-tv)).
- **플랫폼:** CI는 Windows(x86-64와 ARM), macOS(Apple 실리콘과 Intel), Linux(x86-64, 64비트와 32비트 ARM, glibc와 musl), 웹에서 Ruin을 테스트합니다. 매일 밤 iPhone과 Apple TV 시뮬레이터, 그리고 Android의 시계, 자동차, TV 에뮬레이터에서 앱도 돌려 봅니다. RISC-V Linux와 FreeBSD에서는 컴파일되는지만 확인합니다. Ruin은 [Android](../../examples/android/README.md)와 [iPhone](../../examples/ios/README.md)에서 휴대폰다운 모습의 앱 전체를 그릴 수 있고, [Wear OS 시계](../../examples/wear/README.md)와 [자동차 화면](../../examples/car/README.md)에서도 그릴 수 있습니다. iPhone 앱은 iPad에서도, [Apple Vision Pro](../../docs/guide.md#an-ios-app)의 창에서도 열립니다. 거기서는 Apple의 시뮬레이터로 돌려 봤고, 실제 Vision Pro에서는 아직입니다.
- **HarmonyOS:** Android가 전혀 들어 있지 않은, 이 시스템 고유의 앱입니다. 페이지가 터치를 받고 휴대폰의 키보드, 글꼴, 이모지, 다크 모드를 씁니다. HarmonyOS의 바탕이 되는 오픈 소스 시스템인 OpenHarmony의 에뮬레이터에서 돌아가고, Huawei 휴대폰에서는 아직 돌려 보지 않았습니다([예제](../../examples/harmony/README.md)).
- **웹:** 같은 렌더러를 WebAssembly로. WebGPU나 WebGL 2로 돌고, 둘 다 없으면 CPU로 돕니다([플레이그라운드](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** 값싼 버튼식 휴대폰에서 쓰는 시장 노점의 계산대. 이 휴대폰의 앱은 서버의 브라우저에서 돌고, 서버가 휴대폰에 무엇을 그릴지 보내 줍니다. 페이지와 키는 Ruin이 WebAssembly로 맡고, 브라우저의 글자와 상자가 240×320과 128×160으로 보여 줍니다. 그 휴대폰처럼 설정한 Chrome에서 돌아가고, Cloud Phone에서는 아직 돌려 보지 않았습니다([예제](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md)는 직접 만든 엔진에 Ruin을 넣는 과정을, [`docs/input.md`](../../docs/input.md)는 입력을 연결하는 과정을 차근차근 설명합니다.

엔진 다섯 곳에서. 페이지는 Ruin이 그리고, 나머지는 게임이 합니다:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, Third Person 템플릿 위에</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, Boat Attack 위에</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, Third Person Shooter 데모 위에</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, Alien Cake Addict 위에</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, 페이지가 세계 안에서 자신이 따라가는 태양계 모형 뒤에 서 있습니다</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
다시 <b>Lumina</b>, 작은 게임의 HUD와 일시 정지 메뉴</td></tr>
</table>

처음 네 데모는 각각 만든 사람의 것입니다. 누구의 것인지, 어떤 라이선스인지, 페이지를 어떻게 얹는지는 예제마다 README에 적혀 있습니다.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## 게임의 메시로 만든 실물 같은 컨트롤

페이지의 컨트롤이 꼭 페이지 위에 있을 필요는 없습니다. Unreal 예제인 [Cold Berth](../../examples/unreal/README.md#cold-berth)에서 상점은 홀로그램이고, 컨트롤 가운데 둘은 카운터 위의 물건입니다. 홀로그램을 어둡게 하는 레버와 구매하는 커다란 버튼이죠.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

레버와 버튼은 Unreal의 메시라서 Unreal의 빛과 그림자를 받습니다. 동시에 상점의 HTML에서는 평범한 슬라이더와 평범한 버튼입니다:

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

- **컨트롤은 Ruin이 맡습니다.** `appearance: host(...)`는 거기에 아무것도 칠하지 말라고 알려 줍니다. 그래도 Ruin은 슬라이더의 값을 지키고, 올리기, 누르기, 포커스, 마우스, 게임패드를 처리하고, 버튼이 눌리면 게임을 부릅니다.
- **물체는 Unreal이 맡습니다.** 슬라이더 값이 바뀌면 레버가 움직이고, 마우스로 메시를 직접 잡을 수 있습니다.
- **느낌은 CSS가 맡습니다.** 버튼이 얼마나 빨리 들어가는지, 포커스를 받거나 눌리거나 너무 비쌀 때 어떻게 빛나는지는 트랜지션이 걸린 사용자 지정 속성이고, 바뀌는 대로 Unreal이 읽습니다.

조종사의 등줄기를 따라 난 불빛도 같은 방식입니다. 옷에 달린 메시를, 체력을 보여 주는 페이지가 밝힙니다. [직접 만드는 데](../../examples/unreal/README.md#controls-the-game-draws)는 컴포넌트 하나와 C++ 몇 줄이면 되고, [어떤 엔진이든](../../docs/engines.md#controls-the-engine-draws) Ruin의 API로 똑같이 할 수 있습니다.

<a id="on-devices-large-and-small"></a>

## 크고 작은 기기에서

작은 것들, 휴대폰, 시계, 자동차, TV, 전자책 단말기, 헤드셋, 안경. 저마다 자기 에뮬레이터나 시뮬레이터에서 녹화했고, Meta의 안경과 Cloud Phone은 그 크기로 맞춘 Chrome에서 녹화했습니다:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux 레트로 휴대용 게임기</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>전자종이</b></td>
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
<b>Linux 휴대폰</b></td>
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
<b>Android TV와 Google TV</b>. 같은 앱이 Apple TV에서도 돌아갑니다</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, iPhone 예제가 그대로 열립니다</td>
</tr>
</table>

터미널에서도. 먼저 글자로, 그다음에는 일부 터미널이 보여 줄 수 있는 픽셀로. 프로그램은 SSH 너머 다른 컴퓨터에 있어도 됩니다:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

데스크톱이 아예 없는 Linux에서도. 화면 전체와 키보드와 마우스가 모두 페이지의 것입니다:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

나만의 앱을 시작하려면:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## 뻘짓 모음

아무도 이런 걸 필요로 하지 않았습니다. 그래도 하나하나 HTML과 CSS로 쓴 페이지에서 시작하고, 여기에 가짜 시안은 없습니다.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>자기 설정 창에서 쓰러지는 보스</b>: 당신은 마우스 포인터이고, 거인은 팔이 달린 환경설정 창입니다. 기어올라 <code>Armor</code>의 체크를 풀고 <code>Target</code>을 <code>Itself</code>로 바꾸세요. 몸을 흔들어 실행 취소로 버티지만, 자기 주먹을 세 번 맞고 나면 <code>Size</code>를 끌어내려 당신만 하게 줄일 수 있습니다. 몸에 달린 컨트롤은 Unreal Engine 5 안에서 전부 진짜로 작동하고, 플레이하는 것은 봇입니다. 재미로 해 본 곁다리 프로젝트라 다운로드는 없습니다.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>발가락을 찧을 것 같은 저장 메뉴</b>: 덱과 카세트와 라벨기는 웹페이지이고, Unreal이 그 위의 키, 글자, 릴을 하나하나 단단하고 빛을 받는 물건으로 만듭니다. 키의 두께와 눌리는 깊이는 사용자 지정 속성 <code>--depth</code>와 <code>--lift</code>이고, 누르는 것은 그냥 <code>:active</code>입니다. 카드에 다른 CSS를 입력하면 입력하는 대로 키가 바뀝니다. 네, 되감아야 합니다(<a href="../../examples/unreal/README.md#magpie">예제</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>반딧불이 4만 마리, 메뉴 하나</b>: 페이지에는 여느 페이지처럼 버튼, 슬라이더, 호버 스타일이 있지만 한 번도 그려지지 않습니다. 그림으로조차요. Unreal이 Ruin에게 글자와 선이 어디 있는지 묻고, 반딧불이는 저마다 그 위의 제자리로 날아갑니다(<a href="../../examples/unreal/README.md#fireflies">예제</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ 라이브</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89에서 Flexbox</b>. 1998년에 나온 그래프 계산기입니다. 키 하나에 1.2초가 걸립니다. 화학 시간은 더 오래 걸립니다.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>키 열다섯 개 뒤의 페이지 하나</b>: 누군가는 Stream Deck을 봅니다. 우리는 철창 너머의 아주 작은 모니터를 봤습니다.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>안경 없는 3D CSS</b>: Nintendo 3DS의 슬라이더를 올리면 고른 것이 항구 앞에 섭니다.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>전자종이에서 부드러운 스크롤</b>. 종이는 가만히 있고 싶어 했지만, 프로그램이 잉크 점 하나하나를 직접 밀고 다닙니다.</td></tr>
</table>

마지막 네 가지는 지금까지 에뮬레이터와 시뮬레이터, 그리고 Linux가 진짜라고 믿는 가상 Stream Deck에서만 돌려 봤습니다. 하나 갖고 계신가요? [어땠는지 알려 주세요](#tried-by-humans). 더 심한 것을 망가뜨려 보셨다면 [Discord에서 보여 주세요](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## 모두를 위한 UI

누군가 읽을 수도, 닿을 수도, 들을 수도 없는 메뉴는 잠긴 문입니다. 오늘 그 문을 여는 것(모두 테스트가 뒷받침합니다)과 아직 열지 못하는 것을 적었습니다.

- 🔊 **화면 낭독기.** 모든 페이지는 무엇이 있는지 말해 줍니다. 이름, 역할, 값, 표, 그리고 방금 바뀐 것까지. 테스트는 이 모두를 Chrome의 접근성 트리에서 찾아보고, Unity, Unreal, Bevy에 무엇이 전달되는지도 확인합니다. 진짜 화면 낭독기인 Orca가 Linux의 Ruin 창과 Chrome에서 페이지를 소리 내어 읽었습니다.
- ⌨️ **마우스가 없어도 됩니다.** Tab, 화살표 키, 게임패드로 컨트롤 사이를 오가고, 화면을 나눠 쓰는 플레이어는 저마다 자기 포커스를 가집니다.
- 🌍 **플레이어의 언어로.** 페이지의 `{{t('menu.start')}}`가 코드에 낱말을 묻고, 페이지는 실행 중에 언어를 바꿉니다. 같은 페이지가 오른쪽에서 왼쪽으로도 흐르고, 세로로도 쓸 수 있으며, 더 긴 번역이 들어가도록 글자가 줄어들 수도 있습니다. [방법](../../docs/localization.md)
- 🎚️ **플레이어 자신의 설정.** 시스템에 움직임을 줄이거나 대비를 높여 달라고 한 사람의 뜻은 브라우저에서처럼 전해집니다. `@media (prefers-reduced-motion: reduce)`는 Ruin의 창에서도 웹에서도 작동합니다. 창은 원하는 글자 크기도 알고 있습니다.
- 🔎 **출시 전 점검.** `ruin check --access`가 이름 없는 컨트롤, 너무 흐린 글자, 너무 작은 버튼을 찾아냅니다.

**아직 없는 것:** macroquad, Lumina, 오디오 플러그인, 콘솔에서의 화면 낭독기, 번역의 복수형과 날짜, 그리고 Windows의 대비 테마.

**아직 써 보지 않은 것:** 우리가 직접 들어 본 화면 낭독기는 Orca뿐입니다. Godot의 낭독기에도 페이지 내용이 전달되지만, 거기서 페이지를 읽는 테스트는 없습니다. NVDA, 내레이터, VoiceOver, TalkBack, 스위치, 점자 디스플레이를 쓰신다면 [어땠는지 알려 주세요](#tried-by-humans). 좋겠거니 짐작하느니 나쁘다는 말을 듣는 편이 낫습니다.

<a id="tried-by-humans"></a>

## 사람이 써 봤습니다

테스트는 Ruin이 어딘가에서 돌아간다는 것은 말해 주지만, 거기서 정말 좋은지는 말해 주지 못합니다. 그래서 사람들이 평가합니다. 이 가운데 어딘가에서 써 보셨나요? 그 아래 파란 글자를 클릭해서 어땠는지 알려 주세요. 별을 클릭하면 그곳의 리뷰가 열립니다:

<table>
<tr>
<td rowspan="2"><b>🖥️ 컴퓨터</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>데스크톱 없는 Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 휴대폰과 태블릿</b></td>
<td nowrap>Android 앱<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone 또는 iPad 앱<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux 휴대폰<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS 앱<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 웹</b></td>
<td nowrap>컴퓨터의 브라우저<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>휴대폰이나 태블릿의 브라우저<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 게임 엔진</b></td>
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
<td nowrap>직접 만든 엔진<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 다른 언어</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua 또는 LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>엔진 없이 C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 다른 프로그램 안에서</b></td>
<td nowrap>오디오 플러그인<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>터미널<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>OBS 오버레이<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 TV</b></td>
<td nowrap>Android TV 또는 Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 전자책 단말기</b></td>
<td nowrap>reMarkable 또는 Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ 시계와 자동차</b></td>
<td nowrap>Wear OS 시계<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive 자동차<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 헤드셋</b></td>
<td nowrap>VR 헤드셋의 브라우저<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 스마트 안경</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 휴대용 게임기</b></td>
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
<td nowrap>Linux 레트로 휴대용 게임기<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ 아주 작은 것들</b></td>
<td nowrap>임베디드 Linux 기기<br>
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
<td nowrap>전자종이<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet*(실물에서는 아직)은 Ruin이 거기서 돌아 봤더라도 에뮬레이터, 시뮬레이터, 가상 머신에서뿐이라는 뜻입니다. 거기서 처음으로 평가하는 사람이 그것을 바꿉니다.

계정마다 곳에 따라 한 번씩, 가장 최근 평가를 여섯 달 동안 셉니다. 좋은 말도 나쁜 말도 [모두 읽어 보세요](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating). [같은 표를 글로 적은 것](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md)도 있습니다.

<a id="fast-and-measured"></a>

## 빠르고, 재어 봤습니다

한 프레임을 다 그리는 데 얼마나 걸릴까요? **CPU 모드**에서는 릴리스마다 CI가 Linux 컴퓨터 한 대에서 모든 장면을 돌립니다. Ruin은 CPU에서 바로 그립니다. Dear ImGui, egui, RmlUi는 그 CPU에서 소프트웨어 그래픽 드라이버를 씁니다. 러너의 CPU는 릴리스마다 달라질 수 있습니다.

칸마다 최신 중앙값(마이크로초)과, 그 줄에서 가장 빠른 시간에 비해 얼마나 걸렸는지가 나옵니다. **1×가 가장 빠릅니다. 2×는 두 배 걸립니다.** 차이가 커질수록 배수의 색이 초록에서 노랑으로 바뀝니다. 아래 선은 그 라이브러리가 릴리스마다 어떻게 변했는지 보여 줍니다. 내려갈수록 빠릅니다. 줄표는 결과가 없다는 뜻입니다. **Nothing changed** (바뀐 것 없음) 줄에는 배수가 없습니다. Ruin은 바뀐 것이 있는지 살펴보고, 없으면 아무것도 그리지 않습니다.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

[성능 기록](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title)에서 **Version** 을 고르면 릴리스를 찾아볼 수 있고, **Hardware** 를 고르면 같은 구성에서 릴리스끼리 비교할 수 있습니다. [장면마다 어떻게 재는지](../../bench/README.md#completed-rendering-and-the-software-fallback)와 [프레임을 준비하는 CPU 시간](../../bench/README.md#frame-preparation)도 보세요.

**GPU 모드도 곧 나옵니다.** [프로파일링용 Linux PC](../../bench/README.md#gpu-mode)는 아직 조립하지 않았습니다. 프레임을 업데이트하고 화면 밖에서 그리는 시간은, 바뀐 것이 [화면에](../../bench/README.md#comparing-pages-on-screen) 보일 때까지 기다리는 시간과 따로 잴 것입니다.

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## 웹 표준

브라우저 제조사들은 웹 표준을 위한 테스트 모음 [web-platform-tests](https://github.com/web-platform-tests/wpt)를 함께 씁니다. Ruin은 그 가운데 JavaScript가 필요 없는 CSS 테스트를 돌립니다. 테스트마다 페이지 하나가 더 단순한 CSS로 쓴 두 번째 페이지와 픽셀 하나까지 똑같이 나와야 합니다. 2027년 1월 1일에 Ruin은 **21,317개 중 16,166개**, 76%를 통과했습니다. 플렉스박스는 933개 중 827개, 배경은 487개 중 395개, 그리드는 1,678개 중 1,378개입니다. 테스트는 CSS 전체를 다루므로 페이지 나눔처럼 Ruin에 없는 것도 포함됩니다.

[CSS 분야별 결과](https://azazel-labs.github.io/Ruin/conform/#standards)는 `main`이 바뀔 때마다 새로 돌린 것이고, 통과하던 테스트가 통과하지 못하면 매일 밤의 검사가 실패합니다.

[호환성 보고서](https://azazel-labs.github.io/Ruin/conform/#compatibility)에는 W3C가 정의한 모든 CSS 속성, 선택자, at 규칙, 함수와 함께 Ruin이 지원하는지, 주요 브라우저가 모두 지원하는지가 나와 있습니다.

<a id="learn-more"></a>

## 더 알아보기

- [시작하기](../../docs/start.md): 빈 폴더에서 UI가 작동하는 창까지, 그리고 어떤 작성 방식을 고르면 좋은지.
- [API 문서](https://docs.rs/ruin): 모든 Rust 타입과 메서드를 예제와 함께.
- [모든 문서](../../docs/README.md), 주제별로.
- [Ruin 사용하기](../../docs/guide.md): Rust API, 즉시 모드, 위젯, 데이터 바인딩, 효과, C에서 넣어 쓰기, 개발 도구.
- [설계](../../docs/design.md): 계획, 지원하는 CSS 범위, 지금 브라우저와 다른 점.
- [엔진](../../docs/engines.md), [3D 세계 속의 페이지](../../docs/world.md), [입력](../../docs/input.md), [스레드와 작업](../../docs/jobs.md), [검사기](../../docs/inspector.md), [현지화](../../docs/localization.md).
- [변경 기록](../../CHANGELOG.md).
- [기여하기](../../CONTRIBUTING.md), 그리고 비공개로 [보안 문제 알리기](../../SECURITY.md).
- 질문, 아이디어, 직접 만든 것이 있다면 [Discord에 인사하러 오세요](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## 라이선스

[MIT-0](../../LICENSE): 무엇에든 쓰세요. 출처를 밝히지 않아도 됩니다. 그래도 게임 크레딧에 Ruin을 적고 싶다면 [프레스 키트](https://azazel-labs.github.io/Ruin/press/)에 로고와 붙여 넣을 문구가 있습니다.

내장된 Inter 글꼴은 SIL Open Font License를 따르며([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), 수식에 쓰는 STIX Two Math도 같습니다([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). 레이아웃 테스트 페이지는 Taffy의 것으로 Taffy의 MIT 라이선스를 따르고([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), 거기 쓰인 Ahem 글꼴은 퍼블릭 도메인입니다([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). 나머지는 [Notices.md](../../Notices.md)에 있습니다.
