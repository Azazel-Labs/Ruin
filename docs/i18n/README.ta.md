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
  <a href="README.pl.md">Polski</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.hi.md">हिन्दी</a> ·
  <a href="README.bn.md">বাংলা</a> ·
  <b>தமிழ்</b> ·
  <a href="README.ur.md">اردو</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> இந்தப் பக்கம் 2027-01-01 தேதியிட்ட [ஆங்கில README](../../README.md)-இன் இயந்திர மொழிபெயர்ப்பு. வேறுபாடு இருந்தால் ஆங்கிலப் பதிப்பே சரியானது. பிழை ஏதும் கண்டீர்களா? [எங்களுக்குத் தெரிவியுங்கள்](https://github.com/Azazel-Labs/Ruin/issues) அல்லது இந்தப் பக்கத்தை நீங்களே திருத்துங்கள்.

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

<h3 align="center">கேம்கள், ஆப்கள், சிறு கருவிகளுக்கான UI. GPU, CPU, குட்டி-U. மாறிய இடத்தில் மட்டுமே மீண்டும் வரையும். வெப் போல எழுதலாம், imgui போல எழுதலாம், (ஏறக்குறைய) Slate போலவும் எழுதலாம்; கேமின் முதன்மைத் த்ரெடில் ஓட வேண்டியதில்லை; GPU-வில் வரையும், உங்களிடம் CPU மட்டுமே இருந்தால் அதிலேயே வரையும் - மின்னல் வேகம்.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>பிரவுசரிலேயே முயன்று பாருங்கள்</b></a> ·
  <a href="#how-it-works-by-a-button">எப்படி இயங்குகிறது, படமாக</a> ·
  <a href="#see-it-in-action">இயங்குவதைப் பாருங்கள்</a> ·
  <a href="#write-it-your-way">உங்கள் பாணியில் எழுதுங்கள்</a> ·
  <a href="#put-it-in-your-engine">உங்கள் எஞ்சினில் சேருங்கள்</a> ·
  <a href="#ui-for-everybody">எல்லோருக்குமான UI</a> ·
  <a href="#tried-by-humans">மனிதர்கள் முயன்று பார்த்தவை</a> ·
  <a href="#fast-and-measured">வேகம்</a> ·
  <a href="#web-standards">வெப் தரநிலைகள்</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">பிரஸ் கிட்</a>
</p>

**Ruin** என்பது கேம்களுக்கும் ஆப்களுக்குமான ஒரு UI சிஸ்டம். நீங்கள் HTML, CSS எழுதலாம், immediate mode-இல் Rust எழுதலாம், retained விட்ஜெட்கள் எழுதலாம், அல்லது ஒரே பக்கத்தில் மூன்றையும் எழுதலாம். Ruin பக்கத்தை CSS விதிகளின்படி அடுக்கி, GPU-வில் வரைகிறது; அதன் பிறகு ஒரு மாற்றத்துக்குத் தேவையான வேலையை மட்டுமே செய்கிறது: மவுஸ் மேலே வந்தால் ஒரு பட்டன் மட்டும் மீண்டும் வரையப்படும், எண்ணிக்கை மாறினால் ஒரு வரி எழுத்து மட்டும் மீண்டும் வடிவம் பெறும், எதுவும் நடக்காத ஃப்ரேமுக்கு ஒரு மைக்ரோ விநாடியின் சிறு பகுதியே ஆகும்.

தன்னால் என்ன முடியாது என்பதையும் அது துல்லியமாகச் சொல்கிறது. அது புறக்கணிக்கும் ஒவ்வொரு பண்பும், படிக்க முடியாத ஒவ்வொரு மதிப்பும் வரி, நெடுவரிசை, தீர்வு ஆகியவற்றோடு ஒரு செய்தியாக வரும். எனவே நீங்களோ [உங்கள் கோடிங் ஏஜென்டோ](../../llms.txt) எது இயங்கும் என்று ஊகிக்க வேண்டாம்; அதுவே சொல்லிவிடும்.

<a id="who-and-why"></a>

## யார், ஏன்???

ஹாய் - நான் [Nick](https://www.nickdarnell.com/), மனிதன் - உங்கள் UI-ஐ *Ruin* செய்ய ஆசைப்படுகிறேன் (ஆங்கிலத்தில் ruin என்றால் நாசமாக்குவது). சுமார் 20 வருடங்களாக கேம் துறையில் சாஃப்ட்வேர் எழுதி வருகிறேன் (கைகளால்). அதில் பெரும்பாலான நேரம் ஏராளமான UI எழுதுவதிலேயே போனது. குறைந்தது பத்து வருடம் Epic Games-இல் இருந்தேன், அதில் கணிசமான பகுதி Slate-இல் வேலை செய்வதிலும் UMG-ஐ உருவாக்குவதிலும் கழிந்தது. பாருங்கள், கேம் மாதிரி ஒரு சிக்கலான ப்ராஜெக்ட்டை நீங்கள் எப்போதாவது செய்திருந்தால், கடைசியில் குறைந்தது 2+ UI சிஸ்டங்களோடு நிற்பீர்கள். Unreal-இல் Slate + SlateIM + UMG, Canvas UI, Motion Graphics, ஒரு WebView எல்லாம் உண்டு. எத்தனை வெவ்வேறு UI சிஸ்டங்கள்! பெரும்பாலான கேம்கள் கேம் UI-க்கு ஏதோ ஒன்றையும், டீபக் வேலைகளுக்கோ எடிட்டர் UI-க்கோ dear imgui-ஐயும் வைத்துக்கொண்டு முடிகின்றன. ஆப்களின் கதையும் இதே மாதிரிதான், ஆனால் வேறு; எல்லா இடத்திலும் ஓட வேண்டும், அந்தந்த இடத்துக்கே உரியதாகத் தோன்ற வேண்டும்.

இந்த ப்ராஜெக்ட்டுக்காகப் பல முன்மாதிரிகளைச் செய்தேன், [Glyphux](https://github.com/Azazel-Labs/Glyphux) மாதிரி சில சிறு துண்டுகளை வைத்துக்கொண்டேன், ஆனால் கடைசியில் ஸ்டைலுக்கு அடிப்படையாக html/css-ஐயே எடுத்துக்கொள்வது என்று முடிவு செய்தேன். அதை விரிவாக்கலாம்; உண்மையைச் சொன்னால், வெப்பில் உள்ள அத்தனை தகவல்களையும் கண்ணுக்குத் தெரியும்படி சொல்ல ஒரு வழி காண அதற்குப் போன மனித உழைப்பும் விவாதமும் வேறு எதற்கும் போயிருக்காது. வேறு எதுவாக இருந்தாலும் - அதன் மட்டமான, இன்னும் பிடிவாதமான பதிப்பாகத்தான் இருந்திருக்கும்.

ஆனால் - வடிவமைப்பை வெறும் webview அல்லது libRocket மாதிரியான ஒன்றோடு நிறுத்தியிருந்தால், அது இன்னொரு UI எஞ்சின், அவ்வளவுதான்; மற்ற வேலைகளுக்குப் பக்கத்திலேயே இன்னொரு UI சிஸ்டம் கடைசியில் தேவைப்பட்டிருக்கும்.

ஆக - இங்கே வந்து நிற்கிறோம். உங்கள் கேமுக்கோ ஆப்புக்கோ தேவைப்படும் கடைசி UI சிஸ்டத்தை உருவாக்க முயலப் போகிறேன். டீபக் UI வேண்டுமா? நான் பார்த்துக்கறேன். 3D மினிமேப்? நான் பார்த்துக்கறேன். அசத்தலான, ஸ்டைலான UI? நான் பார்த்துக்கறேன். எங்கேயும் ஓட வேண்டுமா? நான் பார்த்துக்கறேன். வேகம்? நான் பார்த்துக்கறேன். உலகின் எல்லா மொழிகளுக்கும் இயங்க வேண்டுமா? நான் பார்த்துக்கறேன். உள்ளேயே வலுவான டீபக் கருவிகள், விட்ஜெட் ரிஃப்ளெக்டர், ஸ்டைல் டீபக்கர், ஃப்ரேம்களை டீபக் செய்ய டைம்லைன் ரெக்கார்டர் எல்லாம் வேண்டுமா? நான் பார்த்துக்கறேன். எம்பெடெட் கருவிகளுக்கான UI? இ-புக் ரீடர்? VR? கார்களுக்கான UI? நான் பார்த்துக்கறேன்.

வாருங்கள் - என்னோடு சேருங்கள், UI-ஐ நிரந்தரமாக *Ruin* செய்வோம்.

இருங்கள், இன்னும் ஒன்று - UI-இல் போய்ச் சரிசெய்யாதீர்கள், *Ruin* செய்துவிடுங்கள்.

**புதியவை**, படங்களில். மிகப் புதிய மூன்று, மேலும் [எல்லா வெளியீட்டுக் குறிப்புகளும்](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## ஏன் Ruin

HUD, டீபக் பேனல்கள், எடிட்டர், ஆப் எல்லாவற்றுக்கும் ஒரே UI சிஸ்டம், நீங்கள் எங்கே வெளியிட்டாலும்:

| | எங்கெல்லாம் ஓடும் |
|---|---|
| 🖥️ **கணினிகள்** | Windows, macOS, Linux, மேலும் கியோஸ்க்குகளுக்கும் இன்ஸ்டாலர்களுக்கும் [டெஸ்க்டாப்பே இல்லாத Linux](../../examples/installer/README.md) |
| 📱 **ஃபோன்களும் டேப்லெட்களும்** | [Android](../../docs/guide.md#an-android-app), [iOS](../../docs/guide.md#an-ios-app), சிஸ்டத்தின் சொந்த கீபோர்டு, கிளிப்போர்டு, ஃபான்ட்கள், எழுத்தளவு ஆகியவற்றோடு; [HarmonyOS](../../examples/harmony/README.md), இப்போதைக்கு கிளிப்போர்டு தவிர மற்ற எல்லாவற்றோடும்; Phosh அல்லது Plasma Mobile கொண்ட, [Linux-ஐயே இயக்கும் ஃபோன்களும்](../../examples/linux-phone/README.md) |
| 🌐 **வெப்** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), WebGPU அல்லது WebGL 2 மேல், இரண்டும் இல்லையென்றால் CPU-வில்; மேலும் Cloud Phone சர்வர்களிலிருந்து ஆப்களைப் பெறும் [பட்டன் ஃபோன்கள்](../../examples/cloud-phone/README.md) |
| 🎮 **கேம் எஞ்சின்கள்** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md), அல்லது [உங்கள் சொந்த எஞ்சின்](../../docs/engines.md), Rust அல்லது C-இலிருந்து |
| 📺 **டிவிகள்** | [Android TV, Google TV](../../examples/tv/README.md), [Apple TV](../../examples/tv/README.md#on-an-apple-tv), சோஃபாவிலிருந்து, ரிமோட்டால் |
| 📖 **மின்-வாசிப்பான்கள்** | [reMarkable, Kobo](../../examples/ereader/README.md), தொடுதலால், அவற்றின் மையின் 16 சாம்பல் நிறங்களில் |
| ⌚ **கடிகாரங்களும் கார்களும்** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md), [Android Automotive](../../examples/car/README.md), தொடுதலாலோ, கடிகாரத்தின் கிரவுனாலோ, காரின் சொந்தக் குமிழாலோ |
| 🥽 **ஹெட்செட்கள்** | [பிரவுசரில் VR](../../docs/guide.md#in-a-headset), கன்ட்ரோலர், கை அல்லது தலையைத் திருப்பி, மேலும் [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro)-வில் ஒரு விண்டோவில் iPad ஆப், கண்களாலும் விரல் சிட்டிகையாலும் |
| 👓 **ஸ்மார்ட் கண்ணாடிகள்** | [Meta Ray-Ban Display, Even Realities G2](../../examples/glasses/README.md), பின்னால் எதுவும் இல்லாத மெல்லிய ஒளிக் கோடுகளில், ஸ்வைப்பாலும் விரல்களைச் சேர்ப்பதாலோ தட்டுவதாலோ |
| 🎹 **ஆடியோ ப்ளக்இன்கள்** | [VST3, CLAP](../../examples/audio-plugin/README.md), இசை ஆப்பின் சொந்த விண்டோவிலேயே, ப்ளக்இனின் அளவுருக்களோடு இணைந்த குமிழ்களோடு |
| 📟 **டெர்மினல்கள்** | [எழுத்துகளாக](../../examples/terminal/README.md), அல்லது டெர்மினல் படங்களைக் காட்டினால் உண்மையான பிக்சல்களாக, SSH வழியாகவும் |
| 👾 **கையடக்க கன்சோல்கள்** | [Nintendo DS](../../examples/nds/README.md), ஒவ்வொரு திரையிலும் ஒரு பக்கமும் ஸ்டைலஸும் கொண்டு; [Nintendo 3DS](../../examples/3ds/README.md), மேல் திரையில் உண்மையான ஆழத்தோடு; [PS Vita](../../examples/vita/README.md), தொடுதலாலும் பட்டன்களாலும்; [PSP](../../examples/psp/README.md); மேலும் [Anbernic-உம் Linux ஓடும் மற்றவையும்](../../examples/handheld/README.md), அவற்றின் பட்டன்களாலேயே, டெஸ்க்டாப்பும் GPU-வும் இல்லாமல் |
| 🎛️ **Stream Deck** | [அதன் எல்லா விசைகளுக்கும் பின்னால் ஒரே பக்கம்](../../examples/streamdeck/README.md), அதனால் அதில் உள்ளது விசைக்கு விசை தொடர்ந்து செல்லும்; மாறியது மட்டுமே USB வழியாக அனுப்பப்படும் |
| 🕹️ **குட்டிப் பொருட்கள்** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md), மேலும் மின்னணுக் காகிதம், [பேட்டரியில் உறங்கியபடி](../../examples/epaper/README.md) அல்லது [விரலுக்கு அடியில்](../../examples/papers3/README.md): பக்கம் முன்கூட்டியே கம்பைல் செய்யப்படுகிறது, முழு ப்ரோகிராமும் 46 முதல் 240 KB வரைதான் |

ஃபோன் ஆப்கள், டிவிகள், மின்-வாசிப்பான்கள், கடிகாரங்கள், கார்கள், ஹெட்செட்கள், ஸ்மார்ட் கண்ணாடிகள், கையடக்க கன்சோல்கள், Stream Deck, குட்டிப் பொருட்கள் எல்லாம் இதுவரை எமுலேட்டர்களிலும் சிமுலேட்டர்களிலும் மட்டுமே ஓடியுள்ளன; பட்டன் ஃபோன்கள் அவற்றைப் போல் அமைத்த பிரவுசரில் மட்டுமே; உண்மையான கேம்பேடையோ Steam Deck-ஐயோ இன்னும் யாரும் முயன்று பார்க்கவில்லை. உங்களிடம் இருக்கிறதா? [எப்படி இருந்தது என்று சொல்லுங்கள்](#tried-by-humans).

- ✍️ **எழுத மூன்று வழிகள், விரும்பியபடி கலக்கலாம்.** திரைகளுக்கும் மெனுக்களுக்கும் HTML, CSS; டீபக் பேனல்களுக்கும் கருவிகளுக்கும் immediate mode; ஆப்களுக்கு, கம்பைலின்போதே சரிபார்க்கப்படும் `ui!` மேக்ரோவோடு retained விட்ஜெட்கள்.
- 🔗 **உங்கள் கோடை அழைக்கும் மார்க்அப்.** `{money(gold)}` ஒரு மதிப்பைக் காட்டும், `{if ready}…{/if}` எது தோன்ற வேண்டும் என்று தேர்ந்தெடுக்கும், `on:activated="{buy(item.id)}"` உங்கள் ஹேண்ட்லரை அழைக்கும், Rust, C, C#, Lua, Python, Godot அல்லது ஒரு ஸ்கிரிப்டில் ([எப்படி](../../docs/binding.md)).
- 📐 **வெப்பின் சொந்தத் தரநிலைகளின்படி லேஅவுட்.** Flexbox, கிரிட், ஃப்ளோட், பொசிஷனிங், வரிக்குள் வரும் எழுத்து, எல்லாம் பிரவுசர் தயாரிப்பாளர்கள் பகிரும் சோதனைகளால் அளக்கப்படுகின்றன. JavaScript தேவையில்லாத 21,317 CSS சோதனைகளில் கிட்டத்தட்ட முக்கால் பங்கில் Ruin தேர்ச்சி பெறுகிறது ([அவை எதையெல்லாம் சோதிக்கின்றன](#web-standards)).
- ⚡ **வேகம், ஒவ்வொரு ஃப்ரேமிலும் வேகம்.** ஒரு மாற்றம் எட்டும் பகுதி மட்டுமே மீண்டும் ஸ்டைல் பெறும், அடுக்கப்படும், வரையப்படும். ட்ரான்சிஷன்கள், கீஃப்ரேம்கள், 3D திருப்பங்கள் GPU-வின் கடிகாரத்தில் ஓடுகின்றன, எதையும் மீண்டும் அடுக்க வேண்டியதில்லை. எதுவும் நடக்காத ஃப்ரேமுக்கு ஒரு மைக்ரோ விநாடிகூட ஆகாது.
- 🎮 **கேம்களுக்காக உருவானது.** Ruin-இன் சொந்த விண்டோ [கேம்பேட்களைப் படிக்கும்](../../docs/guide.md#gamepads-in-the-window), வீரர் கையில் இருக்கும் கேம்பேடின் [பட்டன்களைப்](../../docs/input.md#pictures-of-the-buttons) பக்கங்கள் காட்டும். பிரிந்த திரையில் ஒவ்வொரு வீரருக்கும் தனி எழுத்துக் கர்சரும் திரைக் கீபோர்டும் கிடைக்கும், Steam Deck-க்கு மிகச் சிறியதாக இருக்கும் எழுத்தை `ruin check --deck` கண்டுபிடிக்கும். உங்கள் எஞ்சினில் Ruin உங்கள் ஜாப் சிஸ்டத்தையும் உங்கள் ரெண்டரரையும் பயன்படுத்தலாம்.
- 🛰️ **உலகுக்குள்ளேயே நிற்கும் UI.** [macroquad தவிர மேலே உள்ள எல்லா எஞ்சின்களிலும்](../../docs/world.md) ஒரு பக்கம் 3D காட்சிக்குள் தொங்கலாம், இடையில் டெக்ஸ்ச்சர் ஏதுமின்றி நேராக அதன் ஃப்ரேமுக்குள்ளேயே வரையப்படும்: எந்தத் தொலைவிலிருந்தும் கூர்மையாக, படிப்பவரைச் சுற்றி வளைந்து, அடுக்குகள் அதிலிருந்து எழுந்து நிற்க, கேமின் பொருட்கள் அதற்கு முன்னால் வரலாம். Unreal-இல் அதன் நெம்புகோலோ அளவுமானியோ [அங்கேயே உள்ள உண்மையான ஒன்றாக](../../examples/unreal/README.md#controls-the-game-draws) இருக்கலாம்: [Cold Berth](../../examples/unreal/README.md#cold-berth) வேறு HUD எதுவுமே இல்லாத ஒரு கேம்.
- 🏠 **எந்த சிஸ்டத்திலும் சொந்த வீடு போல.** `ruin:native` என்ற ஒரே ஸ்டைல், ஓடும் இடத்துக்கேற்ப Windows 11, macOS, GNOME, KDE, iOS அல்லது Android போலத் தோன்றும், பயனரின் டார்க் மோடையும் பின்பற்றும். கணினிகளில் Ruin விண்டோவில் உள்ள பக்கத்தை ஸ்கிரீன் ரீடர்கள் படிக்கும், வெப்பிலும் படிக்கும். அல்லது சிஸ்டத்தைக் கண்டுகொள்ளாமல், வேறெதையும் போல் இல்லாத தோற்றத்தைக் கொடுங்கள்.
- 🔌 **GPU தேவையில்லை.** Ruin-இன் CPU ரெண்டரரும் அதே பக்கங்களை வரைகிறது, GPU ரெண்டரரைப் போலவே மாறியதை மட்டும் மீண்டும் வரைகிறது. GPU கோடு இல்லாமல் பில்ட் செய்தால் எம்பெடெட் Linux கருவிகளுக்கும் ஏற்றது: கியோஸ்க்குகள், கட்டுப்பாட்டுப் பேனல்கள், சிறு போர்டுகள்.
- 🌍 **உண்மையான எழுத்து.** சரியான வடிவில் எழுத்து, அதே ஸ்டைல் ஷீட்டிலிருந்து வலமிருந்து இடமாகச் செல்லும் பக்கங்கள், வண்ண இமோஜி, கணிதம், எந்த அளவிலும் கூர்மையாக இருக்கும் MSDF எழுத்து, எல்லா மொழியிலும் தன் பெட்டிக்குள் அடங்கச் சுருங்கவோ வளரவோ செய்யும் எழுத்து.
- ✨ **சுவையான விஷயங்கள்.** பின்னணி மங்கல், ஃபில்டர்கள், 3D ட்ரான்ஸ்ஃபார்ம்கள், 3D வியூக்கள், பட எல்லைகள், SVG, Lottie, கிரேடியன்ட்கள், Rust-இல் எழுதி CSS-இலிருந்து அமைக்கும் உங்கள் சொந்த GPU எஃபெக்ட்கள், டாக்கிங், 100,000 வரிசைகள் கொண்ட வர்ச்சுவலைஸ்டு டேபிள்கள், இழுத்துப் போடுதல்.
- 🔍 **இன்ஸ்பெக்டரும் ஃப்ரேம் டீபக்கரும் உள்ளேயே.** Ruin விண்டோவிலோ, மேலே உள்ள எந்த எஞ்சினிலும் உங்கள் கேமுக்குள்ளோ Ctrl+Shift+W அழுத்தி, ஒரு எலிமென்ட்டைத் தேர்ந்தெடுத்து, அதன் ஸ்டைல்கள், அனிமேஷன்கள், அதை உருவாக்கிய மார்க்அப் அல்லது கோடு வரியைப் பாருங்கள். ஒரு தடங்கலைச் சுற்றியுள்ள ஃப்ரேம்களைப் பதிவு செய்து, பின்னோக்கிச் சென்று ஒவ்வொன்றும் எவ்வளவு செலவானது என்று பாருங்கள், அல்லது ஒரு ஃப்ரேமைப் பிடித்து ஒவ்வொரு வரைதலாக மீண்டும் ஓட்டிப் பாருங்கள். ஒரு சிறிய செயல்திறன் ஓவர்லே கடைசி 120 ஃப்ரேம்களைக் காட்டி, கடைசி மறுகட்டமைப்புக்குக் காரணமான எலிமென்ட்டின் பெயரைச் சொல்லும்; சேமித்த ஃப்ரேமையோ பதிவையோ `ruin capture` பிறகு படிக்கும் ([எப்படி](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## எப்படி இயங்குகிறது, ஒரு பட்டன் சொல்லும் கதை

<a href="https://azazel-labs.github.io/Ruin/film/#lang=ta"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ படத்தை ஓட்டுங்கள்**](https://azazel-labs.github.io/Ruin/film/#lang=ta): ஒரு பட்டன் மார்க்அப்பிலிருந்து பிக்சல்களாக எப்படி ஆகிறது, ஒரு கிளிக் எப்படிப் பக்கத்துக்குத் திரும்பி வருகிறது என்பதைப் பற்றி இருபத்தொன்பது நிமிடங்கள். இது வீடியோ அல்ல. நீங்கள் பார்க்கப் பார்க்க Ruin ஒவ்வொரு ஃப்ரேமையும் வரைகிறது; படம், அதன் கதைசொல்லி, ஒலிகள், பிளேயர் எல்லாம் வேறெதுவும் தேவைப்படாத [ஒரே HTML ஃபைல்](../../examples/film/player).

<a id="see-it-in-action"></a>

## இயங்குவதைப் பாருங்கள்

கீழே உள்ள ஒவ்வொரு கிளிப்பிலும் Ruin தன்னைத் தானே வரைகிறது: ஒரு பக்கமோ Rust ஆப்போ, பயனர் செய்வது போலவே மவுஸ், விசைகள், டைப்பிங் மூலம் இயக்கப்பட்டு, ஃப்ரேம் ஃப்ரேமாகப் பதிவு செய்யப்பட்டது.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>CSS விதிகளின்படி லேஅவுட்</b>: flex மடிதல், கிரிட்கள், எழுத்து, எல்லாம் ஒவ்வொரு அகலத்திலும் மீண்டும் அடுக்கப்படும் (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>இடத்துக்கேற்ப மாறும் கிரிட்கள்</b>: மீடியா க்வெரிகள், ஸ்பேன்கள், <code>order</code> ஆகியவை ஓடிக்கொண்டிருக்கும் ஒரு டாஷ்போர்டை நான்கு நெடுவரிசைகளிலிருந்து ஒன்றுக்குக் கொண்டுவரும், அதன் பட்டைகள் முழு நேரமும் GPU-வில் அசைந்துகொண்டே இருக்கும் (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
immediate mode-இல் <b>100,000 வரிசைகள்</b>, ஒரு நேரத்தில் ஒரு திரை அளவு மட்டுமே கட்டப்படும்: வரிசைப்படுத்துங்கள், நெடுவரிசை அளவை மாற்றுங்கள், வடிகட்டுங்கள், தேர்ந்தெடுங்கள் (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>ஒருபோதும் சும்மா இருக்காத கேம் HUD</b>: பட்டைகள், கூல்டவுன்கள், 2,400 புள்ளிகள் கொண்ட ரேடார், எதிரிகள், சேத எண்கள், ஆப் ஒவ்வொரு ஃப்ரேமிலும் Ruin-இன் வேகமான பாதைகளில் எழுதும் ஆயிரக்கணக்கான எலிமென்ட்கள், அம்பு விசைகளாலோ d-pad-ஆலோ இயங்கும் இடைநிறுத்த மெனு, எல்லாம் கேம் தானே ஒரு canvas-இல் ஒரே ஷேடர் பாஸில் வரையும் உலகின் மேல் (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>ஒரே நேரத்தில் 14,400 அனிமேஷன்கள்</b>: 4,800 ஓடுகள் GPU-வின் கடிகாரத்தில் சுழன்று, நிறம் மாறி, மங்குகின்றன; அவை ஓடும்போது எதுவும் மீண்டும் அடுக்கப்படுவதில்லை (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ நேரலை</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>ஃபீல்டுகளும் ஃபோகஸும்</b>: மவுஸைக் கொண்டுவருதல், அழுத்துதல், டைப் செய்தல், Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ நேரலை</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>ஒரு கேம் மெனு</b>, மவுஸாலும் விசைகளாலும், கேம்பேடின் d-pad செய்வது போலவே (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ நேரலை</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>இழுத்துப் போடுதல்</b>, கோடு ஏதுமின்றி: <code>draggable</code>, <code>dropzone</code>, <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ நேரலை</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>எல்லா கன்ட்ரோல்களும்</b>, டோக்கன்களின் ஒரே ஸ்டைல் ஷீட் (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
அதே ஸ்டைல் ஷீட்டிலிருந்து <b>வலமிருந்து இடம்</b>: தர்க்கரீதியான பண்புகள் (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) <code>direction</code>-ஐப் பின்பற்றும், அரபு எழுத்து சரியான வடிவும் வரிசையும் பெறும் (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>நவீன CSS, கோடு இல்லை</b>: எது டிக் செய்யப்பட்டுள்ளது என்பதைப் பொறுத்து <code>:has(input:checked)</code> ஒவ்வொரு கார்டையும் எண்ணிக்கையையும் பட்டனையும் ஸ்டைல் செய்கிறது, ஒவ்வொரு நிறமும் <code>oklch()</code> அல்லது அதிலிருந்து <code>color-mix()</code>, சார்பு நிறங்கள் மூலம் பிறந்தது, விதிகள் ஒன்றுக்குள் ஒன்றாக எழுதப்பட்டவை (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>கன்டெய்னர் க்வெரிகள்</b>: ஒரே யூனிட் கார்டு, மூன்று லேஅவுட்கள்; விண்டோவின் அகலத்தை அல்ல, கார்டு இருக்கும் பேனலின் அகலத்தைப் பார்த்து <code>@container</code> ஒவ்வொன்றையும் தேர்ந்தெடுக்கும்; ஒரு செக்பாக்ஸ் மீதான <code>:has()</code> திறந்து மூடும் மடிப்பு, <code>width</code> ட்ரான்சிஷனோடு பட்டியலை நகர்த்தும், நகரும்போதே கார்டுகள் லேஅவுட்டை மாற்றிக்கொள்ளும் (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Flex ட்ரான்சிஷன்கள்</b>: <code>drop-shadow</code> ஒளியோடு கூடிய இன்லைன் SVG நிழலுருவங்களின் ஹீரோ தேர்வுத் திரை; மவுஸ் மேலே வந்தால் <code>flex-grow</code> மெதுவாக மாறும், ஒவ்வொரு பேனலும் அகலமாகும்போதே தன் பெயரை <code>cqi</code> அலகுகளால் பெரிதாக்கி, <code>@container</code> மூலம் தன் புள்ளிவிவரங்களைக் காட்டும்; ஹீரோவைத் தேர்வது ஒரு ரேடியோவும் <code>:has()</code>-உம்தான், கோடு இல்லை (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>லேஅவுட் ட்ரான்சிஷன்கள்</b>: ஒவ்வொரு வரிசைமுறையிலும் தன் இடத்தை ஒவ்வொரு வரியும் ஒரு கஸ்டம் பண்பாக வைத்திருக்கும், தேர்ந்தெடுத்த வரிசைமுறையை அதன் <code>top</code> பின்பற்றும்; <code>top</code> மெதுவாக மாறுவதால் பக்கம் ஒவ்வொரு ஃப்ரேமிலும் மீண்டும் அடுக்கப்பட்டு, வரிகள் தம் புதிய இடங்களுக்கு வழுக்கிச் செல்லும்; ஒரு ரேடியோவும் <code>:has()</code>-உம் போதும், கோடு இல்லை (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>பேட் மூலம் நகர்தல்</b>: <code>navkeys="dpad"</code> மேல், கீழ் விசைகளால் அமைப்புகளின் பட்டியலில் நடக்கும், இடம், வலம் விசைகளை எடுத்துக்கொள்ளும் ஸ்லைடர்கள், ரேடியோ பட்டன்கள், ஒரு டிராப்-டவுனைக் கடந்து; Enter ஒரு சுவிட்சை மாற்றும்; முன்னோட்டமும் உதவிக் குறிப்பும் <code>:has()</code> மூலம் பதிலளிக்கும், கோடு இல்லாமலே (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>பிரிந்த திரையில் கீபோர்டுகள்</b>: நான்கு வீரர்கள் தத்தம் பேட், திரைக் கீபோர்டு மூலம் தத்தம் சேமிப்பில் தேடுகிறார்கள், QWERTY, AZERTY, A முதல் Z வரையிலான கிரிட், d-pad-க்காக அடுக்கிய கிரிட் ஆகியவற்றில், எல்லாம் ஒரே நேரத்தில், சிஸ்டம் கீபோர்டு இல்லாமல்; ஒவ்வொரு கீபோர்டும் தன் வீரரின் பகுதிக்குள்ளேயே இருக்கும் (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>ஆங்கர் பொசிஷனிங்</b>: ஒவ்வொரு டூல்டிப்பும் மெனுவும் <code>position-area</code> மூலம் தன் இடத்தை ஒட்டி வைக்கப்படும், ஓரங்களில் <code>position-try-fallbacks</code> மூலம் மறுபக்கம் திரும்பும்; பதிவேடு ஸ்க்ரோல் ஆகும்போது ஒரு குறிச்சீட்டு தான் குறிக்கும் பணியோடு சேர்ந்தே செல்லும், பணி கண்ணிலிருந்து மறைந்ததும் <code>position-visibility</code> அதை மறைக்கும், கோடு இல்லாமலே (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
எந்த மொழியிலும் <b>பொருந்தும் எழுத்து</b>: <code>text-fit: shrink</code> ஒவ்வொரு லேபிளையும் அதன் பட்டனுக்குள் அடங்கும் அளவுக்கு மட்டும் சிறிதாக்கும், <code>text-fit: grow</code> தலைப்பை அதன் அகலம் அளவுக்குப் பெரிதாக்கும், Ruin-இன் சொந்த <code>text-fit: shrink box</code> குறிப்பை அதன் பெட்டிக்குப் பொருந்தும் அளவில் மீண்டும் மடிக்கும் (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ நேரலை</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Immediate mode</b>, ImGui எழுதுவது போலவே (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ நேரலை</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Retained விட்ஜெட்கள்</b>, <code>ui!</code> மேக்ரோவோடும் டேட்டா பைண்டிங்கோடும் (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ நேரலை</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
immediate mode-இல் <b>ஒரு கேம் எடிட்டர்</b>: ட்ரீ, டிராப்-டவுன்கள், மெனுக்கள், <a href="../../docs/properties.md">ஒரு struct-இலிருந்து</a> கட்டப்பட்ட இன்ஸ்பெக்டர் (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ நேரலை</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
GPU-வின் கடிகாரத்தில் <b>கீஃப்ரேம்களும் ட்ரான்சிஷன்களும்</b>, எதுவும் மீண்டும் அடுக்கப்படாது (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>பதிவு செய்த கஸ்டம் பண்புகள்</b> (<code>@property</code>) ட்ரான்சிஷன்களிலும் அனிமேஷன்களிலும் மாறும், எனவே கிரேடியன்ட்டின் கோணமோ வளையத்தின் முன்னேற்றமோ சீராக நகரும் (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
பெர்ஸ்பெக்டிவில் <b>3D ட்ரான்ஸ்ஃபார்ம்கள்</b>, மறுபக்கம் திரும்பிய முகங்கள் மறைந்துவிடும் (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>பெர்ஸ்பெக்டிவ்</b>: 3D-இல் திருப்பிய ஒவ்வொரு அட்டையும் நேராக அதன் ப்ரொஜெக்ஷன் வழியாகவே வரையப்படுகிறது, எனவே தலைப்புகளும் ஓவியங்களும் எல்லா ஆழத்திலும் கூர்மையாக இருக்கும்; ஒவ்வொன்றும் எங்கே திரும்பும் என்பது, தேர்ந்தெடுத்த அட்டைக்குப் பக்கத்தில் அது எங்கே இருக்கிறது என்பதைப் பொறுத்தது, <code>:has()</code> மற்றும் உடன்பிறப்பு காம்பினேட்டர்கள் மூலம்; <code>transform</code> ட்ரான்சிஷனோடு அவை அங்கே வழுக்கிச் செல்லும் (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D வியூக்கள்</b>: ஒரு எலிமென்ட்டின் பெட்டிக்குத் தனி கேமரா கிடைக்கும், சில வரி Rust ஒவ்வொரு ஃப்ரேமிலும் அதில் வளையங்கள், வில்கள், வட்டுகள், அம்புகளை வரையும், எந்தக் கோணத்திலும் துல்லியமான ப்ரொஜெக்ஷனோடு; கிளிக் செய்தால் அடியில் உள்ள வடிவம் தேர்வாகும், அழைப்புப் பெயர்கள் காட்சியின் புள்ளிகளில் குத்தி வைத்த சாதாரண மார்க்அப் (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>ஒளி படும் கோளங்களும் கேப்ஸ்யூல்களும்</b>: 3D வியூவில் ஒரு கோளம் என்பது அதன் துல்லியமான வெளிக்கோடு, ஒரே விளக்கிலிருந்து நிழலூட்டும் கிரேடியன்ட்டால் நிரப்பப்பட்டது, பளபளப்பும் உட்பட; கேப்ஸ்யூல் ஒரு தண்டு போலக் குறுக்காக நிழல் பெறும்; ஒரு சிறிய Rust ஆப் காஃபினின் அணுக்களையும் பிணைப்புகளையும் பின்னிருந்து முன்னாக வரிசைப்படுத்தி ஒவ்வொரு ஃப்ரேமிலும் வரைகிறது, தேர்ந்தெடுத்த அணுவின் மேல் உள்ள லேபிள் அதில் குத்தி வைத்த மார்க்அப் (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>ஒரு முழுத் தீவும் ஒரே வரைபடமாக</b>: ஒரே 3D வியூ கடற்கரையிலிருந்து தெருக்கள் வரை செல்லும், இடையில் லோடிங் எதுவும் இல்லை. ஒரு Rust ஆப் தீவை உருவாக்கி, GPU வைத்துக்கொள்ளும் மாடல்களாகக் கொடுக்கிறது, தொலைவில் கரடுமுரடானவை, அருகில் நுணுக்கமானவை; பெயர்களும் ஐகான்களும் நிலத்தில் குத்தி வைத்த மார்க்அப், ஒன்றுக்கொன்று இடம் விடும்; தவறான திருப்பம் எடுத்தால் வழிகாட்டி வேறு வழியைக் கண்டுபிடிக்கும். மவுஸ், விரல்கள், கேம்பேட் எதுவாலும் இயக்கலாம் (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>தோண்டக்கூடிய நிலம்</b>: 3D வியூவில் வோக்ஸல் நிலப்பரப்பு, அதன் மேற்பரப்பு marching cubes மூலம் கண்டறியப்படுகிறது, அதனால் குகைகளும் தொங்குபாறைகளும் உண்டு, இருந்தும் வழவழப்பாகவே இருக்கும். தோண்டுதல், கட்டுதல், வழவழப்பாக்குதல் ஆகியவை தொட்ட பகுதியை மட்டுமே மீண்டும் உருவாக்கும் (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>அசையாமல் நிற்கும் பொருள் லேபிள்கள்</b>: ஒவ்வொரு பெயரும் ஒரு பட்டன்; பொருள் விழும்போது ஆப் அதை உருவாக்கி, 3D வியூவில் அதன் மேல் வைக்கிறது. அது அருகிலுள்ள காலி இடத்தை எடுத்துக்கொண்டு, கேமரா ஹீரோவைப் பின்தொடர்ந்தாலும் அங்கேயே இருக்கும்; ஒரு பொருளை எடுத்தால் வேறெந்தப் பெயரும் நகராது. இடம் தேரும் கோடு தனியாக ஒரு சிறிய ஃபைல், எடுத்துப் பயன்படுத்திக்கொள்ளலாம் (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>டைப் ஆகி விரியும் ஒரு விஷுவல் நாவல்</b>: ஒவ்வொரு எழுத்தும் தனக்கேயான அனிமேஷன் தாமதத்தில் தோன்றும், எனவே டைப் ஆகும் வரிக்குக் கடிகாரத்தைத் தவிர வேறு செலவில்லை; டைப்பிங் குறிப்பிட்ட சொல்லை எட்டும்போது கதாபாத்திரங்கள் எதிர்வினை காட்டுவார்கள். கதையும் மார்க்அப்தான், ஆங்கிலம், ஜெர்மன், அரபு மொழிகளில், தேர்ந்தெடுக்கப் பதில்களும் இரண்டு முடிவுகளும் உண்டு; ஒரு சிறிய Rust ஆப் அதைப் படிக்கிறது (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>மறைந்த கோடுகள், மங்கலாக</b>: 3D வியூவில் நிரப்பிய கோளங்களும் கேப்ஸ்யூல்களும் தமக்குப் பின்னால் உள்ள கோடுகளை மறைக்கும்; ஒவ்வொரு கோடும் வளையமும் சுற்றுப்பாதையும் பார்வையிலிருந்து மறையும் இடத்தில் Ruin அதைப் பிரித்து, அந்தப் பகுதியை மங்கலாக வரையும்; எனவே கோளின் மறுபக்கமும் அதன் பின்னால் செல்லும் சுற்றுப்பாதைகளும் அப்போதும் புரியும்; நிலவுகளின் பெயர்கள் 3D-இல் வைத்த எழுத்து (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Clip-path வடிவங்கள்</b>: <code>polygon()</code>, <code>circle()</code>, <code>inset()</code> ஆகியவை ஷேடரில் ஒவ்வொரு பிக்சலுக்கும் துல்லியமாகக் கணக்கிடப்படுகின்றன, எந்த அளவிலும் கூர்மை, மாஸ்க் எதுவும் இல்லை; சின்னத்தின் பன்னிரண்டு புள்ளிகளும் பதிவு செய்த கஸ்டம் பண்புகளில் இருப்பதால், ட்ரான்சிஷன் மூலம் வடிவத்திலிருந்து வடிவத்துக்கு உருமாறும் (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>டாக்கிங்</b>: ஒரு டேபைப் பேனலின் ஓரத்துக்கு இழுத்தால் பேனல் பிரியும், அதன் டேப்களுக்கு இடையில் விட்டால் அங்கே அடுக்கப்படும், தன் சொந்தப் பேனலுக்குள் விட்டால் நகர்த்தவும் அளவு மாற்றவும் கூடிய விண்டோவில் மிதக்கும்; லேஅவுட் என்பது ஆப் வைத்துக்கொண்டு ஒரு வரி எழுத்தாகச் சேமிக்கும் ஒரு மதிப்பு (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>விட்ஜெட் இன்ஸ்பெக்டர்</b>: எந்த Ruin விண்டோவிலும் Ctrl+Shift+W, அல்லது C API மூலம் ஒரு கேமின் விண்டோவில். ஒரு எலிமென்ட்டைத் தேர்ந்தெடுத்து அதன் பெட்டி, எங்கே எழுதப்பட்டது, அதன் ஸ்டைல்கள், கேஸ்கேட், அனிமேஷன்களைப் பாருங்கள், ஓரத்தில் பொருத்தியோ, நகர்த்தவும் அளவு மாற்றவும் கூடிய மிதக்கும் விண்டோவாகவோ (<a href="../../docs/inspector.md">ஆய்வு</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>உங்கள் கோடு அதற்குத் தெரியும்.</b> Rust அல்லது C-இல் கட்டிய UI-இல், ஒவ்வொரு விட்ஜெட்டையும் கட்டிய வரியை இன்ஸ்பெக்டர் காட்டும். ஆப்பின் மேல் சுட்டினால் அது பின்தொடரும்; ஒரு வரியைக் கிளிக் செய்தால் உங்கள் எடிட்டரில் திறக்கும், அல்லது அந்த வரியால் வடிகட்டி அது கட்டிய அனைத்தையும் கண்டுபிடியுங்கள் (<a href="../../docs/inspector.md#where-code-built-a-widget">கோடு இடங்கள்</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>சுவைகள்</b>: ஒரே அழைப்பு எல்லா கன்ட்ரோல்களின் தோற்றத்தையும் மாற்றும், நெருக்கமான எடிட்டர் முதல் காட்சியின் மேல் நிற்கும் கேம் HUD வரை (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ நேரலை</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
<b>Lottie</b> அனிமேஷன்கள், ஒரு எலிமென்ட்டாக (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ நேரலை</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>பின்னணி ஃபில்டர்கள்</b>: அனிமேஷனோடு மங்கலும் நிறச்செறிவும் (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Rust-இல் எழுதிய எஃபெக்ட்கள்</b>, பெயரால் பதிவு செய்து CSS-இலிருந்து அமைக்கப்படும்: <code>effect: lightning</code>, நிறம், எண்ணிக்கை, எட்டும் தூரம் ஆகியவற்றுக்கு ட்ரான்சிஷன்கள் சீராக மாற்றும் கஸ்டம் பண்புகளோடு (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ நேரலை</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>பிளென்ட் மோடுகள்</b>: CSS-இன் <code>mix-blend-mode</code>-இல் உள்ள பதினாறும், multiply முதல் luminosity வரை, GPU-விலும் CPU-விலும் ஒரே மாதிரி (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ நேரலை</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## உங்கள் பாணியில் எழுதுங்கள்

இங்கே புதியவரா? [தொடங்குதல்](../../docs/start.md) பக்கத்தில் இவை ஒவ்வொன்றுக்கும் நகலெடுக்க ஒரு முழு ப்ரோகிராம் உள்ளது.

**HTML, CSS**, நீங்கள் திருத்தத் திருத்த மீண்டும் லோட் ஆகும், Ruin ஆதரிக்கும் இடங்களில் வெப் தரநிலை CSS-ஏ:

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

இதைப் பார்க்க, `menu.html` என்று சேமித்து, `ruin` கட்டளையால் திறக்கவும்; அதை [Rust](https://rustup.rs) 1.93 அல்லது அதற்குப் பிந்தைய பதிப்பு நிறுவும்:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Linux-இல் முதலில் libudev-இன் ஹெடர்களை நிறுவுங்கள் (`apt install libudev-dev`, அல்லது `dnf install systemd-devel`): விண்டோ அதன் மூலமே கேம்பேட்களைப் படிக்கிறது.

அல்லது [உங்கள் பிரவுசரிலேயே](https://azazel-labs.github.io/Ruin/playground/) ஒரு பக்கத்தைத் திருத்திப் பாருங்கள், எதையும் நிறுவ வேண்டாம். Rust ஆப்பில் அது ஒரே வரி:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Immediate mode**, Dear ImGui எழுதுவது போலவே. அதே UI-ஐக் கட்டும் ஃப்ரேம் எதையும் மாற்றாது:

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

உங்கள் டேட்டாவைப் பின்தொடரும் **retained விட்ஜெட்கள்**, தவறுகள் கம்பைலின்போதே பிடிபடும்:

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

## உங்கள் எஞ்சினில் சேருங்கள்

Unreal, Unity, Godot, Bevy, macroquad, Lumina ஆகியவற்றுக்கு [ஒவ்வொரு வெளியீட்டிலும்](https://github.com/Azazel-Labs/Ruin/releases/latest) டவுன்லோடு செய்ய ஒரு ப்ளக்இன் உண்டு: அதை அவிழ்த்து, உங்கள் கேமின் ஃபோல்டரைக் கொடுத்து அதன் `setup.bat` அல்லது `setup.sh`-ஐ ஓட்டுங்கள். தேவைப்பட்டால் அது Rust-ஐ நிறுவி, மூலக் கோடிலிருந்து பில்ட் செய்து, எஞ்சின் தேடும் இடத்தில் ப்ளக்இனை வைக்கும்.

- **Rust:** `ruin` என்ற ஒரே crate; விண்டோ, GPU ரெண்டரர், எழுதும் ஒவ்வொரு வழியும் ஒரு feature-க்குப் பின்னால். அவை இல்லாவிட்டால் GPU கோடோ விண்டோ கோடோ சிறிதும் கம்பைல் ஆகாது.
- **உங்கள் சொந்த ரெண்டரர்:** Ruin-இன் டிஸ்ப்ளே லிஸ்ட்டையோ ஒவ்வொரு ஃப்ரேமின் வித்தியாசத்தையோ படித்து, உங்கள் வழியில் வரையுங்கள்.
- **C, C++:** ஒரு லைப்ரரியை இணைத்து, ஒவ்வொரு ஃப்ரேமுக்கும் ஒரு முறை அழைத்து, அது தருவதை ஒரே ஷேடரால் வரையுங்கள், Dear ImGui-இல் செய்வது போலவே. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) தானாக உருவாக்கப்பட்டு CI-இல் சரிபார்க்கப்படுகிறது.
- **C#, Unity:** முழு C API-க்கும் P/Invoke பைண்டிங்குகள், ஹெடரோடு சேர்ந்தே உருவாக்கப்பட்டு CI-இல் சோதிக்கப்படுகின்றன ([ஆவணம்](../../docs/csharp.md)), மேலும் ஒரு பக்கத்தைக் காட்டும் Unity காம்பொனென்ட் ([எடுத்துக்காட்டு](../../examples/unity/README.md)).
- **Lua:** ஒரு சாதாரண Lua டேபிளைக் காட்டும் பக்கம், LuaJIT மற்றும் LÖVE-க்கு, முழு C API-இன் மேல் ([ஆவணம்](../../docs/lua.md)).
- **Swift:** ஒரு பக்கத்தின் எலிமென்ட், அதன் எல்லாவற்றையும் கொண்ட ஒரு மதிப்பாக, முழு C API-இன் மேல் ([ஆவணம்](../../docs/swift.md)), மேலும் ஒரு [Apple Watch ஆப்](../../examples/apple-watch/README.md).
- **Python:** சாதாரண list, dict, dataclass-களையே மதிப்புகளாகக் கொண்ட விண்டோக்களும் படங்களும், பக்கம் அழைப்பவற்றுக்கு டெக்கரேட்டர்களோடு ([ஆவணம்](../../docs/python.md)).
- **வேறு எந்த மொழியும்:** C API ஒரே JSON ஃபைலில் விவரிக்கப்பட்டுள்ளது, அதிலிருந்து ஒரு ராப்பரை உருவாக்குவதற்காகவே ([வழிகாட்டி](../../docs/other-languages.md)).
- **எழுத உங்களுக்கே உரிய வழி:** ஒவ்வொரு புதிய வடிவத்தையும் முந்தையதோடு ஒப்பிட்டுப் பொருத்துவது Rust-இலும் C-யிலும் எல்லோருக்கும் திறந்திருக்கிறது, எனவே ஒரு கேமுக்குச் சொந்த மொழி இருக்கலாம். மாதிரி, Lua கலந்த HTML மற்றும் CSS ([வழிகாட்டி](../../docs/front-ends.md)).
- **Godot 4:** Godot-இன் சொந்த `RenderingDevice` உங்கள் 3D காட்சியின் மேல் வரையும் ஒரு `RuinView` நோடு, C#-இல் அதே வேலை செய்யும் `RuinPage` ([எடுத்துக்காட்டு](../../examples/godot/README.md)).
- **Bevy 0.20:** ஒரு `RuinPage` காம்பொனென்ட், Bevy-இன் சொந்த GPU டிவைஸில் வரையப்படும், கிளிக்குகள் Bevy ஈவென்ட்களாக வரும் ([எடுத்துக்காட்டு](../../examples/bevy/README.md)).
- **Unreal Engine 5:** [Ferreal](https://github.com/Azazel-Labs/Ferreal) மூலம் Rust-இல் எழுதிய ஒரு `URuinView`, Unreal-இன் GPU-வில் Ruin-இன் சொந்த ஷேடரால் வரையப்படுகிறது ([எடுத்துக்காட்டு](../../examples/unreal/README.md)). C++ மட்டுமே உள்ள ப்ளக்இன் அதற்குப் பதிலாக முன்பே பில்ட் செய்த லைப்ரரியை எடுத்துக்கொள்ளும், அதற்கு Rust தேவையில்லை ([எப்படி](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** விண்டோவின் மேலோ ஓர் உலகுக்குள் நின்றோ இருக்கும் பக்கம், C API மூலம் ஒரு C++ எஞ்சினின் சொந்த Vulkan ரெண்டரர் வரைகிறது, ஷேடர்கள் Slang-இல் ([எடுத்துக்காட்டு](../../examples/lumina/README.md)).
- **macroquad 0.4:** உங்கள் கேம் லூப்பில் நீங்களே அப்டேட் செய்து வரையும் ஒரு `RuinPage`, கணினிகளிலும் பிரவுசர்களிலும் ஃபோன்களிலும் ([எடுத்துக்காட்டு](../../examples/macroquad/README.md)).
- **ஆடியோ ப்ளக்இன்கள்:** VST3 அல்லது CLAP ப்ளக்இனின் எடிட்டராக ஒரு பக்கம், இசை ஆப்பின் சொந்த விண்டோவிலேயே, ப்ளக்இனின் அளவுருக்களோடு இணைந்த குமிழ்களோடு ([எடுத்துக்காட்டு](../../examples/audio-plugin/README.md)).
- **எம்பெடெட் கருவிகள்:** X11 அல்லது Wayland உள்ள Linux-இல், `window-software` என்ற feature CPU மட்டுமே வரையும் விண்டோவைத் திறக்கும், பில்டில் wgpu இருக்காது. அதற்கு Rust-இன் ஸ்டாண்டர்டு லைப்ரரி தேவை, எனவே இது ஆபரேட்டிங் சிஸ்டம் ஓடும் போர்டுகளுக்கானது, வெறும் மைக்ரோகன்ட்ரோலர்களுக்கானது அல்ல. உங்கள் சொந்த GPU ஷேடர் வரையும் canvas-க்கு அப்போதும் GPU தேவை.
- **டெஸ்க்டாப் இல்லாத Linux:** ஓர் இன்ஸ்டாலர், கியோஸ்க் அல்லது கட்டுப்பாட்டுப் பேனல், X11 அல்லது Wayland இல்லாமல். `linux-console-kms` என்ற feature-ஓடு பக்கம் நேராகத் திரைக்கே செல்லும் (KMS), கீபோர்டு, மவுஸ், தொடுதிரையை Ruin தானே படிக்கும் ([எடுத்துக்காட்டு](../../examples/installer/README.md), [எப்படி](../../docs/guide.md#on-linux-without-a-desktop)). வேறு எங்கேயும், `ruin::paint::cpu::Renderer` மூலம் மெமரியில் வரைந்து, RGBA8 பிக்சல்களை உங்கள் திரைக்குக் காப்பி செய்யுங்கள்.
- **Linux ஓடும் ரெட்ரோ கையடக்க கன்சோல்கள்:** Anbernic போன்றவற்றுக்கான ஒரு கேம் லாஞ்சர், CPU நேராக கெர்னலின் ஃப்ரேம்பஃபரில் வரைகிறது, கன்சோலின் பட்டன்களாலேயே இயங்குகிறது. அவற்றின் ப்ராசஸர் கொண்ட ஒரு விர்ச்சுவல் மெஷின் ஒவ்வொரு இரவும் அதை ஓட்டுகிறது, உண்மையான ஒன்றில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/handheld/README.md)).
- **Linux ஃபோன்கள்:** Phosh அல்லது Plasma Mobile கொண்ட ஃபோனில் அதே விண்டோ, அந்த ஃபோனின் தோற்றத்தில், அதன் சொந்த கீபோர்டோடு. ஒவ்வொரு இரவும் விர்ச்சுவல் ஃபோன்களில் ஓடுகிறது, உண்மையான ஒன்றில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/linux-phone/README.md), [எப்படி](../../docs/guide.md#a-linux-phone-app)).
- **டெர்மினல்:** அதே பக்கம் எழுத்து, எல்லைக் கோடுகள், பிளாக் எழுத்துகளால் வரையப்படும், மவுஸோடு, SSH வழியாகவும், அல்லது டெர்மினல் படங்களைக் காட்டினால் உண்மையான பிக்சல்களில் ([எடுத்துக்காட்டு](../../examples/terminal/README.md), [எப்படி](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** பதினைந்து விசைகளுக்கும் பின்னால் ஒரே பக்கம், விசைகளுக்கு இடையே உள்ள பகுதி மறைந்திருக்கும், மாறியது மட்டுமே USB வழியாகச் செல்லும். செருகியிருப்பதாக Linux நம்பும் ஒரு விர்ச்சுவல் ஒன்றோடு ஓடுகிறது, உண்மையான ஒன்றில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/streamdeck/README.md)).
- **Nintendo DS:** ஒவ்வொரு திரையிலும் ஒரு பக்கம் கொண்ட சைலோஃபோன், ஸ்டைலஸால் தட்டப்படுகிறது, அதன் பக்கங்கள் [முன்கூட்டியே கம்பைல் செய்யப்பட்டு](../../examples/small/README.md) 239 KB. ஓர் எமுலேட்டர் ஒவ்வொரு இரவும் படத்தோடும் ஒலியோடும் வாசிக்கிறது, கன்சோலிலேயே இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/nds/README.md)).
- **Nintendo 3DS:** முழு Ruin-உம், CPU-வில் வரையப்பட்டு, கன்சோலின் கிராபிக்ஸ் சிப்பால் இரண்டு திரைகளிலும் காட்டப்படுகிறது, மேல் திரையில் ஆழத்தோடு. ஓர் எமுலேட்டர் ஒவ்வொரு இரவும் ஓட்டுகிறது, கன்சோலிலேயே இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/3ds/README.md)).
- **PS Vita:** முழு Ruin-உம், CPU-வில் வரையப்படுகிறது; நகர்ந்து பெரிதாகும் படங்கள் மட்டும் கன்சோலின் கிராபிக்ஸ் சிப்பிடம் விடப்படுகின்றன. ஓர் எமுலேட்டர் ஒவ்வொரு இரவும் ஓட்டுகிறது, கன்சோலிலேயே இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/vita/README.md)).
- **Sony PSP:** 2004-ஆம் ஆண்டின் கன்சோலில் முழு Ruin-உம். ஓர் எமுலேட்டர் ஒவ்வொரு இரவும் ஓட்டுகிறது, கன்சோலிலேயே இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/psp/README.md)).
- **ஸ்மார்ட் கண்ணாடிகள்:** நீங்கள் பார்ப்பதன் மேல் ஒளியாகப் பக்கம், Meta Ray-Ban Display-இலும் (பதிவிறக்கம் 70 KB), ஃபோனில் Ruin வரையும் படங்களைக் காட்டும் Even Realities G2-விலும். கண்ணாடியின் அளவில் Chrome-இலும் Even-இன் சிமுலேட்டரிலும் ஓடுகிறது, உண்மையான கண்ணாடியில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/glasses/README.md)).
- **Playdate:** முழு Ruin-க்கும் போதாத அளவுக்குச் சிறிய கன்சோல், எனவே [பக்கம் முன்கூட்டியே கம்பைல் செய்யப்படுகிறது](../../examples/small/README.md), Ruin-இன் flexbox லேஅவுட்டும் ஒரு சிறிய பெயின்டரும் அதை 66 KB-இல் காட்டுகின்றன. Panic-இன் சிமுலேட்டரில் ஓடுகிறது, Playdate-இல் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/playdate/README.md)).
- **Game Boy Advance:** அதே வழியில், 91 KB-இல், விநாடிக்கு 60 ஃப்ரேம்கள். ஓர் எமுலேட்டர் ஒவ்வொரு இரவும் ஓட்டுகிறது, கன்சோலிலேயே இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/gba/README.md)).
- **Analogue Pocket:** அதே வழியில், 320-க்கு 240 அளவில், 16-பிட் வண்ணத்தில், openfpgaOS மேல். ஓர் எமுலேட்டர் ஒவ்வொரு இரவும் ஓட்டுகிறது, உண்மையான Pocket-இல் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/pocket/README.md)).
- **ESP32-C3:** 400 KB மெமரி கொண்ட, ஆபரேட்டிங் சிஸ்டம் இல்லாத சிப்பில் ஒரு தொடுதிரை, அதே வழியில் சுமார் 125 KB-இல் உருவானது. ஒவ்வொரு இரவும் Espressif-இன் எமுலேட்டரில் ஓடுகிறது, உண்மையான ESP32-C3-இல் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/esp32/README.md)).
- **ESP32:** அதே தெர்மோஸ்டாட் ஓர் உண்மையான போர்டில், அதாவது ESP32-2432S028R அல்லது "மலிவான மஞ்சள் டிஸ்ப்ளே"-இல், டிசம்பர் 29, 2026 முதல். அதன் 320-க்கு 240 தொடுதிரை முழுவதையும் நொடிக்கு 61 முறை புதிதாக வரைய முடியும், 16-பிட் வண்ணத்தில் ([எதில் ஓடியது, என்ன அளக்கப்பட்டது](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** அதே வழியில், 64 KB-க்கும் குறைவாக (அதில் Ruin 29 KB), நான்கு பட்டன்கள் கொண்ட செருகு-திரையில். அதன் சிப்பின் எமுலேட்டர் ஒவ்வொரு மாற்றத்திலும் ஓட்டுகிறது, உண்மையான Pico-வில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/pico/README.md)).
- **Flipper Zero:** எரியும் அல்லது அணையும் 128-க்கு 64 பிக்சல்களில் ஒரு பகடை விளையாட்டு, அதே வழியில் 72 KB-இல் செய்யப்பட்டது. ஓர் எமுலேட்டர் ஒவ்வொரு இரவும் விளையாடுகிறது, உண்மையான ஒன்றில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/flipper/README.md)).
- **TI-89:** 1998-ஆம் ஆண்டின் கிராஃபிங் கால்குலேட்டரில் ஒரு தனிம அட்டவணை, அதன் 68000-க்கும் 256 KB நினைவகத்துக்கும் ஏற்ப அதே வழியில் செய்யப்பட்டது. ஓர் எமுலேட்டர் ஒவ்வொரு இரவும் ஓட்டுகிறது, உண்மையான ஒன்றில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/calculator/README.md)).
- **NumWorks:** இறுதித் தேர்வில் உங்களுக்கு எத்தனை மதிப்பெண் வேண்டும் என்பது, வண்ணத் திரை கொண்ட கிராஃபிங் கால்குலேட்டரில், அதே வழியில் 66 KB-இல் செய்யப்பட்டது. NumWorks-இன் சொந்த சிமுலேட்டர் ஒவ்வொரு இரவும் ஓட்டுகிறது, உண்மையான ஒன்றில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/numworks/README.md)).
- **மின்னணுக் காகிதம்:** 7.5 அங்குலப் பேனலில் ஒரு வீட்டு டாஷ்போர்டு, புதுப்பிப்புகளுக்கு இடையே உறங்கும் பேட்டரி ESP32-C3-க்காக அதே வழியில் உருவானது. Ruin பேனலின் சில மைகளாலேயே வரைந்து, மாறியதை மட்டும் புதுப்பிக்கிறது. சிமுலேட்டரில் ஓடுகிறது, உண்மையான பேனலில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/epaper/README.md), [எப்படி](../../docs/guide.md#electronic-paper)).
- **மின்-வாசிப்பான்கள்:** reMarkable-க்கும் Kobo-வின் புதியவற்றுக்கும் ஒரு வாசிப்பு ஆப். அதன் பக்கங்கள் மினுக்கமின்றி ஒரே புதுப்பிப்பில் புரளும், பட்டன்கள் முதலில் கறுப்பு வெள்ளையில் பதிலளிக்கும். தயாரிப்பாளரின் சொந்த சிஸ்டத்தோடு எமுலேட் செய்யப்பட்ட reMarkable 2-இல் ஓடுகிறது, உண்மையான ஒன்றில் இன்னும் ஓடவில்லை. Kobo-வுக்கு எமுலேட்டர் இல்லாததால், அதற்கு கம்பைல் மட்டுமே செய்யப்பட்டுள்ளது ([எடுத்துக்காட்டு](../../examples/ereader/README.md)).
- **அசையும் மின்னணுக் காகிதம்:** M5Stack PaperS3-க்கான கடைச் சாமான் பட்டியல், விரலுக்கு அடியில் ஸ்க்ரோல் ஆகி, விட்ட பிறகும் வழுக்கிச் செல்லும். ப்ரோகிராம் வெறும் பேனலைத் தானே இயக்குகிறது, மையின் ஒவ்வொரு புள்ளியும் எங்கே இருந்தாலும் அங்கிருந்தே திரும்பும், புதுப்பிப்புக்காகக் காத்திருப்பதில்லை. பாவனைப் பேனலில் ஓடுகிறது, உண்மையான ஒன்றில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/papers3/README.md)).
- **Pebble Time 2:** அதே வழியில், 57 KB-இல் தொடுதலோடு ஒரு கடிகார ஆப். Pebble-இன் எமுலேட்டரில் ஓடுகிறது, கடிகாரத்தில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/pebble/README.md)).
- **Apple Watch:** ஒரு SwiftUI ஆப்பில் ஒரு பக்கம், Apple Watch ஆப்களுக்கு Metal தராததால் CPU வரைகிறது, கிரவுனால் ஸ்க்ரோல் ஆகும். Apple-இன் சிமுலேட்டரில் ஓடியுள்ளது, ஆனால் கடிகாரத்தில் இன்னும் இல்லை ([எடுத்துக்காட்டு](../../examples/apple-watch/README.md)).
- **Android TV, Google TV:** பார்க்க என்ன இருக்கிறது என்று காட்டி அதை ஓட்டும் ஆப், ரிமோட்டோடு. ஒவ்வொரு இரவும் Google-இன் டிவி எமுலேட்டரில் ஓடுகிறது, உண்மையான டிவியில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/tv/README.md), [எப்படி](../../docs/guide.md#a-tv)).
- **Apple TV:** அதே ஆப், ரிமோட்டின் பட்டன்களோடும், அதன் தொடுபரப்பில் ஸ்வைப், ஃப்ளிக், வட்ட அசைவுகளோடும். ஒவ்வொரு இரவும் Apple-இன் சிமுலேட்டரில் அதன் பட்டன்கள் அழுத்தப்படுகின்றன, அங்கே CPU வரைகிறது. Apple TV-இன் GPU-வால் வரைவதையும் உண்மையான ரிமோட்டில் ஸ்வைப் செய்வதையும் இன்னும் முயன்று பார்க்க வேண்டும் ([எடுத்துக்காட்டு](../../examples/tv/README.md#on-an-apple-tv)).
- **பிளாட்ஃபார்ம்கள்:** CI, Ruin-ஐ Windows (x86-64, ARM), macOS (Apple silicon, Intel), Linux (x86-64, 64-பிட் மற்றும் 32-பிட் ARM, glibc, musl), வெப் ஆகியவற்றில் சோதிக்கிறது. ஒவ்வொரு இரவும் iPhone, Apple TV சிமுலேட்டர்களிலும் Android-இன் கடிகார, கார், டிவி எமுலேட்டர்களிலும் ஆப்களை ஓட்டுகிறது. RISC-V Linux, FreeBSD ஆகியவற்றுக்கு Ruin கம்பைல் ஆகிறதா என்று மட்டுமே பார்க்கிறது. Ruin ஒரு முழு ஆப்பையும் வரையும்: [Android](../../examples/android/README.md), [iPhone](../../examples/ios/README.md) ஆகியவற்றில் ஃபோனின் சொந்தத் தோற்றத்தில், [ஒரு Wear OS கடிகாரத்தில்](../../examples/wear/README.md), [காரின் சொந்தத் திரையில்](../../examples/car/README.md). iPhone ஆப் iPad-இலும், [Apple Vision Pro](../../docs/guide.md#an-ios-app)-வில் ஒரு விண்டோவிலும் திறக்கும். அங்கே அது Apple-இன் சிமுலேட்டரில் ஓடியுள்ளது, ஆனால் உண்மையான Vision Pro-வில் இன்னும் இல்லை.
- **HarmonyOS:** சிஸ்டத்தின் சொந்த வகை ஆப், அதில் Android எதுவும் இல்லை: பக்கம் தொடுதலை ஏற்கிறது, ஃபோனின் கீபோர்டு, ஃபான்ட், எமோஜி, டார்க் மோடு ஆகியவற்றைப் பயன்படுத்துகிறது. HarmonyOS-க்கு அடியில் உள்ள ஓப்பன் சோர்ஸ் சிஸ்டமான OpenHarmony-இன் எமுலேட்டரில் ஓடுகிறது, Huawei ஃபோனில் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/harmony/README.md)).
- **வெப்:** அதே ரெண்டரர் WebAssembly-ஆக, WebGPU அல்லது WebGL 2 மேல், இரண்டும் இல்லையென்றால் CPU-வில் ([ப்ளேகிரவுண்டு](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** விலை குறைந்த பட்டன் ஃபோன்களில் ஒரு சந்தைக் கடையின் கல்லா. அந்த ஃபோன்களின் ஆப்கள் ஒரு சர்வரில் உள்ள பிரவுசரில் ஓடுகின்றன, என்ன வரைய வேண்டும் என்பதை அந்த சர்வர் ஃபோனுக்கு அனுப்புகிறது. பக்கமும் பட்டன்களும் WebAssembly-ஆக Ruin-இடம் இருக்கின்றன, பிரவுசரின் சொந்த எழுத்தும் பெட்டிகளும் அதை 240-க்கு 320, 128-க்கு 160 அளவுகளில் காட்டுகின்றன. அந்த ஃபோனைப் போல் அமைத்த Chrome-இல் ஓடுகிறது, Cloud Phone-இல் இன்னும் ஓடவில்லை ([எடுத்துக்காட்டு](../../examples/cloud-phone/README.md)).

உங்கள் சொந்த எஞ்சினில் Ruin-ஐச் சேர்ப்பதை [`docs/engines.md`](../../docs/engines.md) படிப்படியாகக் காட்டும், அதன் உள்ளீட்டை இணைப்பதை [`docs/input.md`](../../docs/input.md) காட்டும்.

ஐந்து எஞ்சின்களில். பக்கத்தை Ruin வரைகிறது, மீதியைக் கேம் செய்கிறது:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, Third Person டெம்ப்ளேட்டின் மேல்</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, Boat Attack-இன் மேல்</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, Third Person Shooter டெமோவின் மேல்</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, Alien Cake Addict-இன் மேல்</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, பக்கம் உலகுக்குள் நிற்கிறது, தான் பின்பற்றும் கோள் மாதிரியின் பின்னால்</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
மீண்டும் <b>Lumina</b>, ஒரு சிறிய கேமின் HUD-உம் பாஸ் மெனுவும்</td></tr>
</table>

முதல் நான்கு டெமோக்களும் அவற்றை உருவாக்கியவர்களுக்கே சொந்தம்: யாருடையது, எந்த உரிமத்தில், அதன் மேல் பக்கத்தை எப்படி வைப்பது என்று ஒவ்வொரு எடுத்துக்காட்டின் README-உம் சொல்லும்.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## உண்மைப் பொருள் போன்ற கன்ட்ரோல்கள், உங்கள் கேமின் மெஷ்களால் ஆனவை

ஒரு பக்கத்தின் கன்ட்ரோல்கள் பக்கத்திலேயே இருக்க வேண்டும் என்றில்லை. [Cold Berth](../../examples/unreal/README.md#cold-berth) என்ற Unreal மாதிரியில், கடை ஒரு ஹோலோகிராம், அதன் இரண்டு கன்ட்ரோல்கள் கவுண்டரில் உள்ள பொருட்கள்: அதை மங்கலாக்கும் ஒரு நெம்புகோல், வாங்கும் ஒரு பெரிய பட்டன்.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

நெம்புகோலும் பட்டனும் Unreal-இன் சொந்த மெஷ்கள், அதன் ஒளியும் நிழலும் அவற்றின் மேல் படும். கடையின் HTML-இல் அவை ஒரு சாதாரண ஸ்லைடரும் சாதாரண பட்டனும்கூட:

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

- **கன்ட்ரோல் Ruin-இடம்.** அங்கே எதையும் வரையாதே என்று `appearance: host(...)` சொல்கிறது. இருந்தும் ஸ்லைடரின் மதிப்பை அதுவே வைத்திருக்கும், மேலே வருதல், அழுத்துதல், ஃபோகஸ், மவுஸ், கேம்பேட் எல்லாவற்றையும் அதுவே கவனிக்கும், பட்டன் அழுத்தப்பட்டால் கேமை அழைக்கும்.
- **பொருள் Unreal-இடம்.** ஸ்லைடரின் மதிப்பு மாற மாற நெம்புகோல் அசையும், மவுஸால் அந்த மெஷ்ஷையே பிடிக்கலாம்.
- **உணர்வு CSS-இடம்.** பட்டன் எவ்வளவு வேகமாக அமிழ்கிறது, ஃபோகஸில் இருக்கும்போதோ, அழுத்தும்போதோ, விலை அதிகமாக இருக்கும்போதோ எப்படி ஒளிர்கிறது என்பதெல்லாம் ட்ரான்சிஷன்கள் கொண்ட கஸ்டம் பண்புகள்; அவை மாற மாற Unreal அவற்றைப் படிக்கிறது.

விமானியின் முதுகெலும்பு வழியே உள்ள விளக்குகளும் அப்படித்தான்: அவை உடையின் மேல் உள்ள மெஷ்கள், உயிர்நிலையைக் காட்டும் ஒரு பக்கம் அவற்றை ஒளிரச் செய்கிறது. [உங்களுடையதை நீங்களே செய்ய](../../examples/unreal/README.md#controls-the-game-draws) ஒரு காம்பொனென்ட்டும் சில வரி C++-உம் போதும், Ruin-இன் API மூலம் [எந்த எஞ்சினும்](../../docs/engines.md#controls-the-engine-draws) இதையே செய்யலாம்.

<a id="on-devices-large-and-small"></a>

## பெரியதும் சிறியதுமான கருவிகளில்

சிறியவை, ஃபோன்கள், கடிகாரங்கள், ஒரு கார், ஒரு டிவி, ஒரு மின்-வாசிப்பான், ஒரு ஹெட்செட், கண்ணாடிகள், ஒவ்வொன்றும் அதன் எமுலேட்டரிலோ சிமுலேட்டரிலோ பதிவு செய்யப்பட்டது; Meta-வின் கண்ணாடியும் Cloud Phone-உம் அவற்றின் அளவில் Chrome-இல்:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux ஓடும் ரெட்ரோ கையடக்க கன்சோல்</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>மின்னணுக் காகிதம்</b></td>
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
<b>Linux ஃபோன்கள்</b></td>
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
<b>Android TV, Google TV</b>, அதே ஆப் Apple TV-இலும் ஓடுகிறது</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, iPhone மாதிரி அப்படியே அங்கே திறக்கிறது</td>
</tr>
</table>

டெர்மினலிலும், முதலில் எழுத்துகளாக, பிறகு சில டெர்மினல்கள் காட்டக்கூடிய பிக்சல்களாக. ப்ரோகிராம் SSH வழியாக வேறொரு மெஷினிலும் இருக்கலாம்:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

டெஸ்க்டாப்பே இல்லாத Linux-இலும், முழுத் திரையும் கீபோர்டும் மவுஸும் பக்கத்துக்கே:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

உங்கள் சொந்த ஆப்பைத் தொடங்க:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## சும்மா ஜாலிக்கு

இவற்றில் எதுவும் யாருக்கும் தேவைப்படவில்லை. இருந்தாலும் ஒவ்வொன்றும் HTML, CSS-இல் எழுதிய பக்கமாகத்தான் தொடங்குகிறது, இங்கே எதுவும் போலி மாதிரிப் படம் அல்ல.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>தன் சொந்த அமைப்புகளிலேயே தோற்கும் பாஸ்</b>: நீங்கள் ஒரு மவுஸ் பாயிண்டர், அந்த ராட்சதன் கைகள் முளைத்த ஒரு விருப்பங்கள் விண்டோ. அவன் மேல் ஏறி, <code>Armor</code> தேர்வை நீக்கி, <code>Target</code>-ஐ <code>Itself</code> என்று மாற்றுங்கள். உடலைக் குலுக்கி எல்லாவற்றையும் பழையபடி ஆக்கிவிடுவான், ஆனால் அவனுடைய மூன்று குத்துகளை அவனே வாங்கிய பிறகு, அவன் ஏறக்குறைய உங்கள் அளவுக்கு வரும் வரை அவனது <code>Size</code>-ஐக் கீழே இழுக்கலாம். அவன் மேல் உள்ள ஒவ்வொரு கட்டுப்பாடும் Unreal Engine 5-இல் உண்மையாகவே வேலை செய்கிறது, விளையாடுவது ஒரு பாட். இது ஜாலியாகச் செய்த சிறு வேலை, பதிவிறக்கம் எதுவும் இல்லை.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>கால்விரலை இடித்துக்கொள்ளக்கூடிய சேவ் மெனு</b>: டெக், கேசட்கள், லேபிள் இயந்திரம் எல்லாம் வெப் பக்கங்கள், அவற்றில் உள்ள ஒவ்வொரு பட்டனையும் எழுத்தையும் ரீலையும் Unreal ஒளி விழும் திடப் பொருளாக்குகிறது. ஒரு பட்டன் எவ்வளவு தடிமன், எவ்வளவு கீழே இறங்கும் என்பவை <code>--depth</code>, <code>--lift</code> என்ற கஸ்டம் பிராப்பர்ட்டிகள், அழுத்துவது வெறும் <code>:active</code>. அதன் அட்டையில் வேறு CSS தட்டச்சு செய்தால், தட்டச்சு செய்யும்போதே பட்டன்கள் மாறும். ஆம், கேசட்டை ரீவைண்ட் செய்துதான் ஆக வேண்டும் (<a href="../../examples/unreal/README.md#magpie">மாதிரி</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40,000 மின்மினிகள், ஒரு மெனு</b>: மற்றப் பக்கங்களைப் போலவே இதிலும் பட்டன்கள், ஸ்லைடர்கள், ஹோவர் ஸ்டைல்கள் உண்டு, ஆனால் இது ஒருபோதும் வரையப்படுவதில்லை, படமாகக்கூட இல்லை. அதன் எழுத்துகளும் கோடுகளும் எங்கே என்று Unreal, Ruin-இடம் கேட்கிறது, ஒவ்வொரு மின்மினியும் அவற்றில் ஒன்றில் தன் சொந்த இடத்துக்குப் பறக்கிறது (<a href="../../examples/unreal/README.md#fireflies">மாதிரி</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ நேரலை</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89-இல் Flexbox</b>, 1998-ஆம் ஆண்டின் கிராஃபிங் கால்குலேட்டர். ஒரு பட்டனுக்கு 1.2 விநாடிகள் ஆகும். வேதியியல் வகுப்பு அதைவிட நீளம்.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>பதினைந்து பட்டன்களுக்குப் பின்னால் ஒரே பக்கம்</b>: சிலருக்கு அது Stream Deck. எங்களுக்குத் தெரிந்தது கம்பிகளுக்குப் பின்னால் ஒரு மிகச் சிறிய மானிட்டர்.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>கண்ணாடி இல்லாமல் 3D-யில் CSS</b>: Nintendo 3DS-இன் ஸ்லைடரை மேலே தள்ளினால், நீங்கள் தேர்ந்தெடுத்தது துறைமுகத்துக்கு முன்னால் நிற்கும்.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>மின்னணுக் காகிதத்தில் மென்மையான ஸ்க்ரோலிங்</b>, அசையாமல் இருக்கவே அது விரும்பியிருக்கும். மையின் ஒவ்வொரு புள்ளியையும் ப்ரோகிராமே தள்ளி நகர்த்துகிறது.</td></tr>
</table>

கடைசி நான்கும் இதுவரை எமுலேட்டர்களிலும் சிமுலேட்டர்களிலும், உண்மையானது என்று Linux நம்பும் ஒரு விர்ச்சுவல் Stream Deck-இலும் மட்டுமே ஓடியுள்ளன. இவற்றில் ஏதாவது உங்களிடம் இருக்கிறதா? [எப்படி இருந்தது என்று சொல்லுங்கள்](#tried-by-humans). இதைவிட மோசமான எதையாவது நீங்கள் பாழாக்கியிருந்தால், [Discord-இல் எங்களுக்குக் காட்டுங்கள்](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## எல்லோருக்குமான UI

ஒருவரால் படிக்கவோ, எட்டவோ, கேட்கவோ முடியாத மெனு ஒரு பூட்டிய கதவு. இன்று அதைத் திறப்பவை இங்கே, ஒவ்வொன்றின் பின்னாலும் சோதனைகளோடு; இன்னும் திறக்காதவையும் இங்கே.

- 🔊 **ஸ்கிரீன் ரீடர்கள்.** ஒவ்வொரு பக்கமும் தன்னில் என்ன இருக்கிறது என்று சொல்கிறது: பெயர்கள், பங்குகள், மதிப்புகள், அட்டவணைகள், இப்போது என்ன மாறியது என்பது. சோதனைகள் இவை எல்லாவற்றையும் Chrome-இன் சொந்த அணுகல்தன்மை மரத்தில் தேடுகின்றன, Unity, Unreal, Bevy ஆகியவற்றுக்கு என்ன சொல்லப்படுகிறது என்பதையும் சரிபார்க்கின்றன. உண்மையான ஸ்கிரீன் ரீடரான Orca, Linux-இல் Ruin-இன் விண்டோவிலும் Chrome-இலும் பக்கங்களை உரக்கப் படித்திருக்கிறது.
- ⌨️ **மவுஸ் தேவையில்லை.** Tab, அம்புக்குறி விசைகள் அல்லது கேம்பேட் ஒரு கட்டுப்பாட்டிலிருந்து இன்னொன்றுக்குச் செல்லும், ஒரே திரையைப் பகிரும் ஒவ்வொரு வீரருக்கும் சொந்த ஃபோகஸ் உண்டு.
- 🌍 **உங்கள் வீரர்களின் மொழிகள்.** பக்கத்தில் `{t('menu.start')}` உங்கள் கோடிடம் சொற்களைக் கேட்கிறது, பக்கம் ஓடிக்கொண்டிருக்கும்போதே மொழியை மாற்றுகிறது. அதே பக்கம் வலமிருந்து இடமாகச் செல்லும், வரிகள் செங்குத்தாக நிற்கலாம், நீளமான மொழிபெயர்ப்பு அடங்க எழுத்து சுருங்கலாம். [எப்படி](../../docs/localization.md)
- 🎚️ **வீரரின் சொந்த அமைப்புகள்.** குறைந்த அசைவையோ அதிக கான்ட்ராஸ்டையோ தன் சிஸ்டத்திடம் கேட்டவரின் விருப்பம், பிரவுசரில் போலவே மதிக்கப்படுகிறது: `@media (prefers-reduced-motion: reduce)` Ruin-இன் விண்டோவிலும் வெப்பிலும் வேலை செய்கிறது. எழுத்து எந்த அளவில் வேண்டும் என்பதும் விண்டோவுக்குத் தெரியும்.
- 🔎 **வெளியிடும் முன் ஒரு சரிபார்ப்பு.** `ruin check --access` பெயரில்லாத கட்டுப்பாடுகளையும், மிக மங்கலான எழுத்தையும், மிகச் சிறிய பட்டன்களையும் கண்டுபிடிக்கிறது.

**இன்னும் இல்லாதவை:** macroquad, Lumina, ஆடியோ ப்ளகின்கள், கன்சோல்கள் ஆகியவற்றில் ஸ்கிரீன் ரீடர்கள், மொழிபெயர்ப்புகளில் பன்மையும் தேதிகளும், தாய், லாவோ, கெமர், பர்மிய மொழிகளில் சொற்களுக்கு இடையே வரி முறிவுகள், Windows-இன் கான்ட்ராஸ்ட் தீம்கள்.

**இன்னும் முயன்று பார்க்காதவை:** நாங்கள் கேட்டுப் பார்த்த ஒரே ஸ்கிரீன் ரீடர் Orca. Godot-இனுடையதற்கும் பக்கத்தில் என்ன இருக்கிறது என்று சொல்லப்படுகிறது, ஆனால் அங்கே எந்தச் சோதனையும் பக்கத்தைப் படிப்பதில்லை. நீங்கள் NVDA, Narrator, VoiceOver, TalkBack, ஒரு ஸ்விட்ச் அல்லது பிரெய்ல் டிஸ்ப்ளே பயன்படுத்தினால், [எப்படி இருந்தது என்று சொல்லுங்கள்](#tried-by-humans). நன்றாக இருக்கிறது என்று ஊகிப்பதைவிட, மோசமாக இருக்கிறது என்று கேட்பதையே விரும்புகிறோம்.

<a id="tried-by-humans"></a>

## மனிதர்கள் முயன்று பார்த்தவை

Ruin ஓர் இடத்தில் இயங்குகிறது என்று சோதனைகள் சொல்லலாம், ஆனால் அங்கே அது நன்றாக இருக்கிறதா என்று சொல்ல முடியாது. அதனால் மனிதர்கள் மதிப்பிடுகிறார்கள். இவற்றில் ஓர் இடத்தில் பயன்படுத்தினீர்களா? அதன் கீழுள்ள நீல நிறச் சொற்களைக் கிளிக் செய்து எப்படி இருந்தது என்று சொல்லுங்கள். ஓர் இடத்தின் நட்சத்திரங்கள் அதன் விமர்சனங்களைத் திறக்கும்:

<table>
<tr>
<td rowspan="2"><b>🖥️ கணினிகள்</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>டெஸ்க்டாப் இல்லாத Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 ஃபோன்களும் டேப்லெட்களும்</b></td>
<td nowrap>Android ஆப்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone அல்லது iPad ஆப்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux ஃபோன்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS ஆப்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 வெப்</b></td>
<td nowrap>கணினியில் பிரவுசர்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>ஃபோன் அல்லது டேப்லெட்டில் பிரவுசர்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 கேம் எஞ்சின்கள்</b></td>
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
<td nowrap>உங்கள் சொந்த எஞ்சின்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 மற்ற மொழிகள்</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua அல்லது LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>எஞ்சின் இல்லாமல் C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 மற்ற ப்ரோகிராம்களுக்குள்</b></td>
<td nowrap>ஆடியோ ப்ளக்இன்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>டெர்மினல்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>OBS-இல் ஓவர்லே<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 டிவிகள்</b></td>
<td nowrap>Android TV அல்லது Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 மின்-வாசிப்பான்கள்</b></td>
<td nowrap>reMarkable அல்லது Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ கடிகாரங்களும் கார்களும்</b></td>
<td nowrap>Wear OS கடிகாரம்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive கார்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 ஹெட்செட்கள்</b></td>
<td nowrap>VR ஹெட்செட்டின் பிரவுசர்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 ஸ்மார்ட் கண்ணாடிகள்</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 கையடக்க கன்சோல்கள்</b></td>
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
<td nowrap>Linux ஓடும் ரெட்ரோ கையடக்க கன்சோல்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ குட்டிப் பொருட்கள்</b></td>
<td nowrap>எம்பெடெட் Linux கருவி<br>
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
<td nowrap>மின்னணுக் காகிதம்<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (உண்மையான ஒன்றில் இன்னும் இல்லை) என்றால், Ruin அங்கே ஓடியிருந்தாலும் எமுலேட்டர், சிமுலேட்டர் அல்லது விர்ச்சுவல் மெஷினில் மட்டுமே ஓடியுள்ளது என்று பொருள். அங்கே முதலில் மதிப்பிடுபவர் அதை மாற்றிவிடுவார்.

ஒவ்வொரு கணக்கும் ஓர் இடத்துக்கு ஒரு முறை, அதன் புதிய மதிப்பீட்டோடு, ஆறு மாதங்களுக்கு எண்ணப்படும். [மக்கள் சொன்னதை](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), நல்லதையும் கெட்டதையும், படியுங்கள், அல்லது [அதே அட்டவணையைச் சொற்களில்](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md) பாருங்கள்.

<a id="fast-and-measured"></a>

## வேகம், அளந்து பார்த்தது

ஒரு ஃப்ரேமை வரைந்து முடிக்க எவ்வளவு நேரம் ஆகும்? **CPU பயன்முறையில்**, ஒவ்வொரு வெளியீட்டுக்கும் CI எல்லாக் காட்சிகளையும் ஒரே Linux மெஷினில் ஓட்டுகிறது. Ruin, ThorVG இரண்டும் நேரடியாக CPU-இல் வரைகின்றன. Dear ImGui, egui, RmlUi ஆகியவை அந்த CPU-இல் மென்பொருள் கிராஃபிக்ஸ் டிரைவர்களைப் பயன்படுத்துகின்றன. ThorVG கையால் அமைக்கப்பட்ட ஒரு தளவமைப்பை வரைகிறது. மெஷினின் CPU வெளியீட்டுக்கு வெளியீடு மாறலாம்.

ஒவ்வொரு கட்டமும் மைக்ரோவினாடிகளில் சமீபத்திய இடைநிலை மதிப்பையும், அந்த வரிசையின் மிக வேகமான நேரத்துடன் ஒப்பிட்டால் எவ்வளவு நேரம் ஆனது என்பதையும் காட்டுகிறது. **1× தான் மிக வேகம். 2× என்றால் இரு மடங்கு நேரம்.** இடைவெளி கூடக்கூட பெருக்கல் எண்கள் பச்சையிலிருந்து மஞ்சளாக மாறும். கீழே உள்ள கோடு அந்த லைப்ரரியை வெளியீடுகள் தோறும் பின்தொடர்கிறது. கீழே இறங்கினால் வேகம் அதிகம். ஒரு சிறுகோடு இருந்தால் முடிவு இல்லை என்று பொருள்.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

ஒரு வெளியீட்டைத் தேட [செயல்திறன் வரலாற்றில்](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) **Version** என்பதைத் தேர்ந்தெடுங்கள், அல்லது ஒரே அமைப்பில் வெளியீடுகளை ஒப்பிட **Hardware** என்பதைத் தேர்ந்தெடுங்கள். [ஒவ்வொரு காட்சியும் எப்படி அளக்கப்படுகிறது](../../bench/README.md#completed-rendering-and-the-software-fallback) என்பதையும் [ஒரு ஃப்ரேமைத் தயாரிக்கும் CPU நேரத்தையும்](../../bench/README.md#frame-preparation) பாருங்கள்.

**GPU பயன்முறை விரைவில் வருகிறது.** [செயல்திறனை அளக்கும் Linux கணினியை](../../bench/README.md#gpu-mode) நாங்கள் இன்னும் உருவாக்கவில்லை. ஒரு ஃப்ரேமைப் புதுப்பித்து திரைக்கு வெளியே வரையும் நேரத்தையும், ஒரு மாற்றத்தை [திரையில்](../../bench/README.md#comparing-pages-on-screen) காண நீங்கள் எவ்வளவு காத்திருக்கிறீர்கள் என்பதையும் தனித்தனியாக அளப்போம்.

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## வெப் தரநிலைகள்

வெப் தரநிலைகளுக்காகப் பிரவுசர் தயாரிப்பாளர்கள் ஒரே சோதனைத் தொகுப்பைப் பகிர்கிறார்கள், [web-platform-tests](https://github.com/web-platform-tests/wpt). அதில் JavaScript தேவையில்லாத CSS சோதனைகளை Ruin ஓட்டுகிறது: ஒவ்வொன்றும் ஒரு பக்கம், எளிய CSS-இல் எழுதிய இரண்டாவது பக்கத்தோடு பிக்சலுக்குப் பிக்சல் அது ஒத்துப்போக வேண்டும். 2026 டிசம்பர் 30 அன்று Ruin **21,317-இல் 15,735** சோதனைகளில் தேர்ச்சி பெற்றது, அதாவது 74%. அதில் flexbox-க்கு 933-இல் 815, பின்னணிகளுக்கு 487-இல் 394, கிரிட்டுக்கு 1,678-இல் 1,350. சோதனைகள் CSS முழுவதையும் தொடுகின்றன, எனவே பக்க முறிவுகள் போன்று Ruin-இல் இல்லாதவையும் அதில் அடக்கம்.

[CSS-இன் ஒவ்வொரு பகுதிக்குமான முடிவுகள்](https://azazel-labs.github.io/Ruin/conform/#standards) ஒவ்வொரு முறை `main` மாறும்போதும் புதிதாக ஓட்டிப் பெறப்படுகின்றன, முன்பு தேர்ச்சி பெற்ற சோதனை இப்போது பெறாவிட்டால் இரவுச் சரிபார்ப்பு தோல்வியடையும்.

W3C வரையறுக்கும் ஒவ்வொரு CSS பண்பு, செலக்டர், at-rule, ஃபங்ஷனையும் [பொருந்துமை அறிக்கை](https://azazel-labs.github.io/Ruin/conform/#compatibility) பட்டியலிடுகிறது, Ruin அதை ஆதரிக்கிறதா, எல்லாப் பெரிய பிரவுசர்களிலும் அது உள்ளதா என்பதோடு.

<a id="learn-more"></a>

## மேலும் அறிய

- [தொடங்குதல்](../../docs/start.md): ஒரு காலி ஃபோல்டரிலிருந்து வேலை செய்யும் UI கொண்ட விண்டோ வரை, அதை எழுத எந்த வழியைத் தேர்ந்தெடுப்பது என்பதும்.
- [API ஆவணம்](https://docs.rs/ruin): Rust-இன் ஒவ்வொரு டைப்பும் மெத்தடும், எடுத்துக்காட்டுகளோடு.
- [எல்லா ஆவணங்களும்](../../docs/README.md), தலைப்பு வாரியாக.
- [Ruin-ஐப் பயன்படுத்துதல்](../../docs/guide.md): Rust API, immediate mode, விட்ஜெட்கள், டேட்டா பைண்டிங், எஃபெக்ட்கள், C-இலிருந்து சேர்த்தல், மேம்பாட்டுக் கருவிகள்.
- [வடிவமைப்பு](../../docs/design.md): திட்டம், CSS-இன் எந்தப் பகுதி, இன்று பிரவுசரிலிருந்து எது வேறுபடுகிறது.
- [எஞ்சின்கள்](../../docs/engines.md), [3D உலகில் பக்கங்கள்](../../docs/world.md), [உள்ளீடு](../../docs/input.md), [த்ரெடுகளும் ஜாப்களும்](../../docs/jobs.md), [இன்ஸ்பெக்டர்](../../docs/inspector.md), [உள்ளூர்மயமாக்கல்](../../docs/localization.md).
- [மாற்றங்களின் பட்டியல்](../../CHANGELOG.md).
- [பங்களித்தல்](../../CONTRIBUTING.md), மேலும் [ஒரு பாதுகாப்புச் சிக்கலைத் தனிப்பட்ட முறையில் தெரிவித்தல்](../../SECURITY.md).
- கேள்விகள், யோசனைகள், அல்லது இதைக் கொண்டு நீங்கள் செய்த ஏதாவது: [Discord-க்கு வந்து ஹாய் சொல்லுங்கள்](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## உரிமம்

[MIT-0](../../LICENSE): எதற்கும் பயன்படுத்தலாம், பெயர் குறிப்பிடத் தேவையில்லை. இருந்தும் உங்கள் கேமின் நன்றிப் பட்டியலில் Ruin-ஐக் குறிப்பிட விரும்பினால், [பிரஸ் கிட்](https://azazel-labs.github.io/Ruin/press/)-இல் லோகோவும் அப்படியே ஒட்டுவதற்கான வரிகளும் உள்ளன.

உள்ளே வரும் Inter ஃபான்ட் SIL Open Font License-இன் கீழ் உள்ளது ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), சூத்திரங்கள் அமைக்கப்படும் STIX Two Math-உம் அப்படியே ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). லேஅவுட் சோதனைப் பக்கங்கள் Taffy-உடையவை, அதன் MIT உரிமத்தின் கீழ் ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), அவற்றின் Ahem ஃபான்ட் பொது உரிமைக்களத்தில் உள்ளது ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). மீதியை [Notices.md](../../Notices.md) பட்டியலிடுகிறது.
