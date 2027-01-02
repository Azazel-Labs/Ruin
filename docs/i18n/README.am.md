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
  <a href="README.ur.md">اردو</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.af.md">Afrikaans</a> ·
  <b>አማርኛ</b>
</p>
<!-- /languages -->

> ይህ ገጽ በ2027-01-02 ከነበረው [የእንግሊዝኛ README](../../README.md) በማሽን የተተረጎመ ነው። ልዩነት ካለ ትክክለኛው የእንግሊዝኛው ነው። ስህተት አገኛችሁ? [አሳውቁን](https://github.com/Azazel-Labs/Ruin/issues) ወይም ይህን ገጽ ራሳችሁ አርሙት።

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

<h3 align="center">ለጌሞች፣ ለመተግበሪያዎችና ለትናንሽ መሣሪያዎች የሚሆን UI። GPU፣ CPU፣ ሚጢጢዬ-U። የሚሣለው የተለወጠው ቦታ ብቻ ነው። እንደ ድረ-ገጽ፣ እንደ imgui ወይም (በመጠኑ) እንደ Slate ይጻፋል፤ በጌሙ ዋና ትሬድ ላይ መሮጥ የለበትም፤ በGPU ይሣላል፣ ያላችሁ CPU ብቻ ከሆነ ደግሞ በእሱ - እንደ መብረቅ ፈጣን።</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>በብራውዘራችሁ ሞክሩት</b></a> ·
  <a href="#how-it-works-by-a-button">እንዴት እንደሚሠራ፣ በፊልም</a> ·
  <a href="#see-it-in-action">ሲሠራ እዩት</a> ·
  <a href="#write-it-your-way">በራሳችሁ መንገድ ጻፉት</a> ·
  <a href="#put-it-in-your-engine">በሞተራችሁ ውስጥ አስገቡት</a> ·
  <a href="#ui-for-everybody">ለሁሉም የሚሆን UI</a> ·
  <a href="#tried-by-humans">ሰዎች የሞከሩት</a> ·
  <a href="#fast-and-measured">ፈጣን</a> ·
  <a href="#web-standards">የድር ደረጃዎች</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">የፕሬስ ጥቅል</a>
</p>

**Ruin** ለጌሞችና ለመተግበሪያዎች የተሠራ የUI ሥርዓት ነው። HTML እና CSS፣ ወይም Rust በimmediate mode፣ ወይም retained ዊጀቶችን፣ ወይም ሦስቱንም በአንድ ገጽ ላይ ትጽፋላችሁ። Ruin ገጹን በCSS ሕግ ይደረድራል፣ በGPU ይሥላል፣ ከዚያ በኋላ ለውጡ የሚፈልገውን ሥራ ብቻ ይሠራል፦ መዳፊት ሲያርፍበት አንድ አዝራር ብቻ እንደገና ይሣላል፣ ቆጣሪ ሲቀየር አንድ የጽሑፍ መስመር ብቻ እንደገና ይቀረጻል፣ ምንም የማይከሰትበት ፍሬም ደግሞ የማይክሮሰከንድ ቅንጣት ብቻ ይፈጃል።

ምን ማድረግ እንደማይችልም በትክክል ይነግራችኋል። ችላ የሚለው እያንዳንዱ ባሕርይና ማንበብ የማይችለው እያንዳንዱ ዋጋ ከመስመር፣ ከዓምድና ከመፍትሔ ጋር መልእክት ሆኖ ይመጣል፤ ስለዚህ እናንተ (ወይም [ኮድ የሚጽፍላችሁ ኤጀንት](../../llms.txt)) የሚሠራውን በመገመት ሳይሆን ተነግሯችሁ ትማራላችሁ።

<a id="who-and-why"></a>

## ማን እና ለምን???

ሰላም - እኔ [Nick](https://www.nickdarnell.com/) ነኝ፣ ሰው - እና UI-አችሁን *Ruin* ማድረግ እፈልጋለሁ (በእንግሊዝኛ ruin ማለት ማበላሸት ነው)። ለ20 ዓመታት ያህል በጌም ኢንዱስትሪ ውስጥ ሶፍትዌር ስጽፍ ቆይቻለሁ (በእጄ)። አብዛኛው ጊዜ ያለፈው እጅግ ብዙ UI በመጻፍ ነው። ከዚያ ውስጥ ቢያንስ አሥር ዓመት በEpic Games ነበርኩ፣ ከዚያም ላይ ጥሩ ክፍሉ Slate ላይ በመሥራትና UMG-ን በመፍጠር አልፏል። እዩ፣ እንደ ጌም ያለ ውስብስብ ፕሮጀክት ሠርታችሁ የምታውቁ ከሆነ፣ መጨረሻ ላይ ቢያንስ 2+ የUI ሥርዓቶች ይኖሯችኋል። Unreal Slate + SlateIM + UMG፣ Canvas UI፣ Motion Graphics እና WebView አለው። ይህ ብዙ የተለያየ የUI ሥርዓት ነው። አብዛኞቹ ጌሞች መጨረሻቸው ለጌሙ UI ያገኙትን መጠቀም፣ ለስህተት ማረሚያ ወይም ለኤዲተሩ UI ደግሞ dear imgui መጠቀም ነው። የመተግበሪያዎች ታሪክም ተመሳሳይ ቢሆንም የተለየ ነው፤ ሁሉም ቦታ እንዲሠራ አድርገው፣ የዚያው ቤት ልጅ እንዲመስል አድርገው።

ለዚህ ፕሮጀክት ብዙ ናሙናዎችን ሠርቻለሁ፣ እንደ [Glyphux](https://github.com/Azazel-Labs/Glyphux) ያሉ ጥቂት ትናንሽ ነገሮችንም አስቀርቻለሁ፣ በመጨረሻ ግን የስታይሉ መሠረት html/css መሆን አለበት ብዬ ወሰንኩ። ሊሰፋ የሚችል ነው፣ እውነቱን ለመናገር ደግሞ በድሩ ላይ ያለውን መረጃ ሁሉ በዓይን ለማስተላለፍ መፍትሔ ለማግኘት ከማንኛውም ነገር በላይ የሰው ልፋትና ክርክር ፈሶበታል። ሌላ ማንኛውም ነገር - የእሱ የባሰና ይበልጥ ግትር ቅጂ ብቻ ይሆን ነበር።

ግን - ንድፉን webview ወይም libRocket ዓይነት ነገር ላይ ብቻ ባቆመው ኖሮ፣ ሌላ አንድ የUI ሞተር ብቻ ይሆን ነበር፤ በመጨረሻም ለሌሎች ነገሮች ከጎኑ ሌላ የUI ሥርዓት ያስፈልጋችሁ ነበር።

ስለዚህ - እዚህ ደርሰናል። ለጌማችሁ ወይም ለመተግበሪያችሁ የሚያስፈልጋችሁን የመጨረሻውን የUI ሥርዓት ለመሥራት ልሞክር ነው። የስህተት ማረሚያ UI ትፈልጋላችሁ? አለሁላችሁ። 3D ትንንሽ ካርታዎችስ? አለሁላችሁ። ያሸበረቀ፣ ልዩ መልክ ያለው UIስ? አለሁላችሁ። በየትም የሚሠራስ? አለሁላችሁ። ፈጣንስ? አለሁላችሁ። በዓለም ቋንቋዎች ሁሉ የሚሠራስ? አለሁላችሁ። ጠንካራ አብሮ የተሠራ የስህተት ማረሚያ፣ የዊጀት መርማሪ፣ የስታይል ማረሚያ፣ ፍሬሞችን ለማረም የጊዜ መስመር መቅጃ ትፈልጋላችሁ? አለሁላችሁ። በመሣሪያ ውስጥ የተከተተ UIስ? የኢ-መጽሐፍ ማንበቢያ? VR? የመኪና UI? አለሁላችሁ።

ኑ - ተቀላቀሉኝ፣ UI-ን ለዘላለም *Ruin* እናድርገው።

ቆይ፣ አንድ ተጨማሪ - በUI ውስጥ አታስተካክሉት፣ *Ruin* አድርጉት።

**ምን አዲስ ነገር አለ**፣ በሥዕሎች። የቅርብ ጊዜዎቹ ሦስቱ፣ እና [ሁሉም የልቀት ማስታወሻዎች](https://azazel-labs.github.io/Ruin/notes/)።

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## ለምን Ruin

ለHUD፣ ለስህተት ማረሚያ ፓነሎች፣ ለኤዲተሩና ለመተግበሪያው አንድ የUI ሥርዓት፣ በየትኛውም መሣሪያ ላይ ብታወጡት፦

| | የሚሠራበት ቦታ |
|---|---|
| 🖥️ **ኮምፒውተሮች** | Windows፣ macOS እና Linux፣ እንዲሁም ለኪዮስኮችና ለመጫኛዎች [ምንም ዴስክቶፕ የሌለው Linux](../../examples/installer/README.md) |
| 📱 **ስልኮችና ታብሌቶች** | [Android](../../docs/guide.md#an-android-app) እና [iOS](../../docs/guide.md#an-ios-app)፣ ከሥርዓቱ የራሱ የቁልፍ ሰሌዳ፣ ቅንጥብ ሰሌዳ፣ ፎንቶችና የጽሑፍ መጠን ጋር፤ [HarmonyOS](../../examples/harmony/README.md)፣ እስካሁን ከቅንጥብ ሰሌዳው በቀር ከሁሉም ጋር፤ እንዲሁም Phosh ወይም Plasma Mobile ያላቸው [ራሱን Linux የሚያስኬዱ ስልኮች](../../examples/linux-phone/README.md) |
| 🌐 **ድሩ** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/)፣ በWebGPU ወይም በWebGL 2 ላይ፣ ሁለቱም ከሌሉ በCPU ላይ፤ እንዲሁም መተግበሪያዎቻቸውን ከCloud Phone ሰርቨሮች የሚያገኙ [ባለ አዝራር ስልኮች](../../examples/cloud-phone/README.md) |
| 🎮 **የጌም ሞተሮች** | [Unreal](../../examples/unreal/README.md)፣ [Unity](../../examples/unity/README.md)፣ [Godot](../../examples/godot/README.md)፣ [Bevy](../../examples/bevy/README.md)፣ [Lumina](../../examples/lumina/README.md)፣ [macroquad](../../examples/macroquad/README.md)፣ ወይም [የራሳችሁ](../../docs/engines.md)፣ ከRust ወይም ከC |
| 📺 **ቴሌቪዥኖች** | [Android TV፣ Google TV](../../examples/tv/README.md) እና [Apple TV](../../examples/tv/README.md#on-an-apple-tv)፣ ከሶፋ ላይ፣ በሪሞት |
| 📖 **ኢ-ሪደሮች** | [reMarkable እና Kobo](../../examples/ereader/README.md)፣ በንክኪ፣ በቀለማቸው 16 ግራጫ ደረጃዎች |
| ⌚ **ሰዓቶችና መኪናዎች** | [Wear OS](../../examples/wear/README.md)፣ [Apple Watch](../../examples/apple-watch/README.md) እና [Android Automotive](../../examples/car/README.md)፣ በንክኪ፣ በሰዓቱ ዘውድ ወይም በመኪናው የራሱ መዞሪያ |
| 🥽 **የራስ መነጽሮች** | [በብራውዘር ውስጥ VR](../../docs/guide.md#in-a-headset)፣ በመቆጣጠሪያ፣ በእጅ ወይም ራስን በማዞር፣ እንዲሁም [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro) ላይ በመስኮት ውስጥ የiPad መተግበሪያ፣ በዓይንና በጣት ቁንጥጫ |
| 👓 **ስማርት መነጽሮች** | [Meta Ray-Ban Display እና Even Realities G2](../../examples/glasses/README.md)፣ ከኋላቸው ምንም በሌለ ቀጭን የብርሃን መስመሮች፣ በማንሸራተትና ጣቶችን በመግጠም ወይም በመንካት |
| 🎹 **የድምፅ ተሰኪዎች** | [VST3 እና CLAP](../../examples/audio-plugin/README.md)፣ በሙዚቃ መተግበሪያው የራሱ መስኮት ውስጥ፣ ከተሰኪው መለኪያዎች ጋር የተያያዙ መዞሪያዎች ይዞ |
| 📟 **ተርሚናሎች** | [በፊደላት](../../examples/terminal/README.md)፣ ወይም ተርሚናሉ ምስል ማሳየት ከቻለ በእውነተኛ ፒክሰሎች፣ በSSH በኩልም |
| 👾 **የእጅ ኮንሶሎች** | [Nintendo DS](../../examples/nds/README.md)፣ በእያንዳንዱ ስክሪን ላይ አንድ ገጽና ስታይለስ ይዞ፤ [Nintendo 3DS](../../examples/3ds/README.md)፣ በላይኛው ስክሪን ላይ እውነተኛ ጥልቀት ይዞ፤ [PS Vita](../../examples/vita/README.md)፣ በንክኪም በአዝራርም፤ [PSP](../../examples/psp/README.md)፤ እንዲሁም [የAnbernic እና Linux የሚያስኬዱ ሌሎች](../../examples/handheld/README.md)፣ በራሳቸው አዝራሮች፣ ያለ ዴስክቶፕና ያለ GPU |
| 🎛️ **Stream Deck** | [ከቁልፎቹ ሁሉ ጀርባ አንድ ገጽ](../../examples/streamdeck/README.md)፣ ስለዚህ በላዩ ያለው ከቁልፍ ወደ ቁልፍ ይቀጥላል፣ በUSB የሚላከውም የተለወጠው ብቻ ነው |
| 🕹️ **ትናንሽ ነገሮች** | [Playdate](../../examples/playdate/README.md)፣ [Game Boy Advance](../../examples/gba/README.md)፣ [Analogue Pocket](../../examples/pocket/README.md)፣ [ESP32](../../examples/esp32/README.md)፣ [Raspberry Pi Pico](../../examples/pico/README.md)፣ [Flipper Zero](../../examples/flipper/README.md)፣ [Pebble](../../examples/pebble/README.md)፣ [TI-89](../../examples/calculator/README.md)፣ [NumWorks](../../examples/numworks/README.md) እና ኤሌክትሮኒክ ወረቀት፣ [በባትሪ ላይ ተኝቶ](../../examples/epaper/README.md) ወይም [ከጣት ሥር](../../examples/papers3/README.md)፦ ገጹ አስቀድሞ ይጠናቀራል፣ ሙሉ ፕሮግራሙም ከ46 እስከ 240 KB ነው |

የስልክ መተግበሪያዎቹ፣ ቴሌቪዥኖቹ፣ ኢ-ሪደሮቹ፣ ሰዓቶቹ፣ መኪናዎቹ፣ የራስ መነጽሮቹ፣ ስማርት መነጽሮቹ፣ የእጅ ኮንሶሎቹ፣ Stream Deck እና ትናንሾቹ ነገሮች እስካሁን የሠሩት በኢሙሌተሮችና በሲሙሌተሮች ውስጥ ብቻ ነው፤ ባለ አዝራር ስልኮቹ ደግሞ እንደ እነሱ በተዘጋጀ ብራውዘር ውስጥ ብቻ፤ እውነተኛ ጌምፓድ ወይም Steam Deck እስካሁን ማንም አልሞከረም። አላችሁ? [እንዴት እንደነበር ንገሩን](#tried-by-humans)።

- ✍️ **ሦስት የአጻጻፍ መንገዶች፣ እንደልብ የሚቀላቀሉ።** ለስክሪኖችና ለምናሌዎች HTML እና CSS፣ ለስህተት ማረሚያ ፓነሎችና ለመሣሪያዎች immediate mode፣ ለመተግበሪያዎች ደግሞ በማጠናቀር ጊዜ በሚመረመር `ui!` ማክሮ የሚጻፉ retained ዊጀቶች።
- 🔗 **ኮዳችሁን የሚጠራ ማርክአፕ።** `{{money(gold)}}` ዋጋ ያሳያል፣ `{{if ready}}…{{/if}}` ምን እንደሚታይ ይመርጣል፣ `on:activated="{{buy(item.id)}}"` ደግሞ የእናንተን ተቀባይ ይጠራል፣ በRust፣ C፣ C#፣ Lua፣ Python፣ Godot ወይም በስክሪፕት ([እንዴት](../../docs/binding.md))።
- 📐 **በድሩ የራሱ ደረጃዎች የሚሠራ አቀማመጥ።** Flexbox፣ ግሪድ፣ ፍሎት፣ ፖዚሽን እና በመስመር ውስጥ ያለ ጽሑፍ፣ የብራውዘር ሠሪዎች በጋራ በሚጠቀሙባቸው ፈተናዎች ይለካሉ። JavaScript ከማይፈልጉት 21,317 የCSS ፈተናዎች Ruin ከሦስት አራተኛ በላይ የሚሆኑትን ያልፋል ([ምን ምን እንደሚሸፍኑ](#web-standards))።
- ⚡ **ፈጣን፣ በእያንዳንዱ ፍሬምም ፈጣን።** ስታይሉ፣ አቀማመጡ ወይም ሥዕሉ እንደገና የሚሠራው ለውጡ የሚደርስበት ብቻ ነው። ሽግግሮች፣ ኪፍሬሞችና 3D ግልበጣዎች በGPU ሰዓት ይሄዳሉ፣ ምንም እንደገና አይደረደርም። ምንም የማይከሰትበት ፍሬም ከአንድ ማይክሮሰከንድ በታች ይወስዳል።
- 🎮 **ለጌሞች የተሠራ።** የRuin የራሱ መስኮት [ጌምፓዶችን ያነባል](../../docs/guide.md#gamepads-in-the-window)፣ ገጾችም በተጫዋቹ እጅ ያለውን ጌምፓድ [አዝራሮች](../../docs/input.md#pictures-of-the-buttons) ያሳያሉ። በተከፈለ ስክሪን ላይ እያንዳንዱ ተጫዋች የራሱን የጽሑፍ ጠቋሚና የስክሪን ላይ የቁልፍ ሰሌዳ ያገኛል፣ `ruin check --deck` ደግሞ ለSteam Deck ያነሰ ጽሑፍን ያገኛል። በሞተራችሁ ውስጥ Ruin የእናንተን የሥራ ሥርዓትና የእናንተን ሠዓሊ መጠቀም ይችላል።
- 🛰️ **በዓለሙ ውስጥ የሚቆም UI።** [ከmacroquad በስተቀር ከላይ ባሉት ሞተሮች ሁሉ](../../docs/world.md) ገጽ በ3D ትዕይንቱ ውስጥ መንጠልጠል ይችላል፣ በመሃል ምንም ቴክስቸር ሳይኖር በቀጥታ በፍሬሙ ውስጥ ይሣላል፦ ከየትኛውም ርቀት የጠራ፣ በአንባቢው ዙሪያ የታጠፈ፣ ንብርብሮቹ ከእሱ ወጣ ብለው የቆሙ፣ የጌሙም ነገሮች ከፊቱ የሚያልፉ። በUnreal ውስጥ ማንሻው ወይም መለኪያው [እዚያው ያለ እውነተኛ ዕቃ](../../examples/unreal/README.md#controls-the-game-draws) ሊሆን ይችላል፦ [Cold Berth](../../examples/unreal/README.md#cold-berth) ሌላ ምንም HUD የሌለው ጌም ነው።
- 🏠 **በእያንዳንዱ ሥርዓት ላይ እንደ ቤቱ።** `ruin:native` የሚባል አንድ ስታይል፣ በሚሠራበት ላይ ተመሥርቶ Windows 11፣ macOS፣ GNOME፣ KDE፣ iOS ወይም Android ይመስላል፣ የተጠቃሚውንም ጨለማ ሁነታ ይከተላል። ስክሪን አንባቢዎች በኮምፒውተሮች ላይ በRuin መስኮት ውስጥ ያለውን ገጽ ያነባሉ፣ በድሩም ላይ እንዲሁ። ወይም ሥርዓቱን ተዉትና ምንም የማይመስለው መልክ ስጡት።
- 🔌 **GPU አያስፈልግም።** የRuin የCPU ሠዓሊ እነዚያኑ ገጾች ይሥላል፣ እንደ GPU-ውም የተለወጠውን ብቻ እንደገና ይሥላል። ያለ GPU ኮድ ሲገነባ ለተከተቱ የLinux መሣሪያዎችም ይስማማል፦ ኪዮስኮች፣ የመቆጣጠሪያ ፓነሎች፣ ትናንሽ ቦርዶች።
- 🌍 **እውነተኛ ጽሑፍ።** በትክክል የተቀረጸ ጽሑፍ፣ ከአንድ የስታይል ሉህ ከቀኝ ወደ ግራ የሚሄዱ ገጾች፣ ባለ ቀለም ኢሞጂ፣ ሒሳብ፣ በማንኛውም መጠን የጠራ MSDF ጽሑፍ፣ እንዲሁም በእያንዳንዱ ቋንቋ ሳጥኑ ውስጥ እንዲገባ የሚያንስ ወይም የሚያድግ ጽሑፍ።
- ✨ **ጣፋጮቹ ነገሮች።** የጀርባ ማደብዘዝ፣ ማጣሪያዎች፣ 3D ትራንስፎርሞችና 3D እይታዎች፣ የምስል ጠርዞች፣ SVG፣ Lottie፣ ግሬዲየንቶች፣ በRust ተጽፈው ከCSS የሚቀመጡ የራሳችሁ የGPU ኢፌክቶች፣ ዶኪንግ፣ 100,000 ረድፎች ያሏቸው ቨርቹዋል ሠንጠረዦች፣ እና ጎትቶ መጣል።
- 🔍 **መርማሪና የፍሬም ማረሚያ አብረው የተሠሩ።** በRuin መስኮት ውስጥ፣ ወይም ከላይ ባሉት ሞተሮች በማንኛቸውም በጌማችሁ ውስጥ Ctrl+Shift+W ተጫኑ፤ አንድ ኤለመንት መርጣችሁ ስታይሎቹን፣ አኒሜሽኖቹንና የሠራውን የማርክአፕ ወይም የኮድ መስመር ታያላችሁ። መንተፋተፍ ሲኖር በዙሪያው ያሉትን ፍሬሞች ቅዱና እያንዳንዱ ምን ያህል እንደፈጀ ለማየት ወደ ኋላ ተመለሱ፣ ወይም አንዱን ያዙና በየሥዕሉ ደረጃ መልሳችሁ አጫውቱት። ትንሽ የአፈጻጸም ማሳያ የመጨረሻዎቹን 120 ፍሬሞች ያሳያል፣ ከቅርቡ ዳግም ግንባታ ጀርባ ያለውንም ኤለመንት በስም ይጠራል፤ `ruin capture` ደግሞ የተቀመጠ ፍሬም ወይም ቅጂ በኋላ ያነባል ([እንዴት](../../docs/inspector.md))።

<a id="how-it-works-by-a-button"></a>

## እንዴት እንደሚሠራ፣ በአንድ አዝራር አንደበት

<a href="https://azazel-labs.github.io/Ruin/film/#lang=am"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ ፊልሙን አጫውቱ**](https://azazel-labs.github.io/Ruin/film/#lang=am)፦ አንድ አዝራር ከማርክአፕ ወደ ፒክሰሎች እንዴት እንደሚደርስና ክሊክ ወደ ገጹ እንዴት እንደሚመለስ የሚያሳይ ሃያ ዘጠኝ ደቂቃ። ቪዲዮ አይደለም። እያያችሁት Ruin እያንዳንዱን ፍሬም ይሥላል፤ ፊልሙ፣ ተራኪው፣ ድምፆቹና ማጫወቻው ሌላ ምንም የማያስፈልገው [አንድ የHTML ፋይል](../../examples/film/player) ናቸው።

<a id="see-it-in-action"></a>

## ሲሠራ እዩት

ከታች ያለው እያንዳንዱ ቅንጭብ Ruin ራሱን ሲሥል ነው፦ ገጽ ወይም የRust መተግበሪያ ተጠቃሚ እንደሚያደርገው በመዳፊት፣ በቁልፎችና በመተየብ ተጫውቶ፣ ፍሬም በፍሬም የተቀዳ።

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>በCSS ሕግ የሚሠራ አቀማመጥ</b>፦ ወደ ቀጣዩ መስመር የሚታጠፍ flex፣ ግሪዶችና ጽሑፍ፣ በእያንዳንዱ ስፋት እንደገና ይደረደራሉ (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>ከስፋቱ ጋር የሚስማሙ ግሪዶች</b>፦ ሚዲያ ኩዌሪዎች፣ ስፓኖችና <code>order</code> በሥራ ላይ ያለ ዳሽቦርድን ከአራት ዓምዶች ወደ አንድ ያመጣሉ፣ አሞሌዎቹም በዚህ ሁሉ ጊዜ በGPU ላይ ይንቀሳቀሳሉ (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
በimmediate mode <b>100,000 ረድፎች</b>፣ በአንድ ጊዜ አንድ ስክሪን ሙሉ ብቻ ይገነባሉ፦ ደርድሩ፣ የዓምድ መጠን ቀይሩ፣ አጣሩ፣ ምረጡ (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>ለአፍታም የማይቆም የጌም HUD</b>፦ አሞሌዎች፣ የመጠባበቂያ ጊዜዎች፣ 2,400 ነጥቦች ያሉት ራዳር፣ ጠላቶችና የጉዳት ቁጥሮች፣ መተግበሪያው በየፍሬሙ በRuin ፈጣን መንገዶች የሚጽፋቸው በሺዎች የሚቆጠሩ ኤለመንቶች፣ በቀስት ቁልፎች ወይም በd-pad የሚሠራ የማቆሚያ ምናሌ፣ ይህ ሁሉ ጌሙ ራሱ በአንድ canvas ውስጥ በአንድ የሼደር ዙር በሚሥለው ዓለም ላይ (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>፣ <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>በአንድ ጊዜ 14,400 አኒሜሽኖች</b>፦ 4,800 ሰቆች በGPU ሰዓት ይዞራሉ፣ ቀለም ይቀይራሉ፣ ይደበዝዛሉ፤ ሲጫወቱ ምንም እንደገና አይደረደርም (<a href="../../examples/stress.html"><code>stress.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>መስኮችና ትኩረት</b>፦ መዳፊት ማሳረፍ፣ መጫን፣ መተየብ፣ Tab (<a href="../../examples/input.html"><code>input.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ በቀጥታ</a>)።</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>የጌም ምናሌ</b>፣ በመዳፊትና በቁልፎች፣ የጌምፓድ d-pad እንደሚያደርገው (<a href="../../examples/menu.html"><code>menu.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
ያለ ምንም ኮድ <b>ጎትቶ መጣል</b>፦ <code>draggable</code>፣ <code>dropzone</code> እና <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ በቀጥታ</a>)።</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>እያንዳንዱ መቆጣጠሪያ</b>፣ አንድ የቶከኖች የስታይል ሉህ (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
ከዚያው የስታይል ሉህ <b>ከቀኝ ወደ ግራ</b>፦ አመክንዮአዊ ባሕርያት (<code>margin-inline</code>፣ <code>border-inline-start</code>፣ <code>border-start-end-radius</code>) <code>direction</code>-ን ይከተላሉ፣ የዓረብኛ ጽሑፍም በትክክል ይቀረጻል፣ ቅደም ተከተሉም ይስተካከላል (<a href="../../examples/directions.html"><code>directions.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>ዘመናዊ CSS፣ ኮድ የለም</b>፦ <code>:has(input:checked)</code> ምልክት በተደረገበት ላይ ተመሥርቶ እያንዳንዱን ካርድ፣ ቁጥሩንና አዝራሩን ያስጌጣል፣ እያንዳንዱ ቀለም <code>oklch()</code> ነው ወይም ከእሱ በ<code>color-mix()</code> እና በአንጻራዊ ቀለሞች የተሠራ ነው፣ ሕጎቹም አንዱ በሌላው ውስጥ ይጻፋሉ (<a href="../../examples/loadout.html"><code>loadout.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>የኮንቴነር ኩዌሪዎች</b>፦ አንድ የክፍል ካርድ፣ ሦስት አቀማመጦች፣ እያንዳንዱን <code>@container</code> የሚመርጠው በመስኮቱ ሳይሆን ካርዱ በተቀመጠበት ፓነል ስፋት ነው፤ በቼክቦክስ ላይ ባለ <code>:has()</code> የሚከፈትና የሚዘጋ እጥፋት ዝርዝሩን በ<code>width</code> ሽግግር ያንሸራትተዋል፣ ካርዶቹም በመንገድ ላይ እያሉ አቀማመጣቸውን ይቀይራሉ (<a href="../../examples/squad.html"><code>squad.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>የFlex ሽግግሮች</b>፦ በ<code>drop-shadow</code> የሚያበሩ የSVG ጥላ ምስሎች ያሉት የጀግና መምረጫ፤ መዳፊት ሲያርፍ <code>flex-grow</code> ቀስ እያለ ይለወጣል፣ እያንዳንዱ ፓነልም ሲሰፋ ስሙን በ<code>cqi</code> መለኪያዎች ያሳድጋል፣ ቁጥሮቹንም በ<code>@container</code> ያሳያል፣ ሁሉም በእንቅስቃሴ ላይ እያለ፤ ጀግና መምረጥ አንድ ሬዲዮ እና <code>:has()</code> ነው፣ ኮድ የለም (<a href="../../examples/heroes.html"><code>heroes.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>የአቀማመጥ ሽግግሮች</b>፦ እያንዳንዱ ረድፍ በየድርድሩ ያለውን ቦታ እንደ ብጁ ባሕርይ ይይዛል፣ <code>top</code> ደግሞ የተመረጠውን ይከተላል፤ <code>top</code> ቀስ እያለ ስለሚለወጥ ገጹ በየፍሬሙ እንደገና ይደረደራል፣ ረድፎቹም ወደ አዲስ ቦታቸው ይንሸራተታሉ፣ በአንድ ሬዲዮ እና በ<code>:has()</code>፣ ያለ ኮድ (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>በፓድ መንቀሳቀስ</b>፦ <code>navkeys="dpad"</code> በላይና በታች ቁልፎች በቅንብሮች ዝርዝር ውስጥ ይሄዳል፣ ግራና ቀኝ የሚቀበሉ ተንሸራታቾችን፣ የሬዲዮ አዝራሮችንና ተቆልቋይ ዝርዝርን እያለፈ፣ Enter ደግሞ ማብሪያ ይቀይራል፤ ቅድመ እይታውና እገዛው በ<code>:has()</code> ምላሽ ይሰጣሉ፣ ያለ ኮድ (<a href="../../examples/settings.html"><code>settings.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>በተከፈለ ስክሪን ላይ የቁልፍ ሰሌዳዎች</b>፦ አራት ተጫዋቾች እያንዳንዳቸው በራሳቸው ፓድና በስክሪን ላይ የቁልፍ ሰሌዳ የራሳቸውን ክምችት ይፈልጋሉ፣ በQWERTY፣ በAZERTY፣ ከA እስከ Z ባለ ግሪድ እና ለd-pad በተደረደረ ግሪድ፣ ሁሉም በአንድ ጊዜ፣ ያለ ሥርዓቱ የቁልፍ ሰሌዳ፤ እያንዳንዱ የቁልፍ ሰሌዳ በተጫዋቹ ክፍል ውስጥ ይቆያል (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>መልሕቅ አቀማመጥ</b>፦ እያንዳንዱ ጠቃሚ ምክርና ምናሌ በ<code>position-area</code> ከቦታው አጠገብ ይቀመጣል፣ ጠርዝ ላይ ደግሞ በ<code>position-try-fallbacks</code> ይገለበጣል፤ መዝገቡ ሲሸበለል መለያው የሚያመለክተውን ተልእኮ ይከተላል፣ ተልእኮው ከእይታ ሲወጣም <code>position-visibility</code> ይደብቀዋል፣ ያለ ኮድ (<a href="../../examples/anchors.html"><code>anchors.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
በማንኛውም ቋንቋ <b>የሚገጥም ጽሑፍ</b>፦ <code>text-fit: shrink</code> እያንዳንዱን መለያ አዝራሩ ውስጥ እንዲገባ ያህል ብቻ ያሳንሰዋል፣ <code>text-fit: grow</code> ርዕሱን እስከ ስፋቱ ያሳድገዋል፣ የRuin የራሱ <code>text-fit: shrink box</code> ደግሞ ምክሩን ሳጥኑ ውስጥ በሚገባ መጠን እንደገና ያጥፈዋል (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Immediate mode</b>፣ እንደ ImGui የሚጻፍ (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ በቀጥታ</a>)።</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Retained ዊጀቶች</b>፣ ከ<code>ui!</code> ማክሮና ከውሂብ ትስስር ጋር (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ በቀጥታ</a>)።</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
በimmediate mode <b>የጌም ኤዲተር</b>፦ ዛፍ፣ ተቆልቋይ ዝርዝሮች፣ ምናሌዎች፣ እና <a href="../../docs/properties.md">ከstruct</a> የተገነባ መርማሪ (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ በቀጥታ</a>)።</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
በGPU ሰዓት ላይ <b>ኪፍሬሞችና ሽግግሮች</b>፣ ምንም እንደገና አይደረደርም (<a href="../../examples/animation.html"><code>animation.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>የተመዘገቡ ብጁ ባሕርያት</b> (<code>@property</code>) በሽግግርና በአኒሜሽን ይለወጣሉ፣ ስለዚህ የግሬዲየንት ማዕዘን ወይም የቀለበት ሂደት ለስለስ ብሎ ይንቀሳቀሳል (<a href="../../examples/property.html"><code>property.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
በፐርስፔክቲቭ <b>3D ትራንስፎርሞች</b>፣ ሲዞሩ የሚደበቁ ገጽታዎች ይዘው (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>ፐርስፔክቲቭ</b>፦ በ3D የዞረ እያንዳንዱ ሽፋን በቀጥታ በፕሮጀክሽኑ በኩል ይሣላል፣ ስለዚህ ርዕሶችና ሥዕሎች በእያንዳንዱ ጥልቀት ይጠራሉ፤ እያንዳንዱ ወዴት እንደሚዞር የሚወሰነው ከተመረጠው አጠገብ የት እንደተቀመጠ ነው፣ በ<code>:has()</code> እና በወንድማማች አጣማሪዎች በኩል፣ በ<code>transform</code> ሽግግርም ወደዚያ ይንሸራተታሉ (<a href="../../examples/library.html"><code>library.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3D እይታዎች</b>፦ የአንድ ኤለመንት ሳጥን የራሱን ካሜራ ያገኛል፣ ጥቂት የRust መስመሮችም በየፍሬሙ ቀለበቶችን፣ ቅስቶችን፣ ዲስኮችንና ቀስቶችን ይሥሉበታል፣ በማንኛውም ማዕዘን በትክክለኛ ፕሮጀክሽን፤ ክሊክ ከሥሩ ያለውን ቅርጽ ይመርጣል፣ የጥሪ ስሞቹም በትዕይንቱ ውስጥ ባሉ ነጥቦች ላይ የተሰኩ ተራ ማርክአፕ ናቸው (<a href="../../examples/radar.html"><code>radar.html</code></a>፣ <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>ብርሃን ያረፈባቸው ሉሎችና ካፕሱሎች</b>፦ በ3D እይታ ውስጥ ሉል ማለት ከአንድ ብርሃን ጥላ በሚሰጠው ግሬዲየንት የተሞላ ትክክለኛ ቅርጹ ነው፣ ነጸብራቁን ጨምሮ፣ ካፕሱል ደግሞ እንደ ዘንግ በጎን በኩል ጥላ ያገኛል፤ ትንሽ የRust መተግበሪያ የካፌይንን አቶሞችና ትስስሮች ከኋላ ወደ ፊት ደርድሮ በየፍሬሙ ይሥላቸዋል፣ በተመረጠው አቶም ላይ ያለው መለያም በእሱ ላይ የተሰካ ማርክአፕ ነው (<a href="../../examples/molecule.html"><code>molecule.html</code></a>፣ <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>ሙሉ ደሴት እንደ አንድ ካርታ</b>፦ አንድ 3D እይታ ከባሕር ዳርቻ እስከ ጎዳናዎቹ ይሄዳል፣ በመሃል ምንም መጫን የለም። የRust መተግበሪያ ደሴቱን ሠርቶ GPU-ው በሚያቆያቸው ሞዴሎች ያስረክባል፣ በሩቅ ሻካራዎቹ፣ በቅርብ ረቂቆቹ፤ ስሞቹና አዶዎቹ መሬት ላይ የተሰኩና አንዳቸው ለሌላው ቦታ የሚለቁ ማርክአፕ ናቸው፣ መንገድ መሪውም ከተሳሳተ መታጠፊያ በኋላ ሌላ መንገድ ያገኛል። በመዳፊት፣ በጣቶች ወይም በጌምፓድ ይሠራል (<a href="../../examples/city.html"><code>city.html</code></a>፣ <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>ልትቆፍሩት የምትችሉት መሬት</b>፦ በ3D እይታ ውስጥ የቮክሰል መልክዓ ምድር፣ ገጽታው በmarching cubes የሚገኝ፣ ስለዚህ ዋሻዎችና የተንጠለጠሉ ቋጥኞች አሉት፣ ግን ለስላሳ ሆኖ ይቆያል። መቆፈር፣ መገንባትና ማለስለስ የነኩትን ክፍል ብቻ እንደገና ይሠራሉ (<a href="../../examples/voxels.html"><code>voxels.html</code></a>፣ <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>ጸንተው የሚቆሙ የምርኮ መለያዎች</b>፦ እያንዳንዱ ስም ዕቃው ሲወድቅ መተግበሪያው የሚሠራው አዝራር ነው፣ በ3D እይታ ውስጥም ከዕቃው በላይ ይቀመጣል። ቅርብ ያለውን ክፍት ቦታ ይይዛል፣ ካሜራው ጀግናውን ሲከተልም ቦታውን አይለቅም፤ አንድ ዕቃ ማንሳት ሌላ ስም አያንቀሳቅስም። ቦታ የሚመርጠው ኮድ ልትዋሱት የምትችሉት ራሱን የቻለ ትንሽ ፋይል ነው (<a href="../../examples/loot.html"><code>loot.html</code></a>፣ <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>እየተተየበ የሚወጣ ሥዕላዊ ልብ ወለድ</b>፦ እያንዳንዱ ፊደል በራሱ የአኒሜሽን መዘግየት ይታያል፣ ስለዚህ በመተየብ ላይ ያለ መስመር ከሰዓቱ በቀር ምንም አያስከፍልም፣ ገጸ ባሕርያቱም ትየባው ያንን ወደሚያስደርጋቸው ቃል ሲደርስ ምላሽ ይሰጣሉ። ታሪኩም ማርክአፕ ነው፣ በእንግሊዝኛ፣ በጀርመንኛና በዓረብኛ፣ የሚመረጡ መልሶችና ሁለት መጨረሻዎች አሉት፤ ትንሽ የRust መተግበሪያ ያነበዋል (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>፣ <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>የተደበቁ መስመሮች፣ ደብዝዘው</b>፦ በ3D እይታ ውስጥ የተሞሉ ሉሎችና ካፕሱሎች ከኋላቸው ያሉትን መስመሮች ይደብቃሉ፤ Ruin እያንዳንዱን መስመር፣ ቀለበትና ምህዋር ከእይታ በሚወጣበት ቦታ ይከፍለውና ያንን ክፍል አደብዝዞ ይሥለዋል፣ ስለዚህ የፕላኔቷ ሌላኛው ጎንና ከኋላዋ የሚሄዱት ምህዋሮች አሁንም ይለያሉ፤ የጨረቃዎቹ ስሞች በ3D የተቀመጡ ጽሑፎች ናቸው (<a href="../../examples/orbits.html"><code>orbits.html</code></a>፣ <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>የClip-path ቅርጾች</b>፦ <code>polygon()</code>፣ <code>circle()</code> እና <code>inset()</code> በሼደሩ ውስጥ ለእያንዳንዱ ፒክሰል በትክክል ይሰላሉ፣ በማንኛውም መጠን የጠሩ፣ ያለ ጭምብል፤ የአርማው አሥራ ሁለት ነጥቦች በተመዘገቡ ብጁ ባሕርያት ላይ ተቀምጠዋል፣ ስለዚህ በሽግግር ከቅርጽ ወደ ቅርጽ ይለወጣል (<a href="../../examples/achievements.html"><code>achievements.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>ዶኪንግ</b>፦ ትርን ወደ ፓነል ጠርዝ ጎትታችሁ ፓነሉን ክፈሉት፣ በትሮቹ መካከል አስገብታችሁ እዚያ ደርቡት፣ ወይም በራሱ ፓነል ውስጥ ጥላችሁ ልታንቀሳቅሱትና መጠኑን ልትቀይሩት በምትችሉት መስኮት ውስጥ አንሳፍፉት፤ አቀማመጡ መተግበሪያው የሚይዘውና እንደ አንድ የጽሑፍ መስመር የሚያስቀምጠው ዋጋ ነው (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>የዊጀት መርማሪው</b>፦ በማንኛውም የRuin መስኮት፣ ወይም በC API በኩል በጌም መስኮት ውስጥ Ctrl+Shift+W። አንድ ኤለመንት መርጣችሁ ሳጥኑን፣ የት እንደተጻፈ፣ ስታይሎቹን፣ ካስኬዱንና አኒሜሽኖቹን እዩ፣ ጠርዝ ላይ ተለጥፎ ወይም ልታንቀሳቅሱትና መጠኑን ልትቀይሩት በምትችሉት ተንሳፋፊ መስኮት (<a href="../../docs/inspector.md">ምርመራ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>ኮዳችሁን ያውቃል።</b> በRust ወይም በC በተገነባ UI ውስጥ መርማሪው እያንዳንዱን ዊጀት የገነባውን መስመር ያሳያል። መተግበሪያው ላይ ስትጠቁሙ ይከተላችኋል፤ መስመር ላይ ክሊክ ብታደርጉ በኤዲተራችሁ ይከፈታል፣ ወይም በእሱ አጣርታችሁ የገነባውን ሁሉ አግኙ (<a href="../../docs/inspector.md#where-code-built-a-widget">የኮድ ቦታዎች</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>ጣዕሞች</b>፦ አንድ ጥሪ የእያንዳንዱን መቆጣጠሪያ መልክ ይቀይራል፣ ከተጨናነቀ ኤዲተር እስከ በትዕይንቱ ላይ ያለ የጌም HUD (<code>set_flavor</code>፣ <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ በቀጥታ</a>)።</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
<b>Lottie</b> አኒሜሽኖች፣ እንደ ኤለመንት (<a href="../../examples/loader.html"><code>loader.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ በቀጥታ</a>)።</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>የጀርባ ማጣሪያዎች</b>፦ በአኒሜሽን የሚለወጡ ማደብዘዝና የቀለም ሙላት (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>በRust የተጻፉ ኢፌክቶች</b>፣ በስም ተመዝግበው ከCSS የሚቀመጡ፦ <code>effect: lightning</code>፣ ለቀለም፣ ለብዛትና ለርቀት ሽግግሮች በለስላሳ ከሚቀይሯቸው ብጁ ባሕርያት ጋር (<a href="../../examples/effects.html"><code>effects.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ በቀጥታ</a>)።</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>የማዋሃጃ ሁነታዎች</b>፦ የCSS <code>mix-blend-mode</code> አሥራ ስድስቱም፣ ከmultiply እስከ luminosity፣ በGPU እና በCPU ላይ በእኩል (<a href="../../examples/blend.html"><code>blend.html</code></a>፣ <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ በቀጥታ</a>)።</td></tr>
</table>

<a id="write-it-your-way"></a>

## በራሳችሁ መንገድ ጻፉት

አዲስ ናችሁ? [መጀመሪያ](../../docs/start.md) ለእያንዳንዳቸው የሚቀዳ ሙሉ ፕሮግራም አለው።

**HTML እና CSS**፣ ስታርሙ ወዲያው እንደገና የሚጫኑ፣ Ruin በሚደግፈው ቦታ በድር ደረጃ CSS፦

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

ለማየት `menu.html` ብላችሁ አስቀምጡትና በ`ruin` ትእዛዝ ክፈቱት፣ እሱንም [Rust](https://rustup.rs) 1.93 ወይም ከዚያ በኋላ ያለው ይጭነዋል፦

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

በLinux ላይ መጀመሪያ የlibudev ሄደሮችን ጫኑ (`apt install libudev-dev`፣ ወይም `dnf install systemd-devel`)፦ መስኮቱ ጌምፓዶችን የሚያነበው በእሱ ነው።

ወይም ምንም ሳትጭኑ ገጽን [በብራውዘራችሁ](https://azazel-labs.github.io/Ruin/playground/) አርሙ። በRust መተግበሪያ ውስጥ አንድ መስመር ነው፦

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Immediate mode**፣ Dear ImGui እንደሚጻፈው። ያንኑ UI የሚገነባ ፍሬም ምንም አይለውጥም፦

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

ውሂባችሁን የሚከተሉ **retained ዊጀቶች**፣ ስህተቶች ሲጠናቀር ይያዛሉ፦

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

## በሞተራችሁ ውስጥ አስገቡት

ለUnreal፣ Unity፣ Godot፣ Bevy፣ macroquad እና Lumina [እያንዳንዱ እትም](https://github.com/Azazel-Labs/Ruin/releases/latest) የሚወርድ ተሰኪ አለው፦ ፍቱትና `setup.bat` ወይም `setup.sh`-ን ከጌማችሁ አቃፊ ጋር አስኪዱ። ካስፈለጋችሁ Rust-ን ይጭናል፣ ከምንጩ ይገነባል፣ ተሰኪውንም ሞተሩ በሚፈልግበት ቦታ ያስቀምጣል።

- **Rust፦** አንድ crate፣ `ruin`፤ መስኮቱ፣ የGPU ሠዓሊውና እያንዳንዱ የአጻጻፍ መንገድ ከfeature ጀርባ ናቸው። ያለ እነሱ ምንም የGPU ወይም የመስኮት ኮድ አይጠናቀርም።
- **የራሳችሁ ሠዓሊ፦** የRuin-ን የማሳያ ዝርዝር ወይም የእያንዳንዱን ፍሬም ልዩነት አንብቡና በራሳችሁ መንገድ ሣሉት።
- **C እና C++፦** አንድ ላይብረሪ አገናኙ፣ በየፍሬሙ አንዴ ጥሩት፣ የሚመልሰውንም በአንድ ሼደር ሣሉት፣ በDear ImGui እንደምታደርጉት። [`ruin.h`](../../crates/ruin-capi/include/ruin.h) በራሱ ይመነጫል፣ በCI-ም ይመረመራል።
- **C# እና Unity፦** የሙሉው C API P/Invoke ማያያዣዎች፣ ከሄደሩ ጋር የሚመነጩና በCI የሚፈተኑ ([ሰነዶች](../../docs/csharp.md))፣ እንዲሁም ገጽ የሚያሳይ የUnity ኮምፖነንት ([ምሳሌ](../../examples/unity/README.md))።
- **Lua፦** ተራ የLua ሠንጠረዥ የሚያሳይ ገጽ፣ ለLuaJIT እና ለLÖVE፣ በሙሉው C API ላይ ([ሰነዶች](../../docs/lua.md))።
- **Swift፦** የገጽ ኤለመንት ሁሉን ነገሩን እንደያዘ እሴት፣ በሙሉው C API ላይ ([ሰነዶች](../../docs/swift.md))፣ እንዲሁም [የApple Watch መተግበሪያ](../../examples/apple-watch/README.md)።
- **Python፦** ዋጋዎቻቸው ተራ list፣ dict እና dataclass የሆኑ መስኮቶችና ምስሎች፣ ገጹ ለሚጠራቸው ነገሮች ዲኮሬተሮች ይዘው ([ሰነዶች](../../docs/python.md))።
- **ማንኛውም ሌላ ቋንቋ፦** C API-ው በአንድ የJSON ፋይል ተገልጿል፣ መጠቅለያ እንዲመነጭበት ታስቦ የተሠራ ([መመሪያ](../../docs/other-languages.md))።
- **የራሳችሁ የአጻጻፍ መንገድ፦** እያንዳንዱን አዲስ ቅጂ ከቀዳሚው ጋር ማዛመድ በRust እና በC ለሁሉም ክፍት ነው፣ ስለዚህ አንድ ጨዋታ የራሱ ቋንቋ ሊኖረው ይችላል። ናሙናው ከLua ጋር የተቀላቀለ HTML እና CSS ነው ([መመሪያ](../../docs/front-ends.md))።
- **Godot 4፦** በGodot የራሱ `RenderingDevice` የሚሣል `RuinView` ኖድ፣ በ3D ትዕይንታችሁ ላይ፣ እና በC# ያው የሆነው `RuinPage` ([ምሳሌ](../../examples/godot/README.md))።
- **Bevy 0.20፦** `RuinPage` ኮምፖነንት፣ በBevy የራሱ የGPU መሣሪያ ላይ የሚሣል፣ ክሊኮቹም የBevy ክስተቶች የሆኑ ([ምሳሌ](../../examples/bevy/README.md))።
- **Unreal Engine 5፦** በ[Ferreal](https://github.com/Azazel-Labs/Ferreal) በRust የተጻፈ `URuinView`፣ በUnreal GPU ላይ በRuin የራሱ ሼደር የሚሣል ([ምሳሌ](../../examples/unreal/README.md))። በC++ ብቻ የተሠራ ተሰኪ በምትኩ አስቀድሞ የተገነባ ላይብረሪ ይወስዳል፣ Rust-ም አያስፈልገውም ([እንዴት](../../docs/consoles.md#in-unreal-engine))።
- **Lumina 0.1፦** ከመስኮቱ በላይ ያለ ወይም በዓለም ውስጥ የቆመ ገጽ፣ የአንድ C++ ሞተር የራሱ የVulkan ሠዓሊ በC API በኩል የሚሥለው፣ ሼደሮቹ በSlang የተጻፉ ([ምሳሌ](../../examples/lumina/README.md))።
- **macroquad 0.4፦** በጌም ዑደታችሁ ውስጥ የምታድሱትና የምትሥሉት `RuinPage`፣ በኮምፒውተሮች፣ በብራውዘሮችና በስልኮች ላይ ([ምሳሌ](../../examples/macroquad/README.md))።
- **የድምፅ ተሰኪዎች፦** ገጽ እንደ VST3 ወይም CLAP ተሰኪ ኤዲተር፣ በሙዚቃ መተግበሪያው የራሱ መስኮት ውስጥ፣ ከተሰኪው መለኪያዎች ጋር የተያያዙ መዞሪያዎች ይዞ ([ምሳሌ](../../examples/audio-plugin/README.md))።
- **የተከተቱ መሣሪያዎች፦** X11 ወይም Wayland ባለው Linux ላይ `window-software` የሚባለው feature በCPU ብቻ የሚሣል መስኮት ይከፍታል፣ በግንባታውም wgpu የለም። የRust መደበኛ ላይብረሪ ያስፈልገዋል፣ ስለዚህ ኦፐሬቲንግ ሲስተም ለሚያስኬዱ ቦርዶች እንጂ ለባዶ ማይክሮኮንትሮለሮች አይደለም። በራሳችሁ የGPU ሼደር የሚሣል canvas አሁንም GPU ያስፈልገዋል።
- **ዴስክቶፕ የሌለው Linux፦** መጫኛ፣ ኪዮስክ ወይም የመቆጣጠሪያ ፓነል፣ ያለ X11 ወይም Wayland። በ`linux-console-kms` feature ገጹ በቀጥታ ወደ ስክሪኑ ይሄዳል (KMS)፣ Ruin-ም የቁልፍ ሰሌዳውን፣ መዳፊቱንና የንክኪ ስክሪኑን ራሱ ያነባል ([ምሳሌ](../../examples/installer/README.md)፣ [እንዴት](../../docs/guide.md#on-linux-without-a-desktop))። በሌላ በማንኛውም ቦታ በ`ruin::paint::cpu::Renderer` ማህደረ ትውስታ ውስጥ ሣሉና RGBA8 ፒክሰሎቹን ወደ ስክሪናችሁ ቅዱ።
- **Linux የሚያስኬዱ ሬትሮ የእጅ ኮንሶሎች፦** እንደ Anbernic ላሉት የጌም ማስጀመሪያ፣ CPU-ው በቀጥታ በከርነሉ ፍሬምባፈር ውስጥ የሚሥለው፣ በኮንሶሉም የራሱ አዝራሮች የሚሠራ። የእነሱ ፕሮሰሰር ያለው ቨርቹዋል ማሽን በየሌሊቱ ይጫወተዋል፣ በእውነተኛ ኮንሶል ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/handheld/README.md))።
- **የLinux ስልኮች፦** Phosh ወይም Plasma Mobile ባለው ስልክ ላይ ያው መስኮት፣ በዚያ ስልክ መልክና በራሱ የቁልፍ ሰሌዳ። በየሌሊቱ በቨርቹዋል ስልኮች ላይ ይሠራል፣ በእውነተኛ ስልክ ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/linux-phone/README.md)፣ [እንዴት](../../docs/guide.md#a-linux-phone-app))።
- **ተርሚናል፦** ያው ገጽ በጽሑፍ፣ በጠርዞችና በብሎክ ፊደላት የሚሣል፣ ከመዳፊት ጋር፣ በSSH በኩልም፣ ወይም ተርሚናሉ ምስል ማሳየት ከቻለ በእውነተኛ ፒክሰሎች ([ምሳሌ](../../examples/terminal/README.md)፣ [እንዴት](../../docs/guide.md#in-a-terminal))።
- **Stream Deck፦** ከአሥራ አምስቱም ቁልፎች ጀርባ አንድ ገጽ፣ በመካከላቸው ያለው ተደብቆ፣ በUSB የሚላከውም የተለወጠው ብቻ። Linux ተሰክቷል ብሎ ከሚያምነው ቨርቹዋል ጋር ይሠራል፣ በእውነተኛው ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/streamdeck/README.md))።
- **Nintendo DS፦** በእያንዳንዱ ስክሪን ላይ አንድ ገጽ ያለው፣ በስታይለስ የሚመታ ዛይሎፎን፤ ገጾቹ [አስቀድመው ተጠናቅረው](../../examples/small/README.md) 239 KB ናቸው። ኢሙሌተር በየሌሊቱ በምስልም በድምፅም ይጫወተዋል፣ በራሱ በኮንሶሉ ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/nds/README.md))።
- **Nintendo 3DS፦** ሙሉው Ruin፣ በCPU ላይ ተሥሎ በኮንሶሉ የግራፊክስ ቺፕ በሁለቱም ስክሪኖች ላይ የሚወጣ፣ በላይኛው ላይ ከጥልቀት ጋር። ኢሙሌተር በየሌሊቱ ይጫወተዋል፣ በራሱ በኮንሶሉ ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/3ds/README.md))።
- **PS Vita፦** ሙሉው Ruin፣ በCPU ላይ የሚሣል፣ የሚንሸራተቱትና የሚያድጉት ሥዕሎች ግን ለኮንሶሉ የግራፊክስ ቺፕ የተተዉ። ኢሙሌተር በየሌሊቱ ይጫወተዋል፣ በራሱ በኮንሶሉ ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/vita/README.md))።
- **Sony PSP፦** ሙሉው Ruin በ2004 በወጣ ኮንሶል ላይ። ኢሙሌተር በየሌሊቱ ይጫወተዋል፣ በራሱ በኮንሶሉ ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/psp/README.md))።
- **ስማርት መነጽሮች፦** ገጹ በምታዩት ነገር ላይ እንደ ብርሃን ሆኖ፣ በMeta Ray-Ban Display (ለማውረድ 70 KB) እና Ruin በስልኩ ላይ የሚስላቸውን ምስሎች በሚያሳየው በEven Realities G2 ላይ። በመነጽሩ መጠን በChrome ውስጥና በEven ሲሙሌተር ውስጥ ይሠራል፣ በእውነተኛ መነጽር ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/glasses/README.md))።
- **Playdate፦** ሙሉውን Ruin ለመያዝ በጣም ትንሽ የሆነ ኮንሶል፣ ስለዚህ [ገጹ አስቀድሞ ይጠናቀራል](../../examples/small/README.md)፣ የRuin flexbox አቀማመጥና ትንሽ ሠዓሊም በ66 KB ያሳዩታል። በPanic ሲሙሌተር ውስጥ ይሠራል፣ በPlaydate ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/playdate/README.md))።
- **Game Boy Advance፦** በተመሳሳይ መንገድ፣ በ91 KB፣ በሰከንድ 60 ፍሬሞች። ኢሙሌተር በየሌሊቱ ይጫወተዋል፣ በራሱ በኮንሶሉ ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/gba/README.md))።
- **Analogue Pocket፦** በተመሳሳይ መንገድ፣ በ320 በ240 እና በ16 ቢት ቀለም፣ በopenfpgaOS ላይ። ኢሙሌተር በየሌሊቱ ይጫወተዋል፣ በእውነተኛ Pocket ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/pocket/README.md))።
- **ESP32-C3፦** 400 KB ማህደረ ትውስታ ባለውና ኦፐሬቲንግ ሲስተም በሌለው ቺፕ ላይ የንክኪ ስክሪን፣ በተመሳሳይ መንገድ በ125 KB ገደማ የተሠራ። በየሌሊቱ በEspressif ኢሙሌተር ውስጥ ይሠራል፣ በእውነተኛ ESP32-C3 ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/esp32/README.md))።
- **ESP32፦** ያው ቴርሞስታት በእውነተኛ ቦርድ ላይ፣ በESP32-2432S028R ወይም "ርካሹ ቢጫ ስክሪን"፣ ከዲሴምበር 29, 2026 ጀምሮ። 320 በ240 የሆነው የንክኪ ስክሪኑ በሙሉ በሰከንድ 61 ጊዜ እንደ አዲስ ሊሣል ይችላል፣ በ16-ቢት ቀለም ([በምን ላይ እንደሠራና ምን እንደተለካ](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own))።
- **Raspberry Pi Pico፦** በተመሳሳይ መንገድ፣ ከ64 KB በታች (ከዚህ ውስጥ Ruin 29 ነው)፣ አራት አዝራሮች ባሉት ተሰኪ ስክሪን ላይ። የቺፑ ኢሙሌተር በእያንዳንዱ ለውጥ ያስኬደዋል፣ በእውነተኛ Pico ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/pico/README.md))።
- **Flipper Zero፦** በሚበሩ ወይም በሚጠፉ 128 በ64 ፒክሰሎች ላይ የዳይስ ጨዋታ፣ በተመሳሳይ መንገድ በ72 KB የተሠራ። ኢሙሌተር በየሌሊቱ ይጫወተዋል፣ በእውነተኛ ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/flipper/README.md))።
- **TI-89፦** በ1998 በወጣ የግራፍ ካልኩሌተር ላይ ያለ የንጥረ ነገሮች ሠንጠረዥ፣ ለ68000 ፕሮሰሰሩና ለ256 KB ማህደረ ትውስታው በተመሳሳይ መንገድ የተሠራ። ኢሙሌተር በየሌሊቱ ያስኬደዋል፣ በእውነተኛ ካልኩሌተር ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/calculator/README.md))።
- **NumWorks፦** በማጠቃለያ ፈተናው ስንት ማምጣት እንዳለባችሁ፣ ባለ ቀለም ስክሪን ባለው የግራፍ ካልኩሌተር ላይ፣ በተመሳሳይ መንገድ በ66 KB የተሠራ። የNumWorks የራሱ ሲሙሌተር በየሌሊቱ ያስኬደዋል፣ በእውነተኛ ካልኩሌተር ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/numworks/README.md))።
- **ኤሌክትሮኒክ ወረቀት፦** በ7.5 ኢንች ፓነል ላይ የቤት ዳሽቦርድ፣ በማደሶች መካከል ለሚተኛ ባለ ባትሪ ESP32-C3 በተመሳሳይ መንገድ የተሠራ። Ruin በፓነሉ ጥቂት ቀለሞች ይሥላል፣ የተለወጠውንም ብቻ ያድሳል። በሲሙሌተር ውስጥ ይሠራል፣ በእውነተኛ ፓነል ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/epaper/README.md)፣ [እንዴት](../../docs/guide.md#electronic-paper))።
- **ኢ-ሪደሮች፦** ለreMarkable እና ለአዳዲሶቹ Kobo የሚሆን የንባብ መተግበሪያ፤ ገጾቹ ያለ ብልጭታ በአንድ ማደሻ ይገለበጣሉ፣ አዝራሮቹም መጀመሪያ በጥቁርና ነጭ ይመልሳሉ። የአምራቹን የራሱን ሥርዓት በያዘ በኢሙሌተር ውስጥ ባለ reMarkable 2 ላይ ይሠራል፣ በእውነተኛ ላይ ግን ገና አልሠራም። Kobo ኢሙሌተር ስለሌለው ለእሱ የተጠናቀረው ብቻ ነው ([ምሳሌ](../../examples/ereader/README.md))።
- **የሚንቀሳቀስ ኤሌክትሮኒክ ወረቀት፦** ለM5Stack PaperS3 የግዢ ዝርዝር፣ ከጣት ሥር የሚሸበለልና እየተንሸራተተ የሚቀጥል። ፕሮግራሙ ባዶውን ፓነል ራሱ ያንቀሳቅሳል፣ እያንዳንዱ የቀለም ነጥብም ባለበት ሆኖ ይዞራል፣ የሚጠበቅ ማደስ የለም። በተመሰለ ፓነል ላይ ይሠራል፣ በእውነተኛው ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/papers3/README.md))።
- **Pebble Time 2፦** በተመሳሳይ መንገድ፣ በ57 KB ንክኪ ያለው የሰዓት መተግበሪያ። በPebble ኢሙሌተር ውስጥ ይሠራል፣ በሰዓት ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/pebble/README.md))።
- **Apple Watch፦** በSwiftUI መተግበሪያ ውስጥ ያለ ገጽ፣ Apple Watch ለመተግበሪያዎች Metal ስለማይሰጥ በCPU የሚሣል፣ በዘውዱም የሚሸበለል። በApple ሲሙሌተር ውስጥ ሠርቷል፣ በሰዓት ላይ ግን ገና ነው ([ምሳሌ](../../examples/apple-watch/README.md))።
- **Android TV እና Google TV፦** ምን የሚታይ እንዳለ የሚያሳይና የሚያጫውት፣ በሪሞት የሚሠራ መተግበሪያ። በየሌሊቱ በGoogle የቴሌቪዥን ኢሙሌተር ውስጥ ይሠራል፣ በእውነተኛ ቴሌቪዥን ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/tv/README.md)፣ [እንዴት](../../docs/guide.md#a-tv))።
- **Apple TV፦** ያው መተግበሪያ፣ በሪሞቱ አዝራሮች፣ እንዲሁም በንክኪ ገጹ ላይ በማንሸራተት፣ በፍጥነት በመጥረግና ክብ በመሥራት። አዝራሮቹ በየሌሊቱ በApple ሲሙሌተር ውስጥ ይጫናሉ፣ እዚያ የሚሥለው CPU ነው። በApple TV GPU መሣልና በእውነተኛ ሪሞት ላይ ማንሸራተት ገና አልተሞከሩም ([ምሳሌ](../../examples/tv/README.md#on-an-apple-tv))።
- **መድረኮች፦** CI Ruin-ን በWindows (x86-64 እና ARM)፣ በmacOS (Apple silicon እና Intel)፣ በLinux (x86-64፣ 64-ቢትና 32-ቢት ARM፣ glibc እና musl) እና በድሩ ላይ ይፈትናል። በየሌሊቱም በiPhone እና በApple TV ሲሙሌተሮች እንዲሁም በAndroid የሰዓት፣ የመኪናና የቴሌቪዥን ኢሙሌተሮች ውስጥ መተግበሪያዎችን ያስኬዳል። ለRISC-V Linux እና ለFreeBSD የሚያረጋግጠው Ruin መጠናቀሩን ብቻ ነው። Ruin ሙሉ መተግበሪያ መሣል ይችላል፣ በ[Android](../../examples/android/README.md) እና በ[iPhone](../../examples/ios/README.md) ላይ፣ በስልኩ የራሱ መልክ፣ [በWear OS ሰዓት](../../examples/wear/README.md) እና [በመኪና የራሱ ስክሪን](../../examples/car/README.md) ላይ። የiPhone መተግበሪያው በiPad ላይም ይከፈታል፣ በ[Apple Vision Pro](../../docs/guide.md#an-ios-app) ላይም በመስኮት ውስጥ። እዚያ በApple ሲሙሌተር ውስጥ ሠርቷል፣ በእውነተኛ Vision Pro ላይ ግን ገና ነው።
- **HarmonyOS፦** ምንም Android የሌለበት፣ የሥርዓቱ የራሱ ዓይነት መተግበሪያ፦ ገጹ ንክኪን ይቀበላል፣ የስልኩን የቁልፍ ሰሌዳ፣ ፎንት፣ ኢሞጂና ጨለማ ሁነታም ይጠቀማል። ከHarmonyOS ሥር ባለው ክፍት ምንጭ ሥርዓት በOpenHarmony ኢሙሌተር ውስጥ ይሠራል፣ በHuawei ስልክ ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/harmony/README.md))።
- **ድሩ፦** ያው ሠዓሊ እንደ WebAssembly፣ በWebGPU ወይም በWebGL 2 ላይ፣ ሁለቱም ከሌሉ በCPU ላይ ([መጫወቻ ሜዳ](https://azazel-labs.github.io/Ruin/playground/))።
- **Cloud Phone፦** በርካሽ ባለ አዝራር ስልኮች ላይ የአንድ የገበያ መደብ ሒሳብ መቀበያ። የእነዚህ ስልኮች መተግበሪያዎች በሰርቨር ላይ ባለ ብራውዘር ውስጥ ይሠራሉ፣ ሰርቨሩም ምን እንደሚሳል ለስልኩ ይልካል። ገጹና አዝራሮቹ በWebAssembly መልክ በRuin ዘንድ ናቸው፣ የብራውዘሩ የራሱ ጽሑፍና ሳጥኖችም በ240 በ320 እና በ128 በ160 ያሳዩታል። እንደዚያ ስልክ በተዘጋጀ Chrome ውስጥ ይሠራል፣ በCloud Phone ላይ ግን ገና አልሠራም ([ምሳሌ](../../examples/cloud-phone/README.md))።

[`docs/engines.md`](../../docs/engines.md) Ruin-ን በራሳችሁ ሞተር ውስጥ ማስገባትን ደረጃ በደረጃ ያሳያል፣ [`docs/input.md`](../../docs/input.md) ደግሞ ግብዓቱን ማገናኘትን።

በአምስት ሞተሮች ውስጥ። ገጹን Ruin ይሥላል፣ የቀረውን ጌሙ ይሠራል፦

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>፣ በThird Person አብነት ላይ</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>፣ በBoat Attack ላይ</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>፣ በThird Person Shooter ማሳያ ላይ</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>፣ በAlien Cake Addict ላይ</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>፣ ገጹ በዓለሙ ውስጥ ቆሞ፣ ከሚከተለው የፕላኔቶች ሞዴል ጀርባ</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
እንደገና <b>Lumina</b>፣ ከአንድ ትንሽ ጨዋታ HUD እና የማቆሚያ ምናሌ ጋር</td></tr>
</table>

የመጀመሪያዎቹ አራት ማሳያዎች የሠሪዎቻቸው ናቸው፦ የእያንዳንዱ ምሳሌ README የማን እንደሆነ፣ በየትኛው ፈቃድ እንደሆነና ገጹን እንዴት በላዩ ማስቀመጥ እንደሚቻል ይናገራል።

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## እውነተኛ ዕቃ የሚመስሉ መቆጣጠሪያዎች፣ ከጌማችሁ ሜሾች የተሠሩ

የገጽ መቆጣጠሪያዎች በገጹ ላይ መሆን የለባቸውም። በ[Cold Berth](../../examples/unreal/README.md#cold-berth)፣ በUnreal ናሙና ውስጥ፣ ሱቁ ሆሎግራም ነው፣ ከመቆጣጠሪያዎቹም ሁለቱ በባንኮኒው ላይ ያሉ ዕቃዎች ናቸው፦ ሆሎግራሙን የሚያደበዝዝ ማንሻና የሚገዛ ትልቅ አዝራር።

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

ማንሻውና አዝራሩ የUnreal የራሱ ሜሾች ናቸው፣ ብርሃኑና ጥላው ያርፍባቸዋል። በሱቁ HTML ውስጥ ደግሞ ተራ ተንሸራታችና ተራ አዝራር ናቸው፦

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

- **መቆጣጠሪያው የRuin ነው።** `appearance: host(...)` እዚያ ምንም እንዳይሥል ይነግረዋል። የተንሸራታቹን ዋጋ አሁንም ይይዛል፣ መዳፊት ማሳረፍን፣ መጫንን፣ ትኩረትን፣ መዳፊቱንና ጌምፓዱን ያስተናግዳል፣ አዝራሩ ሲጫንም ጌሙን ይጠራል።
- **ዕቃው የUnreal ነው።** የተንሸራታቹ ዋጋ ሲለወጥ ማንሻው ይወዛወዛል፣ በመዳፊትም ሜሹን ራሱን መያዝ ይቻላል።
- **ስሜቱ የCSS ነው።** አዝራሩ በምን ፍጥነት እንደሚሰምጥ፣ ትኩረት ሲያገኝ፣ ሲጫን ወይም ዋጋው ሲበዛ እንዴት እንደሚያበራ፣ ሁሉም ሽግግር ያላቸው ብጁ ባሕርያት ናቸው፣ Unreal-ም ሲለወጡ ያነባቸዋል።

በአብራሪው አከርካሪ ላይ ያሉት መብራቶችም እንዲሁ ይሠራሉ፦ በልብሱ ላይ ያሉ ሜሾች ናቸው፣ ጤንነትን የሚያሳይ ገጽ ያበራቸዋል። [የራሳችሁን ለመሥራት](../../examples/unreal/README.md#controls-the-game-draws) አንድ ኮምፖነንትና ጥቂት የC++ መስመሮች ይበቃሉ፣ [ማንኛውም ሞተርም](../../docs/engines.md#controls-the-engine-draws) በRuin API በኩል ይህንኑ ማድረግ ይችላል።

<a id="on-devices-large-and-small"></a>

## በትልልቅና በትናንሽ መሣሪያዎች ላይ

ትናንሾቹ፣ ስልኮቹ፣ ሰዓቶቹ፣ አንድ መኪና፣ አንድ ቴሌቪዥን፣ አንድ ኢ-ሪደር፣ አንድ የራስ መነጽርና ስማርት መነጽሮች፣ እያንዳንዳቸው በኢሙሌተራቸው ወይም በሲሙሌተራቸው የተቀዱ፤ የMeta መነጽርና Cloud Phone ደግሞ በመጠናቸው በChrome ውስጥ፦

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux የሚያስኬድ ሬትሮ የእጅ ኮንሶል</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>ኤሌክትሮኒክ ወረቀት</b></td>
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
<b>የLinux ስልኮች</b></td>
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
<b>Android TV እና Google TV</b>፣ ያው መተግበሪያ በApple TV ላይም ይሠራል</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>፣ የiPhone ናሙና እንዳለ የሚከፈትበት</td>
</tr>
</table>

በተርሚናል ውስጥም፣ መጀመሪያ በፊደላት፣ ከዚያ አንዳንድ ተርሚናሎች በሚያሳዩዋቸው ፒክሰሎች። ፕሮግራሙ በSSH በኩል በሌላ ማሽን ላይ ሊሆን ይችላል፦

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

ምንም ዴስክቶፕ በሌለው Linux ላይም፣ ሙሉ ስክሪኑ፣ የቁልፍ ሰሌዳውና መዳፊቱ የገጹ በሆኑበት፦

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

የራሳችሁን መተግበሪያ ለመጀመር፦

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## ለቀልድ ያህል

ከእነዚህ አንዱንም ማንም አልፈለገውም ነበር። ቢሆንም እያንዳንዱ የሚጀምረው በHTML እና በCSS ከተጻፈ ገጽ ነው፣ እዚህ ያለው ምንም ነገር የማስመሰያ ምስል አይደለም።

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>በራሱ ቅንብሮች ውስጥ የምታሸንፉት አለቃ</b>፦ እናንተ የመዳፊት ጠቋሚ ናችሁ፣ ግዙፉ ደግሞ ክንዶች ያሉት የምርጫዎች መስኮት ነው። ውጡበት፣ የ<code>Armor</code> ምልክትን አንሡና <code>Target</code>ን <code>Itself</code> አድርጉት። ራሱን በማራገፍ ሁሉንም ወደ ነበረበት ይመልሳል፣ ግን የራሱን ሦስት ቡጢዎች ከቀመሰ በኋላ እናንተን እስኪያህል ድረስ <code>Size</code>ን ወደ ታች መጎተት ትችላላችሁ። በላዩ ላይ ያለው እያንዳንዱ መቆጣጠሪያ በUnreal Engine 5 ውስጥ በእርግጥ ይሠራል፣ የሚጫወተውም ቦት ነው። ለመዝናናት የተሠራ የጎን ሥራ ነበር፣ የሚወርድ ነገርም የለም።</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>የእግር ጣት ሊመታበት የሚችል የማስቀመጫ ሜኑ</b>፦ የቴፕ ማጫወቻው፣ ካሴቶቹና የመለያ ማተሚያው ድረ ገጾች ናቸው፤ Unreal በእነሱ ላይ ያለውን እያንዳንዱን አዝራር፣ ፊደልና መጠምጠሚያ ጠጣርና ብርሃን የሚያርፍበት ነገር ያደርገዋል። አዝራሩ ምን ያህል ወፍራም እንደሆነና ምን ያህል እንደሚወርድ <code>--depth</code> እና <code>--lift</code> የሚባሉ ብጁ ባሕርያት ናቸው፣ መጫኑም ተራ <code>:active</code> ነው። በካርዱ ላይ ሌላ CSS ጻፉ፣ እየጻፋችሁ ሳለ አዝራሮቹ ይለወጣሉ። አዎ፣ ካሴቱን ወደ ኋላ ማጠንጠን አለባችሁ (<a href="../../examples/unreal/README.md#magpie">ናሙናው</a>)።</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40,000 የእሳት ዝንቦች፣ አንድ ሜኑ</b>፦ ገጹ እንደ ማንኛውም ገጽ አዝራሮች፣ ተንሸራታቾችና የማንዣበብ ስታይሎች አሉት፣ ግን በጭራሽ አይሳልም፣ እንደ ምስል እንኳ። Unreal ፊደሎቹና መስመሮቹ የት እንዳሉ Ruinን ይጠይቃል፣ እያንዳንዱ የእሳት ዝንብም በአንዱ ላይ ወዳለው የራሱ ቦታ ይበራል (<a href="../../examples/unreal/README.md#fireflies">ናሙናው</a>፣ <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ በቀጥታ</a>)።</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox በTI-89 ላይ</b>፣ በ1998 በወጣ የግራፍ ካልኩሌተር። አንድ አዝራር 1.2 ሰከንድ ይወስዳል። የኬሚስትሪ ክፍለ ጊዜ ከዚያ በላይ ይወስዳል።</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>ከአሥራ አምስት አዝራሮች ኋላ አንድ ገጽ</b>፦ አንዳንዶች Stream Deck ያያሉ። እኛ ያየነው ከፍርግርግ ኋላ ያለ በጣም ትንሽ ማሳያ ነው።</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS በ3D፣ ያለ መነጽር</b>፦ የNintendo 3DS ተንሸራታች ወደ ላይ ሲሆን፣ የመረጣችሁት ነገር ከወደቡ ፊት ይቆማል።</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>ለስላሳ ማሸብለል በኤሌክትሮኒክ ወረቀት ላይ</b>፣ ወረቀቱ ግን ዝም ብሎ መቀመጥን ይመርጥ ነበር። ፕሮግራሙ እያንዳንዱን የቀለም ነጥብ ራሱ እየገፋ ያንቀሳቅሳል።</td></tr>
</table>

የመጨረሻዎቹ አራቱ እስካሁን የሠሩት በኢሙሌተሮችና በሲሙሌተሮች ውስጥ፣ እንዲሁም Linux እውነተኛ ነው ብሎ በሚያምነው ምናባዊ Stream Deck ላይ ብቻ ነው። ከእነሱ አንዱ አላችሁ? [እንዴት እንደነበር ንገሩን](#tried-by-humans)። ከዚህ የባሰ ነገር አበላሽታችሁ ከሆነ ደግሞ [በDiscord አሳዩን](https://discord.gg/utUp8xXV9e)።

<a id="ui-for-everybody"></a>

## ለሁሉም የሚሆን UI

አንድ ሰው ሊያነበው፣ ሊደርስበት ወይም ሊሰማው የማይችል ሜኑ የተቆለፈ በር ነው። ዛሬ የሚከፍተው ምን እንደሆነ፣ እያንዳንዱ ከኋላው ፈተናዎች ይዞ፣ እና ገና የማይከፍተው ምን እንደሆነ እነሆ።

- 🔊 **ስክሪን አንባቢዎች።** እያንዳንዱ ገጽ በላዩ ምን እንዳለ ይናገራል፦ ስሞች፣ ሚናዎች፣ እሴቶች፣ ሠንጠረዦች፣ አሁን ምን እንደተለወጠም። ፈተናዎች ይህን ሁሉ በChrome የራሱ የተደራሽነት ዛፍ ውስጥ ይፈልጋሉ፣ ለUnity፣ ለUnreal እና ለBevy ምን እንደሚነገራቸውም ይፈትሻሉ። እውነተኛ ስክሪን አንባቢ የሆነው Orca በLinux ላይ በRuin መስኮት ውስጥና በChrome ውስጥ ገጾችን ጮክ ብሎ አንብቧል።
- ⌨️ **መዳፊት አያስፈልግም።** Tab፣ የቀስት አዝራሮች ወይም ጌምፓድ ከአንዱ መቆጣጠሪያ ወደ ሌላው ይሄዳሉ፣ አንድ ስክሪን የሚጋሩ ተጫዋቾችም እያንዳንዳቸው የራሳቸው ትኩረት አላቸው።
- 🌍 **የተጫዋቾቻችሁ ቋንቋዎች።** በገጽ ውስጥ `{{t('menu.start')}}` ቃላቱን ከኮዳችሁ ይጠይቃል፣ ገጹም እየሠራ ሳለ ቋንቋ ይቀይራል። ያው ገጽ ከቀኝ ወደ ግራ ይሄዳል፣ መስመሮች ቀጥ ብለው መቆም ይችላሉ፣ ረዘም ያለ ትርጉም እንዲገባም ጽሑፉ ሊያንስ ይችላል። [እንዴት](../../docs/localization.md)
- 🎚️ **የተጫዋቹ የራሱ ቅንብሮች።** ሥርዓቱን ያነሰ እንቅስቃሴ ወይም የበለጠ ንጽጽር የጠየቀ ሰው እንደ ብራውዘር ይሰማል፦ `@media (prefers-reduced-motion: reduce)` በRuin መስኮት ውስጥና በድሩ ላይ ይሠራል። መስኮቱ ጽሑፉን በምን መጠን እንደሚፈልጉም ያውቃል።
- 🔎 **ከመልቀቃችሁ በፊት ምርመራ።** `ruin check --access` ስም የሌላቸውን መቆጣጠሪያዎች፣ በጣም የደበዘዘ ጽሑፍንና በጣም ትንንሽ አዝራሮችን ያገኛል።

**ገና የሌለ፦** በmacroquad፣ በLumina፣ በኦዲዮ ፕለጊኖችና በኮንሶሎች ላይ ስክሪን አንባቢዎች፣ በትርጉሞች ውስጥ ብዙ ቁጥርና ቀኖች፣ እንዲሁም የWindows የንጽጽር ገጽታዎች።

**ገና ያልተሞከረ፦** ያዳመጥነው ብቸኛ ስክሪን አንባቢ Orca ነው። ለGodot አንባቢም በገጹ ላይ ምን እንዳለ ይነገረዋል፣ ግን እዚያ ገጽ የሚያነብ ፈተና የለም። NVDA፣ Narrator፣ VoiceOver፣ TalkBack፣ ማብሪያ ወይም የብሬል ማሳያ የምትጠቀሙ ከሆነ [እንዴት እንደነበር ንገሩን](#tried-by-humans)። ጥሩ ነው ብለን ከመገመት መጥፎ ነው ሲባል መስማት እንመርጣለን።

<a id="tried-by-humans"></a>

## ሰዎች የሞከሩት

ፈተናዎች Ruin አንድ ቦታ እንደሚሠራ ሊናገሩ ይችላሉ፣ እዚያ ጥሩ መሆኑን ግን አይናገሩም። ስለዚህ ሰዎች ደረጃ ይሰጡታል። ከእነዚህ ቦታዎች በአንዱ ተጠቅማችሁበታል? ከሥሩ ያሉትን ሰማያዊ ቃላት ክሊክ አድርጉና እንዴት እንደነበር ተናገሩ። የአንድ ቦታ ኮከቦች ግምገማዎቹን ይከፍታሉ፦

<table>
<tr>
<td rowspan="2"><b>🖥️ ኮምፒውተሮች</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>ዴስክቶፕ የሌለው Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 ስልኮችና ታብሌቶች</b></td>
<td nowrap>የAndroid መተግበሪያ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>የiPhone ወይም የiPad መተግበሪያ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>የLinux ስልክ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>የHarmonyOS መተግበሪያ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 ድሩ</b></td>
<td nowrap>በኮምፒውተር ላይ ብራውዘር<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>በስልክ ወይም በታብሌት ላይ ብራውዘር<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 የጌም ሞተሮች</b></td>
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
<td nowrap>የራሳችሁ ሞተር<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 ሌሎች ቋንቋዎች</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua ወይም LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>ያለ ሞተር C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 በሌሎች ፕሮግራሞች ውስጥ</b></td>
<td nowrap>የድምፅ ተሰኪ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>ተርሚናል<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>በOBS ውስጥ ተደራቢ<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 ቴሌቪዥኖች</b></td>
<td nowrap>Android TV ወይም Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 ኢ-ሪደሮች</b></td>
<td nowrap>reMarkable ወይም Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ ሰዓቶችና መኪናዎች</b></td>
<td nowrap>የWear OS ሰዓት<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>የAndroid Automotive መኪና<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 የራስ መነጽሮች</b></td>
<td nowrap>የVR መነጽር ብራውዘር<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 ስማርት መነጽሮች</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 የእጅ ኮንሶሎች</b></td>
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
<td nowrap>Linux የሚያስኬድ ሬትሮ የእጅ ኮንሶል<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ ትናንሽ ነገሮች</b></td>
<td nowrap>የተከተተ የLinux መሣሪያ<br>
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
<td nowrap>ኤሌክትሮኒክ ወረቀት<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (በእውነተኛው ላይ ገና) ማለት Ruin እዚያ ሠርቶ ከሆነም በኢሙሌተር፣ በሲሙሌተር ወይም በቨርቹዋል ማሽን ውስጥ ብቻ ነው ማለት ነው። እዚያ መጀመሪያ ደረጃ የሚሰጠው ሰው ይህንን ይለውጠዋል።

እያንዳንዱ መለያ ለአንድ ቦታ አንዴ ይቆጠራል፣ በአዲሱ ደረጃው፣ ለስድስት ወራት። ጥሩውንም መጥፎውንም [ሰዎች ያሉትን](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating) አንብቡ፣ ወይም [ያንኑ ሠንጠረዥ በቃላት](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md)።

<a id="fast-and-measured"></a>

## ፈጣን፣ ደግሞም የተለካ

አንድ ፍሬም ስሎ ለመጨረስ ምን ያህል ጊዜ ይወስዳል? በ**CPU ሁነታ**፣ CI ለእያንዳንዱ እትም ሁሉንም ትዕይንቶች በአንድ የLinux ማሽን ላይ ያስኬዳል። Ruin በቀጥታ በCPU ላይ ይስላል። Dear ImGui፣ egui እና RmlUi በዚያው CPU ላይ የሶፍትዌር ግራፊክስ ድራይቨሮችን ይጠቀማሉ። የማሽኑ CPU ከእትም ወደ እትም ሊቀየር ይችላል።

እያንዳንዱ ሳጥን የቅርብ ጊዜውን መካከለኛ ዋጋ በማይክሮ ሰከንድ፣ እንዲሁም በዚያ ረድፍ ካለው ፈጣን ጊዜ ጋር ሲነጻጸር ምን ያህል እንደወሰደ ያሳያል። **1× ከሁሉም ፈጣኑ ነው። 2× እጥፍ ጊዜ ይወስዳል።** ልዩነቱ ሲሰፋ የብዜቶቹ ቀለም ከአረንጓዴ ወደ ቢጫ ይቀየራል። ከታች ያለው መስመር ያንን ላይብረሪ ከእትም ወደ እትም ይከታተላል። ወደ ታች ማለት ይበልጥ ፈጣን ነው። ሰረዝ ውጤት የለም ማለት ነው። **Nothing changed** (ምንም አልተቀየረም) የሚለው ረድፍ ብዜቶች የሉትም፦ Ruin ለውጦችን ይፈልጋል፣ ምንም አያገኝም፣ ምንም አይስልም።

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui and RmlUi by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

አንድን እትም ለማየት [በአፈጻጸም ታሪኩ](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) ውስጥ **Version** የሚለውን ምረጡ፣ ወይም እትሞችን በአንድ ዓይነት ማሽን ላይ ለማወዳደር **Hardware** የሚለውን። [እያንዳንዱ ትዕይንት እንዴት እንደሚለካ](../../bench/README.md#completed-rendering-and-the-software-fallback) እና [ፍሬም ለማዘጋጀት የሚወስደውን የCPU ጊዜ](../../bench/README.md#frame-preparation) ተመልከቱ።

**የGPU ሁነታ በቅርቡ ይመጣል።** [አፈጻጸም የሚለካውን የLinux ኮምፒውተር](../../bench/README.md#gpu-mode) ገና አልሠራነውም። ፍሬምን አድሶ ከስክሪን ውጭ ለመሳል የሚወስደውን ጊዜ፣ ለውጥን [በስክሪን ላይ](../../bench/README.md#comparing-pages-on-screen) ለማየት ከምትጠብቁት ጊዜ ለይተን እንለካለን።

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui and RmlUi offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## የድር ደረጃዎች

የብራውዘር ሠሪዎች ለድሩ ደረጃዎች አንድ የጋራ የፈተና ስብስብ አላቸው፣ [web-platform-tests](https://github.com/web-platform-tests/wpt)። Ruin ከእነዚህ ውስጥ JavaScript የማይፈልጉትን የCSS ፈተናዎች ያስኬዳል፦ እያንዳንዱ በቀለለ CSS ከተጻፈ ሁለተኛ ገጽ ጋር ፒክሰል በፒክሰል መመሳሰል ያለበት ገጽ ነው። በጃንዋሪ 1፣ 2027 Ruin **ከ21,317 ውስጥ 16,166** አልፏል፣ ማለትም 76%። ይህም ለflexbox ከ933 827፣ ለጀርባዎች ከ487 395፣ ለግሪድ ደግሞ ከ1,678 1,378 ነው። ፈተናዎቹ ሙሉውን CSS ይሸፍናሉ፣ ስለዚህ እንደ የገጽ መቁረጫዎች ያሉ Ruin የሌሉትንም ያካትታሉ።

[ለእያንዳንዱ የCSS ክፍል ያሉት ውጤቶች](https://azazel-labs.github.io/Ruin/conform/#standards) `main` በተለወጠ ቁጥር ከሚደረግ አዲስ ሙከራ ይመጣሉ፣ ያልፍ የነበረ ፈተና ማለፉን ሲያቆምም የሌሊቱ ምርመራ ይወድቃል።

[የተኳኋኝነት ሪፖርቱ](https://azazel-labs.github.io/Ruin/conform/#compatibility) W3C የሚተረጉመውን እያንዳንዱን የCSS ባሕርይ፣ መራጭ፣ at-rule እና ፈንክሽን ይዘረዝራል፣ Ruin ይደግፈው እንደሆነና እያንዳንዱ ዋና ብራውዘር ያለው እንደሆነ።

<a id="learn-more"></a>

## ተጨማሪ ለማወቅ

- [መጀመሪያ](../../docs/start.md)፦ ከባዶ ፎልደር እስከ የሚሠራ UI ያለው መስኮት፣ እንዲሁም የትኛውን የአጻጻፍ መንገድ እንደምትመርጡ።
- [የAPI ሰነዶች](https://docs.rs/ruin)፦ እያንዳንዱ የRust ዓይነትና ሜተድ፣ ከምሳሌዎች ጋር።
- [ሁሉም ሰነዶች](../../docs/README.md)፣ በርዕስ።
- [Ruin-ን መጠቀም](../../docs/guide.md)፦ የRust API፣ immediate mode፣ ዊጀቶች፣ የውሂብ ትስስር፣ ኢፌክቶች፣ ከC ማስገባት፣ እና የልማት መሣሪያዎች።
- [ንድፍ](../../docs/design.md)፦ ዕቅዱ፣ የCSS ክፍሉ፣ እና ዛሬ ከብራውዘር የሚለየው።
- [ሞተሮች](../../docs/engines.md)፣ [በ3D ዓለም ውስጥ ገጾች](../../docs/world.md)፣ [ግብዓት](../../docs/input.md)፣ [ትሬዶችና ሥራዎች](../../docs/jobs.md)፣ [መርማሪው](../../docs/inspector.md) እና [ወደ አገር ቋንቋ ማላመድ](../../docs/localization.md)።
- [የለውጦች ዝርዝር](../../CHANGELOG.md)።
- [አስተዋጽኦ ማድረግ](../../CONTRIBUTING.md)፣ እና [የደህንነት ችግርን በግል ማሳወቅ](../../SECURITY.md)።
- ጥያቄ፣ ሐሳብ ወይም በእሱ የሠራችሁት ነገር ካለ፦ [ኑና በDiscord ላይ ሰላም በሉን](https://discord.gg/utUp8xXV9e)።

<a id="license"></a>

## ፈቃድ

[MIT-0](../../LICENSE)፦ ለማንኛውም ነገር ተጠቀሙበት፣ ምንጭ መጥቀስ አያስፈልግም። ቢሆንም Ruin-ን በጌማችሁ ምስጋና ዝርዝር ውስጥ መጥቀስ ከፈለጋችሁ፣ [የፕሬስ ጥቅሉ](https://azazel-labs.github.io/Ruin/press/) አርማውና የሚለጠፉ መስመሮች አሉት።

አብሮ የሚመጣው Inter ፎንት በSIL Open Font License ሥር ነው ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt))፣ ቀመሮች የሚጻፉበት STIX Two Math-ም እንዲሁ ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt))። የአቀማመጥ ፈተና ገጾቹ የTaffy ናቸው፣ በMIT ፈቃዱ ሥር ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE))፣ Ahem ፎንታቸውም በሕዝብ ይዞታ ውስጥ ነው ([`conform/fonts/COPYING`](../../conform/fonts/COPYING))። የቀረውን [Notices.md](../../Notices.md) ይዘረዝራል።
