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
  <a href="README.bn.md">বাংলা</a> ·
  <a href="README.ta.md">தமிழ்</a> ·
  <b>اردو</b> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> یہ صفحہ <span dir="ltr">2027-01-02</span> کی [انگریزی README](../../README.md) کا مشینی ترجمہ ہے۔ فرق ہو تو انگریزی متن درست مانا جائے۔ کوئی غلطی نظر آئی؟ [ہمیں بتائیں](https://github.com/Azazel-Labs/Ruin/issues) یا اس صفحے کو خود درست کر دیں۔

<div dir="rtl">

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

<h3 align="center">گیمز، ایپس اور چھوٹے آلات کے لیے UI۔ GPU، CPU، ننھا سا U۔ صرف وہیں دوبارہ بنتا ہے جہاں کچھ بدلا ہو۔ ویب کی طرح لکھیں، یا imgui کی طرح، یا (کچھ کچھ) Slate کی طرح؛ گیم کے مرکزی تھریڈ پر چلنا ضروری نہیں؛ GPU پر بنتا ہے، اور اگر آپ کے پاس بس CPU ہی ہو تو CPU پر - بلا کا تیز۔</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>اپنے براؤزر میں آزمائیں</b></a> ·
  <a href="#how-it-works-by-a-button">یہ کیسے کام کرتا ہے، فلم میں</a> ·
  <a href="#see-it-in-action">چلتا ہوا دیکھیں</a> ·
  <a href="#write-it-your-way">اپنے انداز میں لکھیں</a> ·
  <a href="#put-it-in-your-engine">اپنے انجن میں لگائیں</a> ·
  <a href="#ui-for-everybody">سب کے لیے UI</a> ·
  <a href="#tried-by-humans">انسانوں کا آزمایا ہوا</a> ·
  <a href="#fast-and-measured">تیز</a> ·
  <a href="#web-standards">ویب کے معیارات</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">پریس کِٹ</a>
</p>

‏**Ruin** گیمز اور ایپس کے لیے ایک UI سسٹم ہے۔ آپ HTML اور CSS لکھتے ہیں، یا immediate mode میں Rust، یا retained وِجٹس، یا ایک ہی صفحے پر تینوں۔ Ruin صفحے کو CSS کے اصولوں سے ترتیب دیتا ہے، GPU پر بناتا ہے، اور اس کے بعد صرف اتنا کام کرتا ہے جتنا کسی تبدیلی کو چاہیے: ماؤس لانے پر ایک بٹن دوبارہ بنتا ہے، گنتی بدلنے پر متن کی ایک سطر نئے سرے سے ڈھلتی ہے، اور جس فریم میں کچھ نہ ہو اس پر ایک مائیکرو سیکنڈ کا معمولی سا حصہ لگتا ہے۔

یہ آپ کو صاف صاف یہ بھی بتاتا ہے کہ یہ کیا نہیں کر سکتا۔ ہر وہ پراپرٹی جسے یہ نظرانداز کرے اور ہر وہ قدر جسے یہ پڑھ نہ سکے، ایک پیغام بن کر آتی ہے جس میں سطر، کالم اور حل ہوتا ہے، تاکہ آپ (یا [آپ کا کوڈنگ ایجنٹ](../../llms.txt)) اندازے لگانے کے بجائے بتائے جانے سے سیکھیں کہ کیا چلتا ہے۔

<a id="who-and-why"></a>

## کون اور کیوں؟؟؟

ہیلو - میں [Nick](https://www.nickdarnell.com/) ہوں، انسان - اور میں آپ کی UI کو *Ruin* کرنا چاہتا ہوں (انگریزی میں ruin کا مطلب ہے بیڑا غرق کرنا)۔ میں کوئی 20 سال سے گیم انڈسٹری میں سافٹ ویئر لکھ رہا ہوں (ہاتھوں سے)۔ اس کا زیادہ تر وقت ڈھیروں ڈھیر UI لکھنے میں گزرا ہے۔ اس میں سے کم از کم ایک دہائی Epic Games میں گزری، اور اس کا ایک بڑا حصہ Slate پر کام کرنے اور UMG بنانے میں۔ دیکھیں، اگر آپ نے کبھی گیم جیسا پیچیدہ پروجیکٹ بنایا ہے تو آخر میں آپ کے پاس کم از کم 2+ UI سسٹم ہو ہی جاتے ہیں۔ Unreal کے پاس Slate + SlateIM + UMG، Canvas UI، Motion Graphics اور ایک WebView ہے۔ یہ بہت سارے الگ الگ UI سسٹم ہیں۔ زیادہ تر گیمز کا انجام یہ ہوتا ہے کہ گیم کی UI کے لیے جو بھی مل جائے، اور ڈیبگنگ یا ایڈیٹر کی UI کے لیے dear imgui۔ ایپس کی کہانی ملتی جلتی ہے مگر الگ ہے؛ ہر جگہ چلاؤ، اور ایسا بناؤ کہ وہیں کا لگے۔

اس پروجیکٹ کے لیے میں نے کئی نمونے بنائے، اور [Glyphux](https://github.com/Azazel-Labs/Glyphux) جیسے کچھ چھوٹے ٹکڑے رکھ بھی لیے، لیکن آخرکار میں نے طے کیا کہ اسٹائل کی بنیاد html/css ہونی چاہیے۔ اسے بڑھایا جا سکتا ہے، اور سچ تو یہ ہے کہ ویب کی ساری معلومات کو نظروں کے سامنے لانے کا حل ڈھونڈنے میں اس پر جتنی انسانی محنت اور بحث ہوئی ہے، شاید ہی کسی اور چیز پر ہوئی ہو۔ کوئی بھی اور چیز - بس اسی کی ایک گھٹیا اور زیادہ ضدی شکل ہوتی۔

لیکن - اگر میں ڈیزائن کو صرف webview یا libRocket قسم کی چیز تک رکھتا، تو یہ بھی بس ایک اور UI انجن ہوتا جس کے ساتھ آخرکار دوسری چیزوں کے لیے ایک اور UI سسٹم رکھنا پڑتا۔

تو - یہ ہے صورتحال۔ میں وہ آخری UI سسٹم بنانے کی کوشش کرنے لگا ہوں جس کی آپ کی گیم یا ایپ کو ضرورت ہو۔ ڈیبگنگ کی UI چاہیے؟ میں ہوں نا۔ 3D منی میپ؟ میں ہوں نا۔ کوئی شاندار، سجی سجائی UI؟ میں ہوں نا۔ ہر جگہ چلنے والی؟ میں ہوں نا۔ تیز؟ میں ہوں نا۔ دنیا کی ساری زبانوں میں چلے؟ میں ہوں نا۔ زبردست بلٹ اِن ڈیبگنگ ٹولز، وِجٹ ریفلیکٹر، اسٹائل ڈیبگر، فریم ڈیبگ کرنے کے لیے ٹائم لائن ریکارڈر چاہییں؟ میں ہوں نا۔ ایمبیڈڈ آلات کی UI؟ ای بک ریڈر؟ VR؟ گاڑیوں کی UI؟ میں ہوں نا۔

آئیں - میرا ساتھ دیں، UI کو ہمیشہ کے لیے *Ruin* کر دیں۔

رکیں، ایک اور - اسے UI میں ٹھیک مت کریں، *Ruin* کر دیں۔

**نیا کیا ہے**، تصویروں میں۔ تازہ ترین تین، اور [تمام ریلیز نوٹس](https://azazel-labs.github.io/Ruin/notes/)۔

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## ‏Ruin کیوں

‏HUD، ڈیبگ پینل، ایڈیٹر اور ایپ، سب کے لیے ایک ہی UI سسٹم، آپ جہاں بھی ریلیز کریں:

| | کہاں چلتا ہے |
|---|---|
| 🖥️ **کمپیوٹر** | Windows، macOS اور Linux، اور کیوسک اور انسٹالر کے لیے [بغیر کسی ڈیسک ٹاپ کے Linux](../../examples/installer/README.md) |
| 📱 **فون اور ٹیبلٹ** | [Android](../../docs/guide.md#an-android-app) اور [iOS](../../docs/guide.md#an-ios-app)، سسٹم کے اپنے کی بورڈ، کلپ بورڈ، فونٹس اور متن کے سائز کے ساتھ، [HarmonyOS](../../examples/harmony/README.md)، جہاں ابھی صرف کلپ بورڈ باقی ہے، اور Phosh یا Plasma Mobile والے [فون جو خود Linux پر چلتے ہیں](../../examples/linux-phone/README.md) |
| 🌐 **ویب** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/)، WebGPU یا WebGL 2 پر، اور دونوں نہ ہوں تو CPU پر، اور [بٹنوں والے فون](../../examples/cloud-phone/README.md) جنہیں ایپس Cloud Phone کے سرورز سے ملتی ہیں |
| 🎮 **گیم انجن** | [Unreal](../../examples/unreal/README.md)، [Unity](../../examples/unity/README.md)، [Godot](../../examples/godot/README.md)، [Bevy](../../examples/bevy/README.md)، [Lumina](../../examples/lumina/README.md)، [macroquad](../../examples/macroquad/README.md)، یا [آپ کا اپنا](../../docs/engines.md)، Rust یا C سے |
| 📺 **ٹی وی** | [Android TV، Google TV](../../examples/tv/README.md) اور [Apple TV](../../examples/tv/README.md#on-an-apple-tv)، صوفے پر بیٹھے، ریموٹ سے |
| 📖 **ای ریڈر** | [reMarkable اور Kobo](../../examples/ereader/README.md)، چھو کر، ان کی سیاہی کے 16 سرمئی درجوں میں |
| ⌚ **گھڑیاں اور گاڑیاں** | [Wear OS](../../examples/wear/README.md)، [Apple Watch](../../examples/apple-watch/README.md) اور [Android Automotive](../../examples/car/README.md)، چھو کر، گھڑی کے کراؤن سے یا گاڑی کی اپنی ناب سے |
| 🥽 **ہیڈسیٹ** | [براؤزر میں VR](../../docs/guide.md#in-a-headset)، کنٹرولر، ہاتھ یا سر گھما کر، اور [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro) پر ایک ونڈو میں iPad ایپ، آنکھوں اور چٹکی سے |
| 👓 **اسمارٹ چشمے** | [Meta Ray-Ban Display اور Even Realities G2](../../examples/glasses/README.md)، روشنی کی باریک لکیروں میں جن کے پیچھے کچھ نہیں، سوائپ اور چٹکی یا ٹیپ سے |
| 🎹 **آڈیو پلگ اِن** | [VST3 اور CLAP](../../examples/audio-plugin/README.md)، موسیقی کی ایپ کی اپنی ونڈو میں، جہاں ناب پلگ اِن کے پیرامیٹرز سے جڑی ہوتی ہیں |
| 📟 **ٹرمینل** | [حروف میں](../../examples/terminal/README.md)، یا جہاں ٹرمینل تصویریں دکھا سکے وہاں اصلی پکسلز میں، SSH پر بھی |
| 👾 **ہینڈ ہیلڈ کنسول** | [Nintendo DS](../../examples/nds/README.md)، ہر اسکرین پر ایک صفحے اور اسٹائلس کے ساتھ، [Nintendo 3DS](../../examples/3ds/README.md)، اوپر والی اسکرین میں اصلی گہرائی کے ساتھ، [PS Vita](../../examples/vita/README.md)، چھو کر بھی اور بٹنوں سے بھی، [PSP](../../examples/psp/README.md)، اور [Anbernic اور دوسرے جو Linux چلاتے ہیں](../../examples/handheld/README.md)، ان کے اپنے بٹنوں سے، بغیر ڈیسک ٹاپ اور بغیر GPU کے |
| 🎛️ **Stream Deck** | [اس کے سارے بٹنوں کے پیچھے ایک ہی صفحہ](../../examples/streamdeck/README.md)، اس لیے تصویر ایک بٹن سے دوسرے تک چلتی جاتی ہے، اور USB پر صرف وہی بھیجا جاتا ہے جو بدلا ہو |
| 🕹️ **ننھی چیزیں** | [Playdate](../../examples/playdate/README.md)، [Game Boy Advance](../../examples/gba/README.md)، [Analogue Pocket](../../examples/pocket/README.md)، [ESP32](../../examples/esp32/README.md)، [Raspberry Pi Pico](../../examples/pico/README.md)، [Flipper Zero](../../examples/flipper/README.md)، [Pebble](../../examples/pebble/README.md)، [TI-89](../../examples/calculator/README.md)، [NumWorks](../../examples/numworks/README.md) اور الیکٹرانک کاغذ، [بیٹری پر سویا ہوا](../../examples/epaper/README.md) یا [انگلی کے نیچے](../../examples/papers3/README.md): صفحہ پہلے ہی کمپائل کر لیا جاتا ہے، اور پورا پروگرام 46 سے 240 KB کا ہوتا ہے |

فون کی ایپس، ٹی وی، ای ریڈر، گھڑیاں، گاڑیاں، ہیڈسیٹ، اسمارٹ چشمے، ہینڈ ہیلڈ کنسول، Stream Deck اور ننھی چیزیں ابھی تک صرف ایمولیٹرز اور سیمولیٹرز میں چلی ہیں، بٹنوں والے فون صرف ایسے براؤزر میں جسے ویسا سیٹ کیا گیا تھا، اور کسی نے ابھی اصلی گیم پیڈ یا Steam Deck نہیں آزمایا۔ آپ کے پاس ہے؟ [بتائیں کیسا رہا](#tried-by-humans)۔

- ✍️ **لکھنے کے تین طریقے، جیسے چاہیں ملائیں۔** اسکرینوں اور مینو کے لیے HTML اور CSS، ڈیبگ پینلز اور ٹولز کے لیے immediate mode، اور ایپس کے لیے retained وِجٹس، جن کا <span dir="ltr">`ui!`</span> میکرو کمپائل کے وقت جانچا جاتا ہے۔
- 🔗 **مارک اپ جو آپ کے کوڈ کو بلاتا ہے۔** <span dir="ltr">`{{money(gold)}}`</span> ایک قدر دکھاتا ہے، <span dir="ltr">`{{if ready}}…{{/if}}`</span> چنتا ہے کہ کیا نظر آئے، اور <span dir="ltr">`on:activated="{{buy(item.id)}}"`</span> آپ کے ہینڈلر کو بلاتا ہے، Rust، C، C#، Lua، Python، Godot یا کسی اسکرپٹ میں ([کیسے](../../docs/binding.md))۔
- 📐 **ویب کے اپنے معیارات کے مطابق لے آؤٹ۔** Flexbox، گرڈ، فلوٹ، پوزیشننگ اور سطر کے اندر کا متن، ان ٹیسٹوں پر پرکھا ہوا جو براؤزر بنانے والوں کے مشترکہ ہیں۔ JavaScript کے بغیر چلنے والے 21,317 CSS ٹیسٹوں میں سے Ruin تین چوتھائی سے زیادہ پاس کرتا ہے ([ان میں کیا کیا ہے](#web-standards))۔
- ⚡ **تیز، اور ہر فریم میں تیز۔** صرف وہی حصہ دوبارہ اسٹائل، ترتیب یا پینٹ ہوتا ہے جہاں تک تبدیلی پہنچے۔ ٹرانزیشن، کی فریم اور 3D پلٹے GPU کی گھڑی پر چلتے ہیں اور کچھ بھی دوبارہ ترتیب نہیں دینا پڑتا۔ جس فریم میں کچھ نہ ہو اس میں ایک مائیکرو سیکنڈ بھی نہیں لگتا۔
- 🎮 **گیمز کے لیے بنا۔** Ruin کی اپنی ونڈو [گیم پیڈ پڑھتی ہے](../../docs/guide.md#gamepads-in-the-window)، اور صفحے کھلاڑی کے ہاتھ میں موجود گیم پیڈ کے [بٹن](../../docs/input.md#pictures-of-the-buttons) دکھاتے ہیں۔ بٹی ہوئی اسکرین پر ہر کھلاڑی کو اپنا متن کا کرسر اور آن اسکرین کی بورڈ ملتا ہے، اور <span dir="ltr">`ruin check --deck`</span> ایسا متن ڈھونڈ لیتا ہے جو Steam Deck کے لیے بہت چھوٹا ہو۔ آپ کے انجن میں Ruin آپ کا جاب سسٹم اور آپ کا رینڈرر استعمال کر سکتا ہے۔
- ‏🛰️ **UI جو دنیا کے اندر کھڑی ہو۔** [macroquad کے سوا اوپر کے ہر انجن میں](../../docs/world.md) صفحہ 3D منظر میں لٹک سکتا ہے، بیچ میں کسی ٹیکسچر کے بغیر سیدھا اسی کے فریم میں بنا ہوا: ہر فاصلے سے صاف، پڑھنے والے کے گرد مڑا ہوا، اس کی تہیں اس سے ابھری ہوئی، اور گیم کی چیزیں اس کے آگے۔ Unreal میں اس کا لیور یا میٹر [وہاں کی ایک اصلی چیز](../../examples/unreal/README.md#controls-the-game-draws) ہو سکتا ہے: [Cold Berth](../../examples/unreal/README.md#cold-berth) ایسی گیم ہے جس میں کوئی اور HUD نہیں۔
- 🏠 **ہر سسٹم پر اپنے گھر جیسا۔** ایک ہی اسٹائل، <span dir="ltr">`ruin:native`</span>، جس پر چلے اسی کے مطابق Windows 11، macOS، GNOME، KDE، iOS یا Android جیسا دکھتا ہے، اور صارف کے ڈارک موڈ پر چلتا ہے۔ اسکرین ریڈر کمپیوٹر پر Ruin کی ونڈو کا صفحہ پڑھ لیتے ہیں، اور ویب پر بھی۔ یا سسٹم کو چھوڑیں اور اسے ایسا بنائیں جیسا کوئی اور نہ ہو۔
- ‏🔌 **GPU کی ضرورت نہیں۔** Ruin کا CPU رینڈرر وہی صفحے بناتا ہے اور GPU والے کی طرح صرف وہی دوبارہ بناتا ہے جو بدلا ہو۔ GPU کے کوڈ کے بغیر بنائیں تو یہ ایمبیڈڈ Linux آلات کے لیے بھی موزوں ہے: کیوسک، کنٹرول پینل، چھوٹے بورڈ۔
- 🌍 **اصلی متن۔** درست ڈھلا ہوا متن، اسی اسٹائل شیٹ سے دائیں سے بائیں صفحے، رنگین ایموجی، ریاضی، MSDF متن جو ہر پیمانے پر صاف رہے، اور ایسا متن جو ہر زبان میں اپنے خانے میں سمانے کے لیے چھوٹا یا بڑا ہو جائے۔
- ✨ **مزے کی چیزیں۔** پس منظر کا دھندلا پن، فلٹر، 3D ٹرانسفارم اور 3D ویو، تصویری بارڈر، SVG، Lottie، گریڈیئنٹ، Rust میں لکھے اور CSS سے لگائے گئے اپنے GPU ایفیکٹ، ڈاکنگ، 100,000 قطاروں والی ورچوئلائزڈ ٹیبلیں، اور ڈریگ اینڈ ڈراپ۔
- 🔍 **انسپکٹر اور فریم ڈیبگر ساتھ ہی۔** Ruin کی ونڈو میں، یا اوپر کے کسی بھی انجن میں اپنی گیم کے اندر Ctrl+Shift+W دبائیں، کوئی ایلیمنٹ چنیں اور اس کے اسٹائل، اس کی اینیمیشنیں اور مارک اپ یا کوڈ کی وہ سطر دیکھیں جس نے اسے بنایا۔ کسی جھٹکے کے آس پاس کے فریم ریکارڈ کریں اور پیچھے جا کر دیکھیں کہ ہر ایک پر کتنا خرچ آیا، یا ایک فریم پکڑ کر اسے ایک ایک ڈرا کر کے چلائیں۔ کارکردگی کا ایک چھوٹا اوورلے آخری 120 فریم دکھاتا ہے اور تازہ ترین ری بلڈ کے پیچھے والے ایلیمنٹ کا نام بتاتا ہے، اور <span dir="ltr">`ruin capture`</span> محفوظ کیے ہوئے فریم یا ریکارڈنگ کو بعد میں پڑھ لیتا ہے ([کیسے](../../docs/inspector.md))۔

<a id="how-it-works-by-a-button"></a>

## یہ کیسے کام کرتا ہے، ایک بٹن کی زبانی

<a href="https://azazel-labs.github.io/Ruin/film/#lang=ur"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ فلم چلائیں**](https://azazel-labs.github.io/Ruin/film/#lang=ur): انتیس منٹ اس پر کہ ایک بٹن مارک اپ سے پکسلز تک کیسے پہنچتا ہے، اور ایک کلک صفحے تک واپس کیسے آتا ہے۔ یہ ویڈیو نہیں ہے۔ آپ کے دیکھتے دیکھتے Ruin ہر فریم بناتا ہے، اور فلم، اس کا راوی، اس کی آوازیں اور پلیئر سب [ایک ہی HTML فائل](../../examples/film/player) ہیں جسے کسی اور فائل کی ضرورت نہیں۔

<a id="see-it-in-action"></a>

## چلتا ہوا دیکھیں

نیچے کی ہر کلپ میں Ruin خود کو بنا رہا ہے: کوئی صفحہ یا Rust ایپ ویسے ہی چلائی گئی جیسے کوئی صارف چلاتا، ماؤس، بٹنوں اور ٹائپنگ سے، اور ایک ایک فریم کر کے ریکارڈ کی گئی۔

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>CSS کے اصولوں سے لے آؤٹ</b>: flex کا اگلی سطر پر جانا، گرڈ اور متن، ہر چوڑائی پر نئے سرے سے ترتیب (<a href="../../examples/flex-cards.html"><span dir="ltr"><code>flex-cards.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>جگہ دیکھ کر بدلتے گرڈ</b>: میڈیا کوئری، اسپین اور <span dir="ltr"><code>order</code></span> ایک چلتے ڈیش بورڈ کو چار کالموں سے ایک پر لے آتے ہیں، اور اس کی پٹیاں اس دوران GPU پر حرکت کرتی رہتی ہیں (<a href="../../examples/grid-dashboard.html"><span dir="ltr"><code>grid-dashboard.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
immediate mode میں <b>100,000 قطاریں</b>، ایک وقت میں بس ایک اسکرین بھر بنتی ہیں: ترتیب دیں، کالموں کا سائز بدلیں، چھانیں اور چنیں (<a href="../../examples/rust/table_demo.rs"><span dir="ltr"><code>table_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>ایک گیم HUD جو کبھی ساکن نہیں رہتا</b>: پٹیاں، کول ڈاؤن، 2,400 نقطوں کا ریڈار، دشمن اور نقصان کے اعداد، ہزاروں ایلیمنٹ جنہیں ایپ ہر فریم میں Ruin کے تیز راستوں سے لکھتی ہے، اور ایک توقف کا مینو جو تیر کے بٹنوں یا d-pad سے چلتا ہے، ایسی دنیا کے اوپر جسے گیم خود ایک canvas میں ایک ہی شیڈر پاس سے بناتی ہے (<a href="../../examples/rust/hud_demo.rs"><span dir="ltr"><code>hud_demo.rs</code></span></a>، <a href="../../examples/rust/hud_world.wgsl"><span dir="ltr"><code>hud_world.wgsl</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>ایک ساتھ 14,400 اینیمیشنیں</b>: 4,800 ٹائلیں GPU کی گھڑی پر گھومتی، رنگ بدلتی اور مدھم ہوتی ہیں، اور ان کے چلتے ہوئے کچھ بھی دوبارہ ترتیب نہیں دیا جاتا (<a href="../../examples/stress.html"><span dir="ltr"><code>stress.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ لائیو</a>)۔</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>فیلڈ اور فوکس</b>: ماؤس لائیں، دبائیں، ٹائپ کریں، Tab (<a href="../../examples/input.html"><span dir="ltr"><code>input.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ لائیو</a>)۔</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>ایک گیم مینو</b>، ماؤس سے اور بٹنوں سے، جیسے گیم پیڈ کا d-pad چلاتا (<a href="../../examples/menu.html"><span dir="ltr"><code>menu.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ لائیو</a>)۔</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>ڈریگ اینڈ ڈراپ</b> بغیر کسی کوڈ کے: <span dir="ltr"><code>draggable</code></span>، <span dir="ltr"><code>dropzone</code></span> اور <span dir="ltr"><code>drop-action="move"</code></span> (<a href="../../examples/drag.html"><span dir="ltr"><code>drag.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ لائیو</a>)۔</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>ہر کنٹرول</b>، ٹوکنز کی ایک ہی اسٹائل شیٹ (<a href="../../examples/rust/gallery_demo.rs"><span dir="ltr"><code>gallery_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
اسی اسٹائل شیٹ سے <b>دائیں سے بائیں</b>: منطقی پراپرٹیز (<span dir="ltr"><code>margin-inline</code></span>، <span dir="ltr"><code>border-inline-start</code></span>، <span dir="ltr"><code>border-start-end-radius</code></span>) <span dir="ltr"><code>direction</code></span> کے پیچھے چلتی ہیں، اور عربی متن ڈھالا اور درست ترتیب میں رکھا جاتا ہے (<a href="../../examples/directions.html"><span dir="ltr"><code>directions.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>جدید CSS، کوئی کوڈ نہیں</b>: <span dir="ltr"><code>:has(input:checked)</code></span> ہر کارڈ، گنتی اور بٹن کو اس کے مطابق اسٹائل کرتا ہے کہ کیا چنا گیا ہے، ہر رنگ <span dir="ltr"><code>oklch()</code></span> ہے یا اسی سے <span dir="ltr"><code>color-mix()</code></span> اور نسبتی رنگوں کے ذریعے بنا ہے، اور قواعد ایک دوسرے کے اندر لکھے ہیں (<a href="../../examples/loadout.html"><span dir="ltr"><code>loadout.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>کنٹینر کوئری</b>: ایک ہی یونٹ کارڈ، تین لے آؤٹ، جن میں سے ہر ایک کو <span dir="ltr"><code>@container</code></span> ونڈو کی نہیں بلکہ اس پینل کی چوڑائی سے چنتا ہے جس میں کارڈ رکھا ہے، اور ایک تہہ جو چیک باکس پر <span dir="ltr"><code>:has()</code></span> سے کھلتی بند ہوتی ہے اور فہرست کو <span dir="ltr"><code>width</code></span> ٹرانزیشن سے سرکاتی ہے، جبکہ کارڈ راستے میں ہی اپنا لے آؤٹ بدل لیتے ہیں (<a href="../../examples/squad.html"><span dir="ltr"><code>squad.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Flex ٹرانزیشن</b>: ان لائن SVG کے سایوں سے بنا ہیرو چننے کا صفحہ، <span dir="ltr"><code>drop-shadow</code></span> کی چمک کے ساتھ، جہاں ماؤس لانے سے <span dir="ltr"><code>flex-grow</code></span> آہستہ آہستہ بدلتا ہے، اور ہر پینل چوڑا ہوتے ہوئے اپنا نام <span dir="ltr"><code>cqi</code></span> اکائیوں سے بڑا کرتا اور <span dir="ltr"><code>@container</code></span> سے اپنے اعداد دکھاتا ہے، سب کچھ چلتے چلتے؛ ہیرو چننا بس ایک ریڈیو اور <span dir="ltr"><code>:has()</code></span> ہے، کوئی کوڈ نہیں (<a href="../../examples/heroes.html"><span dir="ltr"><code>heroes.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>لے آؤٹ ٹرانزیشن</b>: ہر قطار ہر ترتیب میں اپنی جگہ ایک کسٹم پراپرٹی میں رکھتی ہے اور اس کا <span dir="ltr"><code>top</code></span> چنی ہوئی ترتیب کے پیچھے چلتا ہے؛ <span dir="ltr"><code>top</code></span> آہستہ آہستہ بدلتا ہے، اس لیے صفحہ ہر فریم میں دوبارہ ترتیب پاتا ہے اور قطاریں سرک کر اپنی نئی جگہوں پر جاتی ہیں، ایک ریڈیو اور <span dir="ltr"><code>:has()</code></span> سے، بغیر کسی کوڈ کے (<a href="../../examples/leaderboard.html"><span dir="ltr"><code>leaderboard.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>پیڈ سے چلنا پھرنا</b>: <span dir="ltr"><code>navkeys="dpad"</code></span> سیٹنگز کی فہرست میں اوپر نیچے چلتا ہے، سلائیڈر، ریڈیو بٹن اور ڈراپ ڈاؤن سے گزرتا ہوا جو دائیں بائیں لیتے ہیں، اور Enter ایک سوئچ پلٹتا ہے؛ پری ویو اور مدد کا متن <span dir="ltr"><code>:has()</code></span> سے جواب دیتے ہیں، بغیر کسی کوڈ کے (<a href="../../examples/settings.html"><span dir="ltr"><code>settings.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>بٹی ہوئی اسکرین پر کی بورڈ</b>: چار کھلاڑی اپنے اپنے پیڈ اور آن اسکرین کی بورڈ سے اپنا اپنا ذخیرہ تلاش کرتے ہیں، QWERTY، AZERTY، A سے Z تک کے گرڈ اور d-pad کے لیے بنے گرڈ میں، سب ایک ساتھ اور سسٹم کے کی بورڈ کے بغیر؛ ہر کی بورڈ اپنے کھلاڑی کے حصے کے اندر رہتا ہے (<a href="../../examples/splitscreen.html"><span dir="ltr"><code>splitscreen.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>اینکر پوزیشننگ</b>: ہر ٹول ٹِپ اور مینو <span dir="ltr"><code>position-area</code></span> سے اپنے خانے کے ساتھ لگتا ہے اور کناروں پر <span dir="ltr"><code>position-try-fallbacks</code></span> سے پلٹ جاتا ہے، اور لاگ اسکرول ہو تو ایک ٹیگ اپنی نشان زدہ مہم کے ساتھ چلتا ہے، اور مہم نظر سے اوجھل ہو جائے تو <span dir="ltr"><code>position-visibility</code></span> اسے چھپا دیتا ہے، بغیر کسی کوڈ کے (<a href="../../examples/anchors.html"><span dir="ltr"><code>anchors.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
کسی بھی زبان میں <b>پورا آنے والا متن</b>: <span dir="ltr"><code>text-fit: shrink</code></span> ہر لیبل کو بس اتنا چھوٹا کرتا ہے کہ بٹن میں آ جائے، <span dir="ltr"><code>text-fit: grow</code></span> عنوان کو اس کی چوڑائی جتنا بڑا کرتا ہے، اور Ruin کا اپنا <span dir="ltr"><code>text-fit: shrink box</code></span> ٹِپ کو اس سائز پر دوبارہ لپیٹتا ہے جو اس کے خانے میں آ جائے (<a href="../../examples/text-fit.html"><span dir="ltr"><code>text-fit.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ لائیو</a>)۔</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Immediate mode</b>، ویسے ہی لکھا ہوا جیسے ImGui (<a href="../../examples/rust/im_demo.rs"><span dir="ltr"><code>im_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ لائیو</a>)۔</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Retained وِجٹس</b>، <span dir="ltr"><code>ui!</code></span> میکرو اور ڈیٹا بائنڈنگ کے ساتھ (<a href="../../examples/rust/widgets_demo.rs"><span dir="ltr"><code>widgets_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ لائیو</a>)۔</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
immediate mode میں <b>ایک گیم ایڈیٹر</b>: ٹری، ڈراپ ڈاؤن، مینو، اور <a href="../../docs/properties.md">ایک struct سے</a> بنا ہوا انسپکٹر (<a href="../../examples/rust/editor_demo.rs"><span dir="ltr"><code>editor_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ لائیو</a>)۔</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
GPU کی گھڑی پر <b>کی فریم اور ٹرانزیشن</b>، کچھ بھی دوبارہ ترتیب نہیں دیا جاتا (<a href="../../examples/animation.html"><span dir="ltr"><code>animation.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>رجسٹر کی گئی کسٹم پراپرٹیز</b> (<span dir="ltr"><code>@property</code></span>) ٹرانزیشن اور اینیمیشن میں چلتی ہیں، اس لیے گریڈیئنٹ کا زاویہ یا رِنگ کی پیش رفت ہمواری سے بدلتی ہے (<a href="../../examples/property.html"><span dir="ltr"><code>property.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
پرسپیکٹو میں <b>3D ٹرانسفارم</b>، جن کے رخ پھر جانے پر چھپ جاتے ہیں (<a href="../../examples/cards-3d.html"><span dir="ltr"><code>cards-3d.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>پرسپیکٹو</b>: 3D میں مڑا ہوا ہر سرورق سیدھا اپنی پروجیکشن سے بنتا ہے، اس لیے عنوان اور تصویریں ہر گہرائی پر صاف رہتی ہیں؛ کون کدھر مڑے گا، یہ اس سے طے ہوتا ہے کہ وہ چنے ہوئے کے ساتھ کہاں بیٹھا ہے، <span dir="ltr"><code>:has()</code></span> اور ہم پلہ کمبی نیٹرز کے ذریعے، اور وہ <span dir="ltr"><code>transform</code></span> ٹرانزیشن سے سرک کر وہاں پہنچتے ہیں (<a href="../../examples/library.html"><span dir="ltr"><code>library.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D ویو</b>: ایلیمنٹ کے خانے کو اپنا ایک کیمرا ملتا ہے، اور Rust کی چند سطریں ہر فریم میں اس کے اندر رِنگ، قوسیں، ڈسکیں اور تیر بناتی ہیں، ہر زاویے پر بالکل درست پروجیکشن کے ساتھ؛ کلک اپنے نیچے کی شکل چنتے ہیں، اور کال سائن سادہ مارک اپ ہیں جو منظر کے نقطوں سے ٹنکے ہیں (<a href="../../examples/radar.html"><span dir="ltr"><code>radar.html</code></span></a>، <a href="../../examples/rust/radar_demo.rs"><span dir="ltr"><code>radar_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>روشنی میں کُرے اور کیپسول</b>: 3D ویو میں کُرہ اپنا بالکل درست خاکہ ہوتا ہے، جس میں ایسا گریڈیئنٹ بھرا ہے جو اسے ایک روشنی سے سایہ دیتا ہے، چمک سمیت، اور کیپسول پر سایہ سلاخ کی طرح آر پار پڑتا ہے؛ ایک چھوٹی سی Rust ایپ کیفین کے ایٹموں اور بندھنوں کو پیچھے سے آگے ترتیب دے کر ہر فریم میں بناتی ہے، اور چنے ہوئے ایٹم کے اوپر کا لیبل اسی سے ٹنکا مارک اپ ہے (<a href="../../examples/molecule.html"><span dir="ltr"><code>molecule.html</code></span></a>، <a href="../../examples/rust/molecule_demo.rs"><span dir="ltr"><code>molecule_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>پورا جزیرہ ایک ہی نقشے میں</b>: ایک ہی 3D ویو ساحل سے گلیوں تک جاتا ہے، بیچ میں کوئی لوڈنگ نہیں۔ ایک Rust ایپ جزیرہ بناتی ہے اور اسے ایسے ماڈلز کی صورت میں حوالے کرتی ہے جنہیں GPU سنبھالے رکھتا ہے، دور موٹے اور پاس باریک؛ نام اور آئیکن زمین سے ٹنکے مارک اپ ہیں جو ایک دوسرے کو جگہ دیتے ہیں، اور غلط موڑ لینے پر نیویگیشن دوسرا راستہ ڈھونڈ لیتی ہے۔ ماؤس، انگلیاں یا گیم پیڈ، سب چلتا ہے (<a href="../../examples/city.html"><span dir="ltr"><code>city.html</code></span></a>، <a href="../../examples/rust/city_demo.rs"><span dir="ltr"><code>city_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>زمین جسے آپ کھود سکیں</b>: 3D ویو میں ووکسل کی زمین، جس کی سطح marching cubes سے ملتی ہے، اس لیے اس میں غار اور آگے نکلی چٹانیں ہیں اور پھر بھی ہموار رہتی ہے۔ کھودنا، بنانا اور ہموار کرنا صرف اسی حصے کو دوبارہ بناتے ہیں جسے چھوئیں (<a href="../../examples/voxels.html"><span dir="ltr"><code>voxels.html</code></span></a>، <a href="../../examples/rust/voxels_demo.rs"><span dir="ltr"><code>voxels_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>لوٹ کے لیبل جو ٹِک کر رہیں</b>: ہر نام ایک بٹن ہے جسے ایپ چیز گرتے ہی بناتی ہے اور 3D ویو میں اس کے اوپر رکھتی ہے۔ وہ سب سے قریب کی خالی جگہ لیتا ہے اور کیمرا ہیرو کے پیچھے چلے تب بھی وہیں رہتا ہے؛ کوئی چیز اٹھانے سے کوئی اور نام نہیں ہلتا۔ جگہ چننے کا کوڈ الگ سے ایک چھوٹی فائل ہے، جسے آپ لے سکتے ہیں (<a href="../../examples/loot.html"><span dir="ltr"><code>loot.html</code></span></a>، <a href="../../examples/rust/loot_labels.rs"><span dir="ltr"><code>loot_labels.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>ایک ویژول ناول، ٹائپ ہوتا ہوا</b>: ہر حرف اپنی الگ اینیمیشن تاخیر پر ظاہر ہوتا ہے، اس لیے ٹائپ ہوتی سطر پر گھڑی کے سوا کوئی خرچ نہیں، اور کردار اس وقت ردعمل دیتے ہیں جب ٹائپنگ اس لفظ پر پہنچے جو ان سے یہ کرواتا ہے۔ کہانی بھی مارک اپ ہے، انگریزی، جرمن اور عربی میں، چننے کے لیے جوابات اور دو انجام کے ساتھ؛ ایک چھوٹی سی Rust ایپ اسے پڑھتی ہے (<a href="../../examples/visual-novel.html"><span dir="ltr"><code>visual-novel.html</code></span></a>، <a href="../../examples/rust/novel_demo.rs"><span dir="ltr"><code>novel_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>چھپی لکیریں، مدھم کر کے</b>: 3D ویو میں بھرے ہوئے کُرے اور کیپسول اپنے پیچھے کی لکیریں چھپا دیتے ہیں، اور Ruin ہر لکیر، رِنگ اور مدار کو وہاں سے الگ کرتا ہے جہاں وہ اوجھل ہو اور وہ حصہ ہلکا بناتا ہے، تاکہ سیارے کا پچھلا رخ اور اس کے پیچھے جاتے مدار پھر بھی سمجھ آئیں؛ چاندوں کے نام 3D میں رکھا ہوا متن ہیں (<a href="../../examples/orbits.html"><span dir="ltr"><code>orbits.html</code></span></a>، <a href="../../examples/rust/orbits_demo.rs"><span dir="ltr"><code>orbits_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Clip-path شکلیں</b>: <span dir="ltr"><code>polygon()</code></span>، <span dir="ltr"><code>circle()</code></span> اور <span dir="ltr"><code>inset()</code></span> شیڈر میں ہر پکسل کے لیے بالکل درست نکالی جاتی ہیں، ہر سائز پر تیز دھار، بغیر کسی ماسک کے؛ نشان کے بارہ نقطے رجسٹر کی گئی کسٹم پراپرٹیز پر ہیں، اس لیے وہ ٹرانزیشن سے ایک شکل سے دوسری میں ڈھلتا ہے (<a href="../../examples/achievements.html"><span dir="ltr"><code>achievements.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>ڈاکنگ</b>: ٹیب کو پینل کے کنارے تک کھینچیں تو پینل بٹ جاتا ہے، اس کے ٹیبز کے بیچ لائیں تو وہیں جڑ جاتا ہے، اور اپنے ہی پینل کے اندر چھوڑیں تو ایسی ونڈو میں تیرنے لگتا ہے جسے آپ ہلا اور چھوٹا بڑا کر سکتے ہیں؛ لے آؤٹ ایک قدر ہے جسے ایپ رکھتی اور متن کی ایک سطر کے طور پر محفوظ کرتی ہے (<a href="../../examples/rust/editor_demo.rs"><span dir="ltr"><code>editor_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>وِجٹ انسپکٹر</b>: Ruin کی کسی بھی ونڈو میں Ctrl+Shift+W، یا C API کے ذریعے کسی گیم کی ونڈو میں۔ کوئی ایلیمنٹ چنیں اور دیکھیں اس کا خانہ، وہ کہاں لکھا گیا، اس کے اسٹائل، کیسکیڈ اور اینیمیشنیں، کنارے پر لگا ہوا یا ایسی تیرتی ونڈو میں جسے آپ ہلا اور چھوٹا بڑا کر سکیں (<a href="../../docs/inspector.md">معائنہ</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>یہ آپ کے کوڈ کو جانتا ہے۔</b> Rust یا C میں بنی UI میں انسپکٹر وہ سطر دکھاتا ہے جس نے ہر وِجٹ کو بنایا۔ ایپ پر ماؤس لے جائیں تو یہ ساتھ ساتھ چلتا ہے؛ کسی سطر پر کلک کریں تو وہ آپ کے ایڈیٹر میں کھل جاتی ہے، یا اسی سے چھان کر وہ سب ڈھونڈیں جو اس نے بنایا (<a href="../../docs/inspector.md#where-code-built-a-widget">کوڈ کی جگہیں</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>ذائقے</b>: ایک ہی کال ہر کنٹرول کا روپ بدل دیتی ہے، گنجان ایڈیٹر سے لے کر منظر کے اوپر گیم HUD تک (<span dir="ltr"><code>set_flavor</code></span>، <a href="../../examples/rust/gallery_demo.rs"><span dir="ltr"><code>gallery_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ لائیو</a>)۔</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
<b>Lottie</b> اینیمیشنیں، ایک ایلیمنٹ کے طور پر (<a href="../../examples/loader.html"><span dir="ltr"><code>loader.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ لائیو</a>)۔</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>پس منظر کے فلٹر</b>: دھندلا پن اور رنگ کی گہرائی، اینیمیشن کے ساتھ (<a href="../../examples/backdrop-animation.html"><span dir="ltr"><code>backdrop-animation.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Rust میں لکھے ایفیکٹ</b>، نام سے رجسٹر کیے اور CSS سے لگائے گئے: <span dir="ltr"><code>effect: lightning</code></span>، رنگ، تعداد اور پہنچ کے لیے کسٹم پراپرٹیز کے ساتھ، جنہیں ٹرانزیشن ہمواری سے بدلتے ہیں (<a href="../../examples/effects.html"><span dir="ltr"><code>effects.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ لائیو</a>)۔</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>بلینڈ موڈ</b>: CSS کے <span dir="ltr"><code>mix-blend-mode</code></span> کے سولہ کے سولہ، multiply سے luminosity تک، GPU اور CPU دونوں پر ایک جیسے (<a href="../../examples/blend.html"><span dir="ltr"><code>blend.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ لائیو</a>)۔</td></tr>
</table>

<a id="write-it-your-way"></a>

## اپنے انداز میں لکھیں

یہاں نئے ہیں؟ [شروعات](../../docs/start.md) میں ان میں سے ہر طریقے کے لیے کاپی کرنے کو ایک پورا پروگرام موجود ہے۔

‏**HTML اور CSS**، جو آپ کے بدلتے ہی دوبارہ لوڈ ہو جاتے ہیں، اور جہاں Ruin ساتھ دے وہاں ویب کے معیار کا ہی CSS:

<div dir="ltr">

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

</div>

دیکھنے کے لیے اسے <span dir="ltr">`menu.html`</span> کے نام سے محفوظ کریں اور <span dir="ltr">`ruin`</span> کمانڈ سے کھولیں، جسے [Rust](https://rustup.rs) 1.93 یا اس کے بعد کا ورژن انسٹال کرتا ہے:

<div dir="ltr">

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

</div>

‏Linux پر پہلے libudev کے ہیڈر انسٹال کریں (<span dir="ltr">`apt install libudev-dev`</span>، یا <span dir="ltr">`dnf install systemd-devel`</span>): ونڈو گیم پیڈ انہی سے پڑھتی ہے۔

یا کوئی صفحہ [اپنے براؤزر میں](https://azazel-labs.github.io/Ruin/playground/) ہی بدل کر دیکھیں، کچھ انسٹال نہیں کرنا۔ Rust ایپ میں یہ ایک سطر ہے:

<div dir="ltr">

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

</div>

‏**Immediate mode**، جیسے Dear ImGui لکھا جاتا ہے۔ جو فریم وہی UI بنائے وہ کچھ نہیں بدلتا:

<div dir="ltr">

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

</div>

‏**Retained وِجٹس** جو آپ کے ڈیٹا کے پیچھے چلتے ہیں، اور غلطیاں کمپائل ہوتے ہی پکڑی جاتی ہیں:

<div dir="ltr">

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

</div>

<a id="put-it-in-your-engine"></a>

## اپنے انجن میں لگائیں

‏Unreal، Unity، Godot، Bevy، macroquad اور Lumina کے لیے [ہر ریلیز](https://github.com/Azazel-Labs/Ruin/releases/latest) میں ڈاؤن لوڈ کرنے کا ایک پلگ اِن ہوتا ہے: اسے کھولیں اور اپنی گیم کے فولڈر کے ساتھ اس کی <span dir="ltr">`setup.bat`</span> یا <span dir="ltr">`setup.sh`</span> چلائیں۔ ضرورت ہو تو یہ Rust انسٹال کرتا ہے، سورس سے بناتا ہے، اور پلگ اِن وہاں رکھ دیتا ہے جہاں انجن ڈھونڈتا ہے۔

- ‏**Rust:** ایک ہی crate، <span dir="ltr">`ruin`</span>، جس میں ونڈو، GPU رینڈرر اور لکھنے کا ہر طریقہ اپنے اپنے feature کے پیچھے ہے۔ ان کے بغیر GPU یا ونڈو کا کوئی کوڈ کمپائل ہی نہیں ہوتا۔
- **آپ کا اپنا رینڈرر:** Ruin کی ڈسپلے لسٹ یا ہر فریم کا فرق پڑھیں، اور اپنے طریقے سے بنائیں۔
- ‏**C اور C++:** ایک لائبریری لِنک کریں، ہر فریم میں ایک بار بلائیں، اور جو واپس ملے اسے ایک شیڈر سے بنائیں، جیسے Dear ImGui کے ساتھ کرتے۔ [<span dir="ltr">`ruin.h`</span>](../../crates/ruin-capi/include/ruin.h) خودکار بنتا ہے اور CI میں جانچا جاتا ہے۔
- ‏**C# اور Unity:** پورے C API کی P/Invoke بائنڈنگز، ہیڈر کے ساتھ ہی بنی ہوئی اور CI میں ٹیسٹ شدہ ([دستاویزات](../../docs/csharp.md))، اور ایک Unity کمپوننٹ جو صفحہ دکھاتا ہے ([مثال](../../examples/unity/README.md))۔
- ‏**Lua:** ایسا صفحہ جو ایک سادہ Lua ٹیبل دکھائے، LuaJIT اور LÖVE کے لیے، پورے C API کے اوپر ([دستاویزات](../../docs/lua.md))۔
- ‏**Swift:** صفحے کا عنصر ایک ویلیو کے طور پر، جس میں اس کا سب کچھ ہو، پورے C API کے اوپر ([دستاویزات](../../docs/swift.md))، اور ایک [Apple Watch ایپ](../../examples/apple-watch/README.md)۔
- ‏**Python:** ایسی ونڈوز اور تصویریں جن کی قدریں عام list، dict اور dataclass ہیں، اور صفحہ جسے بلائے اس کے لیے ڈیکوریٹر ([دستاویزات](../../docs/python.md))۔
- **کوئی بھی اور زبان:** C API ایک JSON فائل میں بیان کیا گیا ہے، جو اسی لیے ہے کہ اس سے ریپر بنایا جائے ([گائیڈ](../../docs/other-languages.md))۔
- **لکھنے کا آپ کا اپنا انداز:** ہر نئی شکل کو پچھلی سے ملانے کا کام Rust اور C میں سب کے لیے کھلا ہے، اس لیے کسی گیم کی اپنی زبان ہو سکتی ہے۔ نمونہ HTML اور CSS ہے جس میں Lua ملا ہوا ہے ([گائیڈ](../../docs/front-ends.md))۔
- ‏**Godot 4:** ایک <span dir="ltr">`RuinView`</span> نوڈ جسے Godot کا اپنا <span dir="ltr">`RenderingDevice`</span> آپ کے 3D منظر کے اوپر بناتا ہے، اور C# میں وہی چیز <span dir="ltr">`RuinPage`</span> ([مثال](../../examples/godot/README.md))۔
- ‏**Bevy 0.20:** ایک <span dir="ltr">`RuinPage`</span> کمپوننٹ، Bevy کے اپنے GPU ڈیوائس پر بنا ہوا، جس کے کلک Bevy ایونٹ بن کر آتے ہیں ([مثال](../../examples/bevy/README.md))۔
- ‏**Unreal Engine 5:** ایک <span dir="ltr">`URuinView`</span> جو [Ferreal](https://github.com/Azazel-Labs/Ferreal) سے Rust میں لکھا گیا ہے، اور Unreal کے GPU پر Ruin کے اپنے شیڈر سے بنتا ہے ([مثال](../../examples/unreal/README.md))۔ صرف C++ کا پلگ اِن اس کے بجائے پہلے سے بنی لائبریری لیتا ہے اور اسے Rust کی ضرورت نہیں ([کیسے](../../docs/consoles.md#in-unreal-engine))۔
- ‏**Lumina 0.1:** ونڈو کے اوپر یا دنیا میں کھڑا ہوا صفحہ، جسے ایک C++ انجن کا اپنا Vulkan رینڈرر C API کے ذریعے بناتا ہے، اور اس کے شیڈر Slang میں ہیں ([مثال](../../examples/lumina/README.md))۔
- ‏**macroquad 0.4:** ایک <span dir="ltr">`RuinPage`</span> جسے آپ اپنے گیم لوپ میں اپ ڈیٹ کرتے اور بناتے ہیں، کمپیوٹر پر، براؤزر میں اور فون پر ([مثال](../../examples/macroquad/README.md))۔
- **آڈیو پلگ اِن:** VST3 یا CLAP پلگ اِن کے ایڈیٹر کے طور پر ایک صفحہ، موسیقی کی ایپ کی اپنی ونڈو میں، جہاں ناب پلگ اِن کے پیرامیٹرز سے جڑی ہوتی ہیں ([مثال](../../examples/audio-plugin/README.md))۔
- **ایمبیڈڈ آلات:** X11 یا Wayland والے Linux پر <span dir="ltr">`window-software`</span> فیچر ایسی ونڈو کھولتا ہے جسے صرف CPU بناتا ہے، اور بلڈ میں wgpu ہوتا ہی نہیں۔ اسے Rust کی اسٹینڈرڈ لائبریری چاہیے، اس لیے یہ ان بورڈز کے لیے ہے جن پر آپریٹنگ سسٹم چلتا ہو، خالی مائیکرو کنٹرولرز کے لیے نہیں۔ آپ کے اپنے GPU شیڈر سے بننے والے canvas کو پھر بھی GPU چاہیے۔
- **بغیر ڈیسک ٹاپ کے Linux:** انسٹالر، کیوسک یا کنٹرول پینل، X11 یا Wayland کے بغیر۔ <span dir="ltr">`linux-console-kms`</span> فیچر کے ساتھ صفحہ سیدھا اسکرین پر جاتا ہے (KMS)، اور Ruin کی بورڈ، ماؤس اور ٹچ اسکرین خود پڑھتا ہے ([مثال](../../examples/installer/README.md)، [کیسے](../../docs/guide.md#on-linux-without-a-desktop))۔ کہیں اور ہوں تو <span dir="ltr">`ruin::paint::cpu::Renderer`</span> سے میموری میں بنائیں اور RGBA8 پکسلز اپنی اسکرین پر کاپی کر لیں۔
- ‏**Linux والے ریٹرو ہینڈ ہیلڈ:** Anbernic جیسے کنسولز کے لیے ایک گیم لانچر، جسے CPU سیدھا کرنل کے فریم بفر میں بناتا ہے، اور جو ہینڈ ہیلڈ کے اپنے بٹنوں سے چلتا ہے۔ انہی کے پروسیسر والی ایک ورچوئل مشین اسے ہر رات چلاتی ہے، اور یہ ابھی کسی اصلی کنسول پر نہیں چلا ([مثال](../../examples/handheld/README.md))۔
- ‏**Linux فون:** Phosh یا Plasma Mobile والے فون پر وہی ونڈو، اسی فون کی شکل میں اور اس کے اپنے کی بورڈ کے ساتھ۔ یہ ہر رات ورچوئل فونوں پر چلتی ہے، اور ابھی کسی اصلی فون پر نہیں چلی ([مثال](../../examples/linux-phone/README.md)، [کیسے](../../docs/guide.md#a-linux-phone-app))۔
- **ٹرمینل:** وہی صفحہ متن، بارڈر اور بلاک حروف میں بنا ہوا، ماؤس کے ساتھ، SSH پر بھی، یا جہاں ٹرمینل تصویریں دکھا سکے وہاں اصلی پکسلز میں ([مثال](../../examples/terminal/README.md)، [کیسے](../../docs/guide.md#in-a-terminal))۔
- ‏**Stream Deck:** پندرہ کے پندرہ بٹنوں کے پیچھے ایک ہی صفحہ، جس میں بٹنوں کے بیچ کا حصہ چھپا رہتا ہے، اور USB پر صرف وہی جاتا ہے جو بدلا ہو۔ یہ ایک ورچوئل ڈیک کے ساتھ چلتا ہے جسے Linux لگا ہوا سمجھتا ہے، اور ابھی کسی اصلی پر نہیں چلا ([مثال](../../examples/streamdeck/README.md))۔
- ‏**Nintendo DS:** ایک زائلوفون جس کی ہر اسکرین پر ایک صفحہ ہے، اسٹائلس سے بجایا جاتا ہے، اور جس کے صفحے [پہلے ہی کمپائل](../../examples/small/README.md) ہو کر 239 KB کے ہیں۔ ایک ایمولیٹر اسے ہر رات بجاتا ہے، تصویر بھی آواز بھی، اور یہ ابھی خود کنسول پر نہیں چلا ([مثال](../../examples/nds/README.md))۔
- ‏**Nintendo 3DS:** پورا Ruin، جو CPU پر بنتا ہے اور جسے کنسول کی گرافکس چپ دونوں اسکرینوں پر دکھاتی ہے، اوپر والی پر گہرائی کے ساتھ۔ ایک ایمولیٹر اسے ہر رات چلاتا ہے، اور یہ ابھی خود کنسول پر نہیں چلا ([مثال](../../examples/3ds/README.md))۔
- ‏**PS Vita:** پورا Ruin، جو CPU پر بنتا ہے، اور سرکنے اور بڑی ہونے والی تصویریں کنسول کی گرافکس چپ سنبھالتی ہے۔ ایک ایمولیٹر اسے ہر رات چلاتا ہے، اور یہ ابھی خود کنسول پر نہیں چلا ([مثال](../../examples/vita/README.md))۔
- ‏**Sony PSP:** 2004 کے ایک کنسول پر پورا Ruin۔ ایک ایمولیٹر اسے ہر رات چلاتا ہے، اور یہ ابھی خود کنسول پر نہیں چلا ([مثال](../../examples/psp/README.md))۔
- **اسمارٹ چشمے:** جو آپ دیکھ رہے ہیں اس کے اوپر روشنی بن کر صفحہ، Meta Ray-Ban Display پر (70 KB کا ڈاؤن لوڈ) اور Even Realities G2 پر، جو وہ تصویریں دکھاتا ہے جو Ruin فون پر بناتا ہے۔ یہ چشمے کے سائز پر Chrome میں اور Even کے سیمولیٹر میں چلتا ہے، اور ابھی اصلی چشموں پر نہیں چلا ([مثال](../../examples/glasses/README.md))۔
- ‏**Playdate:** ایسا کنسول جو پورے Ruin کے لیے بہت چھوٹا ہے، اس لیے [صفحہ پہلے ہی کمپائل کر لیا جاتا ہے](../../examples/small/README.md)، اور Ruin کا flexbox لے آؤٹ اور ایک چھوٹا سا پینٹر اسے 66 KB میں دکھاتے ہیں۔ یہ Panic کے سیمولیٹر میں چلتا ہے، اور ابھی کسی Playdate پر نہیں چلا ([مثال](../../examples/playdate/README.md))۔
- ‏**Game Boy Advance:** اسی طرح، 91 KB میں، 60 فریم فی سیکنڈ پر۔ ایک ایمولیٹر اسے ہر رات چلاتا ہے، اور یہ ابھی خود کنسول پر نہیں چلا ([مثال](../../examples/gba/README.md))۔
- ‏**Analogue Pocket:** اسی طرح، 320 ضرب 240 پر 16 بِٹ رنگ میں، openfpgaOS پر۔ ایک ایمولیٹر اسے ہر رات چلاتا ہے، اور یہ ابھی کسی اصلی Pocket پر نہیں چلا ([مثال](../../examples/pocket/README.md))۔
- ‏**ESP32-C3:** ایک ٹچ اسکرین، ایسی چِپ پر جس میں 400 KB میموری ہے اور کوئی آپریٹنگ سسٹم نہیں، اسی طرح تقریباً 125 KB میں بنی ہوئی۔ یہ ہر رات Espressif کے ایمولیٹر میں چلتی ہے، اور ابھی کسی اصلی ESP32-C3 پر نہیں چلی ([مثال](../../examples/esp32/README.md))۔
- ‏**ESP32:** وہی تھرموسٹیٹ ایک اصلی بورڈ پر، یعنی ESP32-2432S028R یا ”سستا پیلا ڈسپلے“، 29 دسمبر 2026 سے۔ اس کی 320 ضرب 240 کی پوری ٹچ اسکرین ایک سیکنڈ میں 61 بار نئے سرے سے بنائی جا سکتی ہے، 16 بٹ رنگوں میں ([کس پر چلا، اور کیا ناپا گیا](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own))۔
- ‏**Raspberry Pi Pico:** اسی طرح، 64 KB سے کم میں، جس میں Ruin کا حصہ 29 KB ہے، چار بٹنوں والی ایک لگ جانے والی اسکرین پر۔ اس کی چِپ کا ایک ایمولیٹر ہر تبدیلی پر اسے چلاتا ہے، اور یہ ابھی کسی اصلی Pico پر نہیں چلا ([مثال](../../examples/pico/README.md))۔
- ‏**Flipper Zero:** 128 ضرب 64 پکسلز پر پانسوں کا ایک کھیل، جو یا جلتے ہیں یا بجھے رہتے ہیں، اسی طرح 72 KB میں بنا ہوا۔ ایک ایمولیٹر اسے ہر رات کھیلتا ہے، اور یہ ابھی کسی اصلی پر نہیں چلا ([مثال](../../examples/flipper/README.md))۔
- ‏**TI-89:** 1998 کے ایک گرافنگ کیلکولیٹر پر دوری جدول، جو اس کے 68000 اور 256 KB میموری کے لیے اسی طرح بنایا گیا ہے۔ ایک ایمولیٹر اسے ہر رات چلاتا ہے، اور یہ ابھی کسی اصلی کیلکولیٹر پر نہیں چلا ([مثال](../../examples/calculator/README.md))۔
- ‏**NumWorks:** فائنل امتحان میں آپ کو کتنے نمبر چاہئیں، رنگین اسکرین والے گرافنگ کیلکولیٹر پر، اسی طرح 66 KB میں بنا ہوا۔ NumWorks کا اپنا سیمولیٹر اسے ہر رات چلاتا ہے، اور یہ ابھی کسی اصلی کیلکولیٹر پر نہیں چلا ([مثال](../../examples/numworks/README.md))۔
- **الیکٹرانک کاغذ:** 7.5 انچ کے پینل پر گھر کا ڈیش بورڈ، اسی طرح ایک بیٹری والے ESP32-C3 کے لیے بنا ہوا جو ہر ریفریش کے بعد سو جاتا ہے۔ Ruin پینل کی گنی چنی سیاہیوں سے بناتا ہے اور صرف وہی ریفریش کرتا ہے جو بدلا ہو۔ یہ سیمولیٹر میں چلتا ہے، اور ابھی کسی اصلی پینل پر نہیں چلا ([مثال](../../examples/epaper/README.md)، [کیسے](../../docs/guide.md#electronic-paper))۔
- **ای ریڈر:** reMarkable اور Kobo کے نئے ماڈلز کے لیے پڑھنے کی ایپ، جس کے صفحے ایک ہی ریفریش میں بغیر جھپک کے پلٹتے ہیں، اور جس کے بٹن پہلے سیاہ و سفید میں جواب دیتے ہیں۔ یہ ایک ایمولیٹڈ reMarkable 2 پر اس کے بنانے والے کے اپنے سسٹم کے ساتھ چلتی ہے، اور ابھی کسی اصلی پر نہیں چلی۔ Kobo کے لیے یہ صرف کمپائل ہوئی ہے، کیونکہ اس کا کوئی ایمولیٹر نہیں ([مثال](../../examples/ereader/README.md))۔
- **الیکٹرانک کاغذ جو حرکت کرے:** M5Stack PaperS3 کے لیے سودا سلف کی فہرست، جو انگلی کے نیچے اسکرول ہوتی اور آگے پھسلتی جاتی ہے۔ پروگرام خالی پینل کو خود چلاتا ہے، اور سیاہی کا ہر نقطہ جہاں بھی ہو وہیں سے پلٹ جاتا ہے، کسی ریفریش کا انتظار کیے بغیر۔ یہ ایک نقلی پینل پر چلتا ہے، اور ابھی کسی اصلی پر نہیں چلا ([مثال](../../examples/papers3/README.md))۔
- ‏**Pebble Time 2:** اسی طرح، 57 KB میں گھڑی کی ایک ایپ، ٹچ کے ساتھ۔ یہ Pebble کے ایمولیٹر میں چلتی ہے، اور ابھی کسی گھڑی پر نہیں چلی ([مثال](../../examples/pebble/README.md))۔
- ‏**Apple Watch:** ایک SwiftUI ایپ میں صفحہ، جسے CPU بناتا ہے کیونکہ Apple Watch ایپس کو Metal نہیں دیتی، اور جو کراؤن سے اسکرول ہوتا ہے۔ یہ Apple کے سیمولیٹر میں چلا ہے، مگر ابھی کسی گھڑی پر نہیں ([مثال](../../examples/apple-watch/README.md))۔
- ‏**Android TV اور Google TV:** ایک ایپ جو دکھاتی ہے کہ دیکھنے کو کیا ہے اور اسے چلاتی ہے، ریموٹ سے۔ یہ ہر رات Google کے ٹی وی ایمولیٹر میں چلتی ہے، اور ابھی کسی اصلی ٹی وی پر نہیں چلی ([مثال](../../examples/tv/README.md)، [طریقہ](../../docs/guide.md#a-tv))۔
- ‏**Apple TV:** وہی ایپ، ریموٹ کے بٹنوں سے، اور اس کی ٹچ سطح پر سوائپ، فلک اور دائروں سے۔ اس کے بٹن ہر رات Apple کے سیمولیٹر میں دبائے جاتے ہیں، جہاں اسے CPU بناتا ہے۔ Apple TV کے GPU سے بنانا اور اصلی ریموٹ پر سوائپ کرنا ابھی آزمانا باقی ہے ([مثال](../../examples/tv/README.md#on-an-apple-tv))۔
- **پلیٹ فارم:** CI میں Ruin کو Windows (x86-64 اور ARM)، macOS (Apple silicon اور Intel)، Linux (x86-64، 64 بٹ اور 32 بٹ ARM، glibc اور musl) اور ویب پر ٹیسٹ کیا جاتا ہے۔ ہر رات iPhone اور Apple TV کے سیمولیٹرز میں اور Android کے گھڑی، گاڑی اور ٹی وی والے ایمولیٹرز میں بھی ایپس چلائی جاتی ہیں۔ RISC-V Linux اور FreeBSD کے لیے صرف یہ دیکھا جاتا ہے کہ Ruin کمپائل ہو۔ Ruin پوری ایپ بنا سکتا ہے [Android](../../examples/android/README.md) اور [iPhone](../../examples/ios/README.md) پر، فون کی اپنی شکل میں، [Wear OS گھڑی](../../examples/wear/README.md) پر اور [گاڑی کی اپنی اسکرین](../../examples/car/README.md) پر۔ iPhone کی ایپ iPad پر بھی کھلتی ہے اور [Apple Vision Pro](../../docs/guide.md#an-ios-app) پر ایک ونڈو میں بھی۔ وہاں یہ Apple کے سیمولیٹر میں چلی ہے، مگر ابھی کسی اصلی Vision Pro پر نہیں۔
- ‏**HarmonyOS:** سسٹم کی اپنی قسم کی ایپ، جس میں Android بالکل نہیں: صفحہ چھونے پر چلتا ہے اور فون کا کی بورڈ، اس کا فونٹ، ایموجی اور ڈارک موڈ استعمال کرتا ہے۔ یہ OpenHarmony کے ایمولیٹر میں چلتی ہے، جو HarmonyOS کے نیچے کا اوپن سورس سسٹم ہے، اور ابھی کسی Huawei فون پر نہیں چلی ([مثال](../../examples/harmony/README.md))۔
- **ویب:** وہی رینڈرر WebAssembly کی صورت میں، WebGPU یا WebGL 2 پر، اور دونوں نہ ہوں تو CPU پر ([پلے گراؤنڈ](https://azazel-labs.github.io/Ruin/playground/))۔
- ‏**Cloud Phone:** بازار کے ایک ٹھیلے کا گلّہ، سستے بٹنوں والے فونوں پر، جن کی ایپس ایک سرور کے براؤزر میں چلتی ہیں اور وہ سرور فون کو بھیجتا ہے کہ کیا بنانا ہے۔ صفحہ اور بٹن WebAssembly کی شکل میں Ruin کے پاس ہیں، اور براؤزر کا اپنا متن اور خانے انہیں دکھاتے ہیں، 240 ضرب 320 اور 128 ضرب 160 پر۔ یہ اس فون کی طرح سیٹ کیے ہوئے Chrome میں چلتا ہے، اور ابھی Cloud Phone پر نہیں چلا ([مثال](../../examples/cloud-phone/README.md))۔

‏[<span dir="ltr">`docs/engines.md`</span>](../../docs/engines.md) قدم بہ قدم بتاتا ہے کہ Ruin کو اپنے انجن میں کیسے لگائیں، اور [<span dir="ltr">`docs/input.md`</span>](../../docs/input.md) یہ کہ اس کا اِن پٹ کیسے جوڑیں۔

پانچ انجنوں میں۔ صفحہ Ruin بناتا ہے، باقی سب گیم کرتی ہے:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>، Third Person ٹیمپلیٹ کے اوپر</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>، Boat Attack کے اوپر</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>، Third Person Shooter ڈیمو کے اوپر</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>، Alien Cake Addict کے اوپر</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>، جہاں صفحہ دنیا میں کھڑا ہے، سیاروں کے اس ماڈل کے پیچھے جس کے ساتھ وہ چلتا ہے</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
ایک بار پھر <b>Lumina</b>، ایک چھوٹے گیم کے HUD اور پاز مینو کے ساتھ</td></tr>
</table>

پہلے چار ڈیمو ان کے بنانے والوں کے اپنے ہیں: ہر مثال کے README میں لکھا ہے کہ کس کا ہے، کس لائسنس کے تحت، اور اس کے اوپر صفحہ کیسے لگایا جائے۔

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## اصلی چیزوں جیسے کنٹرول، آپ کی گیم کے میش سے بنے ہوئے

صفحے کے کنٹرول کا صفحے پر ہونا ضروری نہیں۔ [Cold Berth](../../examples/unreal/README.md#cold-berth) میں، جو Unreal کا ایک نمونہ ہے، دکان ایک ہولوگرام ہے، اور اس کے دو کنٹرول کاؤنٹر پر رکھی چیزیں ہیں: ایک لیور جو اسے مدھم کرتا ہے اور ایک بڑا بٹن جو خریدتا ہے۔

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

لیور اور بٹن Unreal کے اپنے میش ہیں، جن پر اسی کی روشنیاں اور سائے پڑتے ہیں۔ دکان کے HTML میں یہی ایک سادہ سلائیڈر اور ایک سادہ بٹن بھی ہیں:

<div dir="ltr">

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

</div>

- **کنٹرول Ruin کے پاس ہے۔** <span dir="ltr">`appearance: host(...)`</span> اسے کہتا ہے کہ وہاں کچھ نہ بنائے۔ سلائیڈر کی قدر پھر بھی وہی رکھتا ہے، ماؤس لانے، دبانے، فوکس، ماؤس اور گیم پیڈ کو وہی سنبھالتا ہے، اور بٹن دبنے پر گیم کو بلاتا ہے۔
- **چیز Unreal کے پاس ہے۔** سلائیڈر کی قدر بدلے تو لیور جھولتا ہے، اور ماؤس سے خود میش کو پکڑا جا سکتا ہے۔
- **احساس CSS کے پاس ہے۔** بٹن کتنی تیزی سے دھنستا ہے، اور فوکس میں ہو، دبایا جائے یا بہت مہنگا ہو تو کیسے چمکتا ہے، یہ سب ٹرانزیشن والی کسٹم پراپرٹیز ہیں، جنہیں Unreal بدلتے بدلتے پڑھتا ہے۔

پائلٹ کی ریڑھ کی ہڈی کے ساتھ ساتھ لگی روشنیاں بھی اسی طرح کام کرتی ہیں: وہ لباس پر لگے میش ہیں، جنہیں صحت دکھانے والا ایک صفحہ روشن کرتا ہے۔ [اپنا بنانے کے لیے](../../examples/unreal/README.md#controls-the-game-draws) ایک کمپوننٹ اور C++ کی چند سطریں چاہییں، اور [کوئی بھی انجن](../../docs/engines.md#controls-the-engine-draws) Ruin کے API سے یہی کر سکتا ہے۔

<a id="on-devices-large-and-small"></a>

## آلات پر، بڑے بھی چھوٹے بھی

چھوٹے والے، فون، گھڑیاں، ایک گاڑی، ایک ٹی وی، ایک ای ریڈر، ایک ہیڈسیٹ اور چشمے، ہر ایک اپنے ایمولیٹر یا سیمولیٹر میں ریکارڈ کیا ہوا، اور Meta کے چشمے اور Cloud Phone اپنے سائز پر Chrome میں:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux والا ریٹرو ہینڈ ہیلڈ</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>الیکٹرانک کاغذ</b></td>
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
<b>Linux فون</b></td>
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
<b>Android TV اور Google TV</b>، اور یہی ایپ Apple TV پر بھی چلتی ہے</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>، جہاں iPhone والا نمونہ جوں کا توں کھلتا ہے</td>
</tr>
</table>

اور ٹرمینل میں، پہلے حروف میں، پھر ان پکسلز میں جو کچھ ٹرمینل دکھا سکتے ہیں۔ پروگرام کسی اور مشین پر بھی ہو سکتا ہے، SSH کے پار:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

اور بغیر کسی ڈیسک ٹاپ کے Linux پر، جہاں پوری اسکرین، کی بورڈ اور ماؤس صفحے کے پاس ہیں:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

اپنی ایپ شروع کرنے کے لیے:

<div dir="ltr">

```sh
cargo add ruin --features window,im,widgets
```

</div>

<a id="shitposts"></a>

## بس شغل کے لیے

ان میں سے کسی کی کسی کو ضرورت نہیں تھی۔ پھر بھی ہر ایک HTML اور CSS کے صفحے سے ہی شروع ہوتا ہے، اور یہاں کچھ بھی نقلی نمونہ نہیں۔

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>ایک باس جسے آپ اسی کی سیٹنگز میں ہراتے ہیں</b>: آپ ماؤس پوائنٹر ہیں، اور دیو ایک ترجیحات کی ونڈو ہے جس کے بازو ہیں۔ اس پر چڑھیں، <span dir="ltr"><code>Armor</code></span> کا نشان ہٹائیں اور <span dir="ltr"><code>Target</code></span> کو <span dir="ltr"><code>Itself</code></span> پر سیٹ کریں۔ وہ خود کو جھٹک کر سب واپس کر دیتا ہے، مگر اپنے ہی تین گھونسے کھانے کے بعد آپ اس کا <span dir="ltr"><code>Size</code></span> نیچے کھینچ سکتے ہیں، یہاں تک کہ وہ تقریباً آپ جتنا رہ جائے۔ اس پر لگا ہر کنٹرول واقعی کام کرتا ہے، Unreal Engine 5 میں، اور کھیل ایک بوٹ رہا ہے۔ یہ ایک مزے کا ضمنی منصوبہ تھا، اور اس کا کوئی ڈاؤن لوڈ نہیں۔</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>ایک سیو مینو جس سے آپ کے پاؤں کی انگلی ٹکرا سکتی ہے</b>: ڈیک، کیسٹیں اور لیبل بنانے والی مشین ویب صفحے ہیں، اور Unreal ان پر ہر بٹن، حرف اور ریل کو ٹھوس، روشنی میں رکھی چیز بنا دیتا ہے۔ بٹن کتنا موٹا ہے اور کتنا دبتا ہے، یہ کسٹم پراپرٹیز <span dir="ltr"><code>--depth</code></span> اور <span dir="ltr"><code>--lift</code></span> ہیں، اور اسے دبانا سیدھا سادہ <span dir="ltr"><code>:active</code></span> ہے۔ اس کے کارڈ پر کوئی اور CSS لکھیں، تو لکھتے لکھتے بٹن بدلتے ہیں۔ جی ہاں، کیسٹ ریوائنڈ کرنی پڑتی ہے (<a href="../../examples/unreal/README.md#magpie">نمونہ</a>)۔</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40,000 جگنو، ایک مینو</b>: صفحے میں کسی بھی دوسرے صفحے کی طرح بٹن، سلائیڈر اور ہوور اسٹائل ہیں، اور یہ کبھی نہیں بنایا جاتا، تصویر کی شکل میں بھی نہیں۔ Unreal، Ruin سے پوچھتا ہے کہ اس کے حروف اور لکیریں کہاں ہیں، اور ہر جگنو ان میں سے کسی ایک پر اپنی جگہ اڑ جاتا ہے (<a href="../../examples/unreal/README.md#fireflies">نمونہ</a>، <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ لائیو</a>)۔</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89 پر Flexbox</b>، جو 1998 کا گرافنگ کیلکولیٹر ہے۔ ایک بٹن 1.2 سیکنڈ لیتا ہے۔ کیمسٹری کی کلاس اس سے زیادہ لیتی ہے۔</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>پندرہ بٹنوں کے پیچھے ایک صفحہ</b>: کچھ لوگوں کو Stream Deck نظر آتا ہے۔ ہمیں سلاخوں کے پیچھے ایک بہت چھوٹا مانیٹر نظر آیا۔</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>3D میں CSS، بغیر چشمے کے</b>: Nintendo 3DS کا سلائیڈر اوپر ہو تو جو آپ نے چنا وہ بندرگاہ کے آگے کھڑا ہوتا ہے۔</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>الیکٹرانک کاغذ پر ہموار اسکرولنگ</b>، حالانکہ کاغذ کو ساکن رہنا زیادہ پسند تھا۔ پروگرام سیاہی کا ہر نقطہ خود دھکیلتا ہے۔</td></tr>
</table>

آخری چار ابھی تک صرف ایمولیٹرز اور سیمولیٹرز میں چلے ہیں، اور ایک ورچوئل Stream Deck پر جسے Linux اصلی سمجھتا ہے۔ آپ کے پاس ان میں سے کوئی ہے؟ [بتائیں کیسا رہا](#tried-by-humans)۔ اور اگر آپ نے اس سے بھی بری کوئی چیز بگاڑی ہے، تو [ہمیں Discord پر دکھائیں](https://discord.gg/utUp8xXV9e)۔

<a id="ui-for-everybody"></a>

## سب کے لیے UI

جو مینو کوئی پڑھ نہ سکے، اس تک پہنچ نہ سکے یا سن نہ سکے، وہ ایک بند دروازہ ہے۔ یہ ہے جو آج اسے کھولتا ہے، ہر ایک کے پیچھے ٹیسٹ ہیں، اور جو ابھی نہیں کھولتا۔

- 🔊 **اسکرین ریڈر۔** ہر صفحہ بتاتا ہے کہ اس پر کیا ہے: نام، کردار، قدریں، جدول، اور ابھی ابھی کیا بدلا۔ ٹیسٹ یہ سب Chrome کے اپنے ایکسیسبیلٹی ٹری میں ڈھونڈتے ہیں، اور دیکھتے ہیں کہ Unity، Unreal اور Bevy کو کیا بتایا جاتا ہے۔ Orca، جو ایک اصلی اسکرین ریڈر ہے، Linux پر Ruin کی ونڈو میں اور Chrome میں صفحے بلند آواز سے پڑھ چکا ہے۔
- ⌨️ **ماؤس کی ضرورت نہیں۔** Tab، تیر والے بٹن یا گیم پیڈ ایک کنٹرول سے دوسرے پر جاتے ہیں، اور ایک اسکرین بانٹنے والے کھلاڑیوں میں ہر ایک کا اپنا فوکس ہوتا ہے۔
- 🌍 **آپ کے کھلاڑیوں کی زبانیں۔** صفحے میں <span dir="ltr">`{{t('menu.start')}}`</span> آپ کے کوڈ سے الفاظ مانگتا ہے، اور صفحہ چلتے چلتے زبان بدل لیتا ہے۔ وہی صفحہ دائیں سے بائیں چلتا ہے، سطریں کھڑی ہو سکتی ہیں، اور متن چھوٹا ہو سکتا ہے تاکہ لمبا ترجمہ سما جائے۔ [طریقہ](../../docs/localization.md)
- 🎚️ **کھلاڑی کی اپنی سیٹنگز۔** جس نے اپنے سسٹم سے کم حرکت یا زیادہ کنٹراسٹ مانگا ہو، اس کی بات براؤزر کی طرح سنی جاتی ہے: <span dir="ltr">`@media (prefers-reduced-motion: reduce)`</span> Ruin کی ونڈو میں بھی چلتا ہے اور ویب پر بھی۔ ونڈو یہ بھی جانتی ہے کہ وہ متن کس سائز میں چاہتے ہیں۔
- 🔎 **جاری کرنے سے پہلے ایک جانچ۔** <span dir="ltr">`ruin check --access`</span> بغیر نام کے کنٹرول، بہت مدھم متن اور بہت چھوٹے بٹن ڈھونڈ نکالتا ہے۔

**ابھی نہیں ہے:** macroquad، Lumina، آڈیو پلگ اِنز اور کنسولز پر اسکرین ریڈر، ترجموں میں جمع کے صیغے اور تاریخیں، اور Windows کے کنٹراسٹ تھیم۔

**ابھی آزمایا نہیں:** Orca واحد اسکرین ریڈر ہے جسے ہم نے سنا ہے۔ Godot والے کو بھی بتایا جاتا ہے کہ صفحے پر کیا ہے، مگر وہاں کوئی ٹیسٹ صفحہ نہیں پڑھتا۔ اگر آپ NVDA، Narrator، VoiceOver، TalkBack، کوئی سوئچ یا بریل ڈسپلے استعمال کرتے ہیں، تو [بتائیں کیسا رہا](#tried-by-humans)۔ یہ اندازہ لگانے سے کہ اچھا ہے، ہم یہ سننا بہتر سمجھتے ہیں کہ برا ہے۔

<a id="tried-by-humans"></a>

## انسانوں کا آزمایا ہوا

ٹیسٹ یہ تو بتا سکتے ہیں کہ Ruin کہیں چلتا ہے، مگر یہ نہیں کہ وہاں کسی کام کا بھی ہے یا نہیں۔ اس لیے لوگ اسے نمبر دیتے ہیں۔ ان میں سے کسی جگہ استعمال کیا ہے؟ اس کے نیچے نیلے الفاظ پر کلک کریں اور بتائیں کیسا رہا۔ کسی جگہ کے ستاروں پر کلک کرنے سے اس کے تبصرے کھلتے ہیں:

<table>
<tr>
<td rowspan="2"><b>🖥️ کمپیوٹر</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>بغیر ڈیسک ٹاپ کے Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 فون اور ٹیبلٹ</b></td>
<td nowrap>Android ایپ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone یا iPad ایپ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux فون<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS ایپ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 ویب</b></td>
<td nowrap>کمپیوٹر پر براؤزر<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>فون یا ٹیبلٹ پر براؤزر<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 گیم انجن</b></td>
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
<td nowrap>آپ کا اپنا انجن<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 دوسری زبانیں</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua یا LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>بغیر انجن کے C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 دوسرے پروگراموں کے اندر</b></td>
<td nowrap>آڈیو پلگ اِن<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>ٹرمینل<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>OBS میں اوورلے<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 ٹی وی</b></td>
<td nowrap>Android TV یا Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 ای ریڈر</b></td>
<td nowrap>reMarkable یا Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ گھڑیاں اور گاڑیاں</b></td>
<td nowrap>Wear OS گھڑی<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive گاڑی<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 ہیڈسیٹ</b></td>
<td nowrap>VR ہیڈسیٹ کا براؤزر<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 اسمارٹ چشمے</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 ہینڈ ہیلڈ کنسول</b></td>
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
<td nowrap>Linux والا ریٹرو ہینڈ ہیلڈ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ ننھی چیزیں</b></td>
<td nowrap>ایمبیڈڈ Linux آلہ<br>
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
<td nowrap>الیکٹرانک کاغذ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

‏*Not on a real one yet* (ابھی کسی اصلی پر نہیں) کا مطلب ہے کہ Ruin وہاں چلا بھی ہے تو صرف ایمولیٹر، سیمولیٹر یا ورچوئل مشین میں۔ جو شخص سب سے پہلے وہاں نمبر دے گا، وہ اسے بدل دے گا۔

ہر اکاؤنٹ ہر جگہ کے لیے ایک بار گنا جاتا ہے، اپنے تازہ ترین نمبر کے ساتھ، چھ مہینے تک۔ پڑھیں [لوگوں نے کیا کہا](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating)، اچھا بھی اور برا بھی، یا [یہی ٹیبل لفظوں میں](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md)۔

<a id="fast-and-measured"></a>

## تیز، اور ناپا ہوا

ایک فریم پورا بنانے میں کتنا وقت لگتا ہے؟ **CPU موڈ** میں CI ہر ریلیز کے لیے سارے منظر ایک ہی Linux مشین پر چلاتا ہے۔ Ruin سیدھا CPU پر بناتا ہے۔ Dear ImGui، egui اور RmlUi اسی CPU پر سافٹ ویئر گرافکس ڈرائیور استعمال کرتے ہیں۔ مشین کا CPU ایک ریلیز سے دوسری تک بدل سکتا ہے۔

ہر خانہ مائیکرو سیکنڈ میں تازہ ترین وسطانیہ دکھاتا ہے، اور یہ کہ اس قطار کے تیز ترین وقت کے مقابلے میں کتنا وقت لگا۔ **1× سب سے تیز ہے۔ 2× میں دگنا وقت لگتا ہے۔** فرق بڑھنے کے ساتھ ضرب کے اعداد سبز سے پیلے ہوتے جاتے ہیں۔ نیچے کی لکیر ریلیز در ریلیز اس لائبریری کا حال دکھاتی ہے۔ نیچے جانا یعنی زیادہ تیز۔ ڈیش کا مطلب ہے کہ کوئی نتیجہ نہیں۔ قطار **Nothing changed** (کچھ نہیں بدلا) میں ضرب کے اعداد نہیں ہیں: Ruin تبدیلیاں ڈھونڈتا ہے، کوئی نہیں ملتی، اور کچھ نہیں بناتا۔

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

کوئی ریلیز دیکھنے کے لیے [کارکردگی کی تاریخ](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) میں **Version** چنیں، یا ایک ہی سیٹ اپ پر ریلیزوں کا موازنہ کرنے کے لیے **Hardware**۔ یہ بھی دیکھیں کہ [ہر منظر کیسے ناپا جاتا ہے](../../bench/README.md#completed-rendering-and-the-software-fallback) اور [فریم تیار کرنے کا CPU وقت](../../bench/README.md#frame-preparation)۔

‏**GPU موڈ جلد آ رہا ہے۔** ہم نے [کارکردگی ناپنے والا Linux پی سی](../../bench/README.md#gpu-mode) ابھی نہیں بنایا۔ فریم کو اپ ڈیٹ کرنے اور اسکرین سے باہر بنانے کا وقت ہم الگ ناپیں گے، اور یہ الگ کہ آپ کو [اسکرین پر](../../bench/README.md#comparing-pages-on-screen) تبدیلی دیکھنے کے لیے کتنا انتظار کرنا پڑتا ہے۔

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## ویب کے معیارات

براؤزر بنانے والوں کا ویب کے معیارات کے لیے ٹیسٹوں کا ایک ہی مشترکہ مجموعہ ہے، [web-platform-tests](https://github.com/web-platform-tests/wpt)۔ Ruin اس کے وہ CSS ٹیسٹ چلاتا ہے جنہیں JavaScript نہیں چاہیے: ہر ایک ایسا صفحہ ہے جسے سادہ تر CSS میں لکھے دوسرے صفحے سے پکسل بہ پکسل ملنا چاہیے۔ 1 جنوری 2027 کو Ruin نے **21,317 میں سے 16,166** پاس کیے، یعنی 76%۔ ان میں flexbox کے 933 میں سے 827، پس منظر کے 487 میں سے 395 اور گرڈ کے 1,678 میں سے 1,378 ہیں۔ یہ ٹیسٹ پورے CSS کے ہیں، اس لیے ان میں وہ بھی ہے جو Ruin میں نہیں، جیسے صفحوں کی تقسیم۔

‏[CSS کے ہر حصے کے نتائج](https://azazel-labs.github.io/Ruin/conform/#standards) ہر بار <span dir="ltr">`main`</span> بدلنے پر نئے سرے سے چلا کر آتے ہیں، اور پہلے پاس ہونے والا کوئی ٹیسٹ پاس نہ ہو تو رات کی جانچ ناکام ہو جاتی ہے۔

[مطابقت کی رپورٹ](https://azazel-labs.github.io/Ruin/conform/#compatibility) میں W3C کی بیان کردہ ہر CSS پراپرٹی، سلیکٹر، at-rule اور فنکشن کی فہرست ہے، یہ کہ Ruin اس کا ساتھ دیتا ہے یا نہیں، اور یہ کہ ہر بڑے براؤزر میں وہ ہے یا نہیں۔

<a id="learn-more"></a>

## مزید جانیں

- [شروعات](../../docs/start.md): ایک خالی فولڈر سے چلتے ہوئے UI والی ونڈو تک، اور یہ کہ اسے لکھنے کا کون سا طریقہ چنیں۔
- ‏[API کی دستاویزات](https://docs.rs/ruin): Rust کی ہر ٹائپ اور میتھڈ، مثالوں کے ساتھ۔
- [تمام دستاویزات](../../docs/README.md)، موضوع کے لحاظ سے۔
- ‏[Ruin کا استعمال](../../docs/guide.md): Rust API، immediate mode، وِجٹس، ڈیٹا بائنڈنگ، ایفیکٹ، C سے شامل کرنا، اور ڈویلپمنٹ کے ٹولز۔
- [ڈیزائن](../../docs/design.md): منصوبہ، CSS کا کون سا حصہ، اور آج براؤزر سے کیا فرق ہے۔
- [انجن](../../docs/engines.md)، [3D دنیا میں صفحے](../../docs/world.md)، [اِن پٹ](../../docs/input.md)، [تھریڈ اور جاب](../../docs/jobs.md)، [انسپکٹر](../../docs/inspector.md) اور [مقامی زبانوں میں ڈھالنا](../../docs/localization.md)۔
- [تبدیلیوں کی فہرست](../../CHANGELOG.md)۔
- [حصہ ڈالنا](../../CONTRIBUTING.md)، اور نجی طور پر [سیکیورٹی کا مسئلہ بتانا](../../SECURITY.md)۔
- سوال، خیال، یا کوئی چیز جو آپ نے اس سے بنائی ہو: [Discord پر آ کر ہیلو کہیں](https://discord.gg/utUp8xXV9e)۔

<a id="license"></a>

## لائسنس

‏[MIT-0](../../LICENSE): جس کام کے لیے چاہیں استعمال کریں، حوالہ دینا ضروری نہیں۔ پھر بھی اگر آپ اپنی گیم کے کریڈٹس میں Ruin کا ذکر کرنا چاہیں تو [پریس کِٹ](https://azazel-labs.github.io/Ruin/press/) میں لوگو اور چسپاں کرنے کے لیے سطریں ہیں۔

ساتھ آنے والا Inter فونٹ SIL Open Font License کے تحت ہے ([<span dir="ltr">`crates/ruin/fonts/Inter-OFL.txt`</span>](../../crates/ruin/fonts/Inter-OFL.txt))، اور STIX Two Math بھی، جس میں فارمولے لکھے جاتے ہیں ([<span dir="ltr">`crates/ruin/fonts/STIXTwoMath-OFL.txt`</span>](../../crates/ruin/fonts/STIXTwoMath-OFL.txt))۔ لے آؤٹ کے ٹیسٹ والے صفحے Taffy کے ہیں، اس کے MIT لائسنس کے تحت ([<span dir="ltr">`conform/taffy/LICENSE`</span>](../../conform/taffy/LICENSE))، اور ان کا Ahem فونٹ پبلک ڈومین میں ہے ([<span dir="ltr">`conform/fonts/COPYING`</span>](../../conform/fonts/COPYING))۔ باقی سب کی فہرست [Notices.md](../../Notices.md) میں ہے۔

</div>
