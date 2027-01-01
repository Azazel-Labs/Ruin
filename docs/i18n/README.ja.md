<!-- From README.md 651c4805eb455521b33d26290919225569d222c0, 2027-01-01. Correct the words here freely; scripts/readme_languages.py keeps them when README.md changes. -->

<!-- languages -->
<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="README.zh-Hans.md">简体中文</a> ·
  <a href="README.zh-Hant.md">繁體中文</a> ·
  <b>日本語</b> ·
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

> このページは 2027-01-01 時点の[英語版 README](../../README.md) を機械翻訳したものです。内容が異なる場合は英語版が正しいものとします。誤りを見つけたら[お知らせください](https://github.com/Azazel-Labs/Ruin/issues)。このページを直接直していただいてもかまいません。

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

<h3 align="center">ゲーム、アプリ、ガジェットのための UI。GPU、CPU、tinyU。描き直すのは変わったところだけ。Web のように、imgui のように、あるいは Slate（っぽく）書けます。ゲームスレッドやメインスレッドで動かす必要はなく、描画は GPU、GPU がなければ CPU。とにかく速い。</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>ブラウザーで試す</b></a> ·
  <a href="#how-it-works-by-a-button">しくみを映画で</a> ·
  <a href="#see-it-in-action">動いているところを見る</a> ·
  <a href="#write-it-your-way">好きな書き方で</a> ·
  <a href="#put-it-in-your-engine">エンジンに組み込む</a> ·
  <a href="#ui-for-everybody">みんなのための UI</a> ·
  <a href="#tried-by-humans">人間が試しました</a> ·
  <a href="#fast-and-measured">速さ</a> ·
  <a href="#web-standards">Web 標準</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">プレスキット</a>
</p>

**Ruin** は、ゲームとアプリのための UI システムです。HTML と CSS でも、即時モードの Rust でも、保持型ウィジェットでも、1 つのページに 3 つ全部でも書けます。Ruin は CSS のルールどおりにページをレイアウトし、GPU で描画し、その後は変化に必要な仕事だけをします。ホバーなら描き直すのはボタン 1 つ、カウンターなら組み直すのはテキスト 1 行、何も変わらないフレームのコストは 1 マイクロ秒にも遠く及びません。

できないことも、はっきり教えてくれます。無視したプロパティも、読み取れなかった値も、行と列と直し方の付いた診断になります。だからあなたも（[あなたのコーディングエージェント](../../llms.txt)も）、何が使えるのかを推測ではなく、教えてもらって知ることができます。

<a id="who-and-why"></a>

## 誰が、なぜ???

どうも、[Nick](https://www.nickdarnell.com/) です。人間です。あなたの UI を *Ruin*（台無しに）したいと思っています。ゲーム業界に 20 年ほどいて、ソフトウェアを（手で）書いてきました。そのほとんどの時間は、ひたすら UI を書いていました。少なくとも 10 年は Epic Games にいて、そのかなりの部分を Slate の開発と UMG の生みの親としての仕事に使いました。ゲームのような複雑なプロジェクトを作ったことがあるなら、UI システムが最低でも 2 つ以上になってしまうのはご存じでしょう。Unreal には Slate + SlateIM + UMG、Canvas UI、Motion Graphics、それに WebView があります。別々の UI システムがこんなにたくさん。たいていのゲームは、ゲーム用の UI に何かを使い、デバッグやエディターの UI には dear imgui を使うことになります。アプリも似たような話ですが、少し違います。どこでも動いて、ネイティブに感じられること、です。

このプロジェクトのためにプロトタイプをいくつも作り、[Glyphux](https://github.com/Azazel-Labs/Glyphux) のような小さな部品は残しましたが、最終的にはスタイリングの土台に HTML/CSS を使うことに決めました。拡張できますし、正直なところ、Web 上のあらゆる情報を視覚的に伝える方法を考えるために、これほど人間の労力と議論が注がれたものはほかにほとんどありません。それ以外のものは、もっと出来が悪くて、もっと押しつけがましいバージョンになるだけです。

でも、webview や libRocket のようなもの「だけ」で終わらせたら、いずれほかの用途のために別の UI システムを横に置くことになる、ただの UI エンジンがまた 1 つ増えるだけです。

というわけで、こうなりました。あなたのゲームやアプリに必要な、最後の UI システムを作ってみます。デバッグ UI が要る？ 任せて。3D ミニマップ？ 任せて。凝ったスタイルの UI？ 任せて。どこでも動く？ 任せて。速い？ 任せて。世界中の言語で使える？ 任せて。強力な内蔵デバッグツール、ウィジェットリフレクター、スタイルデバッガー、フレームを調べるタイムラインレコーダー？ 任せて。組み込み機器の UI は？ 電子書籍リーダーは？ VR は？ 車の UI は？ 任せて。

さあ、一緒に UI を永遠に *Ruin* しましょう。

待って、もうひとつ。UI で直すな、*Ruin* it.

**新着情報**を絵で。最新の 3 つです。[すべてのリリースノート](https://azazel-labs.github.io/Ruin/notes/)もあります。

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## なぜ Ruin なのか

HUD も、デバッグパネルも、エディターも、アプリも、出荷先がどこでも、UI システムは 1 つ。

| | 動く場所 |
|---|---|
| 🖥️ **パソコン** | Windows、macOS、Linux。キオスクやインストーラー向けに、[デスクトップがまったくない Linux](../../examples/installer/README.md) でも |
| 📱 **スマートフォンとタブレット** | [Android](../../docs/guide.md#an-android-app) と [iOS](../../docs/guide.md#an-ios-app)。キーボード、クリップボード、フォント、文字サイズはシステムのもの。[HarmonyOS](../../examples/harmony/README.md) でも（クリップボードだけはまだ）。Phosh や Plasma Mobile を載せた、[Linux そのものが動くスマートフォン](../../examples/linux-phone/README.md)でも |
| 🌐 **Web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/)。WebGPU か WebGL 2 で、どちらもなければ CPU で。Cloud Phone のサーバーからアプリを受け取る[ボタン式の携帯電話](../../examples/cloud-phone/README.md)でも |
| 🎮 **ゲームエンジン** | [Unreal](../../examples/unreal/README.md)、[Unity](../../examples/unity/README.md)、[Godot](../../examples/godot/README.md)、[Bevy](../../examples/bevy/README.md)、[Lumina](../../examples/lumina/README.md)、[macroquad](../../examples/macroquad/README.md)、または[自作のエンジン](../../docs/engines.md)。Rust からも C からも |
| 📺 **テレビ** | [Android TV、Google TV](../../examples/tv/README.md) と [Apple TV](../../examples/tv/README.md#on-an-apple-tv)。ソファから、リモコンで |
| 📖 **電子書籍リーダー** | [reMarkable と Kobo](../../examples/ereader/README.md)。タッチで、電子インクの 16 階調のグレーで |
| ⌚ **腕時計と車** | [Wear OS](../../examples/wear/README.md)、[Apple Watch](../../examples/apple-watch/README.md)、[Android Automotive](../../examples/car/README.md)。タッチ、リューズ、車のつまみで |
| 🥽 **ヘッドセット** | [ブラウザーの VR](../../docs/guide.md#in-a-headset) はコントローラー、手、頭の向きで。[Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro) ではウィンドウの中の iPad アプリを、視線とつまむ動きで |
| 👓 **スマートグラス** | [Meta Ray-Ban Display と Even Realities G2](../../examples/glasses/README.md)。後ろに何もない細い光の線で、スワイプと、つまむ動作かタップで |
| 🎹 **オーディオプラグイン** | [VST3 と CLAP](../../examples/audio-plugin/README.md)。音楽ソフト自身のウィンドウの中で、つまみはプラグインのパラメーターに連動 |
| 📟 **ターミナル** | [文字で](../../examples/terminal/README.md)、または画像を表示できるターミナルなら本物のピクセルで。SSH 越しでも |
| 👾 **携帯ゲーム機** | [Nintendo DS](../../examples/nds/README.md) は 2 つの画面それぞれにページを出し、タッチペンで。[Nintendo 3DS](../../examples/3ds/README.md) は上の画面が本物の立体表示。[PS Vita](../../examples/vita/README.md) はタッチでもボタンでも。[PSP](../../examples/psp/README.md)、そして [Anbernic など Linux で動くもの](../../examples/handheld/README.md)も。本体のボタンで操作し、デスクトップも GPU も不要 |
| 🎛️ **Stream Deck** | [すべてのキーの後ろに 1 枚のページ](../../examples/streamdeck/README.md)。絵はキーからキーへと続き、変わったところだけを USB で送ります |
| 🕹️ **ちいさなもの** | [Playdate](../../examples/playdate/README.md)、[Game Boy Advance](../../examples/gba/README.md)、[Analogue Pocket](../../examples/pocket/README.md)、[ESP32](../../examples/esp32/README.md)、[Raspberry Pi Pico](../../examples/pico/README.md)、[Flipper Zero](../../examples/flipper/README.md)、[Pebble](../../examples/pebble/README.md)、[TI-89](../../examples/calculator/README.md)、[NumWorks](../../examples/numworks/README.md)、そして電子ペーパー（[電池で眠る](../../examples/epaper/README.md)ものも、[指で動かす](../../examples/papers3/README.md)ものも）。ページは前もってコンパイルされ、プログラム全体で 46〜240 KB |

スマートフォンアプリ、テレビ、電子書籍リーダー、腕時計、車、ヘッドセット、スマートグラス、携帯ゲーム機、Stream Deck、ちいさなものは、今のところエミュレーターとシミュレーターでしか動かしていません。ボタン式の携帯電話は、それらしく設定したブラウザーだけです。本物のゲームパッドや Steam Deck も、まだ誰も試していません。持っていますか？ [どうだったか教えてください](#tried-by-humans)。

- ✍️ **書き方は 3 つ、自由に混ぜられます。** 画面やメニューには HTML と CSS、デバッグパネルやツールには即時モード、アプリにはコンパイル時にチェックされる `ui!` マクロの保持型ウィジェット。
- 🔗 **コードを呼び出すマークアップ。** `{money(gold)}` は値を表示し、`{if ready}…{/if}` は何を出すかを選び、`on:activated="{buy(item.id)}"` はハンドラーを呼びます。Rust、C、C#、Lua、Python、Godot、スクリプトのどれでも（[使い方](../../docs/binding.md)）。
- 📐 **Web そのものの標準に沿ったレイアウト。** フレックスボックス、グリッド、フロート、位置指定、インラインテキストを、ブラウザーメーカーが共有するテストで確かめています。Ruin は、JavaScript の要らない CSS テスト 21,317 件の 4 分の 3 近くに合格しています（[何を調べるテストか](#web-standards)）。
- ⚡ **速い。しかも毎フレーム速い。** スタイルの計算も、レイアウトも、描画も、変化が届いたところだけやり直します。トランジション、キーフレーム、3D の回転は GPU の時計で動き、レイアウトのやり直しはありません。何も変わらないフレームは 1 マイクロ秒もかかりません。
- 🎮 **ゲームのために。** Ruin 自身のウィンドウは[ゲームパッドを読み取り](../../docs/guide.md#gamepads-in-the-window)、ページはプレイヤーが手にしているパッドの[ボタン](../../docs/input.md#pictures-of-the-buttons)を表示します。画面分割では、プレイヤーごとにテキストカーソルとオンスクリーンキーボードがあり、`ruin check --deck` は Steam Deck には小さすぎる文字を見つけます。エンジンの中では、あなたのジョブシステムとレンダラーを使えます。
- 🛰️ **世界の中に立つ UI。** [macroquad を除く上のすべてのエンジン](../../docs/world.md)で、ページを 3D シーンの中に掛けられます。間にテクスチャを挟まず、シーンのフレームに直接描くので、どの距離からもくっきり。読む人を囲むように曲げたり、レイヤーを浮かせたり、ゲームの物体を手前に置いたりできます。Unreal では、レバーやメーターを[その世界の本物の物体](../../examples/unreal/README.md#controls-the-game-draws)にすることもできます。[Cold Berth](../../examples/unreal/README.md#cold-berth) は、ほかに HUD のないゲームです。
- 🏠 **どのシステムでもなじむ。** `ruin:native` というスタイル 1 つで、動いている場所に合わせて Windows 11、macOS、GNOME、KDE、iOS、Android の見た目になり、ユーザーのダークモードにも従います。パソコンでも Web でも、スクリーンリーダーが Ruin のウィンドウのページを読み上げます。もちろんシステムを無視して、何にも似ていない見た目にしてもかまいません。
- 🔌 **GPU は不要。** Ruin の CPU レンダラーは同じページを描き、GPU 版と同じく変わったところだけを描き直します。GPU のコードを抜いてビルドすれば、組み込み Linux 機器にも向いています。キオスク、操作パネル、小さなボードなど。
- 🌍 **本物のテキスト。** きちんとシェーピングされた文字、同じスタイルシートのままの右書きページ、カラー絵文字、数式、どの倍率でもくっきりした MSDF テキスト、そしてどの言語でも枠に収まるように縮んだり伸びたりするテキスト。
- ✨ **うれしい機能。** 背景ぼかし、フィルター、3D 変形と 3D ビュー、画像の枠線、SVG、Lottie、グラデーション、Rust で書いて CSS から設定する独自の GPU エフェクト、ドッキング、10 万行の仮想化テーブル、ドラッグ＆ドロップ。
- 🔍 **インスペクターとフレームデバッガーを内蔵。** Ruin のウィンドウで、または上のどのエンジンでもゲームの中で Ctrl+Shift+W を押して要素を選ぶと、スタイル、アニメーション、それを作ったマークアップやコードの行が見えます。カクついた前後のフレームを記録して、1 つずつ戻りながらそれぞれのコストを調べたり、1 フレームをキャプチャーして描画ごとに再生したりできます。小さなパフォーマンス表示は直近の 120 フレームと、最後の再構築の原因になった要素の名前を示し、`ruin capture` は保存したフレームや記録を後から読み込みます（[使い方](../../docs/inspector.md)）。

<a id="how-it-works-by-a-button"></a>

## しくみ、ボタンが語る

<a href="https://azazel-labs.github.io/Ruin/film/#lang=ja"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ 映画を再生**](https://azazel-labs.github.io/Ruin/film/#lang=ja)： ボタンがマークアップからピクセルになるまで、そしてクリックがページに戻るまでを描く 29 分間。これは動画ではありません。見ている間、Ruin がすべてのフレームを描いています。映画も、ナレーターも、音も、プレーヤーも、ほかに何も要らない [1 つの HTML ファイル](../../examples/film/player)です。

<a id="see-it-in-action"></a>

## 動いているところを見る

下のクリップは、どれも Ruin 自身が描いたものです。ページや Rust アプリを、ユーザーと同じようにポインターとキーと文字入力で操作し、1 フレームずつ記録しました。

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>CSS のルールどおりのレイアウト</b>：フレックスの折り返し、グリッド、テキストを、幅が変わるたびにレイアウトし直します（<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>レスポンシブなグリッド</b>：メディアクエリ、スパン、<code>order</code> で、動き続けるダッシュボードが 4 列から 1 列になります。その間も棒グラフは GPU で動いています（<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
即時モードの <b>100,000 行</b>。1 画面分ずつ組み立てます。並べ替え、列幅の変更、絞り込み、選択（<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>一瞬も止まらないゲームの HUD</b>：バー、クールダウン、2,400 個の点が映るレーダー、敵とダメージの数字。アプリが毎フレーム、Ruin の高速な経路で何千もの要素を書き込みます。矢印キーや方向パッドで操作するポーズメニューもあり、その下の世界はゲームが自分で canvas に 1 回のシェーダーパスで描いています（<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>、<a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14,400 個のアニメーションを同時に</b>：4,800 枚のタイルが GPU の時計で回り、色を変え、薄れていきます。再生中にレイアウトし直すものはありません（<a href="../../examples/stress.html"><code>stress.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ ライブ</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>入力欄とフォーカス</b>：ホバー、押す、入力、Tab（<a href="../../examples/input.html"><code>input.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ ライブ</a>）。</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>ゲームのメニュー</b>。マウスでも、ゲームパッドの方向パッドと同じようにキーでも（<a href="../../examples/menu.html"><code>menu.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ ライブ</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
コードなしの<b>ドラッグ＆ドロップ</b>：<code>draggable</code>、<code>dropzone</code>、<code>drop-action="move"</code>（<a href="../../examples/drag.html"><code>drag.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ ライブ</a>）。</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>すべてのコントロール</b>を、トークンのスタイルシート 1 枚で（<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
同じスタイルシートのままの<b>右書き</b>：論理プロパティ（<code>margin-inline</code>、<code>border-inline-start</code>、<code>border-start-end-radius</code>）は <code>direction</code> に従い、アラビア語のテキストはシェーピングされて並べ替えられます（<a href="../../examples/directions.html"><code>directions.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>モダンな CSS、コードなし</b>：<code>:has(input:checked)</code> が、チェックされているものに応じてカード、個数、ボタンのスタイルを決めます。色はすべて <code>oklch()</code> か、そこから <code>color-mix()</code> と相対色で作ったもので、ルールは入れ子です（<a href="../../examples/loadout.html"><code>loadout.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>コンテナークエリ</b>：1 種類のユニットカードに 3 つのレイアウト。どれになるかは、ウィンドウではなく、カードが入っているパネルの幅から <code>@container</code> が選びます。チェックボックスへの <code>:has()</code> で名簿が畳まれ、<code>width</code> のトランジションで滑る途中でカードのレイアウトが変わります（<a href="../../examples/squad.html"><code>squad.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>フレックスのトランジション</b>：<code>drop-shadow</code> で光るインライン SVG のシルエットのヒーロー選択。ホバーすると <code>flex-grow</code> がトランジションし、パネルは広がりながら <code>cqi</code> 単位で名前を拡大し、<code>@container</code> でステータスを表示します。すべて動きの途中で起こります。ヒーローの選択はラジオボタンと <code>:has()</code> で、コードはありません（<a href="../../examples/heroes.html"><code>heroes.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>レイアウトのトランジション</b>：各行は、並べ替えごとの自分の順位をカスタムプロパティとして持ち、<code>top</code> が選ばれた並びに従います。<code>top</code> がトランジションするので、ページは毎フレームレイアウトし直され、行が新しい位置へ滑っていきます。ラジオボタンと <code>:has()</code> だけで、コードなし（<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>パッドでの移動</b>：<code>navkeys="dpad"</code> は設定の一覧を上下で移動し、左右を使うスライダー、ラジオボタン、ドロップダウンも通り抜けます。Enter はスイッチを切り替えます。プレビューとヘルプは <code>:has()</code> で応え、コードはありません（<a href="../../examples/settings.html"><code>settings.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>画面分割のキーボード</b>：4 人のプレイヤーがそれぞれのパッドとオンスクリーンキーボードで、自分の倉庫を検索します。QWERTY、AZERTY、A から Z の格子、方向パッド向けに並べた格子を、システムのキーボードなしで全員が同時に使います。キーボードはそれぞれのプレイヤーの画面から出ません（<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>アンカー位置指定</b>：ツールチップもメニューも、<code>position-area</code> で自分のスロットの横に置かれ、端では <code>position-try-fallbacks</code> で反対側に回ります。ログをスクロールすると、タグは目印にしたクエストに付いていき、クエストが見えなくなると <code>position-visibility</code> で隠れます。コードはありません（<a href="../../examples/anchors.html"><code>anchors.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
どの言語でも<b>収まるテキスト</b>：<code>text-fit: shrink</code> はラベルをボタンにちょうど収まる大きさまで小さくし、<code>text-fit: grow</code> はタイトルを幅いっぱいに大きくし、Ruin 独自の <code>text-fit: shrink box</code> はヒントを枠に収まる大きさで折り返し直します（<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ ライブ</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
ImGui と同じように書く<b>即時モード</b>（<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ ライブ</a>）。</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<code>ui!</code> マクロとデータバインディングの<b>保持型ウィジェット</b>（<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ ライブ</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
即時モードの<b>ゲームエディター</b>：ツリー、ドロップダウン、メニュー、そして<a href="../../docs/properties.md">構造体から</a>組み立てたインスペクター（<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ ライブ</a>）。</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
GPU の時計で動く<b>キーフレームとトランジション</b>。レイアウトのやり直しはなし（<a href="../../examples/animation.html"><code>animation.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>登録済みカスタムプロパティ</b>（<code>@property</code>）はトランジションもアニメーションもするので、グラデーションの角度やリングの進み具合がなめらかに動きます（<a href="../../examples/property.html"><code>property.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
遠近感のある <b>3D 変形</b>。裏を向いた面は隠れます（<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>遠近法</b>：3D で回したカバーはどれも投影を通して直接描くので、タイトルも絵もどの奥行きでもくっきりしています。どちらを向くかは、選ばれたカバーとの位置関係から <code>:has()</code> と兄弟結合子で決まり、<code>transform</code> のトランジションでそこへ滑っていきます（<a href="../../examples/library.html"><code>library.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D ビュー</b>：要素のボックスが自分のカメラを持ち、数行の Rust が毎フレーム、輪、弧、円盤、矢印を、どの角度でも正確に投影して描きます。クリックはその下の図形を選び、コールサインはシーンの点に留めたふつうのマークアップです（<a href="../../examples/radar.html"><code>radar.html</code></a>、<a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>光の当たった球とカプセル</b>：3D ビューの球は、正確な輪郭を、1 つの光源からの陰影とハイライトを付けたグラデーションで塗ったもの。カプセルは棒のように横方向に陰影が付きます。小さな Rust アプリがカフェインの原子と結合を奥から順に並べて毎フレーム描き、選んだ原子の上のラベルは、そこに留めたマークアップです（<a href="../../examples/molecule.html"><code>molecule.html</code></a>、<a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>島をまるごと 1 枚の地図に</b>：1 つの 3D ビューが、途中の読み込みなしで海岸から街路まで続きます。Rust アプリが島を作り、GPU が保持するモデルとして渡します。遠くは粗く、近くは細かく。名前とアイコンは地面に留めたマークアップで、互いに場所を譲り合い、ナビは道を間違えると別の経路を探します。マウスでも指でもゲームパッドでも操作できます（<a href="../../examples/city.html"><code>city.html</code></a>、<a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>掘れる地面</b>：3D ビューの中のボクセル地形。表面はマーチングキューブ法で求めるので、洞窟も張り出しもあり、しかもなめらかです。掘る、盛る、ならす、どれも触れた部分だけを作り直します（<a href="../../examples/voxels.html"><code>voxels.html</code></a>、<a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>じっとしている戦利品の名前</b>：名前はどれも、アイテムが落ちたときにアプリが作り、3D ビューの中でその上に置くボタンです。いちばん近い空き場所を取り、カメラがヒーローを追っても動きません。アイテムを拾っても、ほかの名前は動きません。配置の処理は、借りて使える小さな独立したファイルです（<a href="../../examples/loot.html"><code>loot.html</code></a>、<a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>文字が打たれていくビジュアルノベル</b>：1 文字ずつ、それぞれのアニメーション遅延で現れるので、打たれている最中の行のコストは時計だけです。登場人物は、きっかけの言葉まで文字が進むと反応します。物語もマークアップで、英語、ドイツ語、アラビア語があり、選べる返事と 2 つの結末があります。小さな Rust アプリがそれを読みます（<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>、<a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>隠れた線を薄く</b>：3D ビューでは、塗りつぶした球とカプセルが後ろの線を隠します。Ruin は線、輪、軌道を見えなくなるところで分け、その部分を薄く描くので、惑星の裏側も、その後ろを通る軌道も読み取れます。衛星の名前は 3D に置いたテキストです（<a href="../../examples/orbits.html"><code>orbits.html</code></a>、<a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>clip-path の図形</b>：<code>polygon()</code>、<code>circle()</code>、<code>inset()</code> をシェーダーがピクセルごとに正確に計算するので、どの大きさでもくっきり、マスクは不要です。エンブレムの 12 個の点は登録済みカスタムプロパティに置いてあり、トランジションで形から形へ変わります（<a href="../../examples/achievements.html"><code>achievements.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>ドッキング</b>：タブをパネルの端にドラッグすれば分割、タブの間なら重ねて追加、自分のパネルの中なら、動かしたり大きさを変えたりできるウィンドウとして浮かびます。配置はアプリが持つ値で、1 行のテキストとして保存されます（<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>ウィジェットインスペクター</b>：どの Ruin のウィンドウでも Ctrl+Shift+W。C API を通せばゲームのウィンドウでも。要素を選ぶと、ボックス、書かれた場所、スタイル、カスケード、アニメーションが見えます。端にドッキングしても、動かしたり大きさを変えたりできるウィンドウとして浮かせてもかまいません（<a href="../../docs/inspector.md">調べ方</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>あなたのコードを知っています。</b> Rust や C で作った UI では、インスペクターがそれぞれのウィジェットを作った行を表示します。アプリを指せば付いてきます。行をクリックすればエディターで開き、行で絞り込めばそこで作られたものがすべて見つかります（<a href="../../docs/inspector.md#where-code-built-a-widget">コードの場所</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>：呼び出し 1 つで、すべてのコントロールのスタイルが変わります。密なエディターから、シーンに重なるゲームの HUD まで（<code>set_flavor</code>、<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ ライブ</a>）。</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
要素として使える <b>Lottie</b> アニメーション（<a href="../../examples/loader.html"><code>loader.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ ライブ</a>）。</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>背景フィルター</b>：アニメーションするぼかしと彩度（<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Rust で書いたエフェクト</b>：名前を付けて登録し、CSS から <code>effect: lightning</code> のように設定します。色、本数、届く範囲のカスタムプロパティは、トランジションでなめらかに変わります（<a href="../../examples/effects.html"><code>effects.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ ライブ</a>）。</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>ブレンドモード</b>：CSS の 16 個の <code>mix-blend-mode</code> を、multiply から luminosity まで全部、GPU でも CPU でも（<a href="../../examples/blend.html"><code>blend.html</code></a>、<a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ ライブ</a>）。</td></tr>
</table>

<a id="write-it-your-way"></a>

## 好きな書き方で

はじめての方へ。[はじめに](../../docs/start.md)には、このそれぞれについて、そのままコピーできるプログラムがまるごと載っています。

**HTML と CSS**。編集するそばから読み込み直され、Ruin が対応する範囲で Web 標準の CSS が使えます。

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

見てみるには、`menu.html` として保存し、`ruin` コマンドで開きます。コマンドは [Rust](https://rustup.rs) 1.93 以降でインストールできます。

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Linux では、先に libudev のヘッダーをインストールしてください（`apt install libudev-dev` または `dnf install systemd-devel`）。ウィンドウがゲームパッドを読み取るのに使います。

または、何もインストールせずに[ブラウザーで](https://azazel-labs.github.io/Ruin/playground/)ページを編集できます。Rust アプリなら 1 行です。

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**即時モード**は、Dear ImGui と同じ書き方です。同じ UI を組み立てるフレームは、何も変えません。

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

**保持型ウィジェット**はデータに付いていき、間違いはコンパイル時に見つかります。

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

## エンジンに組み込む

Unreal、Unity、Godot、Bevy、macroquad、Lumina には、[リリースごと](https://github.com/Azazel-Labs/Ruin/releases/latest)にダウンロードできるプラグインがあります。展開して、ゲームのフォルダーを指定して `setup.bat` か `setup.sh` を実行してください。必要なら Rust をインストールし、ソースからビルドして、エンジンが探す場所にプラグインを置きます。

- **Rust：** クレートは `ruin` の 1 つだけ。ウィンドウ、GPU レンダラー、それぞれの書き方は feature で選びます。選ばなければ、GPU やウィンドウのコードはまったくコンパイルされません。
- **自作のレンダラー：** Ruin のディスプレイリストか、フレームごとの差分を読み、好きなように描けます。
- **C と C++：** ライブラリを 1 つリンクして、1 フレームに 1 回呼び、返ってきたものを 1 つのシェーダーで描きます。Dear ImGui と同じ要領です。[`ruin.h`](../../crates/ruin-capi/include/ruin.h) は自動生成され、CI で確認されています。
- **C# と Unity：** C API 全体の P/Invoke バインディング。ヘッダーと一緒に生成し、CI でテストしています（[ドキュメント](../../docs/csharp.md)）。ページを表示する Unity コンポーネントもあります（[サンプル](../../examples/unity/README.md)）。
- **Lua：** ふつうの Lua テーブルを表示するページ。LuaJIT と LÖVE 用で、C API 全体が使えます（[ドキュメント](../../docs/lua.md)）。
- **Swift：** ページの要素を、そのすべてを持った 1 つの値として扱えます。C API 全体の上に作りました（[ドキュメント](../../docs/swift.md)）。[Apple Watch アプリ](../../examples/apple-watch/README.md)もあります。
- **Python：** ウィンドウと画像。値はふつうのリスト、dict、dataclass で、ページから呼ぶものにはデコレーターを付けます（[ドキュメント](../../docs/python.md)）。
- **そのほかの言語：** C API は 1 つの JSON ファイルに記述してあり、そこからラッパーを生成できます（[ガイド](../../docs/other-languages.md)）。
- **自分だけの書き方：** 新しい内容を前回のものと突き合わせる仕組みを Rust と C に公開しているので、ゲームが自分の言語を持てます。サンプルは HTML と CSS に Lua を混ぜたものです（[ガイド](../../docs/front-ends.md)）。
- **Godot 4：** Godot 自身の `RenderingDevice` が 3D シーンの上に描く `RuinView` ノードと、同じことを C# でする `RuinPage`（[サンプル](../../examples/godot/README.md)）。
- **Bevy 0.20：** Bevy 自身の GPU デバイスで描く `RuinPage` コンポーネント。クリックは Bevy のイベントになります（[サンプル](../../examples/bevy/README.md)）。
- **Unreal Engine 5：** [Ferreal](https://github.com/Azazel-Labs/Ferreal) を使って Rust で書いた `URuinView`。Unreal の GPU で、Ruin 自身のシェーダーが描きます（[サンプル](../../examples/unreal/README.md)）。C++ だけのプラグインなら、代わりにビルド済みのライブラリを使い、Rust は要りません（[使い方](../../docs/consoles.md#in-unreal-engine)）。
- **Lumina 0.1：** ウィンドウの上に重ねても、世界の中に立たせてもいいページ。C++ エンジン自身の Vulkan レンダラーが C API を通して描き、シェーダーは Slang で書かれています（[サンプル](../../examples/lumina/README.md)）。
- **macroquad 0.4：** ゲームループの中で更新して描く `RuinPage`。パソコン、ブラウザー、スマートフォンで動きます（[サンプル](../../examples/macroquad/README.md)）。
- **オーディオプラグイン：** VST3 や CLAP プラグインのエディターになるページ。音楽ソフト自身のウィンドウの中で、つまみがプラグインのパラメーターに連動します（[サンプル](../../examples/audio-plugin/README.md)）。
- **組み込み機器：** X11 か Wayland のある Linux では、feature `window-software` が CPU だけで描くウィンドウを開きます。ビルドに wgpu は入りません。Rust の標準ライブラリが要るので、OS の動くボード向けで、ベアメタルのマイコン向けではありません。独自の GPU シェーダーで描く canvas には、やはり GPU が必要です。
- **デスクトップのない Linux：** インストーラー、キオスク、操作パネルを、X11 も Wayland もなしで。feature `linux-console-kms` を使うと、ページは画面に直接出て（KMS）、キーボード、マウス、タッチスクリーンは Ruin が自分で読み取ります（[サンプル](../../examples/installer/README.md)、[使い方](../../docs/guide.md#on-linux-without-a-desktop)）。それ以外の場所では、`ruin::paint::cpu::Renderer` でメモリーに描き、RGBA8 のピクセルを画面にコピーします。
- **Linux のレトロ携帯ゲーム機：** Anbernic などに向けたゲームランチャーです。CPU がカーネルのフレームバッファーに直接描き、本体のボタンで操作します。同じプロセッサーの仮想マシンが毎晩遊んで確かめていますが、実機ではまだ動かしていません（[サンプル](../../examples/handheld/README.md)）。
- **Linux スマートフォン：** 同じウィンドウを、Phosh や Plasma Mobile のスマートフォンで。見た目はその端末に合わせ、キーボードも端末のものを使います。毎晩、仮想のスマートフォンで動かしていますが、実機ではまだ動かしていません（[サンプル](../../examples/linux-phone/README.md)、[使い方](../../docs/guide.md#a-linux-phone-app)）。
- **ターミナル：** 同じページを文字、罫線、ブロック文字で描きます。マウスも使え、SSH 越しでも動きます。画像を表示できるターミナルなら本物のピクセルで（[サンプル](../../examples/terminal/README.md)、[使い方](../../docs/guide.md#in-a-terminal)）。
- **Stream Deck：** 15 個のキーすべての後ろに 1 枚のページがあり、キーの間は隠れます。変わったところだけを USB で送ります。Linux がつながっていると思い込む仮想のもので動きますが、実機ではまだ動かしていません（[サンプル](../../examples/streamdeck/README.md)）。
- **Nintendo DS：** 2 つの画面それぞれにページがある木琴で、タッチペンでたたきます。ページは[前もってコンパイル](../../examples/small/README.md)して 239 KB です。毎晩エミュレーターが映像も音も鳴らしていますが、実機ではまだ動かしていません（[サンプル](../../examples/nds/README.md)）。
- **Nintendo 3DS：** Ruin 全体が動きます。CPU で描き、本体のグラフィックスチップが 2 つの画面に映します。上の画面は立体表示です。毎晩エミュレーターが遊んでいますが、実機ではまだ動かしていません（[サンプル](../../examples/3ds/README.md)）。
- **PS Vita：** Ruin 全体が動きます。CPU で描き、滑ったり大きくなったりする画像は本体のグラフィックスチップに任せます。毎晩エミュレーターが遊んでいますが、実機ではまだ動かしていません（[サンプル](../../examples/vita/README.md)）。
- **Sony PSP：** 2004 年のゲーム機で Ruin 全体が動きます。毎晩エミュレーターが遊んでいますが、実機ではまだ動かしていません（[サンプル](../../examples/psp/README.md)）。
- **スマートグラス：** 見ている景色の上に光として浮かぶページです。Meta Ray-Ban Display（ダウンロードは 70 KB）と、Ruin がスマートフォンで描いた画像を映す Even Realities G2 で。グラスの大きさにした Chrome と Even のシミュレーターで動きますが、本物ではまだ動かしていません（[サンプル](../../examples/glasses/README.md)）。
- **Playdate：** Ruin 全体を載せるには小さすぎるゲーム機なので、[ページは前もってコンパイル](../../examples/small/README.md)し、Ruin のフレックスボックスレイアウトと小さな描画プログラムで、66 KB で表示します。Panic のシミュレーターで動きますが、Playdate の実機ではまだ動かしていません（[サンプル](../../examples/playdate/README.md)）。
- **Game Boy Advance：** 同じ方法で 91 KB、毎秒 60 フレーム。毎晩エミュレーターが遊んでいますが、実機ではまだ動かしていません（[サンプル](../../examples/gba/README.md)）。
- **Analogue Pocket：** 同じ方法で、320×240 の 16 ビットカラー、openfpgaOS の上で。毎晩エミュレーターが遊んでいますが、本物の Pocket ではまだ動かしていません（[サンプル](../../examples/pocket/README.md)）。
- **ESP32-C3：** メモリー 400 KB、OS なしのチップにつないだタッチスクリーン。同じ方法で約 125 KB です。毎晩 Espressif のエミュレーターで動いていますが、本物の ESP32-C3 ではまだ動かしていません（[サンプル](../../examples/esp32/README.md)）。
- **ESP32：** 同じサーモスタットが、2026 年 12 月 29 日から本物のボードで動いています。ESP32-2432S028R、通称「安くて黄色いディスプレイ」です。320×240 のタッチスクリーン全体を、16 ビットカラーで毎秒 61 回描き直せます（[何で動かし、何を測ったか](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)）。
- **Raspberry Pi Pico：** 同じ方法で、64 KB 未満、そのうち Ruin は 29 KB です。ボタンが 4 つ付いた、差し込み式の画面に表示します。変更のたびにチップのエミュレーターで動かしていますが、本物の Pico ではまだ動かしていません（[サンプル](../../examples/pico/README.md)）。
- **Flipper Zero：** 点くか消えるかだけの 128×64 ピクセルで遊ぶサイコロゲーム。同じ方法で 72 KB です。毎晩エミュレーターが遊んでいますが、実機ではまだ動かしていません（[サンプル](../../examples/flipper/README.md)）。
- **TI-89：** 1998 年のグラフ電卓に映る元素周期表。68000 と 256 KB のメモリに合わせて、同じ方法で作っています。毎晩エミュレーターが動かしていますが、実機ではまだ動かしていません（[サンプル](../../examples/calculator/README.md)）。
- **NumWorks：** 期末試験で何点必要かを、カラー画面のグラフ電卓で。同じ方法で 66 KB です。毎晩 NumWorks 自身のシミュレーターが動かしていますが、実機ではまだ動かしていません（[サンプル](../../examples/numworks/README.md)）。
- **電子ペーパー：** 7.5 インチのパネルに出す家庭用ダッシュボード。更新の合間は眠る、電池で動く ESP32-C3 のために、同じ方法で作りました。Ruin はパネルの数少ないインクで描き、変わったところだけを書き換えます。シミュレーターで動きますが、本物のパネルではまだ動かしていません（[サンプル](../../examples/epaper/README.md)、[使い方](../../docs/guide.md#electronic-paper)）。
- **電子書籍リーダー：** reMarkable と Kobo の新しめの機種のための読書アプリです。ページは 1 回の書き換えで、ちらつかずにめくれ、ボタンはまず白黒で反応します。メーカー自身のシステムを載せた reMarkable 2 のエミュレーションで動きますが、実機ではまだ動かしていません。Kobo にはエミュレーターがないので、コンパイルしただけです（[サンプル](../../examples/ereader/README.md)）。
- **動く電子ペーパー：** 指でスクロールすると、そのまま滑っていく M5Stack PaperS3 用の買い物リスト。プログラムがパネルをじかに動かすので、インクの点はどこにあってもその場で向きを変え、書き換えを待ちません。シミュレーションしたパネルで動きますが、本物ではまだ動かしていません（[サンプル](../../examples/papers3/README.md)）。
- **Pebble Time 2：** 同じ方法で、タッチに対応した腕時計アプリを 57 KB で。Pebble のエミュレーターで動きますが、腕時計ではまだ動かしていません（[サンプル](../../examples/pebble/README.md)）。
- **Apple Watch：** SwiftUI アプリの中のページ。Apple Watch ではアプリから Metal を使えないので CPU で描き、リューズでスクロールします。Apple のシミュレーターでは動きましたが、腕時計ではまだです（[サンプル](../../examples/apple-watch/README.md)）。
- **Android TV と Google TV：** 見られるものを一覧にして再生する、リモコンで使うアプリです。毎晩 Google のテレビ用エミュレーターで動いていますが、本物のテレビではまだ動かしていません（[サンプル](../../examples/tv/README.md)、[やり方](../../docs/guide.md#a-tv)）。
- **Apple TV：** 同じアプリを、リモコンのボタンでも、タッチ面でのスワイプ、フリック、円を描く動きでも操作できます。毎晩 Apple のシミュレーターでボタンを押して確かめていて、そこでは CPU が描いています。Apple TV の GPU での描画と、本物のリモコンでのスワイプは、まだ試していません（[サンプル](../../examples/tv/README.md#on-an-apple-tv)）。
- **プラットフォーム：** CI は、Windows（x86-64 と ARM）、macOS（Apple シリコンと Intel）、Linux（x86-64、64 ビットと 32 ビットの ARM、glibc と musl）、Web で Ruin をテストしています。さらに毎晩、iPhone と Apple TV のシミュレーターと、Android の腕時計と車とテレビのエミュレーターでアプリを動かしています。RISC-V Linux と FreeBSD では、コンパイルできることだけを確認しています。Ruin は [Android](../../examples/android/README.md) と [iPhone](../../examples/ios/README.md) で端末らしい見た目のアプリをまるごと描けますし、[Wear OS の腕時計](../../examples/wear/README.md)や[車の画面](../../examples/car/README.md)でも描けます。iPhone のアプリは iPad でも、[Apple Vision Pro](../../docs/guide.md#an-ios-app) のウィンドウでも開きます。Vision Pro では Apple のシミュレーターで動きましたが、実機ではまだです。
- **HarmonyOS：** Android をいっさい含まない、このシステム本来の形のアプリ。ページはタッチに応え、端末のキーボード、フォント、絵文字、ダークモードを使います。HarmonyOS の土台であるオープンソースのシステム、OpenHarmony のエミュレーターで動きますが、Huawei のスマートフォンではまだ動かしていません（[サンプル](../../examples/harmony/README.md)）。
- **Web：** 同じレンダラーを WebAssembly にしたもの。WebGPU か WebGL 2 で動き、どちらもなければ CPU で動きます（[プレイグラウンド](https://azazel-labs.github.io/Ruin/playground/)）。
- **Cloud Phone：** 安価なボタン式の携帯電話で使う、市場の屋台のレジです。この電話のアプリはサーバー上のブラウザーで動き、サーバーが何を描くかを電話に送ります。ページとキーは Ruin が WebAssembly で受け持ち、表示はブラウザー自身の文字と箱が 240×320 と 128×160 で行います。その電話に合わせて設定した Chrome で動きますが、Cloud Phone ではまだ動かしていません（[サンプル](../../examples/cloud-phone/README.md)）。

[`docs/engines.md`](../../docs/engines.md) は自作のエンジンに Ruin を組み込む手順を、[`docs/input.md`](../../docs/input.md) は入力をつなぐ手順を説明しています。

5 つのエンジンで。Ruin がページを描き、残りはゲームがやります。

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>：Third Person テンプレートの上に</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>：Boat Attack の上に</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>：Third Person Shooter デモの上に</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>：Alien Cake Addict の上に</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>：ページは世界の中、動きを追っている太陽系儀の後ろに立っています</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
ふたたび <b>Lumina</b>：小さなゲームの HUD とポーズメニュー</td></tr>
</table>

最初の 4 つのデモは、それぞれの作者のものです。誰のもので、どのライセンスで、どうページを重ねるかは、各サンプルの README に書いてあります。

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## ゲームのメッシュでできた、本物そっくりのコントロール

ページのコントロールは、ページの上になくてもかまいません。Unreal のサンプル [Cold Berth](../../examples/unreal/README.md#cold-berth) では、店はホログラムで、そのコントロールのうち 2 つはカウンターの上の物です。店を暗くするレバーと、買うための大きなボタンです。

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

レバーとボタンは Unreal 自身のメッシュで、Unreal の光と影が当たっています。同時に、店の HTML の中ではただのスライダーとただのボタンです。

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

- **コントロールは Ruin が。** `appearance: host(...)` は、そこに何も描かないよう Ruin に伝えます。それでもスライダーの値を保ち、ホバー、押下、フォーカス、マウス、ゲームパッドを扱い、ボタンが押されればゲームを呼び出します。
- **物体は Unreal が。** スライダーの値が変わるとレバーが振れ、マウスでメッシュそのものをつかめます。
- **手ざわりは CSS が。** ボタンがどれだけ速く沈むか、フォーカスされたとき、押されたとき、高すぎるときにどう光るかは、トランジション付きのカスタムプロパティで、変わっていく値を Unreal が読み取ります。

パイロットの背筋に並ぶライトも同じしくみです。スーツに付いたメッシュを、体力を表示するページが光らせています。[自分で作る](../../examples/unreal/README.md#controls-the-game-draws)のに必要なのは、コンポーネント 1 つと数行の C++ だけ。[どのエンジンでも](../../docs/engines.md#controls-the-engine-draws)、Ruin の API で同じことができます。

<a id="on-devices-large-and-small"></a>

## 大きなデバイスにも、小さなデバイスにも

小さなもの、スマートフォン、腕時計、車、テレビ、電子書籍リーダー、ヘッドセット、グラス。それぞれのエミュレーターやシミュレーターで記録しました。Meta のグラスと Cloud Phone は、その大きさにした Chrome で記録しています。

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux のレトロ携帯ゲーム機</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>電子ペーパー</b></td>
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
<b>Linux スマートフォン</b></td>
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
<b>Android TV と Google TV</b>。同じアプリが Apple TV でも動きます</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>：iPhone のサンプルがそのまま開きます</td>
</tr>
</table>

ターミナルでも。まず文字で、次に、一部のターミナルが表示できるピクセルで。プログラムは SSH 越しに別のマシンにあってもかまいません。

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

デスクトップがまったくない Linux でも。画面全体も、キーボードも、マウスも、ページのものです。

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

自分のアプリを始めるには：

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## ネタ枠

どれも、誰にも必要とされていませんでした。それでもひとつ残らず HTML と CSS のページから始まっていて、ここに作り物の画像はありません。

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>自分の設定画面で倒されるボス</b>：あなたはマウスポインターで、巨人は腕の生えた環境設定ウィンドウです。よじ登って <code>Armor</code> のチェックを外し、<code>Target</code> を <code>Itself</code> にしましょう。体を振って「取り消し」で抵抗してきますが、自分のパンチを 3 発浴びせれば、<code>Size</code> を下げて自分と同じくらいの大きさにできます。ついている操作部品は Unreal Engine 5 の中ですべて本当に動き、遊んでいるのはボットです。楽しい寄り道のプロジェクトだったので、ダウンロードはありません。</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>足の小指をぶつけそうなセーブ画面</b>：デッキもカセットもラベルライターも Web ページで、Unreal がその上のキー、文字、リールをひとつずつ、光の当たる固いものにします。キーの厚みと沈む深さはカスタムプロパティの <code>--depth</code> と <code>--lift</code>、押すのはただの <code>:active</code> です。カードに別の CSS を打ち込むと、打つそばからキーが変わります。はい、巻き戻しは必要です（<a href="../../examples/unreal/README.md#magpie">サンプル</a>）。</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>ホタル 4 万匹、メニューひとつ</b>：ページにはほかと同じようにボタンもスライダーもホバーのスタイルもありますが、一度も描かれません。画像としてすらです。Unreal が Ruin に文字と線の場所をたずね、ホタルは 1 匹ずつ、その上の自分の場所へ飛んでいきます（<a href="../../examples/unreal/README.md#fireflies">サンプル</a>、<a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ ライブ</a>）。</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89 で Flexbox</b>。1998 年のグラフ電卓です。キーひとつに 1.2 秒かかります。化学の授業はもっと長くかかります。</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>15 個のキーの向こうに 1 枚のページ</b>：人によっては Stream Deck に見えます。私たちには、鉄格子の向こうのとても小さなモニターに見えました。</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>メガネなしの 3D CSS</b>：Nintendo 3DS のスライダーを上げると、選んだものが港の手前に立ちます。</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>電子ペーパーでなめらかスクロール</b>。紙のほうは、じっとしていたかったはずです。インクの粒はひとつ残らず、プログラムが自分で動かしています。</td></tr>
</table>

最後の 4 つは、今のところエミュレーターとシミュレーター、それに Linux が本物だと信じている仮想の Stream Deck でしか動かしていません。どれか持っていますか？ [どうだったか教えてください](#tried-by-humans)。もっとひどいものを作ってしまったら、[Discord で見せてください](https://discord.gg/utUp8xXV9e)。

<a id="ui-for-everybody"></a>

## みんなのための UI

読めない、手が届かない、聞こえない人がいるメニューは、鍵のかかったドアです。今日それを開けられるもの（どれもテストつき）と、まだ開けられないものをここに書きます。

- 🔊 **スクリーンリーダー。** どのページも、そこに何があるかを伝えます。名前、役割、値、表、そしてたった今変わったこと。テストは Chrome 自身のアクセシビリティツリーでそのすべてを探し、Unity、Unreal、Bevy に何が伝わるかも確かめます。本物のスクリーンリーダーの Orca が、Linux の Ruin のウィンドウと Chrome でページを読み上げました。
- ⌨️ **マウスはいりません。** Tab、矢印キー、ゲームパッドで部品から部品へ移れます。ひとつの画面を分け合うプレイヤーは、それぞれ自分のフォーカスを持ちます。
- 🌍 **プレイヤーの言葉で。** ページの `{t('menu.start')}` があなたのコードに言葉をたずね、ページは動いたまま言語を切り替えます。同じページが右から左にも流れ、縦書きにもでき、長めの翻訳が収まるように文字を縮めることもできます。[やり方](../../docs/localization.md)
- 🎚️ **プレイヤー自身の設定。** 動きを減らす、コントラストを上げるとシステムに頼んだ人の希望は、ブラウザーと同じように届きます。`@media (prefers-reduced-motion: reduce)` は Ruin のウィンドウでも Web でも働きます。ウィンドウは、望む文字の大きさも知っています。
- 🔎 **出荷前のチェック。** `ruin check --access` が、名前のない部品、薄すぎる文字、小さすぎるボタンを見つけます。

**まだないもの：** macroquad、Lumina、オーディオプラグイン、ゲーム機でのスクリーンリーダー、翻訳での複数形と日付、タイ語、ラオス語、クメール語、ビルマ語の単語の間での改行、Windows のコントラストテーマ。

**まだ試していないもの：** 私たちが耳で確かめたスクリーンリーダーは Orca だけです。Godot のものにもページの内容は伝わりますが、そこでページを読むテストはありません。NVDA、ナレーター、VoiceOver、TalkBack、スイッチ、点字ディスプレイを使っているなら、[どうだったか教えてください](#tried-by-humans)。良いはずだと思い込むより、だめだったと聞くほうがいいのです。

<a id="tried-by-humans"></a>

## 人間が試しました

テストは、Ruin がどこかで動くことは教えてくれますが、そこで本当に良いかどうかは教えてくれません。そこで、人が評価しています。このどこかで使ったことがありますか？ その下の青い文字をクリックして、どうだったか教えてください。星をクリックすると、その場所のレビューが開きます。

<table>
<tr>
<td rowspan="2"><b>🖥️ パソコン</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>デスクトップのない Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 スマートフォンとタブレット</b></td>
<td nowrap>Android アプリ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone か iPad のアプリ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux スマートフォン<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS アプリ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 Web</b></td>
<td nowrap>パソコンのブラウザー<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>スマートフォンやタブレットのブラウザー<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 ゲームエンジン</b></td>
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
<td nowrap>自作のエンジン<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 ほかの言語</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua か LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>エンジンなしの C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 ほかのソフトの中</b></td>
<td nowrap>オーディオプラグイン<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>ターミナル<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>OBS のオーバーレイ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 テレビ</b></td>
<td nowrap>Android TV または Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 電子書籍リーダー</b></td>
<td nowrap>reMarkable または Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ 腕時計と車</b></td>
<td nowrap>Wear OS の腕時計<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive の車<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 ヘッドセット</b></td>
<td nowrap>VR ヘッドセットのブラウザー<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 スマートグラス</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 携帯ゲーム機</b></td>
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
<td nowrap>Linux レトロ携帯ゲーム機<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ ちいさなもの</b></td>
<td nowrap>組み込み Linux 機器<br>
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
<td nowrap>電子ペーパー<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet*（実機ではまだ）は、Ruin がそこでは、動いたとしてもエミュレーター、シミュレーター、仮想マシンの中だけだという意味です。最初に評価してくれた人が、それを変えます。

1 つのアカウントにつき場所ごとに 1 票、最新の評価が 6 か月間有効です。良いことも悪いことも、[みんなの声](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating)を読めます。[同じ表を文字にしたもの](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md)もあります。

<a id="fast-and-measured"></a>

## 速さは、測って確かめています

1 フレームを描き終えるまでにどのくらいかかるでしょうか。**CPU モード**では、リリースごとに、CI が 1 台の Linux マシンですべてのシーンを動かします。Ruin と ThorVG は CPU で直接描きます。Dear ImGui、egui、RmlUi は、その CPU 上でソフトウェアのグラフィックスドライバーを使います。ThorVG が描くのは、手で配置したレイアウトです。ランナーの CPU はリリースによって変わることがあります。

各マスには、最新の中央値（マイクロ秒）と、その行でいちばん速い時間に比べてどれだけかかったかが出ています。**1× が最速です。2× は 2 倍の時間がかかります。** 差が開くほど、倍率の色は緑から黄色に変わります。下の線は、そのライブラリのリリースごとの推移です。下がるほど高速です。ダッシュは結果がないという意味です。

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

[パフォーマンスの履歴](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title)で **Version** を選ぶとリリースを調べられ、**Hardware** を選ぶと同じ構成でリリースどうしを比べられます。[各シーンの測り方](../../bench/README.md#completed-rendering-and-the-software-fallback)と、[フレームを準備する CPU 時間](../../bench/README.md#frame-preparation)もご覧ください。

**GPU モードは近日公開です。** [プロファイリング用の Linux PC](../../bench/README.md#gpu-mode) はまだ組み立てていません。フレームを更新して画面の外で描く時間と、変化が[画面に](../../bench/README.md#comparing-pages-on-screen)見えるまで待つ時間は、別々に測ります。

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Web 標準

ブラウザーメーカーは、Web 標準のためのテスト一式 [web-platform-tests](https://github.com/web-platform-tests/wpt) を共有しています。Ruin は、そのうち JavaScript の要らない CSS のテストを実行しています。どのテストも、あるページが、もっと単純な CSS で書いた 2 つ目のページと 1 ピクセルも違わずに表示されるかを調べるものです。2026 年 12 月 30 日の時点で、Ruin は **21,317 件中 15,735 件**、74% に合格しました。フレックスボックスは 933 件中 815 件、背景は 487 件中 394 件、グリッドは 1,678 件中 1,350 件です。テストは CSS のすべてを対象にしているので、改ページのように Ruin にないものも含まれます。

[CSS の分野ごとの結果](https://azazel-labs.github.io/Ruin/conform/#standards)は `main` が変わるたびに新しく実行したもので、合格していたテストが通らなくなると、毎晩のチェックが失敗します。

[互換性レポート](https://azazel-labs.github.io/Ruin/conform/#compatibility)には、W3C が定義する CSS のプロパティ、セレクター、at 規則、関数のすべてについて、Ruin が対応しているか、主要なブラウザーがすべて対応しているかが載っています。

<a id="learn-more"></a>

## もっと詳しく

- [はじめに](../../docs/start.md)：空のフォルダーから、UI がちゃんと動くウィンドウまで。どの書き方を選べばよいかも。
- [API ドキュメント](https://docs.rs/ruin)：Rust のすべての型とメソッドを、例つきで。
- [すべてのドキュメント](../../docs/README.md)。テーマ別です。
- [Ruin を使う](../../docs/guide.md)： Rust API、即時モード、ウィジェット、データバインディング、エフェクト、C からの組み込み、開発ツール。
- [設計](../../docs/design.md)： 計画、対応する CSS の範囲、現時点でのブラウザーとの違い。
- [エンジン](../../docs/engines.md)、[3D 世界の中のページ](../../docs/world.md)、[入力](../../docs/input.md)、[スレッドとジョブ](../../docs/jobs.md)、[インスペクター](../../docs/inspector.md)、[ローカライズ](../../docs/localization.md)。
- [変更履歴](../../CHANGELOG.md)。
- [貢献のしかた](../../CONTRIBUTING.md)と、[セキュリティ上の問題の報告](../../SECURITY.md)（非公開）。
- 質問、アイデア、作ったものがあれば、[Discord に顔を出してください](https://discord.gg/utUp8xXV9e)。

<a id="license"></a>

## ライセンス

[MIT-0](../../LICENSE)： 何にでも使えて、クレジット表記は不要です。それでもゲームのクレジットに Ruin の名前を入れたいなら、[プレスキット](https://azazel-labs.github.io/Ruin/press/)にロゴとそのまま貼れる文面があります。

内蔵の Inter フォントは SIL Open Font License です（[`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)）。数式に使う STIX Two Math も同じです（[`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)）。レイアウトのテストページは Taffy のもので、Taffy の MIT ライセンスです（[`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)）。そこで使われている Ahem フォントはパブリックドメインです（[`conform/fonts/COPYING`](../../conform/fonts/COPYING)）。残りは [Notices.md](../../Notices.md) にまとめてあります。
