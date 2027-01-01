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
  <b>العربية</b> ·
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

> هذه الصفحة ترجمة آلية لملف [README الإنجليزي](../../README.md) بتاريخ <span dir="ltr">2027-01-01</span>. عند الاختلاف، النص الإنجليزي هو الصحيح. وجدت خطأ؟ [أخبرنا](https://github.com/Azazel-Labs/Ruin/issues) أو صحّح هذه الصفحة.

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

<h3 align="center">واجهات مستخدم للألعاب والتطبيقات والأجهزة: GPU وCPU وtinyU. لا تعيد رسم إلا ما تغيّر. اكتبها كما تكتب للويب، أو كما في imgui، أو كما في Slate (تقريبًا). لا يلزم أن تعمل على خيط اللعبة أو الخيط الرئيسي، وترسمها بطاقة الرسوميات، أو المعالج إن لم يكن لديك سواه. سريعة سرعة جنونية.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>جرّبه في متصفحك</b></a> ·
  <a href="#how-it-works-by-a-button">كيف يعمل، في فيلم</a> ·
  <a href="#see-it-in-action">شاهده وهو يعمل</a> ·
  <a href="#write-it-your-way">اكتب بطريقتك</a> ·
  <a href="#put-it-in-your-engine">أضفه إلى محركك</a> ·
  <a href="#ui-for-everybody">واجهة للجميع</a> ·
  <a href="#tried-by-humans">جرّبه بشر</a> ·
  <a href="#fast-and-measured">السرعة</a> ·
  <a href="#web-standards">معايير الويب</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">الحقيبة الصحفية</a>
</p>

‏**Ruin** نظام واجهات مستخدم للألعاب والتطبيقات. اكتبها بلغتي HTML وCSS، أو بلغة Rust بالنمط الفوري (immediate mode)، أو بعناصر واجهة باقية، أو بالثلاثة معًا في صفحة واحدة. ينسّق Ruin الصفحة وفق قواعد CSS ويرسمها على بطاقة الرسوميات، ثم لا ينجز بعد ذلك إلا ما يتطلبه التغيير: تمرير المؤشر يعيد رسم زر واحد، والعدّاد يعيد بناء سطر واحد من النص، والإطار الذي لا يغيّر شيئًا يكلّف جزءًا من الميكروثانية.

كما يخبرك بالضبط بما لا يستطيع فعله. كل خاصية يتجاهلها وكل قيمة لا يستطيع قراءتها تصبح رسالة تشخيص فيها السطر والعمود وطريقة الإصلاح، فتعرف أنت (أو [وكيلك البرمجي](../../llms.txt)) ما الذي يعمل دون تخمين.

<a id="who-and-why"></a>

## مَن، ولماذا؟؟؟

مرحبًا، أنا [Nick](https://www.nickdarnell.com/)، وأنا إنسان، وأريد أن *Ruin* (أُخرِّب) واجهتك. أمضيت نحو 20 سنة في صناعة الألعاب أكتب البرمجيات (بيدي)، ومعظم ذلك الوقت ذهب في كتابة واجهات المستخدم، كمية هائلة منها. كنت في Epic Games عقدًا من الزمن على الأقل، وقضيت جزءًا كبيرًا منه في تطوير Slate وابتكار UMG. إذا سبق أن عملت على مشاريع معقدة كالألعاب، فأنت تعرف أنك ستنتهي حتمًا بنظامَي واجهات على الأقل أو أكثر. في Unreal تجد Slate + SlateIM + UMG وCanvas UI وMotion Graphics وكذلك WebView. هذه أنظمة واجهات مختلفة كثيرة. ومعظم الألعاب تنتهي بشيء ما لواجهة اللعبة وبمكتبة dear imgui لواجهات التنقيح أو المحرر. والتطبيقات قصتها مشابهة، لكن مختلفة قليلًا: أن تعمل في كل مكان وأن تبدو أصيلة على كل نظام.

صنعت عدة نماذج أولية لهذا المشروع، واحتفظت ببعض القطع الصغيرة مثل [Glyphux](https://github.com/Azazel-Labs/Glyphux)، لكنني قررت في النهاية أن أعتمد HTML/CSS أساسًا للتنسيق. فهو قابل للتوسيع، وبصراحة لا يكاد يوجد شيء آخر بُذل فيه هذا القدر من الجهد البشري والنقاش لإيجاد طريقة تنقل كل معلومات الويب بصريًا. وأي شيء آخر لن يكون إلا نسخة أسوأ وأكثر تعنتًا منه.

لكن لو جعلته *مجرد* شيء مثل webview أو libRocket، لكان لدينا محرك واجهات آخر لا أكثر، ولاضطررت في النهاية إلى وضع نظام واجهات آخر إلى جانبه لأغراض أخرى.

وهكذا وصلنا إلى هنا: سأحاول أن أصنع آخر نظام واجهات تحتاج إليه لعبتك أو تطبيقك. تحتاج إلى واجهة للتنقيح؟ اعتمد عليّ. خريطة مصغرة ثلاثية الأبعاد؟ اعتمد عليّ. واجهة بتنسيق فاخر؟ اعتمد عليّ. تعمل أينما نقلتها؟ اعتمد عليّ. سريعة؟ اعتمد عليّ. بكل لغات العالم؟ اعتمد عليّ. تريد أدوات تنقيح مدمجة قوية، وكاشفًا للعناصر، ومنقّح أنماط، ومسجّل خط زمني لتتبّع الإطارات؟ اعتمد عليّ. واجهة لجهاز مدمج؟ قارئ كتب إلكترونية؟ واقع افتراضي؟ واجهة سيارة؟ اعتمد عليّ.

هيا، تعال معي، ولنقم بـ *Ruin* لواجهات المستخدم إلى الأبد.

لحظة، هناك شيء أخير. لا تُصلحها في الواجهة، *Ruin* it.

**الجديد** بالصور. أحدث ثلاثة، و[كل ملاحظات الإصدارات](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## لماذا Ruin

نظام واجهات واحد لشاشة معلومات اللعبة ولوحات التنقيح والمحررات والتطبيقات، في كل مكان تنشر فيه:

| | أين يعمل |
|---|---|
| 🖥️ **الحواسيب** | Windows وmacOS وLinux، وحتى [Linux بلا سطح مكتب إطلاقًا](../../examples/installer/README.md) لأكشاك الخدمة وبرامج التثبيت |
| 📱 **الهواتف والأجهزة اللوحية** | [Android](../../docs/guide.md#an-android-app) و[iOS](../../docs/guide.md#an-ios-app)، بلوحة مفاتيح النظام نفسه وحافظته وخطوطه وحجم نصه، و[HarmonyOS](../../examples/harmony/README.md)، بكل ذلك ما عدا الحافظة حتى الآن، و[هواتف تعمل بنظام Linux نفسه](../../examples/linux-phone/README.md)، مع Phosh أو Plasma Mobile |
| 🌐 **الويب** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/)، على WebGPU أو WebGL 2، أو على CPU من دونهما، و[الهواتف ذات الأزرار](../../examples/cloud-phone/README.md) التي تصلها تطبيقاتها من خوادم Cloud Phone |
| 🎮 **محركات الألعاب** | [Unreal](../../examples/unreal/README.md) و[Unity](../../examples/unity/README.md) و[Godot](../../examples/godot/README.md) و[Bevy](../../examples/bevy/README.md) و[Lumina](../../examples/lumina/README.md) و[macroquad](../../examples/macroquad/README.md)، أو [محركك الخاص](../../docs/engines.md)، من Rust أو من C |
| 📺 **أجهزة التلفاز** | [Android TV وGoogle TV](../../examples/tv/README.md) و[Apple TV](../../examples/tv/README.md#on-an-apple-tv)، من الأريكة، بجهاز التحكم عن بُعد |
| 📖 **قارئات الكتب الإلكترونية** | [reMarkable وKobo](../../examples/ereader/README.md)، باللمس، بدرجات حبرها الرمادية الست عشرة |
| ⌚ **الساعات والسيارات** | [Wear OS](../../examples/wear/README.md) و[Apple Watch](../../examples/apple-watch/README.md) و[Android Automotive](../../examples/car/README.md)، باللمس أو بتاج الساعة أو بمقبض السيارة |
| 🥽 **النظارات** | [الواقع الافتراضي في المتصفح](../../docs/guide.md#in-a-headset)، بأذرع التحكم أو اليدين أو حركة الرأس، و[Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro)، بتطبيق iPad داخل نافذة، بالعينين وبقرصة الأصابع |
| 👓 **النظارات الذكية** | [Meta Ray-Ban Display وEven Realities G2](../../examples/glasses/README.md)، بخطوط رفيعة من الضوء لا شيء خلفها، بالتمرير وبضم الإصبعين أو بنقرة |
| 🎹 **إضافات الصوت** | [VST3 وCLAP](../../examples/audio-plugin/README.md)، في نافذة برنامج الموسيقى نفسه، بمقابض مرتبطة بمعاملات الإضافة |
| 📟 **الطرفيات** | [كنص](../../examples/terminal/README.md)، أو ببكسلات حقيقية في طرفية تعرض الصور، وعبر SSH أيضًا |
| 👾 **أجهزة الألعاب المحمولة** | [Nintendo DS](../../examples/nds/README.md)، بصفحة على كل شاشة وقلم، و[Nintendo 3DS](../../examples/3ds/README.md)، بعمق حقيقي في الشاشة العليا، و[PS Vita](../../examples/vita/README.md)، باللمس وبالأزرار، و[PSP](../../examples/psp/README.md)، و[أجهزة Anbernic وغيرها مما يعمل بنظام Linux](../../examples/handheld/README.md)، بأزرارها هي، بلا سطح مكتب ولا GPU |
| 🎛️ **Stream Deck** | [صفحة واحدة خلف كل مفاتيحه](../../examples/streamdeck/README.md)، فتمتد الصورة من مفتاح إلى آخر، ولا يُرسَل عبر USB إلا ما تغيّر |
| 🕹️ **الأجهزة الصغيرة جدًا** | [Playdate](../../examples/playdate/README.md) و[Game Boy Advance](../../examples/gba/README.md) و[Analogue Pocket](../../examples/pocket/README.md) و[ESP32](../../examples/esp32/README.md) و[Raspberry Pi Pico](../../examples/pico/README.md) و[Flipper Zero](../../examples/flipper/README.md) و[Pebble](../../examples/pebble/README.md) و[TI-89](../../examples/calculator/README.md) و[NumWorks](../../examples/numworks/README.md) والورق الإلكتروني، [نائمًا على البطارية](../../examples/epaper/README.md) أو [متحركًا تحت الإصبع](../../examples/papers3/README.md). تُترجَم الصفحات مسبقًا، والبرنامج كله من 46 إلى 240 KB |

تطبيقات الهاتف وأجهزة التلفاز وقارئات الكتب الإلكترونية والساعات والسيارات ونظارات الواقع الافتراضي والنظارات الذكية وأجهزة الألعاب المحمولة وجهاز Stream Deck والأجهزة الصغيرة جدًا لم تعمل حتى الآن إلا في المحاكيات، والهواتف ذات الأزرار لم تعمل إلا في متصفح مضبوط على هيئتها، ولم يجرّب أحد بعد ذراع ألعاب حقيقية أو جهاز Steam Deck. هل لديك واحد؟ [أخبرنا كيف كانت التجربة](#tried-by-humans).

- ✍️ **ثلاث طرق للكتابة، امزجها كما تشاء.** HTML وCSS للشاشات والقوائم، والنمط الفوري للوحات التنقيح والأدوات، وعناصر الواجهة الباقية للتطبيقات، مع الماكرو <span dir="ltr">`ui!`</span> الذي يُفحص عند الترجمة.
- 🔗 **ترميز يستدعي شيفرتك.** يعرض <span dir="ltr">`{money(gold)}`</span> قيمة، ويختار <span dir="ltr">`{if ready}…{/if}`</span> ما يظهر، ويستدعي <span dir="ltr">`on:activated="{buy(item.id)}"`</span> معالجك، في Rust أو C أو C#‎ أو Lua أو Python أو Godot أو نص برمجي ([كيف](../../docs/binding.md)).
- 📐 **تنسيق وفق معايير الويب نفسها.** الصناديق المرنة والشبكات والعناصر العائمة والتموضع والنص السطري، نفحصها كلها باختبارات يتشاركها صانعو المتصفحات. ينجح Ruin في ما يقارب ثلاثة أرباع اختبارات CSS البالغة 21,317 التي لا تحتاج إلى JavaScript ([ماذا تغطي](#web-standards)).
- ⚡ **سريع، وسريع في كل إطار.** لا يُعاد حساب الأنماط والتنسيق والرسم إلا حيث يصل التغيير. الانتقالات والإطارات المفتاحية والتقليب ثلاثي الأبعاد تعمل على ساعة بطاقة الرسوميات دون أي إعادة تنسيق. والإطار الذي لا يغيّر شيئًا يكلّف أقل من ميكروثانية.
- 🎮 **صُنع للألعاب.** نوافذ Ruin نفسها [تقرأ أذرع الألعاب](../../docs/guide.md#gamepads-in-the-window)، والصفحات تعرض [أزرار](../../docs/input.md#pictures-of-the-buttons) الذراع التي يمسكها اللاعب. وعند تقسيم الشاشة يحصل كل لاعب على مؤشر نص ولوحة مفاتيح على الشاشة خاصين به، ويجد <span dir="ltr">`ruin check --deck`</span> النصوص الصغيرة جدًا على Steam Deck. وفي محركك يستطيع استخدام نظام المهام والعارض الخاصين بك.
- 🛰️ **واجهات تقف داخل العالم.** في [كل المحركات أعلاه ما عدا macroquad](../../docs/world.md) يمكن تعليق الصفحة داخل مشهدك ثلاثي الأبعاد: تُرسم مباشرة في إطار المشهد بلا نسيج وسيط، فتبقى حادة من أي مسافة، وتنحني حول قارئها، بطبقات تطفو وأشياء من اللعبة تمر أمامها. وفي Unreal يمكن أن تكون الرافعة أو العدّاد [أشياء حقيقية في ذلك العالم](../../examples/unreal/README.md#controls-the-game-draws). و[Cold Berth](../../examples/unreal/README.md#cold-berth) لعبة ليس فيها أي شاشة معلومات أخرى.
- 🏠 **في بيته على كل نظام.** نمط واحد، <span dir="ltr">`ruin:native`</span>، يبدو مثل Windows 11 أو macOS أو GNOME أو KDE أو iOS أو Android بحسب المكان الذي يعمل فيه، ويتبع الوضع الداكن للمستخدم. وتقرأ قارئات الشاشة الصفحات في نوافذ Ruin على الحاسوب، وعلى الويب أيضًا. أو تجاهل النظام واجعلها لا تشبه أي شيء آخر.
- 🔌 **لا حاجة إلى بطاقة رسوميات.** عارض Ruin على المعالج يرسم الصفحات نفسها، ومثل عارض بطاقة الرسوميات لا يعيد رسم إلا ما تغيّر. وإذا بُني دون شيفرة بطاقة الرسوميات فهو مناسب لأجهزة Linux المدمجة: أكشاك الخدمة ولوحات التحكم واللوحات الصغيرة.
- 🌍 **نص حقيقي.** تشكيل صحيح للحروف، وصفحات من اليمين إلى اليسار بورقة الأنماط نفسها، ورموز تعبيرية ملونة، ورياضيات، ونص MSDF حاد عند أي تكبير، ونص يصغر أو يكبر ليناسب صندوقه في أي لغة.
- ✨ **الأشياء الممتعة.** تمويه الخلفية، والمرشحات، والتحويلات والمشاهد ثلاثية الأبعاد، وإطارات من الصور، وSVG، وLottie، والتدرجات، وتأثيرات رسومية خاصة بك تكتبها بلغة Rust وتضبطها من CSS، ولوحات قابلة للإرساء، وجداول افتراضية من 100,000 صف، والسحب والإفلات.
- 🔍 **فاحص ومنقّح إطارات مدمجان.** اضغط Ctrl+Shift+W في نافذة Ruin، أو داخل اللعبة في أي محرك مما سبق، واختر عنصرًا لترى أنماطه وحركاته وسطر الترميز أو الشيفرة الذي أنشأه. سجّل الإطارات المحيطة بلحظة تقطّع وارجع بينها إطارًا إطارًا لترى كلفة كل منها، أو التقط إطارًا وأعد تشغيله رسمة رسمة. وتعرض لوحة أداء صغيرة آخر 120 إطارًا وتسمّي العنصر الذي تسبب في آخر إعادة بناء، ويقرأ <span dir="ltr">`ruin capture`</span> لاحقًا إطارًا أو تسجيلًا محفوظًا ([كيف](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## كيف يعمل، يرويه لك زر

<a href="https://azazel-labs.github.io/Ruin/film/#lang=ar"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ شغّل الفيلم**](https://azazel-labs.github.io/Ruin/film/#lang=ar): 29 دقيقة عن رحلة زر من الترميز إلى البكسلات، وعن رحلة النقرة عودةً إلى الصفحة. ليس مقطع فيديو: يرسم Ruin كل إطار وأنت تشاهد. والفيلم وراويه وصوته ومشغّله كلها [ملف HTML واحد](../../examples/film/player) لا يحتاج إلى شيء آخر.

<a id="see-it-in-action"></a>

## شاهده وهو يعمل

كل مقطع أدناه رسمه Ruin بنفسه: صفحة أو تطبيق Rust يُشغَّل كما يفعل المستخدم، بالمؤشر والمفاتيح والكتابة، ثم يُسجَّل إطارًا إطارًا.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>تنسيق وفق قواعد CSS</b>: التفاف مرن وشبكات ونص، يُعاد تنسيقها عند كل عرض (<a href="../../examples/flex-cards.html"><span dir="ltr"><code>flex-cards.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>شبكة متجاوبة</b>: تنقل استعلامات الوسائط والامتدادات و<span dir="ltr"><code>order</code></span> لوحةَ معلومات حية من أربعة أعمدة إلى عمود واحد، بينما تواصل أعمدتها البيانية الحركة على بطاقة الرسوميات (<a href="../../examples/grid-dashboard.html"><span dir="ltr"><code>grid-dashboard.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100,000 صف</b> بالنمط الفوري، تُبنى شاشةً شاشة: رتّب وغيّر العرض ورشّح واختر (<a href="../../examples/rust/table_demo.rs"><span dir="ltr"><code>table_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>شاشة معلومات لعبة لا تهدأ أبدًا</b>: أشرطة وأوقات انتظار ورادار فيه 2,400 نقطة وأعداء وأرقام ضرر. يكتب التطبيق آلاف العناصر في كل إطار عبر مسار Ruin السريع، وقائمة الإيقاف المؤقت تعمل بأسهم لوحة المفاتيح أو بأزرار الاتجاهات، والعالم تحتها ترسمه اللعبة بنفسها في canvas بتمريرة تظليل واحدة (<a href="../../examples/rust/hud_demo.rs"><span dir="ltr"><code>hud_demo.rs</code></span></a>، <a href="../../examples/rust/hud_world.wgsl"><span dir="ltr"><code>hud_world.wgsl</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14,400 حركة في وقت واحد</b>: 4,800 بلاطة تدور وتغيّر لونها وتتلاشى على ساعة بطاقة الرسوميات، دون إعادة تنسيق أي شيء أثناء العرض (<a href="../../examples/stress.html"><span dir="ltr"><code>stress.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ مباشر</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>الحقول والتركيز</b>: تمرير وضغط وكتابة وTab (<a href="../../examples/input.html"><span dir="ltr"><code>input.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ مباشر</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>قائمة لعبة</b>، بالفأرة وبالمفاتيح مثل أزرار الاتجاهات في ذراع الألعاب (<a href="../../examples/menu.html"><span dir="ltr"><code>menu.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ مباشر</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>سحب وإفلات</b> بلا شيفرة: <span dir="ltr"><code>draggable</code></span> و<span dir="ltr"><code>dropzone</code></span> و<span dir="ltr"><code>drop-action="move"</code></span> (<a href="../../examples/drag.html"><span dir="ltr"><code>drag.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ مباشر</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>كل عناصر التحكم</b>، من ورقة أنماط واحدة مبنية على المتغيرات (<a href="../../examples/rust/gallery_demo.rs"><span dir="ltr"><code>gallery_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>من اليمين إلى اليسار</b> بورقة الأنماط نفسها: الخصائص المنطقية (<span dir="ltr"><code>margin-inline</code></span> و<span dir="ltr"><code>border-inline-start</code></span> و<span dir="ltr"><code>border-start-end-radius</code></span>) تتبع <span dir="ltr"><code>direction</code></span>، والنص العربي تُشكَّل حروفه ويُعاد ترتيبه (<a href="../../examples/directions.html"><span dir="ltr"><code>directions.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>CSS حديث، بلا شيفرة</b>: ينسّق <span dir="ltr"><code>:has(input:checked)</code></span> البطاقات والأعداد والزر بحسب ما هو محدد. كل لون هو <span dir="ltr"><code>oklch()</code></span> أو مشتق منه بواسطة <span dir="ltr"><code>color-mix()</code></span> والألوان النسبية، والقواعد متداخلة (<a href="../../examples/loadout.html"><span dir="ltr"><code>loadout.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>استعلامات الحاوية</b>: بطاقة وحدة واحدة بثلاثة تنسيقات، يختارها <span dir="ltr"><code>@container</code></span> بحسب عرض اللوحة التي توجد فيها لا عرض النافذة. ويطوي <span dir="ltr"><code>:has()</code></span> على مربع اختيار قائمةَ الوحدات بانتقال على <span dir="ltr"><code>width</code></span>، وتبدّل البطاقات تنسيقها في منتصف الطريق (<a href="../../examples/squad.html"><span dir="ltr"><code>squad.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>انتقالات مرنة</b>: شاشة اختيار بطل من ظلال SVG مضمنة تتوهج بخاصية <span dir="ltr"><code>drop-shadow</code></span>. عند تمرير المؤشر تنتقل <span dir="ltr"><code>flex-grow</code></span> تدريجيًا، وبينما تتسع اللوحة تكبّر اسمها بوحدات <span dir="ltr"><code>cqi</code></span> وتُظهر إحصاءاتها عبر <span dir="ltr"><code>@container</code></span>، وكل ذلك في منتصف الحركة. واختيار البطل يعتمد على أزرار الاختيار و<span dir="ltr"><code>:has()</code></span>، بلا شيفرة (<a href="../../examples/heroes.html"><span dir="ltr"><code>heroes.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>انتقالات التنسيق</b>: يحمل كل صف مرتبته في كل ترتيب كخاصية مخصصة، وتتبع <span dir="ltr"><code>top</code></span> الترتيب المحدد. وبما أن <span dir="ltr"><code>top</code></span> لها انتقال، يُعاد تنسيق الصفحة في كل إطار وتنزلق الصفوف إلى أماكنها الجديدة. أزرار اختيار و<span dir="ltr"><code>:has()</code></span>، بلا شيفرة (<a href="../../examples/leaderboard.html"><span dir="ltr"><code>leaderboard.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>التنقل بذراع الألعاب</b>: يتحرك <span dir="ltr"><code>navkeys="dpad"</code></span> في قائمة الإعدادات صعودًا ونزولًا، مرورًا بالمنزلقات وأزرار الاختيار والقوائم المنسدلة التي تستخدم اليسار واليمين، ويبدّل Enter المفتاح. وتستجيب المعاينة والمساعدة عبر <span dir="ltr"><code>:has()</code></span>، بلا شيفرة (<a href="../../examples/settings.html"><span dir="ltr"><code>settings.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>لوحات مفاتيح للشاشة المقسمة</b>: أربعة لاعبين يبحث كل منهم في مخزنه بذراعه ولوحة مفاتيحه على الشاشة: QWERTY وAZERTY وشبكة من A إلى Z وشبكة مرتبة لأزرار الاتجاهات، كلها في وقت واحد، بلا لوحة مفاتيح النظام. وتبقى كل لوحة مفاتيح داخل شاشة صاحبها (<a href="../../examples/splitscreen.html"><span dir="ltr"><code>splitscreen.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>التموضع بالمراسي</b>: تضع <span dir="ltr"><code>position-area</code></span> كل تلميح وكل قائمة بجانب خانتها، وتقلبهما <span dir="ltr"><code>position-try-fallbacks</code></span> عند الحواف. مرّر السجل، فتتبع بطاقةٌ المهمةَ التي تشير إليها، ثم تختفي بخاصية <span dir="ltr"><code>position-visibility</code></span> عندما تغيب المهمة عن النظر. بلا شيفرة (<a href="../../examples/anchors.html"><span dir="ltr"><code>anchors.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>نص يناسب مكانه</b> في أي لغة: تصغّر <span dir="ltr"><code>text-fit: shrink</code></span> التسمية بالقدر الذي يكفي لتتسع في زرها، وتكبّر <span dir="ltr"><code>text-fit: grow</code></span> العنوان ليملأ عرضه، وتعيد <span dir="ltr"><code>text-fit: shrink box</code></span> الخاصة بـ Ruin لفّ التلميح بالحجم الذي يتسع له صندوقه (<a href="../../examples/text-fit.html"><span dir="ltr"><code>text-fit.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ مباشر</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>النمط الفوري</b>، مكتوبًا كما في ImGui (<a href="../../examples/rust/im_demo.rs"><span dir="ltr"><code>im_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ مباشر</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>عناصر واجهة باقية</b> مع الماكرو <span dir="ltr"><code>ui!</code></span> وربط البيانات (<a href="../../examples/rust/widgets_demo.rs"><span dir="ltr"><code>widgets_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ مباشر</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>محرر ألعاب</b> بالنمط الفوري: شجرة وقوائم منسدلة وقوائم وفاحص مبني <a href="../../docs/properties.md">من بنى بياناتك</a> (<a href="../../examples/rust/editor_demo.rs"><span dir="ltr"><code>editor_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ مباشر</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>إطارات مفتاحية وانتقالات</b> على ساعة بطاقة الرسوميات، دون إعادة تنسيق أي شيء (<a href="../../examples/animation.html"><span dir="ltr"><code>animation.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>الخصائص المخصصة المسجلة</b> (<span dir="ltr"><code>@property</code></span>) تقبل الانتقال والتحريك، فتتحرك زاوية التدرج أو تقدّم الحلقة بسلاسة (<a href="../../examples/property.html"><span dir="ltr"><code>property.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>تحويلات ثلاثية الأبعاد</b> بمنظور، وتختفي الوجوه التي تدير ظهرها لك (<a href="../../examples/cards-3d.html"><span dir="ltr"><code>cards-3d.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>المنظور</b>: كل غلاف مُدار في الأبعاد الثلاثة يُرسم مباشرة عبر إسقاطه، فتبقى العناوين والرسوم حادة على أي عمق. ويحدد <span dir="ltr"><code>:has()</code></span> ومُركِّبات الأشقاء اتجاه دوران كل غلاف من موقعه بالنسبة إلى الغلاف المحدد، وينزلق به انتقال <span dir="ltr"><code>transform</code></span> إلى هناك (<a href="../../examples/library.html"><span dir="ltr"><code>library.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>عرض ثلاثي الأبعاد</b>: صندوق عنصر له كاميرته الخاصة، ترسم فيه أسطر قليلة من Rust حلقات وأقواسًا وأقراصًا وأسهمًا في كل إطار، بإسقاط دقيق من أي زاوية. والنقرة تختار الشكل الذي تحتها، وأسماء النداء ترميز عادي مثبّت على نقطة في المشهد (<a href="../../examples/radar.html"><span dir="ltr"><code>radar.html</code></span></a>، <a href="../../examples/rust/radar_demo.rs"><span dir="ltr"><code>radar_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>كرات وكبسولات مضاءة</b>: في العرض ثلاثي الأبعاد تكون الكرة محيطًا دقيقًا مملوءًا بتدرج مظلل ولمعة من ضوء واحد، وتُظلَّل الكبسولة بالعرض كالقضيب. يرتب تطبيق Rust صغير ذرات الكافيين وروابطه من الخلف إلى الأمام ويرسمها في كل إطار، والتسمية فوق الذرة المختارة ترميز مثبّت هناك (<a href="../../examples/molecule.html"><span dir="ltr"><code>molecule.html</code></span></a>، <a href="../../examples/rust/molecule_demo.rs"><span dir="ltr"><code>molecule_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>جزيرة كاملة في خريطة واحدة</b>: عرض ثلاثي الأبعاد واحد من الساحل حتى الشوارع، بلا شاشات تحميل. يصنع تطبيق Rust الجزيرة ويسلّمها كنماذج تحتفظ بها بطاقة الرسوميات، خشنة من بعيد وأدق عن قرب. والأسماء والأيقونات ترميز مثبّت على الأرض يفسح بعضه لبعض، والملاحة تجد طريقًا آخر عندما تخطئ المنعطف. شغّلها بالفأرة أو بالإصبع أو بذراع الألعاب (<a href="../../examples/city.html"><span dir="ltr"><code>city.html</code></span></a>، <a href="../../examples/rust/city_demo.rs"><span dir="ltr"><code>city_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>أرض يمكنك حفرها</b>: تضاريس من الفوكسلات في عرض ثلاثي الأبعاد، يُستخرج سطحها بخوارزمية المكعبات الزاحفة، ففيها كهوف ونتوءات وتبقى ملساء. والحفر والردم والتسوية لا تعيد بناء إلا الجزء الذي لمسته (<a href="../../examples/voxels.html"><span dir="ltr"><code>voxels.html</code></span></a>، <a href="../../examples/rust/voxels_demo.rs"><span dir="ltr"><code>voxels_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>أسماء غنائم تلزم مكانها</b>: كل اسم زر ينشئه التطبيق عند سقوط الغرض، موضوع فوقه في العرض ثلاثي الأبعاد. يأخذ أقرب مكان خالٍ ويحتفظ به بينما تتبع الكاميرا البطل، والتقاط غرض لا يحرك أي اسم آخر. والمسؤول عن الترتيب ملف صغير مستقل يمكنك أخذه (<a href="../../examples/loot.html"><span dir="ltr"><code>loot.html</code></span></a>، <a href="../../examples/rust/loot_labels.rs"><span dir="ltr"><code>loot_labels.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>رواية مرئية تُكتب أمامك</b>: يظهر كل حرف بحسب تأخير حركته الخاص، فلا يكلّف السطر أثناء كتابته سوى الساعة، وتتفاعل الشخصيات حين تصل الحروف إلى الكلمة التي تثيرها. والقصة أيضًا ترميز، بالإنجليزية والألمانية والعربية، مع إجابات تختار بينها ونهايتين. ويقرؤها تطبيق Rust صغير (<a href="../../examples/visual-novel.html"><span dir="ltr"><code>visual-novel.html</code></span></a>، <a href="../../examples/rust/novel_demo.rs"><span dir="ltr"><code>novel_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>الخطوط المخفية، باهتة</b>: في العرض ثلاثي الأبعاد تحجب الكرات والكبسولات المصمتة الخطوط التي خلفها. يقسم Ruin الخطوط والحلقات والمدارات حيث تغيب عن النظر ويرسم ذلك الجزء أبهت، فيبقى الوجه البعيد للكوكب والمدار المار خلفه مقروءين. وأسماء الأقمار نص موضوع في الأبعاد الثلاثة (<a href="../../examples/orbits.html"><span dir="ltr"><code>orbits.html</code></span></a>، <a href="../../examples/rust/orbits_demo.rs"><span dir="ltr"><code>orbits_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>أشكال clip-path</b>: <span dir="ltr"><code>polygon()</code></span> و<span dir="ltr"><code>circle()</code></span> و<span dir="ltr"><code>inset()</code></span>، يحسبها المظلل بدقة عند كل بكسل، فهي حادة بأي حجم وبلا أقنعة. ونقاط الشعار الاثنتا عشرة موجودة في خصائص مخصصة مسجلة، ويحوّل انتقالٌ شكلَها (<a href="../../examples/achievements.html"><span dir="ltr"><code>achievements.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>الإرساء</b>: اسحب لسان تبويب إلى حافة لوحة لتقسيمها، أو بين الألسنة لتكديسه معها، أو إلى داخل لوحته نفسها ليطفو كنافذة تنقلها وتغيّر حجمها. والترتيب قيمة يحتفظ بها تطبيقك وتُحفظ سطرًا واحدًا من النص (<a href="../../examples/rust/editor_demo.rs"><span dir="ltr"><code>editor_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>فاحص عناصر الواجهة</b>: Ctrl+Shift+W في أي نافذة Ruin، وعبر واجهة C البرمجية في نافذة لعبتك أيضًا. اختر عنصرًا لترى صندوقه ومكان كتابته وأنماطه وتتاليها وحركاته. ثبّته على جانب، أو دعه يطفو نافذةً تنقلها وتغيّر حجمها (<a href="../../docs/inspector.md">الفحص</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>يعرف شيفرتك.</b> في الواجهات المبنية بلغة Rust أو C يعرض الفاحص السطر الذي أنشأ كل عنصر. أشِر إلى التطبيق فيتبعك؛ وانقر سطرًا لتفتحه في محررك؛ ورشّح بحسب السطر لتجد كل ما أنشأه (<a href="../../docs/inspector.md#where-code-built-a-widget">مواضع الشيفرة</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: استدعاء واحد يغيّر نمط كل عناصر التحكم، من محرر مكتظ إلى شاشة معلومات فوق مشهد لعبة (<span dir="ltr"><code>set_flavor</code></span>، <a href="../../examples/rust/gallery_demo.rs"><span dir="ltr"><code>gallery_demo.rs</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ مباشر</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
حركات <b>Lottie</b> كعناصر (<a href="../../examples/loader.html"><span dir="ltr"><code>loader.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ مباشر</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>مرشحات الخلفية</b>: تمويه وتشبّع متحركان (<a href="../../examples/backdrop-animation.html"><span dir="ltr"><code>backdrop-animation.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>تأثيرات مكتوبة بلغة Rust</b>، تُسجَّل باسم وتُضبط في CSS: <span dir="ltr"><code>effect: lightning</code></span>، بخصائص مخصصة للونها وعددها ومداها، تجعلها الانتقالات سلسة (<a href="../../examples/effects.html"><span dir="ltr"><code>effects.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ مباشر</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>أوضاع المزج</b>: كل قيم <span dir="ltr"><code>mix-blend-mode</code></span> الست عشرة في CSS، من multiply إلى luminosity، على بطاقة الرسوميات وعلى المعالج (<a href="../../examples/blend.html"><span dir="ltr"><code>blend.html</code></span></a>، <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ مباشر</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## اكتب بطريقتك

جديد هنا؟ في [البداية](../../docs/start.md) برنامج كامل جاهز للنسخ لكل طريقة من هذه الطرق.

‏**HTML وCSS**، يُعاد تحميلهما وأنت تعدّل، بلغة CSS المعيارية في حدود ما يدعمه Ruin:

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

لترى النتيجة، احفظها باسم <span dir="ltr">`menu.html`</span> وافتحها بالأمر <span dir="ltr">`ruin`</span>. ثبّت الأمر باستخدام [Rust](https://rustup.rs) 1.93 أو أحدث:

<div dir="ltr">

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

</div>

على Linux، ثبّت أولًا ملفات ترويسات libudev (<span dir="ltr">`apt install libudev-dev`</span> أو <span dir="ltr">`dnf install systemd-devel`</span>): تستخدمها النافذة لقراءة أذرع الألعاب.

أو عدّل الصفحات [في متصفحك](https://azazel-labs.github.io/Ruin/playground/) دون تثبيت أي شيء. وفي تطبيق Rust يكفي سطر واحد:

<div dir="ltr">

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

</div>

**النمط الفوري**، مكتوبًا كما في Dear ImGui. والإطار الذي يبني الواجهة نفسها لا يغيّر شيئًا:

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

**عناصر واجهة باقية** تتبع بياناتك، وتُكتشف أخطاؤها عند الترجمة:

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

## أضفه إلى محركك

لمحركات Unreal وUnity وGodot وBevy وmacroquad وLumina إضافةٌ للتنزيل مع [كل إصدار](https://github.com/Azazel-Labs/Ruin/releases/latest): فك ضغطها وشغّل <span dir="ltr">`setup.bat`</span> أو <span dir="ltr">`setup.sh`</span> الموجود فيها مع مجلد لعبتك. يثبّت Rust إن احتجت إليه، ويبني من المصدر، ويضع الإضافة حيث يبحث عنها المحرك.

- ‏**Rust:** حزمة واحدة، <span dir="ltr">`ruin`</span>، فيها ميزات (features) للنافذة ولعارض بطاقة الرسوميات ولكل طريقة في الكتابة. ومن دونها لا تُترجَم أي شيفرة لبطاقة الرسوميات أو النوافذ.
- **عارضك الخاص:** اقرأ قائمة العرض من Ruin، أو تغيّراتها في كل إطار، وارسم كما تشاء.
- ‏**C وC++:** اربط مكتبة واحدة، واستدعها مرة في كل إطار، وارسم ما تعيده بمظلل واحد، كما مع Dear ImGui. الملف [<span dir="ltr">`ruin.h`</span>](../../crates/ruin-capi/include/ruin.h) مُولَّد آليًا ومفحوص في CI.
- ‏**C#‎ وUnity:** روابط P/Invoke لواجهة C البرمجية كاملة، تُولَّد مع الترويسة وتُختبر في CI ([التوثيق](../../docs/csharp.md))، ومكوّن Unity يعرض صفحة ([مثال](../../examples/unity/README.md)).
- ‏**Lua:** صفحات تعرض جداول Lua عادية، من أجل LuaJIT وLÖVE، مع واجهة C البرمجية كاملة ([التوثيق](../../docs/lua.md)).
- ‏**Swift:** عنصر الصفحة قيمةٌ تحمل كل ما فيه، فوق واجهة C البرمجية كاملة ([التوثيق](../../docs/swift.md))، و[تطبيق لساعة Apple Watch](../../examples/apple-watch/README.md).
- ‏**Python:** نوافذ وصور، والقيم فيها قوائم وقواميس وأصناف بيانات عادية، مع مزخرفات على ما تستدعيه الصفحة ([التوثيق](../../docs/python.md)).
- **لغات أخرى:** واجهة C البرمجية موصوفة في ملف JSON واحد يمكن توليد غلاف منه ([الدليل](../../docs/other-languages.md)).
- **طريقتك الخاصة في الكتابة:** مطابقة كل نسخة بالتي قبلها متاحة للجميع في Rust وC، فيمكن أن تكون للعبة لغتها الخاصة. والمثال هو HTML وCSS ممزوجان مع Lua ([الدليل](../../docs/front-ends.md)).
- ‏**Godot 4:** عقدة <span dir="ltr">`RuinView`</span> يرسمها <span dir="ltr">`RenderingDevice`</span> الخاص بـ Godot نفسه فوق مشهدك ثلاثي الأبعاد، و<span dir="ltr">`RuinPage`</span> التي تفعل الشيء نفسه من C#‎ ([مثال](../../examples/godot/README.md)).
- ‏**Bevy 0.20:** مكوّن <span dir="ltr">`RuinPage`</span> يُرسم على جهاز الرسوميات الخاص بـ Bevy نفسه، والنقرات أحداث Bevy ([مثال](../../examples/bevy/README.md)).
- ‏**Unreal Engine 5:** صنف <span dir="ltr">`URuinView`</span> مكتوب بلغة Rust باستخدام [Ferreal](https://github.com/Azazel-Labs/Ferreal)، ترسمه مظللات Ruin نفسها على بطاقة الرسوميات عبر Unreal ([مثال](../../examples/unreal/README.md)). أما الإضافة المكتوبة بلغة C++ وحدها فتستخدم مكتبة مبنية مسبقًا ولا تحتاج إلى Rust ([كيف](../../docs/consoles.md#in-unreal-engine)).
- ‏**Lumina 0.1:** صفحات فوق النافذة أو واقفة في العالم، يرسمها عارض Vulkan الخاص بمحرك C++ هذا عبر واجهة C البرمجية، ومظللاتها مكتوبة بلغة Slang ([مثال](../../examples/lumina/README.md)).
- ‏**macroquad 0.4:** صفحة <span dir="ltr">`RuinPage`</span> تحدّثها وترسمها في حلقة لعبتك، على الحاسوب والمتصفح والهاتف ([مثال](../../examples/macroquad/README.md)).
- **إضافات الصوت:** صفحة تكون محرر إضافة VST3 أو CLAP، في نافذة برنامج الموسيقى نفسه، بمقابض مرتبطة بمعاملات الإضافة ([مثال](../../examples/audio-plugin/README.md)).
- **الأجهزة المدمجة:** على Linux مع X11 أو Wayland تفتح الميزة <span dir="ltr">`window-software`</span> نافذة يرسمها المعالج وحده، دون wgpu في البناء. يحتاج إلى مكتبة Rust القياسية، فهو للّوحات التي تشغّل نظام تشغيل، لا للمتحكمات الدقيقة العارية. أما canvas المرسومة بمظللك الخاص فما زالت تحتاج إلى بطاقة رسوميات.
- ‏**Linux بلا سطح مكتب:** برامج تثبيت وأكشاك خدمة ولوحات تحكم، بلا X11 ولا Wayland. مع الميزة <span dir="ltr">`linux-console-kms`</span> تذهب الصفحة مباشرة إلى الشاشة (KMS)، ويقرأ Ruin بنفسه لوحة المفاتيح والفأرة وشاشة اللمس ([مثال](../../examples/installer/README.md)، [كيف](../../docs/guide.md#on-linux-without-a-desktop)). وفي غير ذلك ارسم في الذاكرة باستخدام <span dir="ltr">`ruin::paint::cpu::Renderer`</span> وانسخ بكسلات RGBA8 إلى شاشتك.
- **أجهزة الألعاب المحمولة الكلاسيكية بنظام Linux:** مشغّل ألعاب لأجهزة مثل Anbernic، يرسمه المعالج مباشرة في مخزن الإطارات المؤقت للنواة، وتتحكم به أزرار الجهاز نفسه. تلعب به كل ليلة آلة افتراضية لها المعالج ذاته، ولم يعمل بعد على جهاز حقيقي ([مثال](../../examples/handheld/README.md)).
- **هواتف Linux:** النافذة نفسها على هاتف يعمل بواجهة Phosh أو Plasma Mobile، بمظهر ذلك الهاتف ولوحة مفاتيحه. تعمل كل ليلة على هواتف افتراضية، ولم تعمل بعد على هاتف حقيقي ([مثال](../../examples/linux-phone/README.md)، [كيف](../../docs/guide.md#a-linux-phone-app)).
- **الطرفيات:** الصفحات نفسها كنص وإطارات ومحارف كتلية، مع الفأرة، وعبر SSH أيضًا، أو ببكسلات حقيقية في طرفية تعرض الصور ([مثال](../../examples/terminal/README.md)، [كيف](../../docs/guide.md#in-a-terminal)).
- ‏**Stream Deck:** صفحة واحدة خلف المفاتيح الخمسة عشر كلها، وما يقع بينها مخفي، ولا يُرسَل عبر USB إلا ما تغيّر. تعمل على جهاز افتراضي يظنه Linux موصولًا، ولم تعمل بعد على جهاز حقيقي ([مثال](../../examples/streamdeck/README.md)).
- ‏**Nintendo DS:** آلة إكسيليفون بصفحة على كل شاشة، يُنقر عليها بالقلم، وصفحاتها [مترجَمة مسبقًا](../../examples/small/README.md) في 239 KB. يعزف عليها محاكٍ كل ليلة، صورةً وصوتًا، ولم تعمل بعد على جهاز حقيقي ([مثال](../../examples/nds/README.md)).
- ‏**Nintendo 3DS:** Ruin كله، يُرسم على CPU وتعرضه شريحة الرسوميات في الجهاز على الشاشتين، والعليا منهما بعمق. يلعبه محاكٍ كل ليلة، ولم يعمل بعد على جهاز حقيقي ([مثال](../../examples/3ds/README.md)).
- ‏**PS Vita:** Ruin كله، يُرسم على CPU، أما الصور التي تنزلق وتكبر فتتولاها شريحة الرسوميات في الجهاز. يلعبه محاكٍ كل ليلة، ولم يعمل بعد على جهاز حقيقي ([مثال](../../examples/vita/README.md)).
- ‏**Sony PSP:** Ruin كله على جهاز ألعاب من عام 2004. يلعبه محاكٍ كل ليلة، ولم يعمل بعد على جهاز حقيقي ([مثال](../../examples/psp/README.md)).
- **النظارات الذكية:** الصفحة ضوءٌ فوق ما تراه، على Meta Ray-Ban Display (تنزيل بحجم 70 KB) وعلى Even Realities G2 التي تعرض صورًا يرسمها Ruin على الهاتف. تعمل في Chrome بمقاس النظارة وفي محاكي Even، ولم تعمل بعد على نظارة حقيقية ([مثال](../../examples/glasses/README.md)).
- ‏**Playdate:** جهاز ألعاب محمول أصغر من أن يتسع لـ Ruin كله، لذلك [تُترجَم الصفحات مسبقًا](../../examples/small/README.md) ويعرضها تنسيق الصناديق المرنة من Ruin مع رسّام صغير في 66 KB. يعمل في محاكي Panic، ولم يعمل بعد على جهاز Playdate حقيقي ([مثال](../../examples/playdate/README.md)).
- ‏**Game Boy Advance:** بالطريقة نفسها، في 91 KB وبمعدل 60 إطارًا في الثانية. يلعبه محاكٍ كل ليلة، ولم يعمل بعد على جهاز حقيقي ([مثال](../../examples/gba/README.md)).
- ‏**Analogue Pocket:** بالطريقة نفسها، بدقة 320 في 240 وبألوان 16 بت، على openfpgaOS. يلعبه محاكٍ كل ليلة، ولم يعمل بعد على جهاز Pocket حقيقي ([مثال](../../examples/pocket/README.md)).
- ‏**ESP32-C3:** شاشة لمس على شريحة ذاكرتها 400 KB وبلا نظام تشغيل، بالطريقة نفسها، في نحو 125 KB. يعمل كل ليلة في محاكي Espressif، ولم يعمل بعد على ESP32-C3 حقيقي ([مثال](../../examples/esp32/README.md)).
- ‏**ESP32:** منظّم الحرارة نفسه على لوحة حقيقية، هي ESP32-2432S028R أو «الشاشة الصفراء الرخيصة»، منذ 29 ديسمبر 2026. يمكن إعادة رسم شاشة اللمس كلها، وهي 320 في 240، 61 مرة في الثانية، بألوان 16 بت ([على ماذا عمل، وما الذي قيس](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- ‏**Raspberry Pi Pico:** بالطريقة نفسها، في أقل من 64 KB، منها 29 لـ Ruin، على شاشة تُركَّب عليه ولها أربعة أزرار. يشغّله محاكٍ لشريحته مع كل تغيير، ولم يعمل بعد على Pico حقيقي ([مثال](../../examples/pico/README.md)).
- ‏**Flipper Zero:** لعبة نرد على 128 في 64 بكسل إما مضاءة أو مطفأة، صُنعت بالطريقة نفسها في 72 KB. يلعبها محاكٍ كل ليلة، ولم تعمل بعد على جهاز حقيقي ([مثال](../../examples/flipper/README.md)).
- ‏**TI-89:** جدول دوري على آلة حاسبة بيانية من عام 1998، صُنع بالطريقة نفسها لمعالجها 68000 وذاكرتها البالغة 256 KB. يشغّله محاكٍ كل ليلة، ولم يعمل بعد على آلة حقيقية ([مثال](../../examples/calculator/README.md)).
- ‏**NumWorks:** الدرجة التي تحتاجها في الامتحان النهائي، على آلة حاسبة بيانية بشاشة ملونة، صُنعت بالطريقة نفسها في 66 KB. يشغّلها محاكي NumWorks نفسه كل ليلة، ولم تعمل بعد على آلة حقيقية ([مثال](../../examples/numworks/README.md)).
- **الورق الإلكتروني:** لوحة معلومات منزلية على شاشة 7.5 بوصة، بالطريقة نفسها، لشريحة ESP32-C3 تعمل بالبطارية وتنام بين تحديث وآخر. يرسم Ruin بأحبار الشاشة القليلة ولا يحدّث إلا ما تغيّر. يعمل في محاكٍ، ولم يعمل بعد على شاشة حقيقية ([مثال](../../examples/epaper/README.md)، [كيف](../../docs/guide.md#electronic-paper)).
- **قارئات الكتب الإلكترونية:** تطبيق قراءة لجهاز reMarkable ولأجهزة Kobo الأحدث، تُقلب صفحاته بتحديث واحد بلا وميض، وتستجيب أزراره أولًا بالأبيض والأسود. يعمل على جهاز reMarkable 2 محاكى بنظام صانعه نفسه، ولم يعمل بعد على جهاز حقيقي. أما على Kobo فقد تُرجم برمجيًا فقط، إذ لا محاكي له ([مثال](../../examples/ereader/README.md)).
- **ورق إلكتروني يتحرك:** قائمة تسوق لجهاز M5Stack PaperS3 تُمرَّر تحت إصبعك وتواصل الانزلاق. يقود البرنامج الشاشة بنفسه، فتستطيع كل نقطة حبر أن تعكس اتجاهها أينما كانت دون انتظار تحديث. يعمل على شاشة محاكاة، ولم يعمل بعد على جهاز حقيقي ([مثال](../../examples/papers3/README.md)).
- ‏**Pebble Time 2:** تطبيق ساعة بالطريقة نفسها، يدعم اللمس، في 57 KB. يعمل في محاكي Pebble، ولم يعمل بعد على ساعة ([مثال](../../examples/pebble/README.md)).
- ‏**Apple Watch:** صفحة في تطبيق SwiftUI، تُرسم على المعالج لأن Apple Watch لا تتيح Metal للتطبيقات، وتُمرَّر بتاج الساعة. عملت في محاكي Apple، ولم تعمل بعد على ساعة ([مثال](../../examples/apple-watch/README.md)).
- ‏**Android TV وGoogle TV:** تطبيق يعرض ما يمكن مشاهدته ويشغّله، بجهاز التحكم عن بُعد. يعمل كل ليلة في محاكي التلفاز من Google، ولم يعمل بعد على تلفاز حقيقي ([مثال](../../examples/tv/README.md)، [الطريقة](../../docs/guide.md#a-tv)).
- ‏**Apple TV:** التطبيق نفسه، بأزرار جهاز التحكم، وبالسحب والنقر السريع والدوائر على سطحه اللمسي. تُضغط أزراره كل ليلة في محاكي Apple، حيث يرسمه المعالج. أما الرسم بمعالج الرسوميات في Apple TV والسحب على جهاز تحكم حقيقي فلم يُجرَّبا بعد ([مثال](../../examples/tv/README.md#on-an-apple-tv)).
- **المنصات:** يختبر CI عمل Ruin على Windows (‏x86-64 وARM) وmacOS (معالجات Apple وIntel) وLinux (‏x86-64 وARM بنسختي 64 بت و32 بت، مع glibc وmusl) والويب. وكل ليلة يشغّل أيضًا تطبيقات في محاكيي iPhone وApple TV وفي محاكيات الساعة والسيارة والتلفاز من Android. وعلى Linux RISC-V وFreeBSD يتحقق فقط من أن Ruin يُترجَم. يستطيع Ruin رسم تطبيق كامل على [Android](../../examples/android/README.md) وعلى [iPhone](../../examples/ios/README.md) بمظهر الهاتف نفسه، وكذلك على [ساعة Wear OS](../../examples/wear/README.md) وعلى [شاشة سيارة](../../examples/car/README.md). ويُفتح تطبيق iPhone على iPad أيضًا، وفي نافذة على [Apple Vision Pro](../../docs/guide.md#an-ios-app): هناك عمل في محاكي Apple، ولم يعمل بعد على جهاز حقيقي.
- ‏**HarmonyOS:** تطبيق من نوع النظام نفسه، لا شيء من Android فيه: تستجيب الصفحة للمس، وتستخدم لوحة مفاتيح الهاتف وخطه ورموزه التعبيرية ووضعه الداكن. يعمل في محاكٍ لنظام OpenHarmony، وهو النظام مفتوح المصدر الذي يقوم عليه HarmonyOS، ولم يعمل بعد على هاتف Huawei ([مثال](../../examples/harmony/README.md)).
- **الويب:** العارض نفسه بصيغة WebAssembly، على WebGPU أو WebGL 2، أو على CPU من دونهما ([ساحة التجربة](https://azazel-labs.github.io/Ruin/playground/)).
- ‏**Cloud Phone:** صندوق محاسبة لبسطة في السوق على هواتف رخيصة ذات أزرار، تعمل تطبيقاتها في متصفح على خادم يرسل إلى الهاتف ما يرسمه. لدى Ruin الصفحة والمفاتيح بصيغة WebAssembly، ويعرضها نص المتصفح نفسه وصناديقه، بمقاس 240 في 320 و128 في 160. يعمل في Chrome مضبوطًا مثل الهاتف، ولم يعمل بعد على Cloud Phone ([مثال](../../examples/cloud-phone/README.md)).

يشرح [<span dir="ltr">`docs/engines.md`</span>](../../docs/engines.md) خطوة بخطوة إضافة Ruin إلى محركك الخاص، ويشرح [<span dir="ltr">`docs/input.md`</span>](../../docs/input.md) توصيل الإدخال.

في خمسة محركات، يرسم Ruin الصفحة وتتولى اللعبة الباقي:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>، فوق قالب Third Person</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>، فوق Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>، فوق عرض Third Person Shooter</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>، فوق Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>، والصفحة واقفة في العالم خلف نموذج المجموعة الشمسية الذي تتابعه</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
<b>Lumina</b> مرة أخرى، مع واجهة HUD وقائمة إيقاف مؤقت للعبة صغيرة</td></tr>
</table>

العروض الأربعة الأولى ملك لأصحابها. ويذكر README كل مثال لمن هو، وبأي رخصة، وكيف توضع الصفحة فوقه.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## عناصر تحكم تحاكي الواقع من مجسمات لعبتك

ليس من الضروري أن تكون عناصر التحكم في الصفحة على الصفحة. في [Cold Berth](../../examples/unreal/README.md#cold-berth)، مثالنا على Unreal، المتجر صورة هولوغرام، واثنان من عناصر تحكمه أشياء على المنضدة: رافعة تخفت إضاءته، وزر كبير للشراء.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

الرافعة والزر من مجسمات Unreal نفسه، بإضاءة Unreal وظلاله. وهما أيضًا منزلق عادي وزر عادي في HTML المتجر:

<div dir="ltr">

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

</div>

- **يحتفظ Ruin بالتحكم.** تخبره <span dir="ltr">`appearance: host(...)`</span> ألا يرسم شيئًا هناك. ومع ذلك يحتفظ بقيمة المنزلق، ويتولى التمرير والضغط والتركيز والفأرة وذراع الألعاب، ويستدعي اللعبة عند ضغط الزر.
- **ويحتفظ Unreal بالمجسم.** تتأرجح الرافعة عندما تتغير قيمة المنزلق، ويمكن للفأرة أن تمسك المجسم نفسه.
- **ويحتفظ CSS بالإحساس.** سرعة غوص الزر، وطريقة توهجه عند التركيز أو الضغط أو عندما يكون السعر باهظًا، هي خصائص مخصصة لها انتقالات، يقرؤها Unreal وهي تتغير.

والأضواء على امتداد عمود الطيار الفقري تعمل بالطريقة نفسها: مجسمات على البدلة تضيئها الصفحة التي تعرض صحة صاحبها. [صنع واحدة بنفسك](../../examples/unreal/README.md#controls-the-game-draws) يحتاج إلى مكوّن وبضعة أسطر من C++، و[أي محرك](../../docs/engines.md#controls-the-engine-draws) يستطيع فعل ذلك بواجهة Ruin البرمجية.

<a id="on-devices-large-and-small"></a>

## على الأجهزة الكبيرة والصغيرة

الأجهزة الصغيرة جدًا والهواتف والساعات وسيارة وتلفاز وقارئ كتب ونظارة واقع افتراضي ونظارات ذكية، كل منها مسجَّل في محاكيه الخاص، أو في Chrome بمقاسه في حالة نظارة Meta وCloud Phone:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>جهاز ألعاب محمول كلاسيكي بنظام Linux</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>الورق الإلكتروني</b></td>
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
<b>هواتف Linux</b></td>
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
<b>Android TV وGoogle TV</b>، والتطبيق نفسه يعمل على Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>، يفتح مثال iPhone كما هو</td>
</tr>
</table>

وفي الطرفية، أولًا كنص ثم كبكسلات تستطيع بعض الطرفيات عرضها. ويمكن أن يكون البرنامج على جهاز آخر عبر SSH:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

وعلى Linux بلا سطح مكتب إطلاقًا، والشاشة كلها ولوحة المفاتيح والفأرة ملك للصفحة:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

لتبدأ تطبيقك الخاص:

<div dir="ltr">

```sh
cargo add ruin --features window,im,widgets
```

</div>

<a id="shitposts"></a>

## منشورات للضحك

لم يكن أحد بحاجة إلى أي من هذه. ومع ذلك يبدأ كل منها صفحةً مكتوبة بلغتي HTML وCSS، ولا شيء هنا مجرد نموذج شكلي.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>زعيم تهزمه من داخل إعداداته</b>: أنت مؤشر فأرة، والعملاق نافذة تفضيلات لها ذراعان. تسلّقه، وأزل علامة <span dir="ltr"><code>Armor</code></span>، واضبط <span dir="ltr"><code>Target</code></span> على <span dir="ltr"><code>Itself</code></span>. يقاومك بهزّ نفسه للتراجع، لكن بعد ثلاث من لكماته هو يمكنك سحب <span dir="ltr"><code>Size</code></span> الخاص به إلى أسفل حتى يصبح بحجمك تقريبًا. كل عنصر تحكم عليه يعمل فعلًا، في Unreal Engine 5، والذي يلعب روبوت. كان مشروعًا جانبيًا للمتعة، ولا يوجد ما يُنزَّل.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>قائمة حفظ قد تصدم بها إصبع قدمك</b>: جهاز الكاسيت والأشرطة وآلة الملصقات صفحات ويب، ويصنع Unreal من كل مفتاح وحرف وبكرة عليها شيئًا صلبًا مضاءً. سماكة المفتاح ومقدار نزوله خاصيتان مخصصتان، <span dir="ltr"><code>--depth</code></span> و<span dir="ltr"><code>--lift</code></span>، والضغط عليه مجرد <span dir="ltr"><code>:active</code></span>. اكتب CSS آخر على بطاقتها، فتتغير المفاتيح وأنت تكتب. نعم، عليك إعادة لفّ الشريط (<a href="../../examples/unreal/README.md#magpie">المثال</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40,000 يراعة وقائمة واحدة</b>: في الصفحة أزرار ومنزلقات وأنماط تمرير مثل أي صفحة أخرى، ولا تُرسم أبدًا، ولا حتى كصورة. يسأل Unreal برنامج Ruin عن أماكن حروفها وخطوطها، فتطير كل يراعة إلى مكانها الخاص على أحدها (<a href="../../examples/unreal/README.md#fireflies">المثال</a>، <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ مباشر</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox على TI-89</b>، آلة حاسبة بيانية من عام 1998. يستغرق المفتاح الواحد 1.2 ثانية. وحصة الكيمياء تستغرق أكثر.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>صفحة واحدة خلف خمسة عشر مفتاحًا</b>: يرى بعض الناس جهاز Stream Deck. أما نحن فرأينا شاشة صغيرة جدًا خلف القضبان.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS ثلاثي الأبعاد بلا نظارات</b>: حين يكون منزلق Nintendo 3DS مرفوعًا، يقف ما اخترته أمام المرفأ.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>تمرير سلس على ورق إلكتروني</b> كان يفضّل ألا يتحرك. يدفع البرنامج كل نقطة حبر بنفسه.</td></tr>
</table>

الأربعة الأخيرة لم تعمل حتى الآن إلا في المحاكيات، وعلى جهاز Stream Deck افتراضي يظنه Linux حقيقيًا. هل لديك واحد منها؟ [أخبرنا كيف كانت التجربة](#tried-by-humans). وإن كنت قد خرّبت شيئًا أسوأ، [فأرنا إياه على Discord](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## واجهة للجميع

القائمة التي لا يستطيع أحدهم قراءتها أو الوصول إليها أو سماعها باب مقفل. إليك ما يفتحه اليوم، وخلف كل بند اختبارات، وما لا يفتحه بعد.

- 🔊 **قارئات الشاشة.** تقول كل صفحة ما عليها: الأسماء والأدوار والقيم والجداول وما تغيّر للتو. تبحث الاختبارات عن ذلك كله في شجرة إمكانية الوصول الخاصة بمتصفح Chrome، وتتحقق مما يُقال لمحركات Unity وUnreal وBevy. وقد قرأ Orca، وهو قارئ شاشة حقيقي، صفحات بصوت عالٍ في نافذة Ruin على Linux وفي Chrome.
- ⌨️ **لا حاجة إلى فأرة.** ينتقل مفتاح Tab أو الأسهم أو ذراع الألعاب من عنصر إلى آخر، ولكل لاعب يشارك الشاشة تركيزه الخاص.
- 🌍 **لغات لاعبيك.** تطلب <span dir="ltr">`{t('menu.start')}`</span> في الصفحة الكلمات من شيفرتك، وتغيّر الصفحة لغتها وهي تعمل. الصفحة نفسها تسير من اليمين إلى اليسار، ويمكن أن تقف الأسطر عموديًا، ويمكن أن يصغر النص ليتسع المكان لترجمة أطول. [الطريقة](../../docs/localization.md)
- 🎚️ **إعدادات اللاعب نفسه.** من طلب من نظامه حركة أقل أو تباينًا أكبر يُستجاب له كما في المتصفح: تعمل <span dir="ltr">`@media (prefers-reduced-motion: reduce)`</span> في نافذة Ruin وعلى الويب. وتعرف النافذة أيضًا حجم النص الذي يريده.
- 🔎 **فحص قبل الإصدار.** يعثر <span dir="ltr">`ruin check --access`</span> على عناصر التحكم التي بلا اسم، والنص الباهت جدًا، والأزرار الصغيرة جدًا.

**غير موجود بعد:** قارئات الشاشة في macroquad وLumina وإضافات الصوت وعلى أجهزة الألعاب المنزلية، وصيغ الجمع والتواريخ في الترجمات، وفواصل الأسطر بين كلمات التايلندية واللاوية والخميرية والبورمية، وسمات التباين في Windows.

**لم يُجرَّب بعد:** Orca هو قارئ الشاشة الوحيد الذي استمعنا إليه. ويُخبَر قارئ Godot أيضًا بما على الصفحة، لكن لا اختبار يقرأ صفحة هناك. إن كنت تستخدم NVDA أو Narrator أو VoiceOver أو TalkBack أو مفتاح تحويل أو شاشة برايل، [فأخبرنا كيف كانت التجربة](#tried-by-humans). نفضّل أن نسمع أنه سيئ على أن نخمّن أنه جيد.

<a id="tried-by-humans"></a>

## جرّبه بشر

تخبرنا الاختبارات بأن Ruin يعمل في مكان ما، لا بأنه جيد فعلًا هناك. لذلك يقيّمه الناس. هل استخدمته في أحد هذه الأماكن؟ انقر على الكلمات الزرقاء تحته وأخبرنا كيف كانت التجربة. ونجوم كل مكان تفتح مراجعاته:

<table>
<tr>
<td rowspan="2"><b>🖥️ الحواسيب</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux بلا سطح مكتب<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 الهواتف والأجهزة اللوحية</b></td>
<td nowrap>تطبيق Android<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>تطبيق iPhone أو iPad<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>هاتف Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>تطبيق HarmonyOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 الويب</b></td>
<td nowrap>متصفح على الحاسوب<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>متصفح على الهاتف أو الجهاز اللوحي<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 محركات الألعاب</b></td>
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
<td nowrap>محركك الخاص<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 لغات أخرى</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua أو LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C#‎ دون محرك<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 داخل برامج أخرى</b></td>
<td nowrap>إضافة صوت<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>طرفية<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>طبقة فوق البث في OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 أجهزة التلفاز</b></td>
<td nowrap>Android TV أو Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 قارئات الكتب الإلكترونية</b></td>
<td nowrap>reMarkable أو Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ الساعات والسيارات</b></td>
<td nowrap>ساعة Wear OS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>سيارة Android Automotive<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 النظارات</b></td>
<td nowrap>متصفح نظارة الواقع الافتراضي<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 النظارات الذكية</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 أجهزة الألعاب المحمولة</b></td>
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
<td nowrap>جهاز ألعاب كلاسيكي بنظام Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ الأجهزة الصغيرة جدًا</b></td>
<td nowrap>أجهزة Linux المدمجة<br>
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
<td nowrap>الورق الإلكتروني<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

عبارة *Not on a real one yet* (ليس على جهاز حقيقي بعد) تعني أن Ruin لم يعمل هناك، إن عمل أصلًا، إلا في محاكٍ أو آلة افتراضية. وأول من يقيّمه هناك يغيّر ذلك.

تقييم واحد لكل حساب في كل مكان، هو الأحدث، ويُحتسب ستة أشهر. اقرأ [ما يقوله الناس](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating)، الجيد منه والسيئ، أو [الجدول نفسه بالكلمات](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## سريع، وبالقياس

كم يستغرق إكمال رسم إطار واحد؟ في **وضع المعالج**، يشغّل CI كل المشاهد على جهاز Linux واحد عند كل إصدار. يرسم Ruin وThorVG مباشرة على المعالج. ويستخدم Dear ImGui وegui وRmlUi برامج تشغيل رسومية برمجية على ذلك المعالج. ويرسم ThorVG تخطيطًا وُضعت عناصره يدويًا. وقد يتغير معالج جهاز التشغيل بين إصدار وآخر.

تعرض كل خانة أحدث قيمة وسيط بالميكروثانية، وكم استغرق الأمر مقارنة بأسرع زمن في ذلك الصف. **1× هو الأسرع. 2× يستغرق ضعف الوقت.** تتحول المضاعِفات من الأخضر إلى الأصفر كلما كبر الفارق. ويتتبع الخط في الأسفل تلك المكتبة عبر الإصدارات. النزول يعني أسرع. والشرطة تعني أنه لا توجد نتيجة.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

اختر **Version** في [سجل الأداء](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) للبحث عن إصدار، أو **Hardware** لمقارنة الإصدارات على جهاز واحد. انظر أيضًا [كيف يُقاس كل مشهد](../../bench/README.md#completed-rendering-and-the-software-fallback) و[زمن المعالج لتحضير إطار](../../bench/README.md#frame-preparation).

**وضع بطاقة الرسوميات قادم قريبًا.** لم نجمّع بعد [حاسوب Linux المخصص لقياس الأداء](../../bench/README.md#gpu-mode). سنقيس زمن تحديث إطار ورسمه خارج الشاشة على حدة، ومدة انتظارك حتى ترى تغييرًا [على الشاشة](../../bench/README.md#comparing-pages-on-screen) على حدة.

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## معايير الويب

يتشارك صانعو المتصفحات مجموعة اختبارات لمعايير الويب هي [web-platform-tests](https://github.com/web-platform-tests/wpt). يشغّل Ruin منها اختبارات CSS التي لا تحتاج إلى JavaScript: يتحقق كل اختبار من أن صفحة تظهر مطابقة تمامًا، حتى آخر بكسل، لصفحة ثانية مكتوبة بلغة CSS أبسط. في 30 ديسمبر 2026 نجح Ruin في **15,735 من 21,317**، أي 74%: الصناديق المرنة 815 من 933، والخلفيات 394 من 487، والشبكات 1,350 من 1,678. تغطي الاختبارات CSS كله، بما فيه أشياء ليست في Ruin مثل فواصل الصفحات.

تأتي [النتائج بحسب مجالات CSS](https://azazel-labs.github.io/Ruin/conform/#standards) من تشغيل جديد كلما تغيّر <span dir="ltr">`main`</span>، ويفشل فحص ليلي إذا توقف اختبار كان ناجحًا عن النجاح.

يسرد [تقرير التوافق](https://azazel-labs.github.io/Ruin/conform/#compatibility) كل خاصية ومحدِّد وقاعدة at ودالة في CSS يعرّفها W3C، وهل يدعمها Ruin وكل متصفح رئيسي.

<a id="learn-more"></a>

## اعرف المزيد

- [البداية](../../docs/start.md): من مجلد فارغ إلى نافذة فيها واجهة تعمل، وأي طريقة لكتابتها تختار.
- [توثيق الواجهة البرمجية](https://docs.rs/ruin): كل نوع ودالة في Rust، مع أمثلة.
- [كل التوثيق](../../docs/README.md)، حسب الموضوع.
- [استخدام Ruin](../../docs/guide.md): واجهة Rust البرمجية، والنمط الفوري، وعناصر الواجهة، وربط البيانات، والتأثيرات، والتضمين من C، وأدوات المطورين.
- [التصميم](../../docs/design.md): الخطة، والجزء المدعوم من CSS، وما يختلف اليوم عن المتصفحات.
- [المحركات](../../docs/engines.md)، و[الصفحات في عالم ثلاثي الأبعاد](../../docs/world.md)، و[الإدخال](../../docs/input.md)، و[الخيوط والمهام](../../docs/jobs.md)، و[الفاحص](../../docs/inspector.md)، و[التوطين](../../docs/localization.md).
- [سجل التغييرات](../../CHANGELOG.md).
- [المساهمة](../../CONTRIBUTING.md)، و[الإبلاغ عن مشكلة أمنية](../../SECURITY.md) بشكل خاص.
- لديك أسئلة أو أفكار أو شيء صنعته؟ [تعال وألقِ التحية على Discord](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## الرخصة

‏[MIT-0](../../LICENSE): استخدمه لأي شيء دون ذكر المصدر. وإن أردت مع ذلك ذكر Ruin في شارة لعبتك، ففي [الحقيبة الصحفية](https://azazel-labs.github.io/Ruin/press/) الشعار ونص جاهز للصق.

خط Inter المدمج مرخّص برخصة SIL Open Font License ([<span dir="ltr">`crates/ruin/fonts/Inter-OFL.txt`</span>](../../crates/ruin/fonts/Inter-OFL.txt))، وكذلك STIX Two Math المستخدم للرياضيات ([<span dir="ltr">`crates/ruin/fonts/STIXTwoMath-OFL.txt`</span>](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). وصفحات اختبار التنسيق من Taffy، برخصة MIT الخاصة بـ Taffy ([<span dir="ltr">`conform/taffy/LICENSE`</span>](../../conform/taffy/LICENSE))؛ وخط Ahem الذي تستخدمه ملكية عامة ([<span dir="ltr">`conform/fonts/COPYING`</span>](../../conform/fonts/COPYING)). ويسرد [Notices.md](../../Notices.md) الباقي.

</div>
