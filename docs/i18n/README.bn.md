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
  <b>বাংলা</b> ·
  <a href="README.ta.md">தமிழ்</a> ·
  <a href="README.ur.md">اردو</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> এই পাতাটি 2027-01-02 তারিখের [ইংরেজি README](../../README.md)-এর যান্ত্রিক অনুবাদ। কোথাও না মিললে ইংরেজিটাই ঠিক বলে ধরতে হবে। ভুল চোখে পড়েছে? [আমাদের জানান](https://github.com/Azazel-Labs/Ruin/issues), কিংবা এই পাতাটি নিজেই শুধরে দিন।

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

<h3 align="center">গেম, অ্যাপ আর ছোট গ্যাজেটের UI। GPU, CPU, পুঁচকে-U। যেখানে বদলেছে শুধু সেখানেই আবার আঁকা হয়। লিখুন ওয়েবের মতো, imgui-র মতো, কিংবা (খানিকটা) Slate-এর মতো; গেমের মূল থ্রেডে চালানোর দরকার নেই; আঁকা হয় GPU-তে, আর শুধু CPU থাকলে CPU-তেই - দুর্দান্ত দ্রুত।</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>ব্রাউজারে চালিয়ে দেখুন</b></a> ·
  <a href="#how-it-works-by-a-button">কীভাবে কাজ করে, সেই ফিল্ম</a> ·
  <a href="#see-it-in-action">চলতে দেখুন</a> ·
  <a href="#write-it-your-way">নিজের মতো করে লিখুন</a> ·
  <a href="#put-it-in-your-engine">আপনার ইঞ্জিনে বসান</a> ·
  <a href="#ui-for-everybody">সবার জন্য UI</a> ·
  <a href="#tried-by-humans">মানুষ যেখানে চালিয়ে দেখেছে</a> ·
  <a href="#fast-and-measured">দ্রুত</a> ·
  <a href="#web-standards">ওয়েবের মানদণ্ড</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">প্রেস কিট</a>
</p>

**Ruin** হলো গেম আর অ্যাপের জন্য একটি UI সিস্টেম। আপনি লেখেন HTML আর CSS, কিংবা immediate mode-এ Rust, কিংবা retained উইজেট, অথবা এক পাতাতেই তিনটেই। Ruin পাতাটি CSS-এর নিয়মে সাজায়, GPU-তে আঁকে, আর তারপর একটা বদলের জন্য যেটুকু কাজ লাগে শুধু সেটুকুই করে: মাউস রাখলে একটা বোতাম আবার আঁকা হয়, কাউন্টার বদলালে এক লাইন লেখা নতুন করে গড়া হয়, আর যে ফ্রেমে কিছুই ঘটে না তাতে লাগে এক মাইক্রোসেকেন্ডের সামান্য ভগ্নাংশ।

কী পারে না, সেটাও Ruin আপনাকে স্পষ্ট বলে দেয়। যে প্রপার্টি সে উপেক্ষা করে আর যে মান সে পড়তে পারে না, তার প্রতিটির জন্য একটি বার্তা আসে, সঙ্গে লাইন, কলাম আর সমাধান। তাই কী চলে তা আপনাকে (বা [আপনার কোডিং এজেন্টকে](../../llms.txt)) আন্দাজ করতে হয় না, জানিয়ে দেওয়া হয়।

<a id="who-and-why"></a>

## কে আর কেন???

হাই - আমি [Nick](https://www.nickdarnell.com/), মানুষ - আর আমি আপনার UI-কে *Ruin* করতে চাই (ইংরেজিতে ruin মানে বারোটা বাজানো)। প্রায় 20 বছর ধরে আমি গেম ইন্ডাস্ট্রিতে সফটওয়্যার লিখছি (হাত দিয়ে)। তার বেশির ভাগটাই গেছে গাদা গাদা UI লিখতে। এর মধ্যে অন্তত এক দশক কেটেছে Epic Games-এ, আর তার একটা বড় অংশ Slate-এ কাজ করে আর UMG বানিয়ে। দেখুন, গেমের মতো জটিল কোনো প্রজেক্ট যদি কখনও বানিয়ে থাকেন, শেষে গিয়ে অন্তত 2+ খানা UI সিস্টেম জুটে যায়। Unreal-এর আছে Slate + SlateIM + UMG, Canvas UI, Motion Graphics, আর একটা WebView। এতগুলো আলাদা UI সিস্টেম! বেশির ভাগ গেমে শেষ পর্যন্ত থাকে গেমের UI-এর জন্য যা হোক একটা কিছু, আর ডিবাগ বা এডিটরের UI-এর জন্য dear imgui। অ্যাপের গল্পটা একই রকম, তবু আলাদা; সব জায়গায় চালাও, আর যেন সেখানকারই জিনিস মনে হয়।

এই প্রজেক্টের জন্য আমি বেশ কয়েকটা প্রোটোটাইপ বানিয়েছি, আর [Glyphux](https://github.com/Azazel-Labs/Glyphux)-এর মতো কিছু ছোট টুকরো রেখেও দিয়েছি, কিন্তু শেষমেশ ঠিক করলাম স্টাইলের ভিত হবে html/css। এটা বাড়ানো যায়, আর সত্যি বলতে কী, ওয়েবের যাবতীয় তথ্য চোখের সামনে তুলে ধরার উপায় বের করতে এর পেছনে মানুষের যত খাটনি আর তর্ক গেছে, তত আর প্রায় কিছুতেই যায়নি। অন্য যা-ই হোক - হতো এরই একটা বাজে, আরও গোঁয়ার সংস্করণ।

কিন্তু - ডিজাইনটা যদি শুধুই একটা webview বা libRocket গোছের জিনিসে আটকে রাখতাম, তাহলে সেটা হতো আরও একটা UI ইঞ্জিন, যার পাশে শেষে অন্য কাজের জন্য আবার আরেকটা UI সিস্টেম লাগত।

তো - এই হলো ব্যাপার। আপনার গেম বা অ্যাপের জন্য শেষ যে UI সিস্টেমটা লাগবে, আমি সেটাই বানানোর চেষ্টা করছি। ডিবাগিং UI চাই? আমি আছি তো। 3D মিনিম্যাপ? আমি আছি তো। বাহারি, স্টাইল করা UI? আমি আছি তো। সব জায়গায় চলবে এমন? আমি আছি তো। দ্রুত? আমি আছি তো। দুনিয়ার সব ভাষায় চলবে? আমি আছি তো। জবরদস্ত বিল্ট-ইন ডিবাগিং টুল, উইজেট রিফ্লেক্টর, স্টাইল ডিবাগার, ফ্রেম ডিবাগ করার টাইমলাইন রেকর্ডার চাই? আমি আছি তো। এমবেডেড ডিভাইসের UI? ইবুক রিডার? VR? গাড়ির UI? আমি আছি তো।

আসুন - আমার সঙ্গে, চিরকালের মতো UI-কে *Ruin* করে দিই।

দাঁড়ান, আর একটা - UI-তে গিয়ে সারাবেন না, *Ruin* করে দিন।

**নতুন কী**, ছবিতে। সবচেয়ে নতুন তিনটি, আর [সব রিলিজ নোট](https://azazel-labs.github.io/Ruin/notes/)।

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Ruin কেন

HUD, ডিবাগ প্যানেল, এডিটর আর অ্যাপ, সবকিছুর জন্য একটাই UI সিস্টেম, যেখানেই আপনি প্রকাশ করুন না কেন:

| | কোথায় চলে |
|---|---|
| 🖥️ **কম্পিউটার** | Windows, macOS আর Linux, এবং কিয়স্ক আর ইনস্টলারের জন্য [ডেস্কটপ ছাড়াই Linux](../../examples/installer/README.md) |
| 📱 **ফোন ও ট্যাবলেট** | [Android](../../docs/guide.md#an-android-app) আর [iOS](../../docs/guide.md#an-ios-app), সিস্টেমের নিজের কিবোর্ড, ক্লিপবোর্ড, ফন্ট আর লেখার মাপ সমেত, [HarmonyOS](../../examples/harmony/README.md), যেখানে আপাতত শুধু ক্লিপবোর্ডটাই বাকি, আর Phosh বা Plasma Mobile-ওয়ালা [যেসব ফোন নিজেরাই Linux-এ চলে](../../examples/linux-phone/README.md) |
| 🌐 **ওয়েব** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), WebGPU বা WebGL 2-র ওপরে, কোনোটাই না থাকলে CPU-তে, আর [বোতামওয়ালা ফোন](../../examples/cloud-phone/README.md), যেগুলো অ্যাপ পায় Cloud Phone-এর সার্ভার থেকে |
| 🎮 **গেম ইঞ্জিন** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md), কিংবা [আপনার নিজের](../../docs/engines.md), Rust বা C থেকে |
| 📺 **টিভি** | [Android TV, Google TV](../../examples/tv/README.md) আর [Apple TV](../../examples/tv/README.md#on-an-apple-tv), সোফায় বসে, রিমোট দিয়ে |
| 📖 **ই-রিডার** | [reMarkable আর Kobo](../../examples/ereader/README.md), ছুঁয়ে, তাদের কালির 16টা ধূসর রঙে |
| ⌚ **ঘড়ি ও গাড়ি** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) আর [Android Automotive](../../examples/car/README.md), ছুঁয়ে, ঘড়ির ক্রাউন ঘুরিয়ে বা গাড়ির নিজের নব দিয়ে |
| 🥽 **হেডসেট** | [ব্রাউজারে VR](../../docs/guide.md#in-a-headset), কন্ট্রোলার, হাত বা মাথা ঘুরিয়ে, আর [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro)-তে জানালায় একটি iPad অ্যাপ, চোখ আর চিমটি দিয়ে |
| 👓 **স্মার্ট চশমা** | [Meta Ray-Ban Display আর Even Realities G2](../../examples/glasses/README.md), আলোর সরু রেখায়, যার পেছনে কিছু নেই, সোয়াইপ আর চিমটি বা টোকায় |
| 🎹 **অডিও প্লাগইন** | [VST3 আর CLAP](../../examples/audio-plugin/README.md), গানের অ্যাপের নিজের জানালায়, নবগুলো প্লাগইনের প্যারামিটারের সঙ্গে জোড়া |
| 📟 **টার্মিনাল** | [অক্ষর দিয়ে](../../examples/terminal/README.md), কিংবা টার্মিনাল ছবি দেখাতে পারলে আসল পিক্সেলে, SSH দিয়েও |
| 👾 **হ্যান্ডহেল্ড কনসোল** | [Nintendo DS](../../examples/nds/README.md), প্রতিটি স্ক্রিনে একটা করে পাতা আর একটা স্টাইলাস সমেত, [Nintendo 3DS](../../examples/3ds/README.md), ওপরের স্ক্রিনে সত্যিকারের গভীরতা সমেত, [PS Vita](../../examples/vita/README.md), ছুঁয়েও, বোতামেও, [PSP](../../examples/psp/README.md), আর [Anbernic আর অন্য যেগুলো Linux-এ চলে](../../examples/handheld/README.md), তাদের নিজের বোতামে, ডেস্কটপ আর GPU ছাড়াই |
| 🎛️ **Stream Deck** | [সব কটি বোতামের পেছনে একটাই পাতা](../../examples/streamdeck/README.md), তাই ছবিটা এক বোতাম থেকে পরেরটায় গড়িয়ে যায়, আর USB দিয়ে পাঠানো হয় শুধু যেটুকু বদলেছে |
| 🕹️ **পুঁচকে জিনিস** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) আর ইলেকট্রনিক কাগজ, [ব্যাটারিতে ঘুমন্ত](../../examples/epaper/README.md) বা [আঙুলের নিচে](../../examples/papers3/README.md): পাতাটি আগেভাগেই কম্পাইল করা থাকে, আর গোটা প্রোগ্রাম 46 থেকে 240 KB |

ফোনের অ্যাপ, টিভি, ই-রিডার, ঘড়ি, গাড়ি, হেডসেট, স্মার্ট চশমা, হ্যান্ডহেল্ড কনসোল, Stream Deck আর পুঁচকে জিনিসগুলো এ পর্যন্ত শুধু এমুলেটর আর সিমুলেটরেই চলেছে, বোতামওয়ালা ফোন শুধু তেমন করে সাজানো একটা ব্রাউজারে, আর আসল গেমপ্যাড বা Steam Deck-এ এখনও কেউ চালিয়ে দেখেনি। আপনার কাছে আছে? [কেমন চলল জানান](#tried-by-humans)।

- ✍️ **লেখার তিনটি উপায়, ইচ্ছেমতো মেশান।** স্ক্রিন আর মেনুর জন্য HTML আর CSS, ডিবাগ প্যানেল আর টুলের জন্য immediate mode, আর অ্যাপের জন্য retained উইজেট, যার `ui!` ম্যাক্রো কম্পাইলের সময়েই যাচাই হয়।
- 🔗 **যে মার্কআপ আপনার কোডকে ডাকে।** `{{money(gold)}}` একটা মান দেখায়, `{{if ready}}…{{/if}}` ঠিক করে কী দেখা যাবে, আর `on:activated="{{buy(item.id)}}"` ডাকে আপনার হ্যান্ডলারকে, Rust, C, C#, Lua, Python, Godot বা কোনো স্ক্রিপ্টে ([কীভাবে](../../docs/binding.md))।
- 📐 **ওয়েবের নিজের মানদণ্ডে লেআউট।** Flexbox, গ্রিড, ফ্লোট, পজিশনিং আর লাইনের ভেতরের লেখা, ব্রাউজার নির্মাতাদের যৌথ পরীক্ষায় যাচাই করা। JavaScript লাগে না এমন 21,317টি CSS পরীক্ষার তিন-চতুর্থাংশের বেশি Ruin পাস করে ([সেগুলোতে কী কী আছে](#web-standards))।
- ⚡ **দ্রুত, আর প্রতিটি ফ্রেমেই দ্রুত।** একটা বদল যেখানে পৌঁছায় শুধু সেখানেই আবার স্টাইল, লেআউট বা আঁকা হয়। ট্রানজিশন, কিফ্রেম আর 3D উল্টানো চলে GPU-র ঘড়িতে, নতুন করে কিছুই সাজাতে হয় না। যে ফ্রেমে কিছু ঘটে না তাতে এক মাইক্রোসেকেন্ডও লাগে না।
- 🎮 **গেমের জন্য গড়া।** Ruin-এর নিজের জানালা [গেমপ্যাড পড়ে](../../docs/guide.md#gamepads-in-the-window), আর খেলোয়াড়ের হাতে যেটা আছে পাতায় তারই [বোতামগুলো](../../docs/input.md#pictures-of-the-buttons) দেখা যায়। ভাগ করা স্ক্রিনে প্রত্যেক খেলোয়াড় নিজের লেখার কার্সর আর অন-স্ক্রিন কিবোর্ড পায়, আর `ruin check --deck` খুঁজে দেয় কোন লেখা Steam Deck-এর জন্য বেশি ছোট। আপনার ইঞ্জিনে Ruin আপনার জব সিস্টেম আর আপনার রেন্ডারার ব্যবহার করতে পারে।
- 🛰️ **যে UI জগতের ভেতরে দাঁড়ায়।** [macroquad বাদে ওপরের সব ইঞ্জিনে](../../docs/world.md) পাতা 3D দৃশ্যের মধ্যে ঝুলতে পারে, মাঝে কোনো টেক্সচার ছাড়াই সোজা দৃশ্যের ফ্রেমে আঁকা: যেকোনো দূরত্ব থেকে ঝকঝকে, পাঠককে ঘিরে বাঁকানো, স্তরগুলো সামনে আলাদা হয়ে ভাসে, আর গেমের জিনিস তার সামনে দিয়ে যেতে পারে। Unreal-এ তার লিভার বা মিটার হতে পারে [সেখানকার সত্যিকারের একটা](../../examples/unreal/README.md#controls-the-game-draws): [Cold Berth](../../examples/unreal/README.md#cold-berth) এমন একটি গেম যাতে আর কোনো HUD নেই।
- 🏠 **সব সিস্টেমেই ঘরের মতো।** একটাই স্টাইল, `ruin:native`, যেখানে চলছে সেই অনুযায়ী Windows 11, macOS, GNOME, KDE, iOS বা Android-এর মতো দেখায়, আর ব্যবহারকারীর ডার্ক মোড মেনে চলে। স্ক্রিন রিডার কম্পিউটারে Ruin-এর জানালার পাতা পড়তে পারে, ওয়েবেও পারে। কিংবা সিস্টেমকে পাত্তা না দিয়ে এমন চেহারা দিন যা আর কিছুর মতো নয়।
- 🔌 **GPU লাগে না।** Ruin-এর CPU রেন্ডারার একই পাতা আঁকে, আর GPU-রটার মতোই শুধু যা বদলেছে তা-ই আবার আঁকে। GPU-র কোড বাদ দিয়ে বানালে এটি এমবেডেড Linux ডিভাইসেও মানায়: কিয়স্ক, কন্ট্রোল প্যানেল, ছোট বোর্ড।
- 🌍 **সত্যিকারের লেখা।** অক্ষরের গড়ন ঠিক রেখে লেখা, একই স্টাইল শিট থেকে ডান-থেকে-বাঁয়ে পাতা, রঙিন ইমোজি, গণিত, যেকোনো মাপে ঝকঝকে MSDF লেখা, আর এমন লেখা যা প্রতিটি ভাষায় বাক্সে আঁটতে ছোট বা বড় হয়।
- ✨ **মজার জিনিসগুলো।** পেছনের দৃশ্য ঝাপসা করা, ফিল্টার, 3D ট্রান্সফর্ম আর 3D ভিউ, ছবির বর্ডার, SVG, Lottie, গ্রেডিয়েন্ট, Rust-এ লিখে CSS থেকে বসানো নিজের GPU ইফেক্ট, ডকিং, 100,000 সারির ভার্চুয়ালাইজড টেবিল, আর ড্র্যাগ অ্যান্ড ড্রপ।
- 🔍 **ইন্সপেক্টর আর ফ্রেম ডিবাগার সঙ্গেই আছে।** Ruin-এর জানালায়, কিংবা ওপরের যেকোনো ইঞ্জিনে আপনার গেমের ভেতরে Ctrl+Shift+W চাপুন, একটা এলিমেন্ট বেছে নিয়ে দেখুন তার স্টাইল, তার অ্যানিমেশন আর মার্কআপ বা কোডের যে লাইন তাকে বানিয়েছে। কোথাও আটকে গেলে তার আশপাশের ফ্রেমগুলো রেকর্ড করুন আর পিছিয়ে গিয়ে দেখুন কোনটায় কত খরচ হয়েছে, কিংবা একটা ফ্রেম ধরে রেখে আঁকার প্রতিটি ধাপ একে একে চালিয়ে দেখুন। একটা ছোট পারফরম্যান্স ওভারলে শেষ 120টি ফ্রেম দেখায় আর সর্বশেষ রিবিল্ডের পেছনে কোন এলিমেন্ট ছিল তার নাম বলে, আর সেভ করা ফ্রেম বা রেকর্ডিং পরে পড়ে দেয় `ruin capture` ([কীভাবে](../../docs/inspector.md))।

<a id="how-it-works-by-a-button"></a>

## কীভাবে কাজ করে, একটা বোতামের মুখে

<a href="https://azazel-labs.github.io/Ruin/film/#lang=bn"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ ফিল্মটি চালান**](https://azazel-labs.github.io/Ruin/film/#lang=bn): ঊনত্রিশ মিনিট ধরে দেখুন একটা বোতাম কীভাবে মার্কআপ থেকে পিক্সেলে পৌঁছায়, আর একটা ক্লিক কীভাবে পাতায় ফিরে আসে। এটা ভিডিও নয়। আপনি দেখতে দেখতেই Ruin প্রতিটি ফ্রেম আঁকে, আর ফিল্ম, তার কথক, তার শব্দ আর প্লেয়ার, সব মিলিয়ে [একটাই HTML ফাইল](../../examples/film/player), যার আর কোনো ফাইল লাগে না।

<a id="see-it-in-action"></a>

## চলতে দেখুন

নিচের প্রতিটি ক্লিপে Ruin নিজেই নিজেকে আঁকছে: কোনো পাতা বা Rust অ্যাপ ব্যবহারকারীর মতো করেই চালানো হয়েছে, মাউস, কি আর টাইপ করে, আর ফ্রেম ধরে ধরে রেকর্ড করা হয়েছে।

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>CSS-এর নিয়মে লেআউট</b>: flex-এর ভাঁজ হওয়া, গ্রিড আর লেখা, প্রতিটি প্রস্থে নতুন করে সাজানো (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>মাপ বুঝে বদলানো গ্রিড</b>: মিডিয়া কোয়েরি, স্প্যান আর <code>order</code> একটা চালু ড্যাশবোর্ডকে চার কলাম থেকে একে নামায়, আর তার বারগুলো পুরো সময় GPU-তে নড়তে থাকে (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
immediate mode-এ <b>100,000 সারি</b>, একবারে এক স্ক্রিন করে বানানো: সাজান, কলামের মাপ বদলান, ছেঁকে নিন আর বেছে নিন (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>যে গেম HUD কখনও স্থির থাকে না</b>: বার, কুলডাউন, 2,400 বিন্দুর রাডার, শত্রু আর ক্ষতির সংখ্যা, হাজার হাজার এলিমেন্ট যা অ্যাপ প্রতি ফ্রেমে Ruin-এর দ্রুত পথে লেখে, আর তীর-চিহ্নের কি বা ডি-প্যাডে চলা একটা পজ মেনু, এমন এক জগতের ওপরে যা গেম নিজেই একটা canvas-এ এক শেডার পাসে আঁকে (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>একসঙ্গে 14,400 অ্যানিমেশন</b>: 4,800টি টাইল GPU-র ঘড়িতে ঘুরছে, রং বদলাচ্ছে আর মিলিয়ে যাচ্ছে, চলার সময় নতুন করে কিছুই সাজানো হয় না (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ লাইভ</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>ফিল্ড আর ফোকাস</b>: মাউস রাখা, চাপা, টাইপ করা, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ লাইভ</a>)।</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>একটা গেম মেনু</b>, মাউসে আর কি-তে, গেমপ্যাডের ডি-প্যাড যেমন চালাত (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ লাইভ</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>ড্র্যাগ অ্যান্ড ড্রপ</b>, কোনো কোড ছাড়াই: <code>draggable</code>, <code>dropzone</code> আর <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ লাইভ</a>)।</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>সব কন্ট্রোল</b>, টোকেনের একটাই স্টাইল শিট (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
একই স্টাইল শিট থেকে <b>ডান থেকে বাঁয়ে</b>: লজিক্যাল প্রপার্টিগুলো (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) <code>direction</code> মেনে চলে, আর আরবি লেখার গড়ন আর ক্রম ঠিক করা হয় (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>আধুনিক CSS, কোনো কোড নয়</b>: <code>:has(input:checked)</code> কোনটায় টিক দেওয়া আছে তা দেখে প্রতিটি কার্ড, গুনতি আর বোতামের স্টাইল ঠিক করে, প্রতিটি রং <code>oklch()</code> কিংবা তা থেকে <code>color-mix()</code> আর আপেক্ষিক রং দিয়ে বানানো, আর নিয়মগুলো একটার ভেতরে আরেকটা লেখা (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>কন্টেইনার কোয়েরি</b>: একটাই ইউনিট কার্ড, তিন রকম লেআউট, <code>@container</code> প্রতিটি বেছে নেয় জানালার নয়, যে প্যানেলে কার্ডটি বসে আছে তার প্রস্থ দেখে, আর চেকবক্সে <code>:has()</code> দিয়ে খোলা-বন্ধ হওয়া একটা ভাঁজ <code>width</code> ট্রানজিশনে তালিকাটা সরায়, চলতে চলতেই কার্ডগুলোর লেআউট বদলায় (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Flex ট্রানজিশন</b>: ইনলাইন SVG ছায়ামূর্তির একটা হিরো বাছাই, <code>drop-shadow</code>-এর আভা সমেত; মাউস রাখলে <code>flex-grow</code> ধীরে বদলায়, আর প্রতিটি প্যানেল চওড়া হতে হতে <code>cqi</code> এককে নিজের নাম বড় করে আর <code>@container</code> দিয়ে নিজের পরিসংখ্যান দেখায়, সবই চলতে চলতে; হিরো বাছা মানে একটা রেডিও আর <code>:has()</code>, কোনো কোড নেই (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>লেআউট ট্রানজিশন</b>: প্রতিটি সারি সব রকম সাজানোয় নিজের জায়গা একটা কাস্টম প্রপার্টিতে রাখে, আর তার <code>top</code> চলে যেটা বাছা হয়েছে সেই অনুযায়ী; <code>top</code> ধীরে বদলায়, তাই পাতা প্রতি ফ্রেমে নতুন করে সাজে আর সারিগুলো পিছলে নতুন জায়গায় যায়, একটা রেডিও আর <code>:has()</code> দিয়ে, কোনো কোড ছাড়াই (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>প্যাডে চলাফেরা</b>: <code>navkeys="dpad"</code> ওপর-নিচ দিয়ে সেটিংসের তালিকায় হাঁটে, স্লাইডার, রেডিও বোতাম আর ড্রপ-ডাউন পেরিয়ে, যেগুলো বাঁ-ডান নেয়, আর Enter একটা সুইচ চালু-বন্ধ করে; প্রিভিউ আর সাহায্যের লেখা সাড়া দেয় <code>:has()</code> দিয়ে, কোনো কোড ছাড়াই (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>ভাগ করা স্ক্রিনে কিবোর্ড</b>: চার খেলোয়াড় যে যার প্যাড আর অন-স্ক্রিন কিবোর্ড দিয়ে নিজের ভাঁড়ার খোঁজে, QWERTY, AZERTY, A থেকে Z গ্রিড আর ডি-প্যাডের জন্য সাজানো একটা গ্রিডে, সব একসঙ্গে, সিস্টেমের কোনো কিবোর্ড ছাড়াই; প্রতিটি কিবোর্ড তার খেলোয়াড়ের অংশের ভেতরেই থাকে (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>অ্যাঙ্কর পজিশনিং</b>: প্রতিটি টুলটিপ আর মেনু <code>position-area</code> দিয়ে তার খোপের গায়ে বসে, আর ধারে এসে <code>position-try-fallbacks</code> দিয়ে উল্টো দিকে যায়; লগ স্ক্রল করলে একটা ট্যাগ তার চিহ্নিত কোয়েস্টের সঙ্গে সঙ্গে চলে, আর কোয়েস্ট চোখের আড়ালে গেলে <code>position-visibility</code> তাকে লুকোয়, কোনো কোড ছাড়াই (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
যেকোনো ভাষায় <b>যে লেখা এঁটে যায়</b>: <code>text-fit: shrink</code> প্রতিটি লেবেলকে ঠিক ততটুকু ছোট করে যাতে বোতামে ধরে, <code>text-fit: grow</code> শিরোনামকে তার প্রস্থের সমান বড় করে, আর Ruin-এর নিজের <code>text-fit: shrink box</code> টিপটাকে এমন মাপে আবার ভাঁজ করে যাতে বাক্সে আঁটে (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ লাইভ</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Immediate mode</b>, ঠিক ImGui-এর মতো করে লেখা (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ লাইভ</a>)।</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Retained উইজেট</b>, <code>ui!</code> ম্যাক্রো আর ডেটা বাইন্ডিং দিয়ে (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ লাইভ</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
immediate mode-এ <b>একটা গেম এডিটর</b>: ট্রি, ড্রপডাউন, মেনু, আর <a href="../../docs/properties.md">একটা struct থেকে</a> বানানো ইন্সপেক্টর (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ লাইভ</a>)।</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
GPU-র ঘড়িতে <b>কিফ্রেম আর ট্রানজিশন</b>, নতুন করে কিছুই সাজাতে হয় না (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>নথিভুক্ত কাস্টম প্রপার্টি</b> (<code>@property</code>) ট্রানজিশন আর অ্যানিমেশনে চলে, তাই গ্রেডিয়েন্টের কোণ বা রিংয়ের অগ্রগতি মসৃণভাবে বদলায় (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
পার্সপেক্টিভে <b>3D ট্রান্সফর্ম</b>, যেখানে উল্টো দিকে ঘোরা তলগুলো লুকিয়ে যায় (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>পার্সপেক্টিভ</b>: 3D-তে ঘোরানো প্রতিটি কভার সোজা তার প্রজেকশনের ভেতর দিয়ে আঁকা হয়, তাই শিরোনাম আর ছবি সব গভীরতাতেই ঝকঝকে থাকে; কে কতটা ঘুরবে তা ঠিক হয় বাছাই করা কভারের কোন পাশে সে আছে তা দিয়ে, <code>:has()</code> আর সহোদর কম্বিনেটরের মাধ্যমে, আর <code>transform</code> ট্রানজিশনে তারা পিছলে সেখানে যায় (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D ভিউ</b>: একটা এলিমেন্টের বাক্স নিজের একটা ক্যামেরা পায়, আর কয়েক লাইন Rust প্রতি ফ্রেমে তাতে রিং, বৃত্তচাপ, চাকতি আর তীর আঁকে, যেকোনো কোণে নিখুঁত প্রজেকশনে; ক্লিক করলে তার নিচের আকৃতিটা বাছা হয়, আর কলসাইনগুলো সাধারণ মার্কআপ, দৃশ্যের নানা বিন্দুতে গাঁথা (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>আলো-পড়া গোলক আর ক্যাপসুল</b>: 3D ভিউতে গোলক হলো তার নিখুঁত রূপরেখা, ভেতরে এমন গ্রেডিয়েন্ট যা একটা আলো থেকে তার ছায়া গড়ে, চকচকে দাগ সমেত, আর ক্যাপসুলের ছায়া পড়ে আড়াআড়ি, দণ্ডের মতো; একটা ছোট Rust অ্যাপ ক্যাফেইনের পরমাণু আর বন্ধনগুলোকে পেছন থেকে সামনে সাজিয়ে প্রতি ফ্রেমে আঁকে, আর বাছা পরমাণুর ওপরের লেবেলটি তাতে গাঁথা মার্কআপ (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>গোটা দ্বীপ, একটাই ম্যাপ</b>: একটা 3D ভিউ উপকূল থেকে রাস্তা পর্যন্ত যায়, মাঝে কোনো লোডিং নেই। একটা Rust অ্যাপ দ্বীপটা বানায় আর মডেল হিসেবে তুলে দেয়, যা GPU রেখে দেয়, দূরে মোটা দাগের আর কাছে সূক্ষ্ম; নাম আর আইকনগুলো মাটিতে গাঁথা মার্কআপ, যারা একে অন্যকে জায়গা ছেড়ে দেয়, আর ভুল মোড় নিলে স্যাট-ন্যাভ অন্য পথ খুঁজে নেয়। মাউস, আঙুল বা গেমপ্যাড, সবেই চলে (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>যে মাটি খোঁড়া যায়</b>: 3D ভিউতে ভক্সেলের জমি, যার পৃষ্ঠ বের হয় marching cubes দিয়ে, তাই তাতে গুহা আর ঝুলে থাকা পাথর আছে, তবু মসৃণ। খোঁড়া, গড়া আর মসৃণ করা শুধু ছোঁয়া অংশটুকুই নতুন করে বানায় (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>যে লুট-লেবেল স্থির থাকে</b>: প্রতিটি নাম একটা বোতাম, জিনিসটা পড়ার সঙ্গে সঙ্গে অ্যাপ বানায় আর 3D ভিউতে তার ওপরে বসায়। সবচেয়ে কাছের ফাঁকা জায়গাটা সে নেয় আর ক্যামেরা হিরোর পেছনে চললেও সেটা ধরে রাখে; একটা জিনিস তুলে নিলে আর কোনো নাম নড়ে না। জায়গা বাছার কোডটা আলাদা একটা ছোট ফাইল, ধার নিতে পারেন (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>একটা ভিজ্যুয়াল নভেল, টাইপ হয়ে ওঠা</b>: প্রতিটি অক্ষর আসে নিজের আলাদা অ্যানিমেশন-বিলম্বে, তাই টাইপ হতে থাকা লাইনের খরচ শুধু ঘড়িটুকু, আর টাইপ নির্দিষ্ট শব্দে পৌঁছালে চরিত্ররা সাড়া দেয়। গল্পটাও মার্কআপ, ইংরেজি, জার্মান আর আরবিতে, বেছে নেওয়ার উত্তর আর দুটো সমাপ্তি সমেত; একটা ছোট Rust অ্যাপ সেটা পড়ে (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>আড়ালের রেখা, ফিকে করে</b>: 3D ভিউতে ভরাট গোলক আর ক্যাপসুল তাদের পেছনের রেখা ঢেকে দেয়, আর Ruin প্রতিটি রেখা, রিং আর কক্ষপথকে যেখানে চোখের আড়ালে যায় সেখানে ভাগ করে ওই অংশটা হালকা করে আঁকে, তাই গ্রহের উল্টো দিক আর তার পেছন দিয়ে যাওয়া কক্ষপথ তবুও বোঝা যায়; চাঁদগুলোর নাম 3D-তে বসানো লেখা (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Clip-path আকৃতি</b>: <code>polygon()</code>, <code>circle()</code> আর <code>inset()</code> শেডারে প্রতিটি পিক্সেলের জন্য নিখুঁতভাবে হিসাব করা, যেকোনো মাপে ধারালো, কোনো মাস্ক ছাড়াই; প্রতীকটির বারোটি বিন্দু নথিভুক্ত কাস্টম প্রপার্টিতে থাকে, তাই ট্রানজিশনে এক আকৃতি থেকে আরেক আকৃতিতে গলে যায় (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>ডকিং</b>: একটা ট্যাব প্যানেলের ধারে টেনে নিলে প্যানেল ভাগ হয়, তার ট্যাবগুলোর মাঝে ফেললে সেখানে জমা হয়, আর নিজের প্যানেলের ভেতরে ফেললে ভেসে ওঠে এমন এক জানালায় যা সরানো আর ছোট-বড় করা যায়; লেআউটটা একটা মান, অ্যাপ সেটা রাখে আর এক লাইন লেখা হিসেবে সেভ করে (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>উইজেট ইন্সপেক্টর</b>: Ruin-এর যেকোনো জানালায় Ctrl+Shift+W, কিংবা C API-র মাধ্যমে কোনো গেমের জানালায়। একটা এলিমেন্ট বেছে দেখুন তার বাক্স, কোথায় লেখা হয়েছে, তার স্টাইল, ক্যাসকেড আর অ্যানিমেশন, ধারে ডক করা কিংবা ভাসমান জানালায়, যা সরানো আর ছোট-বড় করা যায় (<a href="../../docs/inspector.md">ইন্সপেকশন</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>এ আপনার কোড চেনে।</b> Rust বা C-তে বানানো UI-তে ইন্সপেক্টর দেখায় কোন লাইন কোন উইজেট বানিয়েছে। অ্যাপের দিকে মাউস নিলে সেও পিছু পিছু যায়; একটা লাইনে ক্লিক করলে আপনার এডিটরে খোলে, কিংবা সেই লাইন দিয়ে ছেঁকে দেখুন সে আর কী কী বানিয়েছে (<a href="../../docs/inspector.md#where-code-built-a-widget">কোডের জায়গা</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>স্বাদ</b>: একটা কলেই সব কন্ট্রোলের চেহারা বদলে যায়, ঠাসা এডিটর থেকে দৃশ্যের ওপরে গেম HUD পর্যন্ত (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ লাইভ</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
<b>Lottie</b> অ্যানিমেশন, একটা এলিমেন্ট হিসেবে (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ লাইভ</a>)।</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>ব্যাকড্রপ ফিল্টার</b>: ঝাপসা আর রঙের গাঢ়ত্ব, অ্যানিমেশন সমেত (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Rust-এ লেখা ইফেক্ট</b>, নাম দিয়ে নথিভুক্ত আর CSS থেকে বসানো: <code>effect: lightning</code>, রং, সংখ্যা আর বিস্তারের জন্য কাস্টম প্রপার্টি সমেত, যেগুলো ট্রানজিশনে মসৃণভাবে বদলায় (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ লাইভ</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>ব্লেন্ড মোড</b>: CSS-এর <code>mix-blend-mode</code>-এর ষোলোটিই, multiply থেকে luminosity, GPU আর CPU দুটোতেই এক রকম (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ লাইভ</a>)।</td></tr>
</table>

<a id="write-it-your-way"></a>

## নিজের মতো করে লিখুন

এখানে নতুন? [শুরু করা](../../docs/start.md) পাতায় এগুলোর প্রতিটির জন্য কপি করার মতো একটা গোটা প্রোগ্রাম আছে।

**HTML আর CSS**, বদলানোর সঙ্গে সঙ্গে আবার লোড হয়, Ruin যেখানে সমর্থন করে সেখানে ওয়েবের মানদণ্ডের CSS-ই চলে:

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

দেখতে হলে `menu.html` নামে সেভ করুন আর `ruin` কমান্ড দিয়ে খুলুন, যা [Rust](https://rustup.rs) 1.93 বা তার পরের সংস্করণ দিয়ে ইনস্টল হয়:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Linux-এ আগে libudev-এর হেডার ইনস্টল করুন (`apt install libudev-dev`, কিংবা `dnf install systemd-devel`): জানালাটি তা দিয়েই গেমপ্যাড পড়ে।

কিংবা [ব্রাউজারেই](https://azazel-labs.github.io/Ruin/playground/) একটা পাতা বদলে দেখুন, কিছুই ইনস্টল করতে হবে না। Rust অ্যাপে এটা এক লাইন:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Immediate mode**, ঠিক যেমন Dear ImGui লেখা হয়। একই UI বানায় এমন ফ্রেমে কিছুই বদলায় না:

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

**Retained উইজেট**, যা আপনার ডেটার সঙ্গে সঙ্গে চলে, আর ভুল ধরা পড়ে কম্পাইলের সময়েই:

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

## আপনার ইঞ্জিনে বসান

Unreal, Unity, Godot, Bevy, macroquad আর Lumina-র জন্য [প্রতিটি রিলিজে](https://github.com/Azazel-Labs/Ruin/releases/latest) ডাউনলোড করার মতো একটা প্লাগইন থাকে: খুলে নিন আর আপনার গেমের ফোল্ডার দিয়ে তার `setup.bat` বা `setup.sh` চালান। দরকার হলে সে Rust ইনস্টল করে, সোর্স থেকে বানায়, আর ইঞ্জিন যেখানে খোঁজে সেখানে প্লাগইনটা রাখে।

- **Rust:** একটাই crate, `ruin`; জানালা, GPU রেন্ডারার আর লেখার প্রতিটি উপায় একেকটা feature-এর পেছনে। সেগুলো বাদ দিলে GPU বা জানালার কোনো কোডই কম্পাইল হয় না।
- **আপনার নিজের রেন্ডারার:** Ruin-এর ডিসপ্লে লিস্ট বা প্রতি ফ্রেমের পার্থক্যটুকু পড়ুন, আর নিজের মতো করে আঁকুন।
- **C আর C++:** একটা লাইব্রেরি লিঙ্ক করুন, প্রতি ফ্রেমে একবার ডাকুন, আর যা ফেরত দেয় তা একটা শেডার দিয়ে আঁকুন, যেমন Dear ImGui-তে করতেন। [`ruin.h`](../../crates/ruin-capi/include/ruin.h) নিজে থেকে তৈরি হয় আর CI-তে যাচাই হয়।
- **C# আর Unity:** গোটা C API-র P/Invoke বাইন্ডিং, হেডারের সঙ্গে একসঙ্গে তৈরি আর CI-তে পরীক্ষিত ([ডকস](../../docs/csharp.md)), আর একটা Unity কম্পোনেন্ট যা পাতা দেখায় ([উদাহরণ](../../examples/unity/README.md))।
- **Lua:** সাধারণ একটা Lua টেবিল দেখায় এমন পাতা, LuaJIT আর LÖVE-এর জন্য, গোটা C API-র ওপরে ([ডকস](../../docs/lua.md))।
- **Swift:** পাতার একটা এলিমেন্ট একটা মান হিসেবে, তার সবকিছু সমেত, গোটা C API-র ওপরে ([ডকস](../../docs/swift.md)), আর একটা [Apple Watch অ্যাপ](../../examples/apple-watch/README.md)।
- **Python:** জানালা আর ছবি, যার মানগুলো সাধারণ list, dict আর dataclass, আর পাতা যা ডাকে তার জন্য ডেকোরেটর ([ডকস](../../docs/python.md))।
- **অন্য যেকোনো ভাষা:** C API-র বর্ণনা একটা JSON ফাইলে আছে, তা থেকে র‍্যাপার তৈরি করার জন্যই ([গাইড](../../docs/other-languages.md))।
- **লেখার আপনার নিজের ধরন:** প্রতিবারের নতুন রূপকে আগেরটার সঙ্গে মেলানোর কাজটা Rust আর C-তে সবার জন্য খোলা, তাই একটা গেমের নিজের ভাষা থাকতে পারে। নমুনাটি হলো Lua-র সঙ্গে মেশানো HTML আর CSS ([গাইড](../../docs/front-ends.md))।
- **Godot 4:** Godot-এর নিজের `RenderingDevice` দিয়ে আঁকা একটা `RuinView` নোড, আপনার 3D দৃশ্যের ওপরে, আর C#-এ একই জিনিস `RuinPage` ([উদাহরণ](../../examples/godot/README.md))।
- **Bevy 0.20:** একটা `RuinPage` কম্পোনেন্ট, Bevy-র নিজের GPU ডিভাইসে আঁকা, ক্লিকগুলো Bevy ইভেন্ট হয়ে আসে ([উদাহরণ](../../examples/bevy/README.md))।
- **Unreal Engine 5:** [Ferreal](https://github.com/Azazel-Labs/Ferreal) দিয়ে Rust-এ লেখা একটা `URuinView`, Unreal-এর GPU-তে Ruin-এর নিজের শেডার দিয়ে আঁকা ([উদাহরণ](../../examples/unreal/README.md))। শুধু C++-এর প্লাগইন তার বদলে আগে থেকে বানানো লাইব্রেরি নেয়, Rust লাগে না ([কীভাবে](../../docs/consoles.md#in-unreal-engine))।
- **Lumina 0.1:** জানালার ওপরে কিংবা জগতের ভেতরে দাঁড়ানো একটা পাতা, C API-র মাধ্যমে একটা C++ ইঞ্জিনের নিজের Vulkan রেন্ডারার দিয়ে আঁকা, শেডারগুলো Slang-এ লেখা ([উদাহরণ](../../examples/lumina/README.md))।
- **macroquad 0.4:** একটা `RuinPage`, যা আপনি নিজের গেম লুপে আপডেট করেন আর আঁকেন, কম্পিউটারে, ব্রাউজারে আর ফোনে ([উদাহরণ](../../examples/macroquad/README.md))।
- **অডিও প্লাগইন:** VST3 বা CLAP প্লাগইনের এডিটর হিসেবে একটা পাতা, গানের অ্যাপের নিজের জানালায়, নবগুলো প্লাগইনের প্যারামিটারের সঙ্গে জোড়া ([উদাহরণ](../../examples/audio-plugin/README.md))।
- **এমবেডেড ডিভাইস:** X11 বা Wayland সমেত Linux-এ `window-software` ফিচার এমন একটা জানালা খোলে যা শুধু CPU আঁকে, বিল্ডে wgpu থাকেই না। Rust-এর স্ট্যান্ডার্ড লাইব্রেরি লাগে, তাই এটা অপারেটিং সিস্টেম চলে এমন বোর্ডের জন্য, খালি মাইক্রোকন্ট্রোলারের জন্য নয়। আপনার নিজের GPU শেডারে আঁকা canvas-এর তবুও GPU লাগবে।
- **ডেস্কটপ ছাড়া Linux:** ইনস্টলার, কিয়স্ক বা কন্ট্রোল প্যানেল, X11 বা Wayland ছাড়াই। `linux-console-kms` ফিচারে পাতাটি সোজা স্ক্রিনে যায় (KMS), আর Ruin নিজেই কিবোর্ড, মাউস আর টাচ স্ক্রিন পড়ে ([উদাহরণ](../../examples/installer/README.md), [কীভাবে](../../docs/guide.md#on-linux-without-a-desktop))। অন্য যেকোনো জায়গায় `ruin::paint::cpu::Renderer` দিয়ে মেমরিতে আঁকুন আর RGBA8 পিক্সেলগুলো নিজের স্ক্রিনে কপি করুন।
- **Linux-এ চলা রেট্রো হ্যান্ডহেল্ড:** Anbernic-এর মতো কনসোলের জন্য একটা গেম লঞ্চার, CPU সোজা কার্নেলের ফ্রেমবাফারে আঁকে, আর চলে হ্যান্ডহেল্ডের নিজের বোতামে। তাদেরই প্রসেসরওয়ালা একটা ভার্চুয়াল মেশিন প্রতি রাতে এটা খেলে, আসল কনসোলে এখনও চলেনি ([উদাহরণ](../../examples/handheld/README.md))।
- **Linux ফোন:** Phosh বা Plasma Mobile-ওয়ালা ফোনে সেই একই উইন্ডো, সেই ফোনের চেহারায়, তার নিজের কিবোর্ড সমেত। প্রতি রাতে এটা ভার্চুয়াল ফোনে চলে, আসল ফোনে এখনও চলেনি ([উদাহরণ](../../examples/linux-phone/README.md), [কীভাবে](../../docs/guide.md#a-linux-phone-app))।
- **টার্মিনাল:** একই পাতা লেখা, বর্ডার আর ব্লক-অক্ষরে আঁকা, মাউস সমেত, SSH দিয়েও, কিংবা টার্মিনাল ছবি দেখাতে পারলে আসল পিক্সেলে ([উদাহরণ](../../examples/terminal/README.md), [কীভাবে](../../docs/guide.md#in-a-terminal))।
- **Stream Deck:** পনেরোটা বোতামের পেছনে একটাই পাতা, বোতামের মাঝের অংশ ঢাকা, আর USB দিয়ে পাঠানো হয় শুধু যেটুকু বদলেছে। এটা চলে একটা ভার্চুয়াল ডেকে, যেটা Linux ভাবে সত্যিই লাগানো আছে; আসলটায় এখনও চলেনি ([উদাহরণ](../../examples/streamdeck/README.md))।
- **Nintendo DS:** একটা জাইলোফোন, প্রতিটি স্ক্রিনে একটা করে পাতা, স্টাইলাস দিয়ে টোকা দিয়ে বাজে, পাতাগুলো [আগেভাগেই কম্পাইল করা](../../examples/small/README.md), 239 KB-তে। একটা এমুলেটর প্রতি রাতে এটা বাজায়, ছবি আর শব্দ দুটোই, আসল কনসোলে এখনও চলেনি ([উদাহরণ](../../examples/nds/README.md))।
- **Nintendo 3DS:** গোটা Ruin, CPU-তে আঁকা, আর কনসোলের গ্রাফিক্স চিপ সেটা দুটো স্ক্রিনেই দেখায়, ওপরেরটায় গভীরতা সমেত। একটা এমুলেটর প্রতি রাতে এটা খেলে, আসল কনসোলে এখনও চলেনি ([উদাহরণ](../../examples/3ds/README.md))।
- **PS Vita:** গোটা Ruin, CPU-তে আঁকা, আর যেসব ছবি সরে বা বড় হয় সেগুলোর ভার কনসোলের গ্রাফিক্স চিপের ওপর। একটা এমুলেটর প্রতি রাতে এটা খেলে, আসল কনসোলে এখনও চলেনি ([উদাহরণ](../../examples/vita/README.md))।
- **Sony PSP:** 2004 সালের একটা কনসোলে গোটা Ruin। একটা এমুলেটর প্রতি রাতে এটা খেলে, আসল কনসোলে এখনও চলেনি ([উদাহরণ](../../examples/psp/README.md))।
- **স্মার্ট চশমা:** যা দেখছেন তার ওপরে আলো হয়ে পাতা, Meta Ray-Ban Display-তে (ডাউনলোড 70 KB) আর Even Realities G2-তে, যা ফোনে Ruin-এর আঁকা ছবি দেখায়। চশমার মাপে Chrome-এ আর Even-এর সিমুলেটরে চলে, আসল চশমায় এখনও চলেনি ([উদাহরণ](../../examples/glasses/README.md))।
- **Playdate:** গোটা Ruin-এর পক্ষে বেশি ছোট একটা কনসোল, তাই [পাতাটা আগেভাগেই কম্পাইল করা হয়](../../examples/small/README.md), আর Ruin-এর flexbox লেআউট আর ছোট একটা পেইন্টার সেটা 66 KB-তে দেখায়। এটা Panic-এর সিমুলেটরে চলে, আসল Playdate-এ এখনও চলেনি ([উদাহরণ](../../examples/playdate/README.md))।
- **Game Boy Advance:** একইভাবে, 91 KB-তে, সেকেন্ডে 60 ফ্রেম। একটা এমুলেটর প্রতি রাতে এটা খেলে, আসল কনসোলে এখনও চলেনি ([উদাহরণ](../../examples/gba/README.md))।
- **Analogue Pocket:** একইভাবে, 320 বাই 240 মাপে 16-বিট রঙে, openfpgaOS-এ। একটা এমুলেটর প্রতি রাতে এটা খেলে, আসল Pocket-এ এখনও চলেনি ([উদাহরণ](../../examples/pocket/README.md))।
- **ESP32-C3:** 400 KB মেমরির আর কোনো অপারেটিং সিস্টেম ছাড়া একটা চিপে টাচস্ক্রিন, একইভাবে প্রায় 125 KB-তে বানানো। প্রতি রাতে Espressif-এর এমুলেটরে চলে, আসল ESP32-C3-তে এখনও চলেনি ([উদাহরণ](../../examples/esp32/README.md))।
- **ESP32:** সেই একই থার্মোস্ট্যাট একটা আসল বোর্ডে, ESP32-2432S028R বা "সস্তা হলুদ ডিসপ্লে"-তে, 29 ডিসেম্বর 2026 থেকে। এর 320 বাই 240-এর গোটা টাচস্ক্রিন সেকেন্ডে 61 বার নতুন করে আঁকা যায়, 16-বিট রঙে ([কীসে চলেছে, আর কী মাপা হয়েছে](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own))।
- **Raspberry Pi Pico:** একইভাবে, 64 KB-র কমে, যার মধ্যে Ruin 29 KB, চার বোতামওয়ালা একটা লাগানো-যায় এমন স্ক্রিনে। প্রতিটি বদলে তার চিপের একটা এমুলেটর এটা চালায়, আসল Pico-তে এখনও চলেনি ([উদাহরণ](../../examples/pico/README.md))।
- **Flipper Zero:** 128 বাই 64 পিক্সেলে একটা ছক্কার খেলা, যেখানে পিক্সেল হয় জ্বলে নয় নেভে, একইভাবে 72 KB-তে বানানো। একটা এমুলেটর প্রতি রাতে এটা খেলে, আসলটায় এখনও চলেনি ([উদাহরণ](../../examples/flipper/README.md))।
- **TI-89:** 1998 সালের একটা গ্রাফিং ক্যালকুলেটরে পর্যায় সারণি, তার 68000 আর 256 KB মেমরির জন্য একইভাবে বানানো। একটা এমুলেটর প্রতি রাতে এটা চালায়, আসল ক্যালকুলেটরে এখনও চলেনি ([উদাহরণ](../../examples/calculator/README.md))।
- **NumWorks:** ফাইনাল পরীক্ষায় কত পেতে হবে, রঙিন স্ক্রিনের একটা গ্রাফিং ক্যালকুলেটরে, একইভাবে 66 KB-তে বানানো। NumWorks-এর নিজের সিমুলেটর প্রতি রাতে এটা চালায়, আসল ক্যালকুলেটরে এখনও চলেনি ([উদাহরণ](../../examples/numworks/README.md))।
- **ইলেকট্রনিক কাগজ:** 7.5 ইঞ্চির প্যানেলে বাড়ির একটা ড্যাশবোর্ড, একইভাবে বানানো, ব্যাটারিতে চলা এমন এক ESP32-C3-এর জন্য যা দুই রিফ্রেশের মাঝে ঘুমায়। Ruin প্যানেলের অল্প কটা কালিতেই আঁকে আর শুধু যা বদলেছে তা-ই রিফ্রেশ করে। এটা সিমুলেটরে চলে, আসল প্যানেলে এখনও চলেনি ([উদাহরণ](../../examples/epaper/README.md), [কীভাবে](../../docs/guide.md#electronic-paper))।
- **ই-রিডার:** reMarkable আর Kobo-র নতুনগুলোর জন্য পড়ার একটা অ্যাপ, যার পাতা একবারের রিফ্রেশেই ঝলক ছাড়া উল্টায়, আর যার বোতাম আগে সাদা-কালোয় সাড়া দেয়। নির্মাতার নিজের সিস্টেম সমেত এমুলেট করা একটা reMarkable 2-তে চলে, আসলটায় এখনও চলেনি। Kobo-র কোনো এমুলেটর নেই, তাই তার জন্য শুধু কম্পাইল করা হয়েছে ([উদাহরণ](../../examples/ereader/README.md))।
- **যে ইলেকট্রনিক কাগজ নড়ে:** M5Stack PaperS3-এর জন্য একটা বাজারের ফর্দ, যা আঙুলের নিচে স্ক্রল হয় আর গড়িয়ে চলে। প্রোগ্রাম নিজেই খালি প্যানেলটা চালায়, আর কালির প্রতিটি বিন্দু যেখানেই থাকুক সেখান থেকেই ঘুরে যায়, রিফ্রেশের জন্য বসে থাকতে হয় না। এটা একটা নকল প্যানেলে চলে, আসলটায় এখনও চলেনি ([উদাহরণ](../../examples/papers3/README.md))।
- **Pebble Time 2:** একইভাবে, 57 KB-তে ঘড়ির একটা অ্যাপ, ছোঁয়া সমেত। Pebble-এর এমুলেটরে চলে, আসল ঘড়িতে এখনও চলেনি ([উদাহরণ](../../examples/pebble/README.md))।
- **Apple Watch:** একটা SwiftUI অ্যাপের ভেতরে পাতা, আঁকে CPU, কারণ Apple Watch অ্যাপকে Metal দেয় না, আর স্ক্রল হয় ক্রাউন ঘুরিয়ে। Apple-এর সিমুলেটরে চলেছে, কিন্তু ঘড়িতে এখনও নয় ([উদাহরণ](../../examples/apple-watch/README.md))।
- **Android TV আর Google TV:** একটা অ্যাপ, যা দেখায় কী কী দেখার আছে আর তা চালায়, রিমোট দিয়ে। প্রতি রাতে Google-এর টিভি এমুলেটরে চলে, আসল টিভিতে এখনও চলেনি ([উদাহরণ](../../examples/tv/README.md), [কীভাবে](../../docs/guide.md#a-tv))।
- **Apple TV:** সেই একই অ্যাপ, রিমোটের বোতাম দিয়ে, আর তার টাচ সারফেসে সোয়াইপ, ফ্লিক আর গোল করে আঙুল ঘুরিয়ে। প্রতি রাতে Apple-এর সিমুলেটরে এর বোতামগুলো টেপা হয়, সেখানে আঁকে CPU। Apple TV-র GPU দিয়ে আঁকা আর আসল রিমোটে সোয়াইপ করা এখনও পরখ করা বাকি ([উদাহরণ](../../examples/tv/README.md#on-an-apple-tv))।
- **প্ল্যাটফর্ম:** CI Ruin-কে পরীক্ষা করে Windows (x86-64 আর ARM), macOS (Apple silicon আর Intel), Linux (x86-64, 64-বিট আর 32-বিট ARM, glibc আর musl) আর ওয়েবে। প্রতি রাতে iPhone আর Apple TV-র সিমুলেটরে আর Android-এর ঘড়ি, গাড়ি আর টিভির এমুলেটরেও অ্যাপ চালায়। RISC-V Linux আর FreeBSD-র জন্য শুধু দেখা হয় Ruin কম্পাইল হয় কি না। Ruin গোটা একটা অ্যাপ আঁকতে পারে [Android](../../examples/android/README.md) আর [iPhone-এ](../../examples/ios/README.md), ফোনের নিজের চেহারায়, [Wear OS ঘড়িতে](../../examples/wear/README.md) আর [গাড়ির নিজের স্ক্রিনে](../../examples/car/README.md)। iPhone-এর অ্যাপটি iPad-এও খোলে, আর [Apple Vision Pro](../../docs/guide.md#an-ios-app)-তে একটা জানালায়। সেখানে এটা Apple-এর সিমুলেটরে চলেছে, কিন্তু আসল Vision Pro-তে এখনও নয়।
- **HarmonyOS:** সিস্টেমের নিজস্ব ধরনের একটা অ্যাপ, ভেতরে Android-এর কিছুই নেই: পাতাটা ছোঁয়ায় সাড়া দেয়, আর ফোনের কিবোর্ড, ফন্ট, ইমোজি আর ডার্ক মোড ব্যবহার করে। এটা OpenHarmony-র এমুলেটরে চলে, যেটা HarmonyOS-এর তলার ওপেন সোর্স সিস্টেম, Huawei ফোনে এখনও চলেনি ([উদাহরণ](../../examples/harmony/README.md))।
- **ওয়েব:** একই রেন্ডারার WebAssembly হিসেবে, WebGPU বা WebGL 2-র ওপরে, কোনোটাই না থাকলে CPU-তে ([প্লেগ্রাউন্ড](https://azazel-labs.github.io/Ruin/playground/))।
- **Cloud Phone:** বাজারের একটা দোকানের ক্যাশবাক্স, সস্তা বোতামওয়ালা ফোনে, যেগুলোর অ্যাপ চলে সার্ভারের একটা ব্রাউজারে, আর সেই সার্ভার ফোনকে জানায় কী আঁকতে হবে। পাতা আর বোতাম WebAssembly হিসেবে Ruin-এর কাছে, আর ব্রাউজারের নিজের লেখা আর বাক্স সেটা দেখায়, 240 বাই 320 আর 128 বাই 160 মাপে। ওই ফোনের মতো করে সাজানো Chrome-এ চলে, Cloud Phone-এ এখনও চলেনি ([উদাহরণ](../../examples/cloud-phone/README.md))।

[`docs/engines.md`](../../docs/engines.md) ধাপে ধাপে দেখায় কীভাবে আপনার নিজের ইঞ্জিনে Ruin বসাবেন, আর [`docs/input.md`](../../docs/input.md) দেখায় কীভাবে তার ইনপুট জুড়বেন।

পাঁচটি ইঞ্জিনে। পাতা আঁকে Ruin, বাকিটা করে গেম:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, Third Person টেমপ্লেটের ওপরে</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, Boat Attack-এর ওপরে</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, Third Person Shooter ডেমোর ওপরে</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, Alien Cake Addict-এর ওপরে</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, পাতাটি জগতের ভেতরে দাঁড়িয়ে, যে গ্রহমডেলকে সে অনুসরণ করে তার পেছনে</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
আবার <b>Lumina</b>, ছোট একটা গেমের HUD আর পজ মেনু নিয়ে</td></tr>
</table>

প্রথম চারটি ডেমো তাদের নির্মাতাদের নিজস্ব: কার, কোন লাইসেন্সে, আর তার ওপরে কীভাবে পাতা বসাতে হয়, তা প্রতিটি উদাহরণের README-তে লেখা আছে।

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## আসল জিনিসের মতো কন্ট্রোল, আপনার গেমের মেশ দিয়ে গড়া

পাতার কন্ট্রোলকে যে পাতাতেই থাকতে হবে, এমন নয়। [Cold Berth](../../examples/unreal/README.md#cold-berth) নামের Unreal নমুনায় দোকানটা একটা হলোগ্রাম, আর তার দুটো কন্ট্রোল কাউন্টারের ওপরে রাখা জিনিস: একটা লিভার যা হলোগ্রামকে ম্লান করে, আর একটা বড় বোতাম যা কেনে।

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

লিভার আর বোতাম দুটোই Unreal-এর নিজের মেশ, তার আলো আর ছায়া ওদের গায়ে পড়ে। দোকানের HTML-এ আবার ওরা সাধারণ একটা স্লাইডার আর সাধারণ একটা বোতামও:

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

- **কন্ট্রোলটা Ruin-এর।** `appearance: host(...)` তাকে বলে সেখানে কিছুই না আঁকতে। তবু স্লাইডারের মান সে-ই রাখে, মাউস রাখা, চাপা, ফোকাস, মাউস আর গেমপ্যাড সে-ই সামলায়, আর বোতাম চাপলে গেমকে ডাকে।
- **জিনিসটা Unreal-এর।** স্লাইডারের মান বদলালে লিভার দোলে, আর মাউস দিয়ে মেশটাকেই ধরা যায়।
- **অনুভূতিটা CSS-এর।** বোতাম কত তাড়াতাড়ি বসে যায়, আর ফোকাসে থাকলে, চাপলে বা দাম বেশি হলে কেমন জ্বলে, সবই ট্রানজিশনওয়ালা কাস্টম প্রপার্টি, আর Unreal বদলানোর সঙ্গে সঙ্গেই সেগুলো পড়ে।

পাইলটের মেরুদণ্ড বরাবর আলোগুলোও একইভাবে চলে: ওগুলো স্যুটের গায়ে মেশ, আর জ্বালায় এমন একটা পাতা যা স্বাস্থ্য দেখায়। [নিজেরটা বানাতে](../../examples/unreal/README.md#controls-the-game-draws) লাগে একটা কম্পোনেন্ট আর কয়েক লাইন C++, আর [যেকোনো ইঞ্জিন](../../docs/engines.md#controls-the-engine-draws) Ruin-এর API দিয়ে একই কাজ করতে পারে।

<a id="on-devices-large-and-small"></a>

## ডিভাইসে, ছোট-বড় সব

ছোটগুলো, ফোন, ঘড়ি, একটা গাড়ি, একটা টিভি, একটা ই-রিডার, একটা হেডসেট আর চশমা, প্রতিটি তার এমুলেটর বা সিমুলেটরে রেকর্ড করা, আর Meta-র চশমা ও Cloud Phone তাদের মাপে Chrome-এ:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux-এ চলা রেট্রো হ্যান্ডহেল্ড</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>ইলেকট্রনিক কাগজ</b></td>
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
<b>Linux ফোন</b></td>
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
<b>Android TV আর Google TV</b>, আর একই অ্যাপ Apple TV-তেও চলে</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, যেখানে iPhone-এর নমুনা যেমন আছে তেমনই খোলে</td>
</tr>
</table>

আর টার্মিনালে, প্রথমে অক্ষর দিয়ে, তারপর কিছু টার্মিনাল যে পিক্সেল দেখাতে পারে তা দিয়ে। প্রোগ্রামটা অন্য মেশিনেও থাকতে পারে, SSH-এর ওপারে:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

আর একেবারে ডেস্কটপ ছাড়া Linux-এ, যেখানে গোটা স্ক্রিন, কিবোর্ড আর মাউস পাতাটির দখলে:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

নিজের একটা অ্যাপ শুরু করতে:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## নিছক মজা

এগুলোর একটাও কারও দরকার ছিল না। তবু প্রতিটির শুরু HTML আর CSS-এর একটা পাতা থেকে, আর এখানে কোনোটাই সাজানো নকল নয়।

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>এক বস, যাকে তার নিজের সেটিংসেই হারাতে হয়</b>: আপনি একটা মাউস পয়েন্টার, আর দৈত্যটা হলো হাতওয়ালা একটা পছন্দসই সেটিংসের জানালা। ওটার গায়ে চড়ুন, <code>Armor</code>-এর টিক তুলে দিন আর <code>Target</code>-কে <code>Itself</code> করুন। সে গা ঝাঁকিয়ে সব আগের মতো করে দেয়, কিন্তু নিজের তিনটে ঘুসি খাওয়ার পর আপনি তার <code>Size</code> টেনে নামাতে পারেন, যতক্ষণ না সে প্রায় আপনার সমান হয়। তার গায়ের প্রতিটি কন্ট্রোল সত্যিই কাজ করে, Unreal Engine 5-এ, আর খেলছে একটা বট। এটা ছিল মজার একটা পার্শ্ব প্রকল্প, ডাউনলোড করার কিছু নেই।</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>একটা সেভ মেনু, যাতে পায়ের আঙুলে হোঁচট লাগতে পারে</b>: ডেক, ক্যাসেট আর লেবেল বানানোর যন্ত্র হলো ওয়েব পাতা, আর Unreal সেগুলোর প্রতিটি বোতাম, অক্ষর আর রিলকে নিরেট, আলো-পড়া জিনিস বানিয়ে দেয়। বোতাম কতটা মোটা আর কতটা দাবে, তা হলো কাস্টম প্রপার্টি <code>--depth</code> আর <code>--lift</code>, আর চাপ দেওয়াটা স্রেফ <code>:active</code>। তার কার্ডে অন্য CSS লিখুন, লিখতে লিখতেই বোতাম বদলাবে। হ্যাঁ, ক্যাসেট রিওয়াইন্ড করতে হবে (<a href="../../examples/unreal/README.md#magpie">নমুনা</a>)।</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40,000 জোনাকি, একটা মেনু</b>: পাতাটায় আর সব পাতার মতোই বোতাম, স্লাইডার আর হোভার স্টাইল আছে, অথচ সেটা কখনও আঁকা হয় না, ছবি হিসেবেও নয়। Unreal জিজ্ঞেস করে Ruin-কে, তার অক্ষর আর রেখা কোথায়, আর প্রতিটি জোনাকি উড়ে যায় তার একটায় নিজের জায়গায় (<a href="../../examples/unreal/README.md#fireflies">নমুনা</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ লাইভ</a>)।</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89-এ Flexbox</b>, 1998 সালের একটা গ্রাফিং ক্যালকুলেটর। একটা বোতামে 1.2 সেকেন্ড লাগে। রসায়নের ক্লাসে আরও বেশি।</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>পনেরোটা বোতামের পেছনে একটা পাতা</b>: কেউ কেউ দেখেন একটা Stream Deck। আমরা দেখেছিলাম গরাদের পেছনে খুব ছোট একটা মনিটর।</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>চশমা ছাড়াই 3D-তে CSS</b>: Nintendo 3DS-এর স্লাইডার ওপরে থাকলে, যা বেছেছেন তা বন্দরের সামনে এসে দাঁড়ায়।</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>ইলেকট্রনিক কাগজে মসৃণ স্ক্রলিং</b>, যদিও কাগজটা স্থির থাকতেই বেশি ভালোবাসত। প্রোগ্রামটা কালির প্রতিটি বিন্দু নিজেই ঠেলে সরায়।</td></tr>
</table>

শেষ চারটা এ পর্যন্ত শুধু এমুলেটর আর সিমুলেটরে চলেছে, আর এমন একটা ভার্চুয়াল Stream Deck-এ, যেটাকে Linux আসল ভাবে। এর কোনোটা আপনার কাছে আছে? [কেমন চলল জানান](#tried-by-humans)। আর এর চেয়েও খারাপ কিছুর বারোটা বাজিয়ে থাকলে [Discord-এ আমাদের দেখান](https://discord.gg/utUp8xXV9e)।

<a id="ui-for-everybody"></a>

## সবার জন্য UI

যে মেনু কেউ পড়তে, নাগাল পেতে বা শুনতে পারে না, সেটা একটা তালাবন্ধ দরজা। আজ কী কী সেটা খোলে, প্রতিটির পেছনে পরীক্ষা সমেত, আর কী এখনও খোলে না, তা এখানে।

- 🔊 **স্ক্রিন রিডার।** প্রতিটি পাতা বলে দেয় তাতে কী আছে: নাম, ভূমিকা, মান, টেবিল, আর এইমাত্র কী বদলাল। পরীক্ষাগুলো Chrome-এর নিজের অ্যাক্সেসিবিলিটি ট্রিতে এর সবকিছু খোঁজে, আর Unity, Unreal ও Bevy-কে কী বলা হয় তা যাচাই করে। Orca, একটা আসল স্ক্রিন রিডার, Linux-এ Ruin-এর জানালায় আর Chrome-এ পাতা জোরে পড়ে শুনিয়েছে।
- ⌨️ **মাউস লাগে না।** Tab, তীর চিহ্নের বোতাম বা গেমপ্যাড এক কন্ট্রোল থেকে আরেকটায় যায়, আর একই স্ক্রিন ভাগ করে খেলা প্রত্যেক খেলোয়াড়ের নিজের ফোকাস থাকে।
- 🌍 **আপনার খেলোয়াড়দের ভাষা।** পাতায় `{{t('menu.start')}}` আপনার কোডের কাছে শব্দ চায়, আর পাতা চলতে চলতেই ভাষা বদলায়। একই পাতা ডান থেকে বাঁয়ে চলে, লাইন খাড়া দাঁড়াতে পারে, আর লম্বা অনুবাদ আঁটাতে লেখা ছোট হতে পারে। [কীভাবে](../../docs/localization.md)
- 🎚️ **খেলোয়াড়ের নিজের সেটিংস।** যিনি সিস্টেমকে কম নড়াচড়া বা বেশি কনট্রাস্ট দিতে বলেছেন, তাঁর কথা ব্রাউজারের মতোই শোনা হয়: `@media (prefers-reduced-motion: reduce)` Ruin-এর জানালায় আর ওয়েবে কাজ করে। তিনি কত বড় লেখা চান, জানালা সেটাও জানে।
- 🔎 **ছাড়ার আগে একবার যাচাই।** `ruin check --access` খুঁজে বের করে নামহীন কন্ট্রোল, খুব ফিকে লেখা আর খুব ছোট বোতাম।

**এখনও নেই:** macroquad, Lumina, অডিও প্লাগইন আর কনসোলে স্ক্রিন রিডার, অনুবাদে বহুবচন আর তারিখ, আর Windows-এর কনট্রাস্ট থিম।

**এখনও চালিয়ে দেখা হয়নি:** Orca-ই একমাত্র স্ক্রিন রিডার যা আমরা শুনেছি। Godot-এরটাকেও বলা হয় পাতায় কী আছে, কিন্তু সেখানে কোনো পরীক্ষা পাতা পড়ে না। আপনি NVDA, Narrator, VoiceOver, TalkBack, সুইচ বা ব্রেইল ডিসপ্লে ব্যবহার করলে [কেমন চলল জানান](#tried-by-humans)। ভালো হয়েছে বলে আন্দাজ করার চেয়ে খারাপ হয়েছে শোনাই আমাদের পছন্দ।

<a id="tried-by-humans"></a>

## মানুষ যেখানে চালিয়ে দেখেছে

পরীক্ষা বলতে পারে Ruin কোথাও চলে কি না, কিন্তু সেখানে সেটা আদৌ ভালো কি না তা বলতে পারে না। তাই মানুষই নম্বর দেয়। এগুলোর কোনো একটায় ব্যবহার করেছেন? তার নিচের নীল লেখায় ক্লিক করে বলুন কেমন লাগল। কোনো জায়গার তারাগুলোতে ক্লিক করলে তার রিভিউ খোলে:

<table>
<tr>
<td rowspan="2"><b>🖥️ কম্পিউটার</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>ডেস্কটপ ছাড়া Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 ফোন ও ট্যাবলেট</b></td>
<td nowrap>Android অ্যাপ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone বা iPad অ্যাপ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux ফোন<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS অ্যাপ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 ওয়েব</b></td>
<td nowrap>কম্পিউটারের ব্রাউজার<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>ফোন বা ট্যাবলেটের ব্রাউজার<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 গেম ইঞ্জিন</b></td>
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
<td nowrap>আপনার নিজের ইঞ্জিন<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 অন্যান্য ভাষা</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua বা LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>ইঞ্জিন ছাড়া C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 অন্য প্রোগ্রামের ভেতরে</b></td>
<td nowrap>অডিও প্লাগইন<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>টার্মিনাল<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>OBS-এ ওভারলে<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 টিভি</b></td>
<td nowrap>Android TV বা Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 ই-রিডার</b></td>
<td nowrap>reMarkable বা Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ ঘড়ি ও গাড়ি</b></td>
<td nowrap>Wear OS ঘড়ি<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive গাড়ি<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 হেডসেট</b></td>
<td nowrap>VR হেডসেটের ব্রাউজার<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 স্মার্ট চশমা</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 হ্যান্ডহেল্ড কনসোল</b></td>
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
<td nowrap>Linux-এ চলা রেট্রো হ্যান্ডহেল্ড<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ পুঁচকে জিনিস</b></td>
<td nowrap>এমবেডেড Linux ডিভাইস<br>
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
<td nowrap>ইলেকট্রনিক কাগজ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (আসলটায় এখনও নয়) মানে Ruin সেখানে চলে থাকলেও শুধু এমুলেটর, সিমুলেটর বা ভার্চুয়াল মেশিনে চলেছে। প্রথম যে মানুষ সেখানে নম্বর দেবেন, তিনিই এটা বদলে দেবেন।

প্রতিটি অ্যাকাউন্ট প্রতি জায়গার জন্য একবার গোনা হয়, সবচেয়ে নতুন নম্বরটি দিয়ে, ছয় মাস ধরে। পড়ুন [মানুষ কী বলেছে](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), ভালো আর মন্দ, কিংবা [একই টেবিল কথায়](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md)।

<a id="fast-and-measured"></a>

## দ্রুত, আর মেপে দেখা

একটা ফ্রেম পুরো আঁকতে কত সময় লাগে? **CPU মোডে** প্রতিটি রিলিজে CI সব দৃশ্য একটাই Linux মেশিনে চালায়। Ruin সরাসরি CPU-তে আঁকে। Dear ImGui, egui আর RmlUi সেই CPU-তে সফটওয়্যার গ্রাফিক্স ড্রাইভার ব্যবহার করে। এক রিলিজ থেকে আরেক রিলিজে মেশিনের CPU বদলাতে পারে।

প্রতিটি ঘরে আছে মাইক্রোসেকেন্ডে সর্বশেষ মধ্যমা, আর সেই সারির সবচেয়ে দ্রুত সময়ের তুলনায় কত সময় লেগেছে। **1× সবচেয়ে দ্রুত। 2× মানে দ্বিগুণ সময়।** ব্যবধান যত বাড়ে, গুণকের রং তত সবুজ থেকে হলুদ হয়। নিচের রেখাটা রিলিজের পর রিলিজ ধরে সেই লাইব্রেরির গতিপথ দেখায়। নিচে নামা মানে আরও দ্রুত। ড্যাশ মানে কোনো ফলাফল নেই। **Nothing changed** (কিছুই বদলায়নি) সারিতে কোনো গুণক নেই: Ruin বদল খোঁজে, কিছু পায় না, আর কিছুই আঁকে না।

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

কোনো রিলিজ খুঁজতে [পারফরম্যান্সের ইতিহাসে](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) **Version** বাছুন, কিংবা একই সেটআপে রিলিজগুলোর তুলনা করতে **Hardware**। আরও দেখুন [প্রতিটি দৃশ্য কীভাবে মাপা হয়](../../bench/README.md#completed-rendering-and-the-software-fallback) আর [একটা ফ্রেম তৈরি করার CPU সময়](../../bench/README.md#frame-preparation)।

**GPU মোড শিগগিরই আসছে।** আমরা এখনও [প্রোফাইলিংয়ের Linux পিসিটা](../../bench/README.md#gpu-mode) বানাইনি। একটা ফ্রেম আপডেট করে পর্দার বাইরে আঁকার সময় আমরা আলাদা মাপব, আর [পর্দায়](../../bench/README.md#comparing-pages-on-screen) কোনো বদল দেখতে আপনাকে কতক্ষণ অপেক্ষা করতে হয় সেটা আলাদা।

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## ওয়েবের মানদণ্ড

ব্রাউজার নির্মাতারা ওয়েবের মানদণ্ডের জন্য একটাই যৌথ পরীক্ষাগুচ্ছ ব্যবহার করে, [web-platform-tests](https://github.com/web-platform-tests/wpt)। Ruin তার যে CSS পরীক্ষাগুলোয় JavaScript লাগে না সেগুলো চালায়: প্রতিটি এমন একটা পাতা যাকে আরও সরল CSS-এ লেখা দ্বিতীয় একটা পাতার সঙ্গে পিক্সেলে পিক্সেলে মিলতে হবে। 1 জানুয়ারি 2027-এ Ruin পাস করেছে **21,317টির মধ্যে 16,166টি**, অর্থাৎ 76%। এর মধ্যে flexbox-এ 933টির 827টি, ব্যাকগ্রাউন্ডে 487টির 395টি আর গ্রিডে 1,678টির 1,378টি। পরীক্ষাগুলো গোটা CSS জুড়ে, তাই Ruin-এ যা নেই, যেমন পাতার বিরতি, সেগুলোও এতে আছে।

[CSS-এর প্রতিটি অংশের ফল](https://azazel-labs.github.io/Ruin/conform/#standards) আসে `main` বদলালেই নতুন করে চালানো পরীক্ষা থেকে, আর আগে পাস করা কোনো পরীক্ষা আর পাস না করলে রাতের যাচাই ব্যর্থ হয়।

[সামঞ্জস্য প্রতিবেদনে](https://azazel-labs.github.io/Ruin/conform/#compatibility) W3C-র সংজ্ঞা দেওয়া প্রতিটি CSS প্রপার্টি, সিলেক্টর, at-rule আর ফাংশনের তালিকা আছে, Ruin সেটা সমর্থন করে কি না, আর সব বড় ব্রাউজারে সেটা আছে কি না।

<a id="learn-more"></a>

## আরও জানুন

- [শুরু করা](../../docs/start.md): একটা খালি ফোল্ডার থেকে চালু UI-সমেত একটা জানালা পর্যন্ত, আর লেখার কোন উপায়টা বেছে নেবেন।
- [API ডকস](https://docs.rs/ruin): Rust-এর প্রতিটি টাইপ আর মেথড, উদাহরণসহ।
- [সব ডকস](../../docs/README.md), বিষয় অনুযায়ী।
- [Ruin ব্যবহার](../../docs/guide.md): Rust API, immediate mode, উইজেট, ডেটা বাইন্ডিং, ইফেক্ট, C থেকে বসানো, আর ডেভেলপমেন্টের টুল।
- [ডিজাইন](../../docs/design.md): পরিকল্পনা, CSS-এর কোন অংশটুকু, আর আজ ব্রাউজারের সঙ্গে কী কী তফাত।
- [ইঞ্জিন](../../docs/engines.md), [3D জগতে পাতা](../../docs/world.md), [ইনপুট](../../docs/input.md), [থ্রেড আর জব](../../docs/jobs.md), [ইন্সপেক্টর](../../docs/inspector.md) আর [স্থানীয়করণ](../../docs/localization.md)।
- [পরিবর্তনের তালিকা](../../CHANGELOG.md)।
- [অবদান রাখা](../../CONTRIBUTING.md), আর গোপনে [নিরাপত্তার সমস্যা জানানো](../../SECURITY.md)।
- প্রশ্ন, ভাবনা, কিংবা এটা দিয়ে বানানো কিছু থাকলে: [Discord-এ এসে হাই বলুন](https://discord.gg/utUp8xXV9e)।

<a id="license"></a>

## লাইসেন্স

[MIT-0](../../LICENSE): যা খুশি করুন, কৃতজ্ঞতা জানানোর দরকার নেই। তবু যদি আপনার গেমের ক্রেডিটে Ruin-এর নাম রাখতে চান, [প্রেস কিটে](https://azazel-labs.github.io/Ruin/press/) লোগো আর বসিয়ে দেওয়ার মতো লাইন আছে।

সঙ্গে দেওয়া Inter ফন্টটি SIL Open Font License-এর অধীনে ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), STIX Two Math-ও তাই, যা দিয়ে সূত্র বসানো হয় ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt))। লেআউট পরীক্ষার পাতাগুলো Taffy-র, তার MIT লাইসেন্সের অধীনে ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), আর সেগুলোর Ahem ফন্ট পাবলিক ডোমেনে ([`conform/fonts/COPYING`](../../conform/fonts/COPYING))। বাকিগুলোর তালিকা [Notices.md](../../Notices.md)-এ।
