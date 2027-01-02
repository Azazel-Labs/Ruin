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
  <b>हिन्दी</b> ·
  <a href="README.bn.md">বাংলা</a> ·
  <a href="README.ta.md">தமிழ்</a> ·
  <a href="README.ur.md">اردو</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> यह पेज 2027-01-02 के [अंग्रेज़ी README](../../README.md) का मशीनी अनुवाद है। फ़र्क हो तो अंग्रेज़ी वाला सही माना जाए। कोई ग़लती दिखी? [हमें बताएँ](https://github.com/Azazel-Labs/Ruin/issues) या इस पेज को ख़ुद सुधार दें।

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

<h3 align="center">गेम, ऐप और गैजेट के लिए UI: GPU, CPU, tinyU. सिर्फ़ वही दोबारा बनाता है जो बदला है। वेब की तरह लिखें, imgui की तरह लिखें, या (लगभग) Slate की तरह। इसे गेम थ्रेड या मुख्य थ्रेड पर चलाना ज़रूरी नहीं, इसे GPU बनाता है, और अगर आपके पास सिर्फ़ CPU है तो CPU. ग़ज़ब का तेज़।</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>अपने ब्राउज़र में आज़माएँ</b></a> ·
  <a href="#how-it-works-by-a-button">यह कैसे काम करता है, एक फ़िल्म में</a> ·
  <a href="#see-it-in-action">इसे चलते हुए देखें</a> ·
  <a href="#write-it-your-way">अपने ढंग से लिखें</a> ·
  <a href="#put-it-in-your-engine">अपने इंजन में लगाएँ</a> ·
  <a href="#ui-for-everybody">सबके लिए UI</a> ·
  <a href="#tried-by-humans">इंसानों ने आज़माया</a> ·
  <a href="#fast-and-measured">रफ़्तार</a> ·
  <a href="#web-standards">वेब मानक</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">प्रेस किट</a>
</p>

**Ruin** गेम और ऐप के लिए एक UI सिस्टम है। इसे HTML और CSS में लिखें, immediate mode वाले Rust में लिखें, टिके रहने वाले विजेट के रूप में लिखें, या एक ही पेज पर तीनों में। Ruin पेज को CSS के नियमों से सजाता है, GPU पर बनाता है, और उसके बाद सिर्फ़ उतना ही काम करता है जितना किसी बदलाव के लिए चाहिए: माउस ले जाने पर एक बटन दोबारा बनता है, काउंटर बदलने पर टेक्स्ट की एक लाइन, और जिस फ़्रेम में कुछ नहीं बदलता उसमें माइक्रोसेकंड का एक छोटा सा हिस्सा ही लगता है।

यह साफ़-साफ़ यह भी बताता है कि क्या नहीं कर सकता। जिस प्रॉपर्टी को यह छोड़ देता है और जिस मान को पढ़ नहीं पाता, वह लाइन, कॉलम और सुधार के तरीक़े के साथ एक सूचना बन जाता है। इसलिए आपको (या [आपके कोडिंग एजेंट](../../llms.txt) को) बिना अंदाज़ा लगाए पता रहता है कि क्या चलता है।

<a id="who-and-why"></a>

## कौन, और क्यों???

नमस्ते, मैं [Nick](https://www.nickdarnell.com/) हूँ, मैं इंसान हूँ, और मैं आपके UI को *Ruin* (बर्बाद) करना चाहता हूँ। गेम की दुनिया में मुझे क़रीब 20 साल हो गए, (अपने हाथों से) सॉफ़्टवेयर लिखते हुए, और उसमें से ज़्यादातर वक़्त UI लिखने में गया, इतना सारा UI कि पूछिए मत। कम से कम एक दशक मैं Epic Games में रहा, और वहाँ का अच्छा-ख़ासा वक़्त Slate को विकसित करने और UMG को बनाने में लगाया। अगर आपने गेम जितने पेचीदा प्रोजेक्ट किए हैं, तो आप जानते हैं कि आख़िर में कम से कम 2 या उससे ज़्यादा UI सिस्टम तो हो ही जाते हैं। Unreal में Slate + SlateIM + UMG, Canvas UI, Motion Graphics, और WebView हैं। यानी ढेर सारे अलग-अलग UI सिस्टम। ज़्यादातर गेम में गेम के UI के लिए कुछ और होता है, और डीबग या एडिटर के UI के लिए dear imgui. ऐप की कहानी भी मिलती-जुलती है, पर थोड़ी अलग: हर जगह चले और अपने सिस्टम का ही लगे।

इस प्रोजेक्ट के लिए मैंने कई प्रोटोटाइप बनाए, और [Glyphux](https://github.com/Azazel-Labs/Glyphux) जैसे कुछ छोटे टुकड़े रख भी लिए, लेकिन आख़िर में मैंने तय किया कि स्टाइल की बुनियाद HTML/CSS ही होगी। इसे बढ़ाया जा सकता है, और सच कहूँ तो वेब की सारी जानकारी को आँखों तक पहुँचाने का तरीक़ा निकालने में जितनी इंसानी मेहनत और बहस इसमें लगी है, उतनी शायद ही किसी और चीज़ में लगी हो। बाक़ी जो भी होगा, वह इसी का एक बदतर और ज़्यादा ज़िद्दी रूप होगा।

लेकिन अगर मैं इसे *सिर्फ़* webview या libRocket जैसी चीज़ बनाता, तो हमें बस एक और UI इंजन मिलता, जिसके बगल में आपको दूसरे कामों के लिए फिर एक और UI सिस्टम रखना पड़ता।

तो अब हम यहाँ हैं: मैं वह आख़िरी UI सिस्टम बनाने की कोशिश करूँगा जिसकी आपके गेम या ऐप को ज़रूरत पड़े। डीबग के लिए UI चाहिए? मैं हूँ ना। 3D मिनीमैप? मैं हूँ ना। शानदार स्टाइल वाला UI? मैं हूँ ना। कहीं भी ले जा सकें? मैं हूँ ना। तेज़ हो? मैं हूँ ना। दुनिया की हर भाषा में? मैं हूँ ना। ताक़तवर, पहले से मौजूद डीबग टूल, विजेट रिफ़्लेक्टर, स्टाइल डीबगर, और फ़्रेम की पड़ताल के लिए टाइमलाइन रिकॉर्डर? मैं हूँ ना। एम्बेडेड डिवाइस का UI? ई-बुक रीडर? VR? कार का UI? मैं हूँ ना।

आइए, मेरे साथ चलिए, UI को हमेशा के लिए *Ruin* करते हैं।

रुकिए, एक बात और। इसे UI में ठीक मत कीजिए, *Ruin* it.

**नया क्या है**, तस्वीरों में। सबसे नए तीन, और [सभी रिलीज़ नोट्स](https://azazel-labs.github.io/Ruin/notes/)।

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Ruin क्यों

आपके HUD, डीबग पैनल, एडिटर और ऐप के लिए एक ही UI सिस्टम, हर उस जगह जहाँ आप रिलीज़ करते हैं:

| | यह कहाँ चलता है |
|---|---|
| 🖥️ **कंप्यूटर** | Windows, macOS और Linux, यहाँ तक कि कियोस्क और इंस्टॉलर के लिए [बिना किसी डेस्कटॉप वाला Linux](../../examples/installer/README.md) भी |
| 📱 **फ़ोन और टैबलेट** | [Android](../../docs/guide.md#an-android-app) और [iOS](../../docs/guide.md#an-ios-app), सिस्टम के अपने कीबोर्ड, क्लिपबोर्ड, फ़ॉन्ट और टेक्स्ट के आकार के साथ, [HarmonyOS](../../examples/harmony/README.md), जहाँ अभी बस क्लिपबोर्ड बाक़ी है, और Phosh या Plasma Mobile वाले [फ़ोन जो ख़ुद Linux पर चलते हैं](../../examples/linux-phone/README.md) |
| 🌐 **वेब** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), WebGPU या WebGL 2 पर, और दोनों न हों तो CPU पर, और [बटन वाले फ़ोन](../../examples/cloud-phone/README.md), जिन्हें ऐप Cloud Phone के सर्वर से मिलते हैं |
| 🎮 **गेम इंजन** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md), या [आपका अपना इंजन](../../docs/engines.md), Rust से या C से |
| 📺 **टीवी** | [Android TV, Google TV](../../examples/tv/README.md) और [Apple TV](../../examples/tv/README.md#on-an-apple-tv), सोफ़े से, रिमोट से |
| 📖 **ई-रीडर** | [reMarkable और Kobo](../../examples/ereader/README.md), टच से, उनकी स्याही के 16 स्लेटी रंगों में |
| ⌚ **घड़ियाँ और कारें** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) और [Android Automotive](../../examples/car/README.md), टच से, घड़ी के क्राउन से या कार के नॉब से |
| 🥽 **हेडसेट** | [ब्राउज़र में VR](../../docs/guide.md#in-a-headset), कंट्रोलर, हाथों या सिर घुमाने से, और [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), जहाँ iPad ऐप एक विंडो में खुलता है, आँखों और चुटकी से |
| 👓 **स्मार्ट चश्मे** | [Meta Ray-Ban Display और Even Realities G2](../../examples/glasses/README.md), रोशनी की पतली लकीरों में जिनके पीछे कुछ नहीं, स्वाइप और चुटकी या टैप से |
| 🎹 **ऑडियो प्लगइन** | [VST3 और CLAP](../../examples/audio-plugin/README.md), म्यूज़िक प्रोग्राम की अपनी विंडो में, प्लगइन के पैरामीटर से जुड़े नॉब के साथ |
| 📟 **टर्मिनल** | [टेक्स्ट के रूप में](../../examples/terminal/README.md), या जो टर्मिनल तस्वीरें दिखाता है उसमें असली पिक्सेल, SSH पर भी |
| 👾 **हैंडहेल्ड कंसोल** | [Nintendo DS](../../examples/nds/README.md), हर स्क्रीन पर एक पेज और स्टाइलस के साथ, [Nintendo 3DS](../../examples/3ds/README.md), ऊपर वाली स्क्रीन में असली गहराई के साथ, [PS Vita](../../examples/vita/README.md), टच से भी और बटनों से भी, [PSP](../../examples/psp/README.md), और [Anbernic के और Linux पर चलने वाले दूसरे](../../examples/handheld/README.md), उन्हीं के बटनों से, बिना डेस्कटॉप और बिना GPU के |
| 🎛️ **Stream Deck** | [सारे बटनों के पीछे एक ही पेज](../../examples/streamdeck/README.md): तस्वीर एक बटन से दूसरे तक चलती है, और USB से सिर्फ़ वही जाता है जो बदला |
| 🕹️ **नन्हे-मुन्ने** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) और इलेक्ट्रॉनिक पेपर, जो [बैटरी पर सोता है](../../examples/epaper/README.md) या [उँगली के नीचे चलता है](../../examples/papers3/README.md)। पेज पहले से कंपाइल होते हैं, और पूरा प्रोग्राम 46 से 240 KB का है |

फ़ोन ऐप, टीवी, ई-रीडर, घड़ियाँ, कारें, हेडसेट, स्मार्ट चश्मे, हैंडहेल्ड कंसोल, Stream Deck और नन्हे-मुन्ने अब तक सिर्फ़ एमुलेटर और सिम्युलेटर में चले हैं, बटन वाले फ़ोन सिर्फ़ उनकी तरह सेट किए गए ब्राउज़र में, और किसी ने अभी असली गेमपैड या Steam Deck पर इसे नहीं आज़माया। आपके पास है? [बताइए कैसा रहा](#tried-by-humans)।

- ✍️ **लिखने के तीन तरीक़े, जैसे चाहें मिलाएँ।** स्क्रीन और मेन्यू के लिए HTML और CSS, डीबग पैनल और टूल के लिए immediate mode, और ऐप के लिए टिके रहने वाले विजेट, जिनका `ui!` मैक्रो कंपाइल होते समय जाँचा जाता है।
- 🔗 **मार्कअप जो आपका कोड बुलाता है।** `{{money(gold)}}` एक मान दिखाता है, `{{if ready}}…{{/if}}` चुनता है कि क्या दिखे, और `on:activated="{{buy(item.id)}}"` आपका हैंडलर बुलाता है, Rust, C, C#, Lua, Python, Godot या किसी स्क्रिप्ट में ([कैसे](../../docs/binding.md))।
- 📐 **वेब के अपने मानकों से लेआउट।** फ़्लेक्सबॉक्स, ग्रिड, फ़्लोट, पोज़िशनिंग और इनलाइन टेक्स्ट, जिन्हें ब्राउज़र बनाने वालों के साझा टेस्ट से जाँचा जाता है। जिन 21,317 CSS टेस्ट को JavaScript नहीं चाहिए, उनमें से Ruin तीन-चौथाई से ज़्यादा पास करता है ([इनमें क्या-क्या है](#web-standards))।
- ⚡ **तेज़, और हर फ़्रेम में तेज़।** स्टाइल, लेआउट और पेंट सिर्फ़ वहीं दोबारा होते हैं जहाँ बदलाव पहुँचता है। ट्रांज़िशन, कीफ़्रेम और 3D फ़्लिप GPU की घड़ी पर चलते हैं, बिना दोबारा लेआउट किए। जिस फ़्रेम में कुछ नहीं बदलता उसमें एक माइक्रोसेकंड से भी कम लगता है।
- 🎮 **गेम के लिए बना।** Ruin की अपनी विंडो [गेमपैड पढ़ती हैं](../../docs/guide.md#gamepads-in-the-window), और पेज उसी पैड के [बटन](../../docs/input.md#pictures-of-the-buttons) दिखाते हैं जो खिलाड़ी के हाथ में है। स्प्लिट स्क्रीन पर हर खिलाड़ी को अपना टेक्स्ट कर्सर और अपना ऑन-स्क्रीन कीबोर्ड मिलता है, और `ruin check --deck` वह टेक्स्ट ढूँढ निकालता है जो Steam Deck पर बहुत छोटा है। आपके इंजन में यह आपका जॉब सिस्टम और आपका रेंडरर इस्तेमाल कर सकता है।
- 🛰️ **दुनिया के भीतर खड़ा UI.** [macroquad को छोड़कर ऊपर के हर इंजन](../../docs/world.md) में पेज आपके 3D सीन में टँग सकता है: सीधे सीन के फ़्रेम में बनता है, बीच में कोई टेक्सचर नहीं, इसलिए हर दूरी से साफ़ दिखता है, पढ़ने वाले के चारों ओर मुड़ता है, उसकी परतें तैरती हैं और गेम की चीज़ें उसके आगे आ सकती हैं। Unreal में लीवर या मीटर [उस दुनिया की असली चीज़](../../examples/unreal/README.md#controls-the-game-draws) हो सकते हैं। [Cold Berth](../../examples/unreal/README.md#cold-berth) एक ऐसा गेम है जिसमें और कोई HUD है ही नहीं।
- 🏠 **हर सिस्टम पर घर जैसा।** एक ही स्टाइल, `ruin:native`, जहाँ चले वहाँ के हिसाब से Windows 11, macOS, GNOME, KDE, iOS या Android जैसा दिखता है और यूज़र के डार्क मोड को मानता है। स्क्रीन रीडर कंप्यूटर पर Ruin की विंडो के पेज पढ़ते हैं, और वेब पर भी। या फिर सिस्टम को भूल जाइए और ऐसा बनाइए जो किसी और जैसा न दिखे।
- 🔌 **GPU ज़रूरी नहीं।** Ruin का CPU रेंडरर वही पेज बनाता है और GPU वाले की तरह सिर्फ़ बदला हुआ हिस्सा दोबारा बनाता है। GPU के कोड के बिना बनाने पर यह एम्बेडेड Linux डिवाइस के लिए सही बैठता है: कियोस्क, कंट्रोल पैनल, छोटे बोर्ड।
- 🌍 **असली टेक्स्ट।** अक्षरों की सही बनावट, उसी स्टाइलशीट से दाएँ से बाएँ वाले पेज, रंगीन इमोजी, गणित, हर ज़ूम पर साफ़ MSDF टेक्स्ट, और ऐसा टेक्स्ट जो किसी भी भाषा में अपने बॉक्स के हिसाब से छोटा या बड़ा हो जाता है।
- ✨ **मज़ेदार चीज़ें।** बैकड्रॉप ब्लर, फ़िल्टर, 3D ट्रांसफ़ॉर्म और 3D व्यू, तस्वीरों के बॉर्डर, SVG, Lottie, ग्रेडिएंट, Rust में लिखे और CSS से लगाए जाने वाले आपके अपने GPU इफ़ेक्ट, डॉकिंग, 100,000 पंक्तियों वाली वर्चुअल टेबल, ड्रैग और ड्रॉप।
- 🔍 **इंस्पेक्टर और फ़्रेम डीबगर साथ में।** Ruin की विंडो में, या ऊपर के किसी भी इंजन के गेम में, Ctrl+Shift+W दबाइए और कोई एलिमेंट चुनिए: उसकी स्टाइल, उसके एनिमेशन और मार्कअप या कोड की वह लाइन दिखेगी जिसने उसे बनाया। किसी अटकन के आसपास के फ़्रेम रिकॉर्ड कीजिए और एक-एक करके पीछे जाकर देखिए कि हर एक में कितना वक़्त लगा, या एक फ़्रेम पकड़कर उसे ड्रॉ-दर-ड्रॉ दोबारा चलाइए। एक छोटा परफ़ॉर्मेंस पैनल पिछले 120 फ़्रेम दिखाता है और उस एलिमेंट का नाम बताता है जिसकी वजह से आख़िरी बार दोबारा बनाना पड़ा, और `ruin capture` सहेजे हुए फ़्रेम या रिकॉर्डिंग को बाद में पढ़ता है ([कैसे](../../docs/inspector.md))।

<a id="how-it-works-by-a-button"></a>

## यह कैसे काम करता है, एक बटन की ज़ुबानी

<a href="https://azazel-labs.github.io/Ruin/film/#lang=hi"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ फ़िल्म चलाएँ**](https://azazel-labs.github.io/Ruin/film/#lang=hi): 29 मिनट, इस पर कि एक बटन मार्कअप से पिक्सेल तक कैसे पहुँचता है और एक क्लिक पेज तक वापस कैसे आता है। यह वीडियो नहीं है: आप देखते हैं और Ruin हर फ़्रेम उसी वक़्त बनाता है। फ़िल्म, उसका सूत्रधार, उसकी आवाज़ और उसका प्लेयर, सब [एक ही HTML फ़ाइल](../../examples/film/player) में हैं, जिसे और कुछ नहीं चाहिए।

<a id="see-it-in-action"></a>

## इसे चलते हुए देखें

नीचे की हर क्लिप Ruin ने ख़ुद बनाई है: एक पेज या Rust ऐप, जिसे यूज़र की तरह पॉइंटर, बटनों और टाइपिंग से चलाया गया और फ़्रेम-दर-फ़्रेम रिकॉर्ड किया गया।

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>CSS के नियमों से लेआउट</b>: फ़्लेक्स रैप, ग्रिड और टेक्स्ट, हर चौड़ाई पर दोबारा सजाए हुए (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>रिस्पॉन्सिव ग्रिड</b>: मीडिया क्वेरी, स्पैन और <code>order</code> एक लाइव डैशबोर्ड को चार कॉलम से एक कॉलम पर ले आते हैं, और इस बीच उसके बार GPU पर चलते रहते हैं (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
immediate mode में <b>100,000 पंक्तियाँ</b>, एक बार में एक स्क्रीन जितनी: क्रम बदलिए, चौड़ाई बदलिए, छाँटिए, चुनिए (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>गेम का HUD जो कभी नहीं ठहरता</b>: बार, कूलडाउन, 2,400 बिंदुओं वाला रडार, दुश्मन और नुक़सान के अंक। ऐप हर फ़्रेम में Ruin के तेज़ रास्ते से हज़ारों एलिमेंट लिखता है, पॉज़ मेन्यू तीर वाले बटनों या D-pad से चलता है, और उसके नीचे की दुनिया को गेम ख़ुद एक canvas में एक ही शेडर पास से बनाता है (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>एक साथ 14,400 एनिमेशन</b>: 4,800 टाइलें GPU की घड़ी पर घूमती, रंग बदलती और धुँधली होती हैं, और चलते समय कुछ भी दोबारा सजाना नहीं पड़ता (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ लाइव</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>इनपुट और फ़ोकस</b>: माउस ले जाना, दबाना, टाइप करना, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ लाइव</a>)।</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>गेम मेन्यू</b>, माउस से, और गेमपैड के D-pad की तरह बटनों से (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ लाइव</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
बिना कोड के <b>ड्रैग और ड्रॉप</b>: <code>draggable</code>, <code>dropzone</code>, <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ लाइव</a>)।</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>हर कंट्रोल</b>, टोकन वाली एक ही स्टाइलशीट से (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
उसी स्टाइलशीट से <b>दाएँ से बाएँ</b>: लॉजिकल प्रॉपर्टी (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) <code>direction</code> के हिसाब से चलती हैं, और अरबी टेक्स्ट सही बनावट और सही क्रम में आता है (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>आधुनिक CSS, बिना कोड</b>: <code>:has(input:checked)</code> कार्ड, गिनती और बटन की स्टाइल इस हिसाब से बदलता है कि क्या चुना गया है। हर रंग <code>oklch()</code> है या उसी से <code>color-mix()</code> और रिलेटिव रंगों के ज़रिए बना है, और नियम एक-दूसरे के अंदर लिखे हैं (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>कंटेनर क्वेरी</b>: एक यूनिट कार्ड, तीन लेआउट, जिन्हें <code>@container</code> उस पैनल की चौड़ाई देखकर चुनता है जिसमें कार्ड है, विंडो की नहीं। एक चेकबॉक्स पर लगा <code>:has()</code> सूची को <code>width</code> के ट्रांज़िशन से समेटता है, और कार्ड बीच रास्ते में ही लेआउट बदल लेते हैं (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>फ़्लेक्स ट्रांज़िशन</b>: हीरो चुनने की स्क्रीन, इनलाइन SVG की परछाइयों के साथ जो <code>drop-shadow</code> से चमकती हैं। माउस ले जाने पर <code>flex-grow</code> का ट्रांज़िशन चलता है, और पैनल चौड़ा होते-होते अपना नाम <code>cqi</code> इकाइयों में बड़ा करता है और <code>@container</code> से अपने आँकड़े दिखाता है, सब कुछ एनिमेशन के बीच में। हीरो चुनना रेडियो बटन और <code>:has()</code> से होता है, बिना कोड (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>लेआउट ट्रांज़िशन</b>: हर पंक्ति हर क्रम में अपनी जगह को कस्टम प्रॉपर्टी के रूप में रखती है, और <code>top</code> चुने हुए क्रम के पीछे चलता है। <code>top</code> में ट्रांज़िशन है, इसलिए पेज हर फ़्रेम में दोबारा सजता है और पंक्तियाँ खिसककर अपनी नई जगह पहुँचती हैं। रेडियो बटन और <code>:has()</code>, बिना कोड (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>गेमपैड से चलना</b>: <code>navkeys="dpad"</code> सेटिंग की सूची में ऊपर-नीचे चलता है, उन स्लाइडर, रेडियो बटन और ड्रॉपडाउन से होते हुए जो बाएँ-दाएँ का इस्तेमाल करते हैं, और Enter स्विच बदलता है। झलक और मदद <code>:has()</code> से जवाब देते हैं, बिना कोड (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>स्प्लिट स्क्रीन कीबोर्ड</b>: चार खिलाड़ी अपने-अपने पैड और अपने-अपने ऑन-स्क्रीन कीबोर्ड से अपना सामान खोजते हैं: QWERTY, AZERTY, A से Z की ग्रिड, और D-pad के हिसाब से सजी ग्रिड, सब एक साथ, बिना सिस्टम कीबोर्ड के। हर कीबोर्ड अपने खिलाड़ी की स्क्रीन के अंदर ही रहता है (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>एंकर पोज़िशनिंग</b>: हर टूलटिप और मेन्यू को <code>position-area</code> उसके खाने के बगल में रखता है, और किनारों पर वह <code>position-try-fallbacks</code> से दूसरी तरफ़ पलट जाता है। लॉग को स्क्रॉल कीजिए, तो एक टैग अपने मिशन के साथ-साथ चलता है, और मिशन नज़र से हटते ही <code>position-visibility</code> से छिप जाता है। बिना कोड (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
किसी भी भाषा में <b>सही बैठने वाला टेक्स्ट</b>: <code>text-fit: shrink</code> लेबल को बस इतना छोटा करता है कि वह बटन में आ जाए, <code>text-fit: grow</code> शीर्षक को पूरी चौड़ाई तक बड़ा करता है, और Ruin का अपना <code>text-fit: shrink box</code> संकेत को उस आकार पर दोबारा लाइनों में तोड़ता है जो उसके बॉक्स में आ जाए (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ लाइव</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Immediate mode</b>, ImGui की तरह लिखा हुआ (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ लाइव</a>)।</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<code>ui!</code> मैक्रो और डेटा बाइंडिंग के साथ <b>टिके रहने वाले विजेट</b> (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ लाइव</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
immediate mode में <b>गेम एडिटर</b>: ट्री, ड्रॉपडाउन, मेन्यू, और <a href="../../docs/properties.md">आपके struct से</a> बना इंस्पेक्टर (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ लाइव</a>)।</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
GPU की घड़ी पर <b>कीफ़्रेम और ट्रांज़िशन</b>, कुछ भी दोबारा सजाए बिना (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>रजिस्टर की हुई कस्टम प्रॉपर्टी</b> (<code>@property</code>) में ट्रांज़िशन और एनिमेशन चलते हैं, इसलिए ग्रेडिएंट का कोण या छल्ले की प्रगति आराम से सरकती है (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
पर्सपेक्टिव के साथ <b>3D ट्रांसफ़ॉर्म</b>, और जो सतह आपसे मुँह फेर ले वह छिप जाती है (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>पर्सपेक्टिव</b>: 3D में घूमा हर कवर सीधे अपने प्रोजेक्शन से बनता है, इसलिए शीर्षक और चित्र हर गहराई पर साफ़ रहते हैं। कौन सा कवर किधर घूमेगा, यह <code>:has()</code> और सिबलिंग कॉम्बिनेटर चुने हुए कवर के हिसाब से उसकी जगह देखकर तय करते हैं, और <code>transform</code> का ट्रांज़िशन उसे वहाँ तक सरकाता है (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D व्यू</b>: एक एलिमेंट का बॉक्स जिसका अपना कैमरा है, जहाँ Rust की कुछ लाइनें हर फ़्रेम में छल्ले, चाप, डिस्क और तीर बनाती हैं, हर कोण से बिल्कुल सही प्रोजेक्शन में। क्लिक अपने नीचे की आकृति चुनता है, और कॉल साइन साधारण मार्कअप हैं जो सीन के एक बिंदु पर टिके हैं (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>रोशनी में गोले और कैप्सूल</b>: 3D व्यू में गोला एक बिल्कुल सही रूपरेखा है जिसमें एक ही रोशनी की छाया और चमक वाला ग्रेडिएंट भरा है, और कैप्सूल पर छड़ की तरह आड़ी छाया पड़ती है। एक छोटा Rust ऐप कैफ़ीन के परमाणु और बंधन पीछे से आगे के क्रम में लगाकर हर फ़्रेम में बनाता है, और चुने हुए परमाणु के ऊपर का लेबल वहीं टिका मार्कअप है (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>एक ही नक़्शे में पूरा द्वीप</b>: एक ही 3D व्यू, समुद्र तट से लेकर गलियों तक, बिना किसी लोडिंग स्क्रीन के। Rust ऐप द्वीप बनाता है और उसे ऐसे मॉडल के रूप में सौंपता है जिन्हें GPU अपने पास रखता है, दूर से मोटे-मोटे और पास से बारीक। नाम और आइकन ज़मीन पर टिके मार्कअप हैं जो एक-दूसरे को जगह देते हैं, और ग़लत मोड़ लेने पर नेविगेशन दूसरा रास्ता ढूँढ लेता है। माउस, उँगली या गेमपैड से चलाइए (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>ज़मीन जिसे आप खोद सकते हैं</b>: 3D व्यू में वॉक्सेल वाली ज़मीन, जिसकी सतह marching cubes से निकलती है, इसलिए उसमें गुफाएँ और बाहर निकली चट्टानें हैं और फिर भी वह चिकनी रहती है। खोदना, भरना और समतल करना सिर्फ़ उसी हिस्से को दोबारा बनाते हैं जिसे छुआ गया (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>लूट के नाम जो अपनी जगह टिके रहते हैं</b>: हर नाम एक बटन है जिसे ऐप सामान गिरते ही बनाता है और 3D व्यू में उसके ऊपर रखता है। वह सबसे पास की ख़ाली जगह लेता है और कैमरा हीरो के पीछे चले तब भी वहीं रहता है, और एक चीज़ उठाने से कोई दूसरा नाम नहीं हिलता। जगह तय करने वाला हिस्सा एक छोटी अलग फ़ाइल है जिसे आप ले सकते हैं (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>विज़ुअल नॉवेल जो टाइप होता है</b>: हर अक्षर अपनी एनिमेशन देरी पर आता है, इसलिए टाइप हो रही लाइन का ख़र्च सिर्फ़ घड़ी है, और जब अक्षर उस शब्द तक पहुँचते हैं जो पात्रों को छूता है, तो वे प्रतिक्रिया देते हैं। कहानी भी मार्कअप है, अंग्रेज़ी, जर्मन और अरबी में, चुनने के लिए जवाबों और दो अंतों के साथ। एक छोटा Rust ऐप उसे पढ़ता है (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>छिपी रेखाएँ, हल्की</b>: 3D व्यू में भरे हुए गोले और कैप्सूल अपने पीछे की रेखाओं को छिपा देते हैं। Ruin रेखाओं, छल्लों और कक्षाओं को वहीं से बाँट देता है जहाँ वे नज़र से ओझल होती हैं और उस हिस्से को हल्का बनाता है, इसलिए ग्रह का दूसरा पहलू और उसके पीछे से गुज़रती कक्षा भी पढ़ी जा सकती है। चंद्रमाओं के नाम 3D में रखा टेक्स्ट हैं (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>clip-path आकृतियाँ</b>: <code>polygon()</code>, <code>circle()</code> और <code>inset()</code>, जिन्हें शेडर हर पिक्सेल पर बिल्कुल सही निकालता है, इसलिए हर आकार में साफ़ और बिना किसी मास्क के। प्रतीक के बारह बिंदु रजिस्टर की हुई कस्टम प्रॉपर्टी में हैं, और एक ट्रांज़िशन उनका आकार बदलता है (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>डॉकिंग</b>: टैब को पैनल के किनारे तक खींचिए तो वह बँट जाएगा, टैबों के बीच ले जाइए तो वहीं जुड़ जाएगा, और उसी के पैनल के अंदर छोड़िए तो एक विंडो बनकर तैरेगा जिसे आप खिसका सकते हैं और जिसका आकार बदल सकते हैं। यह सजावट एक मान है जिसे आपका ऐप रखता है, और वह टेक्स्ट की एक लाइन के रूप में सहेजी जाती है (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>विजेट इंस्पेक्टर</b>: Ruin की किसी भी विंडो में Ctrl+Shift+W, और C API के ज़रिए आपके गेम की विंडो में भी। कोई एलिमेंट चुनिए और देखिए उसका बॉक्स, वह कहाँ लिखा है, उसकी स्टाइल, उसका कैस्केड और उसके एनिमेशन। इसे एक किनारे लगा दीजिए, या विंडो की तरह तैरने दीजिए जिसे आप खिसका सकें और जिसका आकार बदल सकें (<a href="../../docs/inspector.md">जाँचना</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>यह आपका कोड जानता है।</b> Rust या C से बने UI में इंस्पेक्टर वह लाइन दिखाता है जिसने हर विजेट को बनाया। ऐप की ओर इशारा कीजिए और यह साथ चलता है; लाइन पर क्लिक कीजिए तो वह आपके एडिटर में खुलती है; लाइन से छाँटिए तो उसका बनाया सब कुछ मिल जाता है (<a href="../../docs/inspector.md#where-code-built-a-widget">कोड की जगहें</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: एक कॉल हर कंट्रोल की स्टाइल बदल देता है, ठसाठस भरे एडिटर से लेकर सीन के ऊपर के गेम HUD तक (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ लाइव</a>)।</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
एलिमेंट के रूप में <b>Lottie</b> एनिमेशन (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ लाइव</a>)।</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>बैकड्रॉप फ़िल्टर</b>: एनिमेट किया हुआ ब्लर और सैचुरेशन (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Rust में लिखे इफ़ेक्ट</b>, जो नाम से रजिस्टर होते हैं और CSS में लगते हैं: <code>effect: lightning</code>, और उनके रंग, गिनती और पहुँच के लिए कस्टम प्रॉपर्टी, जिन्हें ट्रांज़िशन आराम से बदलते हैं (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ लाइव</a>)।</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>ब्लेंड मोड</b>: CSS के सभी सोलह <code>mix-blend-mode</code>, multiply से luminosity तक, GPU और CPU दोनों पर (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ लाइव</a>)।</td></tr>
</table>

<a id="write-it-your-way"></a>

## अपने ढंग से लिखें

यहाँ नए हैं? [शुरुआत](../../docs/start.md) में इनमें से हर तरीक़े के लिए कॉपी करने को एक पूरा प्रोग्राम है।

**HTML और CSS**, जो आपके बदलते ही दोबारा लोड होते हैं, वेब मानक वाले CSS के साथ, जितना Ruin में मौजूद है:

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

इसे देखने के लिए `menu.html` नाम से सहेजिए और `ruin` कमांड से खोलिए। कमांड को [Rust](https://rustup.rs) 1.93 या उससे नए संस्करण से इंस्टॉल कीजिए:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Linux पर पहले libudev के हेडर इंस्टॉल कीजिए (`apt install libudev-dev` या `dnf install systemd-devel`): विंडो इन्हीं से गेमपैड पढ़ती है।

या [अपने ब्राउज़र में](https://azazel-labs.github.io/Ruin/playground/) पेज बदलिए, बिना कुछ इंस्टॉल किए। Rust ऐप में बस एक लाइन लगती है:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Immediate mode**, Dear ImGui की तरह लिखा हुआ। जो फ़्रेम वही UI बनाता है, वह कुछ नहीं बदलता:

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

**टिके रहने वाले विजेट**, जो आपके डेटा के साथ चलते हैं, और जिनकी ग़लतियाँ कंपाइल होते समय ही पकड़ी जाती हैं:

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

## अपने इंजन में लगाएँ

Unreal, Unity, Godot, Bevy, macroquad और Lumina के लिए [हर रिलीज़](https://github.com/Azazel-Labs/Ruin/releases/latest) में डाउनलोड करने को एक प्लगइन है: उसे खोलिए और अपने गेम के फ़ोल्डर के साथ उसका `setup.bat` या `setup.sh` चलाइए। ज़रूरत हो तो वह Rust इंस्टॉल करता है, सोर्स से बनाता है, और प्लगइन को वहीं रखता है जहाँ इंजन उसे ढूँढता है।

- **Rust:** एक ही crate, `ruin`, जिसमें विंडो, GPU रेंडरर और लिखने के हर तरीक़े के लिए अलग feature हैं। इनके बिना GPU या विंडो का कोई कोड कंपाइल ही नहीं होता।
- **आपका अपना रेंडरर:** Ruin की डिस्प्ले लिस्ट पढ़िए, या हर फ़्रेम में उसके बदलाव, और जैसे चाहें बनाइए।
- **C और C++:** एक लाइब्रेरी लिंक कीजिए, हर फ़्रेम में उसे एक बार बुलाइए, और वह जो लौटाए उसे एक शेडर से बनाइए, जैसे Dear ImGui में। [`ruin.h`](../../crates/ruin-capi/include/ruin.h) अपने आप बनती है और CI में जाँची जाती है।
- **C# और Unity:** पूरे C API के P/Invoke बाइंडिंग, जो हेडर के साथ बनते हैं और CI में परखे जाते हैं ([दस्तावेज़](../../docs/csharp.md)), और एक Unity कंपोनेंट जो पेज दिखाता है ([उदाहरण](../../examples/unity/README.md))।
- **Lua:** पेज जो साधारण Lua टेबल दिखाते हैं, LuaJIT और LÖVE के लिए, पूरे C API के साथ ([दस्तावेज़](../../docs/lua.md))।
- **Swift:** पेज का एलिमेंट एक वैल्यू के रूप में, जिसमें उसका सब कुछ हो, पूरे C API के ऊपर ([दस्तावेज़](../../docs/swift.md)), और एक [Apple Watch ऐप](../../examples/apple-watch/README.md)।
- **Python:** विंडो और तस्वीरें, जिनमें मान साधारण list, dict और dataclass होते हैं, और पेज जिसे बुलाता है उस पर डेकोरेटर ([दस्तावेज़](../../docs/python.md))।
- **दूसरी भाषाएँ:** C API एक JSON फ़ाइल में बयान है, जिससे रैपर बनाया जा सकता है ([गाइड](../../docs/other-languages.md))।
- **लिखने का आपका अपना तरीक़ा:** हर नई बनावट को पिछली से मिलाने का काम Rust और C में सबके लिए खुला है, इसलिए किसी गेम की अपनी भाषा हो सकती है। नमूना HTML और CSS है, जिसमें Lua मिली है ([गाइड](../../docs/front-ends.md))।
- **Godot 4:** एक `RuinView` नोड, जिसे Godot का अपना `RenderingDevice` आपके 3D सीन के ऊपर बनाता है, और `RuinPage`, जो यही काम C# से करता है ([उदाहरण](../../examples/godot/README.md))।
- **Bevy 0.20:** एक `RuinPage` कंपोनेंट, जो Bevy के अपने GPU डिवाइस पर बनता है, और क्लिक Bevy के इवेंट बनते हैं ([उदाहरण](../../examples/bevy/README.md))।
- **Unreal Engine 5:** एक `URuinView`, जो [Ferreal](https://github.com/Azazel-Labs/Ferreal) के साथ Rust में लिखा है और जिसे Unreal के GPU पर Ruin के अपने शेडर बनाते हैं ([उदाहरण](../../examples/unreal/README.md))। सिर्फ़ C++ वाला प्लगइन इसकी जगह पहले से बनी लाइब्रेरी लेता है और उसे Rust नहीं चाहिए ([कैसे](../../docs/consoles.md#in-unreal-engine))।
- **Lumina 0.1:** विंडो के ऊपर या दुनिया के भीतर खड़े पेज, जिन्हें इस C++ इंजन का अपना Vulkan रेंडरर C API के ज़रिए बनाता है, और जिनके शेडर Slang में हैं ([उदाहरण](../../examples/lumina/README.md))।
- **macroquad 0.4:** एक `RuinPage`, जिसे आप अपने गेम लूप में अपडेट करते और बनाते हैं, कंप्यूटर, ब्राउज़र और फ़ोन पर ([उदाहरण](../../examples/macroquad/README.md))।
- **ऑडियो प्लगइन:** VST3 या CLAP प्लगइन के एडिटर के रूप में एक पेज, म्यूज़िक प्रोग्राम की अपनी विंडो में, प्लगइन के पैरामीटर से जुड़े नॉब के साथ ([उदाहरण](../../examples/audio-plugin/README.md))।
- **एम्बेडेड डिवाइस:** X11 या Wayland वाले Linux पर `window-software` feature ऐसी विंडो खोलता है जिसे सिर्फ़ CPU बनाता है, और बिल्ड में wgpu नहीं होता। इसे Rust की स्टैंडर्ड लाइब्रेरी चाहिए, इसलिए यह उन बोर्ड के लिए है जिन पर ऑपरेटिंग सिस्टम चलता है, बिना ऑपरेटिंग सिस्टम वाले माइक्रोकंट्रोलर के लिए नहीं। आपके अपने GPU शेडर से बनने वाले canvas को अब भी GPU चाहिए।
- **बिना डेस्कटॉप वाला Linux:** इंस्टॉलर, कियोस्क और कंट्रोल पैनल, बिना X11 या Wayland के। `linux-console-kms` feature के साथ पेज सीधे स्क्रीन पर जाता है (KMS), और कीबोर्ड, माउस और टचस्क्रीन को Ruin ख़ुद पढ़ता है ([उदाहरण](../../examples/installer/README.md), [कैसे](../../docs/guide.md#on-linux-without-a-desktop))। बाक़ी जगहों पर `ruin::paint::cpu::Renderer` से मेमोरी में बनाइए और RGBA8 पिक्सेल अपनी स्क्रीन पर कॉपी कीजिए।
- **Linux वाले रेट्रो हैंडहेल्ड:** Anbernic जैसे डिवाइस के लिए एक गेम लॉन्चर, जिसे CPU सीधे कर्नेल के फ़्रेमबफ़र में बनाता है और जो हैंडहेल्ड के अपने बटनों से चलता है। उसी प्रोसेसर वाली एक वर्चुअल मशीन इसे हर रात खेलती है, और असली डिवाइस पर यह अभी नहीं चला है ([उदाहरण](../../examples/handheld/README.md))।
- **Linux फ़ोन:** Phosh या Plasma Mobile वाले फ़ोन पर वही विंडो, उसी फ़ोन के रूप में और उसके अपने कीबोर्ड के साथ। यह हर रात वर्चुअल फ़ोन पर चलती है, और असली फ़ोन पर अभी नहीं चली है ([उदाहरण](../../examples/linux-phone/README.md), [कैसे](../../docs/guide.md#a-linux-phone-app))।
- **टर्मिनल:** वही पेज टेक्स्ट, बॉर्डर और ब्लॉक अक्षरों में, माउस के साथ, SSH पर भी, या जो टर्मिनल तस्वीरें दिखाता है उसमें असली पिक्सेल ([उदाहरण](../../examples/terminal/README.md), [कैसे](../../docs/guide.md#in-a-terminal))।
- **Stream Deck:** पंद्रहों बटनों के पीछे एक ही पेज, जिसमें बटनों के बीच का हिस्सा छिपा रहता है, और USB से सिर्फ़ वही जाता है जो बदला। यह एक वर्चुअल डिवाइस के साथ चलता है जिसे Linux जुड़ा हुआ मानता है, असली पर अभी नहीं चला ([उदाहरण](../../examples/streamdeck/README.md))।
- **Nintendo DS:** एक ज़ाइलोफ़ोन, हर स्क्रीन पर एक पेज के साथ, जिसे स्टाइलस से बजाते हैं और जिसके पेज [पहले से कंपाइल](../../examples/small/README.md) होकर 239 KB के हैं। हर रात एक एमुलेटर इसे बजाता है, तस्वीर भी और आवाज़ भी, असली कंसोल पर अभी नहीं चला ([उदाहरण](../../examples/nds/README.md))।
- **Nintendo 3DS:** पूरा Ruin, जो CPU पर बनता है और जिसे कंसोल की ग्राफ़िक्स चिप दोनों स्क्रीनों पर दिखाती है, ऊपर वाली पर गहराई के साथ। हर रात एक एमुलेटर इसे खेलता है, असली कंसोल पर अभी नहीं चला ([उदाहरण](../../examples/3ds/README.md))।
- **PS Vita:** पूरा Ruin, जो CPU पर बनता है, और सरकने और बड़ी होने वाली तस्वीरें कंसोल की ग्राफ़िक्स चिप सँभालती है। हर रात एक एमुलेटर इसे खेलता है, असली कंसोल पर अभी नहीं चला ([उदाहरण](../../examples/vita/README.md))।
- **Sony PSP:** 2004 के एक कंसोल पर पूरा Ruin। हर रात एक एमुलेटर इसे खेलता है, असली कंसोल पर अभी नहीं चला ([उदाहरण](../../examples/psp/README.md))।
- **स्मार्ट चश्मे:** जो आप देख रहे हैं उसके ऊपर रोशनी बनकर पेज, Meta Ray-Ban Display पर (70 KB का डाउनलोड) और Even Realities G2 पर, जो फ़ोन पर Ruin की बनाई तस्वीरें दिखाता है। यह चश्मे के साइज़ पर Chrome में और Even के सिम्युलेटर में चलता है, असली चश्मे पर अभी नहीं चला ([उदाहरण](../../examples/glasses/README.md))।
- **Playdate:** यह गेम कंसोल पूरे Ruin के लिए बहुत छोटा है, इसलिए [पेज पहले से कंपाइल होते हैं](../../examples/small/README.md), और Ruin का फ़्लेक्सबॉक्स लेआउट और एक छोटा पेंटर उन्हें 66 KB में दिखाते हैं। यह Panic के सिम्युलेटर में चलता है, असली Playdate पर अभी नहीं चला ([उदाहरण](../../examples/playdate/README.md))।
- **Game Boy Advance:** इसी तरीक़े से, 91 KB में, 60 फ़्रेम प्रति सेकंड पर। हर रात एक एमुलेटर इसे खेलता है, असली कंसोल पर अभी नहीं चला ([उदाहरण](../../examples/gba/README.md))।
- **Analogue Pocket:** इसी तरीक़े से, 320 गुणा 240 पर 16-बिट रंगों में, openfpgaOS पर। हर रात एक एमुलेटर इसे खेलता है, असली Pocket पर अभी नहीं चला ([उदाहरण](../../examples/pocket/README.md))।
- **ESP32-C3:** 400 KB मेमोरी और बिना ऑपरेटिंग सिस्टम वाली चिप पर एक टचस्क्रीन, इसी तरीक़े से, क़रीब 125 KB में। यह हर रात Espressif के एमुलेटर में चलता है, असली ESP32-C3 पर अभी नहीं चला ([उदाहरण](../../examples/esp32/README.md))।
- **ESP32:** वही थर्मोस्टैट एक असली बोर्ड पर, यानी ESP32-2432S028R या "सस्ता पीला डिस्प्ले", 29 दिसंबर 2026 से। इसकी 320 गुणा 240 की पूरी टचस्क्रीन एक सेकंड में 61 बार नए सिरे से बनाई जा सकती है, 16-बिट रंगों में ([किस पर चला, और क्या नापा गया](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own))।
- **Raspberry Pi Pico:** इसी तरीक़े से, 64 KB से कम में, जिसमें Ruin का हिस्सा 29 KB है, चार बटनों वाली ऊपर लगने वाली स्क्रीन पर। इसकी चिप का एमुलेटर इसे हर बदलाव पर चलाता है, असली Pico पर यह अभी नहीं चला ([उदाहरण](../../examples/pico/README.md))।
- **Flipper Zero:** 128 गुणा 64 पिक्सेल पर पासों का एक खेल, जो या तो जलते हैं या बुझे रहते हैं, इसी तरीक़े से 72 KB में बना। हर रात एक एमुलेटर इसे खेलता है, असली पर अभी नहीं चला ([उदाहरण](../../examples/flipper/README.md))।
- **TI-89:** 1998 के एक ग्राफ़िंग कैलकुलेटर पर आवर्त सारणी, जो उसके 68000 और 256 KB मेमोरी के लिए इसी तरीक़े से बनी है। हर रात एक एमुलेटर इसे चलाता है, असली कैलकुलेटर पर अभी नहीं चली ([उदाहरण](../../examples/calculator/README.md))।
- **NumWorks:** फ़ाइनल परीक्षा में आपको कितने नंबर चाहिए, रंगीन स्क्रीन वाले ग्राफ़िंग कैलकुलेटर पर, इसी तरीक़े से 66 KB में बना। हर रात NumWorks का अपना सिम्युलेटर इसे चलाता है, असली कैलकुलेटर पर अभी नहीं चला ([उदाहरण](../../examples/numworks/README.md))।
- **इलेक्ट्रॉनिक पेपर:** 7.5 इंच के पैनल पर घर का डैशबोर्ड, इसी तरीक़े से, बैटरी से चलने वाले उस ESP32-C3 के लिए जो दो रिफ़्रेश के बीच सोता है। Ruin पैनल की गिनी-चुनी स्याहियों से बनाता है और सिर्फ़ बदला हुआ हिस्सा रिफ़्रेश करता है। यह सिम्युलेटर में चलता है, असली पैनल पर अभी नहीं चला ([उदाहरण](../../examples/epaper/README.md), [कैसे](../../docs/guide.md#electronic-paper))।
- **ई-रीडर:** reMarkable और Kobo के नए मॉडलों के लिए पढ़ने का ऐप, जिसके पेज एक ही रिफ़्रेश में बिना झपके पलटते हैं और जिसके बटन पहले काले-सफ़ेद में जवाब देते हैं। यह एमुलेट किए गए reMarkable 2 पर उसके निर्माता के अपने सिस्टम के साथ चलता है, असली पर अभी नहीं चला। Kobo के लिए इसे सिर्फ़ कंपाइल किया गया है, क्योंकि उसका कोई एमुलेटर नहीं है ([उदाहरण](../../examples/ereader/README.md))।
- **चलता-फिरता इलेक्ट्रॉनिक पेपर:** M5Stack PaperS3 के लिए ख़रीदारी की सूची, जो आपकी उँगली के नीचे स्क्रॉल होती है और फिसलती रहती है। प्रोग्राम पैनल को ख़ुद चलाता है, इसलिए स्याही का हर बिंदु जहाँ है वहीं से पलट सकता है, रिफ़्रेश का इंतज़ार किए बिना। यह सिम्युलेट किए गए पैनल पर चलता है, असली पर अभी नहीं चला ([उदाहरण](../../examples/papers3/README.md))।
- **Pebble Time 2:** इसी तरीक़े से एक घड़ी का ऐप, टच के साथ, 57 KB में। यह Pebble के एमुलेटर में चलता है, घड़ी पर अभी नहीं चला ([उदाहरण](../../examples/pebble/README.md))।
- **Apple Watch:** SwiftUI ऐप में एक पेज, जो CPU पर बनता है क्योंकि Apple Watch ऐप को Metal नहीं देती, और जिसे क्राउन से स्क्रॉल करते हैं। यह Apple के सिम्युलेटर में चल चुका है, घड़ी पर अभी नहीं ([उदाहरण](../../examples/apple-watch/README.md))।
- **Android TV और Google TV:** एक ऐप जो दिखाता है कि देखने को क्या है और उसे चलाता है, रिमोट से। यह हर रात Google के टीवी एमुलेटर में चलता है, असली टीवी पर अभी नहीं चला ([उदाहरण](../../examples/tv/README.md), [कैसे](../../docs/guide.md#a-tv))।
- **Apple TV:** वही ऐप, रिमोट के बटनों से, और उसकी टच सतह पर स्वाइप, फ़्लिक और गोल घुमाव से। हर रात Apple के सिम्युलेटर में इसके बटन दबाए जाते हैं, जहाँ इसे CPU बनाता है। Apple TV के GPU से बनाना और असली रिमोट पर स्वाइप करना अभी आज़माना बाक़ी है ([उदाहरण](../../examples/tv/README.md#on-an-apple-tv))।
- **प्लैटफ़ॉर्म:** CI में Ruin को Windows (x86-64 और ARM), macOS (Apple silicon और Intel), Linux (x86-64, 64-बिट और 32-बिट ARM, glibc और musl) और वेब पर परखा जाता है। हर रात iPhone और Apple TV के सिम्युलेटर में और Android के घड़ी, कार और टीवी वाले एमुलेटर में ऐप भी चलाए जाते हैं। RISC-V Linux और FreeBSD पर सिर्फ़ यह जाँचा जाता है कि Ruin कंपाइल होता है। Ruin [Android](../../examples/android/README.md) पर और [iPhone](../../examples/ios/README.md) पर पूरा ऐप फ़ोन के अपने रूप में बना सकता है, और [Wear OS घड़ी](../../examples/wear/README.md) और [कार की स्क्रीन](../../examples/car/README.md) पर भी। iPhone वाला ऐप iPad पर भी खुलता है, और [Apple Vision Pro](../../docs/guide.md#an-ios-app) पर एक विंडो में: वहाँ वह Apple के सिम्युलेटर में चल चुका है, असली डिवाइस पर अभी नहीं।
- **HarmonyOS:** सिस्टम की अपनी क़िस्म का ऐप, जिसमें Android बिल्कुल नहीं है: पेज टच पर चलता है और फ़ोन का कीबोर्ड, उसका फ़ॉन्ट, इमोजी और डार्क मोड इस्तेमाल करता है। यह OpenHarmony के एमुलेटर में चलता है, जो HarmonyOS के नीचे का ओपन सोर्स सिस्टम है, और Huawei के फ़ोन पर अभी नहीं चला ([उदाहरण](../../examples/harmony/README.md))।
- **वेब:** वही रेंडरर WebAssembly के रूप में, WebGPU या WebGL 2 पर, और दोनों न हों तो CPU पर ([प्लेग्राउंड](https://azazel-labs.github.io/Ruin/playground/))।
- **Cloud Phone:** बाज़ार की एक दुकान का गल्ला, सस्ते बटन वाले फ़ोनों पर, जिनके ऐप एक सर्वर के ब्राउज़र में चलते हैं और वह सर्वर फ़ोन को बताता है कि क्या बनाना है। पेज और बटन WebAssembly के रूप में Ruin के पास हैं, और ब्राउज़र का अपना टेक्स्ट और बॉक्स उन्हें दिखाते हैं, 240 गुणा 320 और 128 गुणा 160 पर। यह उस फ़ोन की तरह सेट किए गए Chrome में चलता है, Cloud Phone पर अभी नहीं चला ([उदाहरण](../../examples/cloud-phone/README.md))।

[`docs/engines.md`](../../docs/engines.md) क़दम-दर-क़दम बताता है कि Ruin को अपने इंजन में कैसे लगाएँ, और [`docs/input.md`](../../docs/input.md) बताता है कि इनपुट कैसे जोड़ें।

पाँच इंजनों में, पेज Ruin बनाता है और बाक़ी सब गेम:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, Third Person टेम्पलेट के ऊपर</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, Boat Attack के ऊपर</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, Third Person Shooter डेमो के ऊपर</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, Alien Cake Addict के ऊपर</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, पेज दुनिया के भीतर उस सौरमंडल के मॉडल के पीछे खड़ा है जिस पर वह नज़र रखता है</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
फिर से <b>Lumina</b>, एक छोटे गेम के HUD और पॉज़ मेन्यू के साथ</td></tr>
</table>

पहले चार डेमो उनके अपने बनाने वालों के हैं। हर उदाहरण का README बताता है कि वह किसका है, किस लाइसेंस में है, और पेज उसके ऊपर कैसे रखा जाता है।

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## आपके गेम के मेश से बने असली जैसे कंट्रोल

पेज के कंट्रोल का पेज पर होना ज़रूरी नहीं। हमारे Unreal वाले उदाहरण [Cold Berth](../../examples/unreal/README.md#cold-berth) में दुकान एक होलोग्राम है, और उसके दो कंट्रोल काउंटर पर रखी चीज़ें हैं: एक लीवर जो उसे धुँधला करता है, और ख़रीदने का एक बड़ा बटन।

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

लीवर और बटन Unreal के अपने मेश हैं, Unreal की रोशनी और छाया के साथ। साथ ही, दुकान के HTML में वे बस एक साधारण स्लाइडर और एक साधारण बटन हैं:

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

- **कंट्रोल Ruin के पास रहता है।** `appearance: host(...)` उसे बताता है कि वहाँ कुछ न बनाए। फिर भी स्लाइडर का मान वही रखता है, माउस ले जाना, दबाना, फ़ोकस, माउस और गेमपैड वही सँभालता है, और बटन दबने पर गेम को वही बुलाता है।
- **चीज़ Unreal के पास रहती है।** स्लाइडर का मान बदलते ही लीवर झूलता है, और माउस सीधे मेश को पकड़ सकता है।
- **एहसास CSS के पास रहता है।** बटन कितनी तेज़ी से धँसता है, और फ़ोकस में, दबाने पर या बहुत महँगा होने पर कैसे चमकता है, ये ट्रांज़िशन वाली कस्टम प्रॉपर्टी हैं, जिन्हें Unreal बदलते-बदलते पढ़ता है।

पायलट की रीढ़ के साथ लगी बत्तियाँ भी इसी तरह काम करती हैं: सूट पर लगे मेश, जिन्हें वह पेज जलाता है जो पायलट की सेहत दिखाता है। [ऐसा एक ख़ुद बनाने](../../examples/unreal/README.md#controls-the-game-draws) के लिए एक कंपोनेंट और C++ की कुछ लाइनें चाहिए, और Ruin के API से [कोई भी इंजन](../../docs/engines.md#controls-the-engine-draws) यही कर सकता है।

<a id="on-devices-large-and-small"></a>

## छोटे-बड़े हर डिवाइस पर

नन्हे-मुन्ने, फ़ोन, घड़ियाँ, एक कार, एक टीवी, एक ई-रीडर, एक हेडसेट और चश्मे, हर एक अपने एमुलेटर या सिम्युलेटर में रिकॉर्ड किया हुआ, और Meta के चश्मे और Cloud Phone अपने साइज़ पर Chrome में:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux वाला रेट्रो हैंडहेल्ड</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>इलेक्ट्रॉनिक पेपर</b></td>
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
<b>Linux फ़ोन</b></td>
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
<b>Android TV और Google TV</b>, और यही ऐप Apple TV पर भी चलता है</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, जो iPhone वाला उदाहरण ज्यों का त्यों खोलता है</td>
</tr>
</table>

और टर्मिनल में, पहले टेक्स्ट के रूप में, फिर पिक्सेल के रूप में, जिन्हें कुछ टर्मिनल दिखा सकते हैं। प्रोग्राम SSH के ज़रिए किसी दूसरी मशीन पर भी हो सकता है:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

और बिना किसी डेस्कटॉप वाले Linux पर, जहाँ पूरी स्क्रीन, कीबोर्ड और माउस पेज के होते हैं:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

अपना ऐप शुरू करने के लिए:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## बस मज़े के लिए

इनमें से किसी की किसी को ज़रूरत नहीं थी। फिर भी हर एक HTML और CSS के पेज से ही शुरू होता है, और यहाँ कुछ भी नक़ली नमूना नहीं है।

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>एक बॉस जिसे आप उसी की सेटिंग्स में हराते हैं</b>: आप एक माउस पॉइंटर हैं, और दैत्य बाँहों वाली एक प्राथमिकताओं की विंडो है। उस पर चढ़िए, <code>Armor</code> का निशान हटाइए और <code>Target</code> को <code>Itself</code> पर सेट कीजिए। वह ख़ुद को झटककर सब वापस कर देता है, पर अपने ही तीन मुक्के खाने के बाद आप उसका <code>Size</code> खींचकर घटा सकते हैं, जब तक वह लगभग आपके जितना न रह जाए। उस पर लगा हर कंट्रोल सच में काम करता है, Unreal Engine 5 में, और खेल एक बॉट रहा है। यह मज़े के लिए बना एक छोटा प्रोजेक्ट था, और इसका कोई डाउनलोड नहीं है।</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>एक सेव मेन्यू जिससे पैर की उँगली टकरा सकती है</b>: डेक, कैसेट और लेबल बनाने वाली मशीन वेब पेज हैं, और Unreal उन पर हर बटन, अक्षर और रील को ठोस, रोशनी पड़ती चीज़ बना देता है। बटन कितना मोटा है और कितना दबता है, ये कस्टम प्रॉपर्टी <code>--depth</code> और <code>--lift</code> हैं, और उसे दबाना सीधा-सादा <code>:active</code> है। उसके कार्ड पर दूसरी CSS लिखिए, और लिखते-लिखते बटन बदलते हैं। हाँ, कैसेट रिवाइंड करनी पड़ती है (<a href="../../examples/unreal/README.md#magpie">नमूना</a>)।</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40,000 जुगनू, एक मेन्यू</b>: पेज में किसी भी दूसरे पेज जैसे बटन, स्लाइडर और होवर स्टाइल हैं, और उसे कभी बनाया नहीं जाता, तस्वीर के रूप में भी नहीं। Unreal, Ruin से पूछता है कि उसके अक्षर और लकीरें कहाँ हैं, और हर जुगनू उनमें से किसी एक पर अपनी जगह उड़ जाता है (<a href="../../examples/unreal/README.md#fireflies">नमूना</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ लाइव</a>)।</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89 पर Flexbox</b>, 1998 का एक ग्राफ़िंग कैलकुलेटर। एक बटन में 1.2 सेकंड लगते हैं। केमिस्ट्री की क्लास में इससे ज़्यादा।</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>पंद्रह बटनों के पीछे एक पेज</b>: कुछ लोगों को Stream Deck दिखता है। हमें सलाख़ों के पीछे एक बहुत छोटा मॉनिटर दिखा।</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>3D में CSS, बिना चश्मे के</b>: Nintendo 3DS का स्लाइडर ऊपर हो, तो जो आपने चुना वह बंदरगाह के आगे खड़ा होता है।</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>इलेक्ट्रॉनिक पेपर पर स्मूद स्क्रॉलिंग</b>, जबकि पेपर को स्थिर रहना ज़्यादा पसंद था। प्रोग्राम स्याही का हर बिंदु ख़ुद धकेलता है।</td></tr>
</table>

आख़िरी चार अब तक सिर्फ़ एमुलेटर और सिम्युलेटर में चले हैं, और एक वर्चुअल Stream Deck पर जिसे Linux असली मानता है। आपके पास इनमें से कोई है? [बताइए कैसा रहा](#tried-by-humans)। और अगर आपने इससे भी बुरी कोई चीज़ बिगाड़ी है, तो [हमें Discord पर दिखाइए](https://discord.gg/utUp8xXV9e)।

<a id="ui-for-everybody"></a>

## सबके लिए UI

जिस मेन्यू को कोई पढ़ न सके, उस तक पहुँच न सके या सुन न सके, वह एक बंद दरवाज़ा है। यह रहा वह जो आज उसे खोलता है, हर एक के पीछे टेस्ट के साथ, और वह जो अभी नहीं खोलता।

- 🔊 **स्क्रीन रीडर।** हर पेज बताता है कि उस पर क्या है: नाम, भूमिकाएँ, मान, टेबल, और अभी-अभी क्या बदला। टेस्ट यह सब Chrome के अपने एक्सेसिबिलिटी ट्री में ढूँढते हैं, और जाँचते हैं कि Unity, Unreal और Bevy को क्या बताया जाता है। Orca, जो एक असली स्क्रीन रीडर है, Linux पर Ruin की विंडो में और Chrome में पेज बोलकर पढ़ चुका है।
- ⌨️ **माउस की ज़रूरत नहीं।** Tab, तीर वाले बटन या गेमपैड एक कंट्रोल से दूसरे पर जाते हैं, और एक स्क्रीन बाँटने वाले खिलाड़ियों में हर एक का अपना फ़ोकस होता है।
- 🌍 **आपके खिलाड़ियों की भाषाएँ।** पेज में `{{t('menu.start')}}` आपके कोड से शब्द माँगता है, और पेज चलते-चलते भाषा बदल लेता है। वही पेज दाएँ से बाएँ चलता है, पंक्तियाँ खड़ी हो सकती हैं, और टेक्स्ट छोटा हो सकता है ताकि लंबा अनुवाद समा जाए। [कैसे](../../docs/localization.md)
- 🎚️ **खिलाड़ी की अपनी सेटिंग्स।** जिसने अपने सिस्टम से कम हलचल या ज़्यादा कंट्रास्ट माँगा है, उसकी बात ब्राउज़र की तरह सुनी जाती है: `@media (prefers-reduced-motion: reduce)` Ruin की विंडो में भी चलता है और वेब पर भी। विंडो यह भी जानती है कि उन्हें टेक्स्ट किस साइज़ में चाहिए।
- 🔎 **रिलीज़ से पहले एक जाँच।** `ruin check --access` बिना नाम के कंट्रोल, बहुत फीका टेक्स्ट और बहुत छोटे बटन ढूँढ निकालता है।

**अभी नहीं है:** macroquad, Lumina, ऑडियो प्लगइन और कंसोल पर स्क्रीन रीडर, अनुवादों में बहुवचन और तारीख़ें, और Windows की कंट्रास्ट थीम।

**अभी आज़माया नहीं:** Orca अकेला स्क्रीन रीडर है जिसे हमने सुना है। Godot वाले को भी बताया जाता है कि पेज पर क्या है, पर वहाँ कोई टेस्ट पेज नहीं पढ़ता। अगर आप NVDA, Narrator, VoiceOver, TalkBack, स्विच या ब्रेल डिस्प्ले इस्तेमाल करते हैं, तो [बताइए कैसा रहा](#tried-by-humans)। अच्छा होने का अंदाज़ा लगाने से हम यह सुनना बेहतर समझते हैं कि यह ख़राब है।

<a id="tried-by-humans"></a>

## इंसानों ने आज़माया

टेस्ट हमें यह बताते हैं कि Ruin कहीं चलता है, यह नहीं कि वह वहाँ सच में अच्छा है। इसलिए लोग इसे रेटिंग देते हैं। इनमें से किसी जगह इसे इस्तेमाल किया है? उसके नीचे के नीले शब्दों पर क्लिक कीजिए और बताइए कैसा रहा। किसी जगह के सितारों पर क्लिक करने से उसकी समीक्षाएँ खुलती हैं:

<table>
<tr>
<td rowspan="2"><b>🖥️ कंप्यूटर</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>बिना डेस्कटॉप वाला Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 फ़ोन और टैबलेट</b></td>
<td nowrap>Android ऐप<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone या iPad ऐप<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux फ़ोन<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS ऐप<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 वेब</b></td>
<td nowrap>कंप्यूटर का ब्राउज़र<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>फ़ोन या टैबलेट का ब्राउज़र<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 गेम इंजन</b></td>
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
<td nowrap>आपका अपना इंजन<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 दूसरी भाषाएँ</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua या LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>बिना इंजन के C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 दूसरे प्रोग्राम के अंदर</b></td>
<td nowrap>ऑडियो प्लगइन<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>टर्मिनल<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>OBS में ओवरले<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 टीवी</b></td>
<td nowrap>Android TV या Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 ई-रीडर</b></td>
<td nowrap>reMarkable या Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ घड़ियाँ और कारें</b></td>
<td nowrap>Wear OS घड़ी<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive कार<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 हेडसेट</b></td>
<td nowrap>VR हेडसेट का ब्राउज़र<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 स्मार्ट चश्मे</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 हैंडहेल्ड कंसोल</b></td>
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
<td nowrap>Linux वाला रेट्रो हैंडहेल्ड<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ नन्हे-मुन्ने</b></td>
<td nowrap>एम्बेडेड Linux डिवाइस<br>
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
<td nowrap>इलेक्ट्रॉनिक पेपर<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (असली डिवाइस पर अभी नहीं) का मतलब है कि Ruin वहाँ अगर चला भी है, तो सिर्फ़ एमुलेटर, सिम्युलेटर या वर्चुअल मशीन में। वहाँ सबसे पहले रेटिंग देने वाला इसे बदल देगा।

हर खाते की हर जगह के लिए एक रेटिंग, सबसे नई वाली, और वह छह महीने तक गिनी जाती है। पढ़िए [लोगों ने क्या कहा](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), अच्छा भी और बुरा भी, या [यही तालिका शब्दों में](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md)।

<a id="fast-and-measured"></a>

## तेज़, और नापा हुआ

एक फ़्रेम पूरा बनाने में कितना समय लगता है? **CPU मोड** में CI हर रिलीज़ पर सारे सीन एक ही Linux मशीन पर चलाता है। Ruin सीधे CPU पर बनाता है। Dear ImGui, egui और RmlUi उसी CPU पर सॉफ़्टवेयर ग्राफ़िक्स ड्राइवर इस्तेमाल करते हैं। रनर का CPU एक रिलीज़ से दूसरी में बदल सकता है।

हर खाने में माइक्रोसेकंड में सबसे नया माध्यिका मान है, और यह भी कि उस पंक्ति के सबसे तेज़ समय के मुक़ाबले कितना समय लगा। **1× सबसे तेज़ है। 2× में दोगुना समय लगता है।** फ़र्क बढ़ने के साथ गुणक हरे से पीले होते जाते हैं। नीचे की रेखा रिलीज़-दर-रिलीज़ उस लाइब्रेरी का हाल दिखाती है। नीचे जाना यानी ज़्यादा तेज़। डैश का मतलब है कि कोई नतीजा नहीं है। **Nothing changed** (कुछ नहीं बदला) वाली पंक्ति में गुणक नहीं हैं: Ruin बदलाव ढूँढता है, कोई नहीं मिलता, और कुछ नहीं बनाता।

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

कोई रिलीज़ देखने के लिए [परफ़ॉर्मेंस का इतिहास](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) में **Version** चुनें, या एक ही सेटअप पर रिलीज़ों की तुलना करने के लिए **Hardware**। यह भी देखें कि [हर सीन कैसे नापा जाता है](../../bench/README.md#completed-rendering-and-the-software-fallback) और [फ़्रेम तैयार करने का CPU समय](../../bench/README.md#frame-preparation)।

**GPU मोड जल्द आ रहा है।** हमने [प्रोफ़ाइलिंग वाला Linux PC](../../bench/README.md#gpu-mode) अभी नहीं बनाया है। फ़्रेम को अपडेट करने और स्क्रीन से बाहर बनाने का समय हम अलग नापेंगे, और यह अलग कि [स्क्रीन पर](../../bench/README.md#comparing-pages-on-screen) बदलाव दिखने तक आपको कितना इंतज़ार करना पड़ता है।

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## वेब मानक

ब्राउज़र बनाने वाले वेब मानकों के लिए टेस्ट का एक साझा सेट रखते हैं, [web-platform-tests](https://github.com/web-platform-tests/wpt)। Ruin उनमें से वे CSS टेस्ट चलाता है जिन्हें JavaScript नहीं चाहिए: हर टेस्ट जाँचता है कि एक पेज ठीक वैसा ही दिखे, आख़िरी पिक्सेल तक, जैसा ज़्यादा सरल CSS में लिखा दूसरा पेज। 1 जनवरी 2027 को Ruin ने **21,317 में से 16,166** पास किए, यानी 76%: फ़्लेक्सबॉक्स 933 में से 827, बैकग्राउंड 487 में से 395, और ग्रिड 1,678 में से 1,378. ये टेस्ट पूरे CSS के हैं, जिनमें वे चीज़ें भी हैं जो Ruin में नहीं हैं, जैसे पेज ब्रेक।

[CSS के हर हिस्से के नतीजे](https://azazel-labs.github.io/Ruin/conform/#standards) `main` के हर बदलाव पर नए सिरे से चलाकर निकाले जाते हैं, और अगर पहले पास होने वाला कोई टेस्ट पास होना बंद कर दे तो रात की जाँच फ़ेल हो जाती है।

[अनुकूलता रिपोर्ट](https://azazel-labs.github.io/Ruin/conform/#compatibility) में W3C की तय की हुई हर CSS प्रॉपर्टी, सेलेक्टर, at-rule और फ़ंक्शन है, और यह भी कि Ruin और हर बड़े ब्राउज़र में वह है या नहीं।

<a id="learn-more"></a>

## और जानें

- [शुरुआत](../../docs/start.md): ख़ाली फ़ोल्डर से चलते हुए UI वाली विंडो तक, और उसे लिखने का कौन-सा तरीक़ा चुनें।
- [API दस्तावेज़](https://docs.rs/ruin): Rust का हर टाइप और मेथड, उदाहरणों के साथ।
- [सारे दस्तावेज़](../../docs/README.md), विषय के हिसाब से।
- [Ruin का इस्तेमाल](../../docs/guide.md): Rust API, immediate mode, विजेट, डेटा बाइंडिंग, इफ़ेक्ट, C से जोड़ना, और डेवलपर टूल।
- [डिज़ाइन](../../docs/design.md): योजना, CSS का कितना हिस्सा मौजूद है, और आज ब्राउज़र से क्या अलग है।
- [इंजन](../../docs/engines.md), [3D दुनिया में पेज](../../docs/world.md), [इनपुट](../../docs/input.md), [थ्रेड और जॉब](../../docs/jobs.md), [इंस्पेक्टर](../../docs/inspector.md) और [स्थानीयकरण](../../docs/localization.md)।
- [बदलावों की सूची](../../CHANGELOG.md)।
- [योगदान देना](../../CONTRIBUTING.md), और निजी तौर पर [सुरक्षा की समस्या बताना](../../SECURITY.md)।
- कोई सवाल, कोई विचार, या कुछ बनाया है? [Discord पर आकर नमस्ते कहिए](https://discord.gg/utUp8xXV9e)।

<a id="license"></a>

## लाइसेंस

[MIT-0](../../LICENSE): किसी भी काम में लीजिए, श्रेय देना ज़रूरी नहीं। फिर भी अगर आप अपने गेम के क्रेडिट में Ruin का नाम देना चाहें, तो [प्रेस किट](https://azazel-labs.github.io/Ruin/press/) में लोगो और चिपकाने के लिए तैयार टेक्स्ट है।

साथ आने वाला Inter फ़ॉन्ट SIL Open Font License में है ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), और गणित के लिए इस्तेमाल होने वाला STIX Two Math भी ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt))। लेआउट के टेस्ट पेज Taffy के हैं, Taffy के MIT लाइसेंस में ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)); उनमें इस्तेमाल हुआ Ahem फ़ॉन्ट पब्लिक डोमेन में है ([`conform/fonts/COPYING`](../../conform/fonts/COPYING))। बाक़ी की सूची [Notices.md](../../Notices.md) में है।
