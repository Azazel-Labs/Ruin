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
  <a href="README.ta.md">தமிழ்</a> ·
  <a href="README.ur.md">اردو</a> ·
  <a href="README.id.md">Bahasa Indonesia</a> ·
  <b>Tiếng Việt</b> ·
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> Trang này được dịch máy từ [README tiếng Anh](../../README.md) ngày 2027-01-01. Nếu có khác biệt, bản tiếng Anh là đúng. Thấy lỗi? [Hãy báo cho chúng tôi](https://github.com/Azazel-Labs/Ruin/issues) hoặc sửa trực tiếp trang này.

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

<h3 align="center">UI cho game, ứng dụng và thiết bị: GPU, CPU, tinyU. Chỉ vẽ lại những gì thay đổi. Viết như viết web, như imgui, hoặc (gần) như Slate. Không cần chạy trên luồng game hay luồng chính, được vẽ bằng GPU, hoặc bằng CPU nếu bạn chỉ có thế. Nhanh khủng khiếp.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Thử ngay trên trình duyệt</b></a> ·
  <a href="#how-it-works-by-a-button">Cách hoạt động, qua một bộ phim</a> ·
  <a href="#see-it-in-action">Xem chạy thật</a> ·
  <a href="#write-it-your-way">Viết theo cách của bạn</a> ·
  <a href="#put-it-in-your-engine">Đưa vào engine của bạn</a> ·
  <a href="#ui-for-everybody">Giao diện cho mọi người</a> ·
  <a href="#tried-by-humans">Người thật đã thử</a> ·
  <a href="#fast-and-measured">Tốc độ</a> ·
  <a href="#web-standards">Tiêu chuẩn web</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Bộ tài liệu báo chí</a>
</p>

**Ruin** là một hệ thống UI cho game và ứng dụng. Bạn có thể viết bằng HTML và CSS, bằng Rust theo kiểu tức thời (immediate mode), bằng các widget được giữ lại, hoặc dùng cả ba trên cùng một trang. Ruin dàn trang theo đúng quy tắc của CSS, vẽ bằng GPU, rồi sau đó chỉ làm phần việc mà một thay đổi cần đến: rê chuột chỉ vẽ lại một nút, bộ đếm chỉ dựng lại một dòng chữ, còn khung hình không có gì thay đổi chỉ tốn một phần nhỏ của micro giây.

Nó cũng nói rõ những gì nó không làm được. Mỗi thuộc tính bị bỏ qua và mỗi giá trị không đọc được đều trở thành một chẩn đoán kèm dòng, cột và cách sửa. Nhờ vậy bạn (hoặc [tác nhân lập trình của bạn](../../llms.txt)) biết cái gì dùng được mà không phải đoán.

<a id="who-and-why"></a>

## Ai, và tại sao???

Xin chào, tôi là [Nick](https://www.nickdarnell.com/), tôi là con người, và tôi muốn *Ruin* (phá nát) UI của bạn. Tôi đã ở trong ngành game khoảng 20 năm, viết phần mềm (bằng tay), và phần lớn thời gian đó là để viết UI, nhiều UI đến phát sợ. Tôi ở Epic Games ít nhất một thập kỷ, và một phần lớn thời gian ở đó tôi dành để phát triển Slate và tạo ra UMG. Nếu bạn từng làm những dự án phức tạp cỡ một game, bạn biết rằng cuối cùng kiểu gì cũng có ít nhất 2 hệ thống UI trở lên. Unreal có Slate + SlateIM + UMG, Canvas UI, Motion Graphics và cả WebView. Đó là rất nhiều hệ thống UI khác nhau. Hầu hết game rốt cuộc dùng một thứ gì đó cho UI trong game và dear imgui cho UI gỡ lỗi hoặc trình biên tập. Ứng dụng cũng na ná vậy, nhưng hơi khác một chút: chạy ở mọi nơi và cho cảm giác như ứng dụng gốc.

Tôi đã làm vài bản thử nghiệm cho dự án này, và giữ lại vài mảnh nhỏ như [Glyphux](https://github.com/Azazel-Labs/Glyphux), nhưng cuối cùng tôi quyết định dùng HTML/CSS làm nền cho phần tạo kiểu. Nó mở rộng được, và thật lòng mà nói, hầu như không có thứ gì khác nhận được nhiều công sức và tranh luận của con người đến thế để tìm ra cách truyền đạt mọi thông tin trên web bằng hình ảnh. Bất cứ thứ gì khác cũng chỉ là một phiên bản tệ hơn và áp đặt hơn.

Nhưng nếu tôi *chỉ* làm nó như một webview, hay như libRocket, thì ta chỉ có thêm một engine UI nữa, mà rồi bạn vẫn phải đặt một hệ thống UI khác bên cạnh để làm những việc khác.

Và thế là ta có mặt ở đây: tôi sẽ thử làm ra hệ thống UI cuối cùng mà game hay ứng dụng của bạn cần đến. Cần UI gỡ lỗi? Để tôi lo. Bản đồ nhỏ 3D? Để tôi lo. UI thật lộng lẫy? Để tôi lo. Phải mang đi đâu cũng chạy? Để tôi lo. Nhanh? Để tôi lo. Bằng mọi ngôn ngữ trên thế giới? Để tôi lo. Muốn có công cụ gỡ lỗi mạnh mẽ sẵn bên trong, trình soi widget, trình gỡ lỗi kiểu dáng, máy ghi dòng thời gian để truy từng khung hình? Để tôi lo. UI cho thiết bị nhúng? Máy đọc sách? VR? UI trên ô tô? Để tôi lo.

Nào, đi cùng tôi, ta hãy *Ruin* UI mãi mãi.

Khoan, còn một điều nữa. Đừng sửa nó trong UI, hãy *Ruin* nó.

**Có gì mới**, bằng hình ảnh. Ba bản mới nhất, và [tất cả ghi chú phát hành](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Vì sao chọn Ruin

Một hệ thống UI duy nhất cho HUD, bảng gỡ lỗi, trình biên tập và ứng dụng, ở mọi nơi bạn phát hành:

| | Nơi nó chạy |
|---|---|
| 🖥️ **Máy tính** | Windows, macOS và Linux, kể cả [Linux hoàn toàn không có màn hình nền](../../examples/installer/README.md) cho ki-ốt và trình cài đặt |
| 📱 **Điện thoại và máy tính bảng** | [Android](../../docs/guide.md#an-android-app) và [iOS](../../docs/guide.md#an-ios-app), với bàn phím, bảng nhớ tạm, phông chữ và cỡ chữ của chính hệ thống, [HarmonyOS](../../examples/harmony/README.md), hiện có đủ trừ bảng nhớ tạm, cùng [những điện thoại chạy chính Linux](../../examples/linux-phone/README.md), với Phosh hoặc Plasma Mobile |
| 🌐 **Web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), trên WebGPU hoặc WebGL 2, hoặc trên CPU nếu không có cả hai, cùng [điện thoại phím bấm](../../examples/cloud-phone/README.md) nhận ứng dụng từ máy chủ của Cloud Phone |
| 🎮 **Engine game** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md), hoặc [engine của riêng bạn](../../docs/engines.md), từ Rust hoặc C |
| 📺 **TV** | [Android TV, Google TV](../../examples/tv/README.md) và [Apple TV](../../examples/tv/README.md#on-an-apple-tv), từ ghế sofa, bằng điều khiển từ xa |
| 📖 **Máy đọc sách** | [reMarkable và Kobo](../../examples/ereader/README.md), bằng cảm ứng, trong 16 sắc xám của mực điện tử |
| ⌚ **Đồng hồ và ô tô** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) và [Android Automotive](../../examples/car/README.md), bằng cảm ứng, núm xoay đồng hồ hoặc núm điều khiển trên xe |
| 🥽 **Kính thực tế ảo** | [VR trong trình duyệt](../../docs/guide.md#in-a-headset), bằng tay cầm, bàn tay hoặc cử động đầu, và [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), với ứng dụng iPad trong một cửa sổ, bằng mắt và động tác chụm ngón tay |
| 👓 **Kính thông minh** | [Meta Ray-Ban Display và Even Realities G2](../../examples/glasses/README.md), bằng những nét sáng mảnh không có gì phía sau, với thao tác vuốt và chụm ngón hoặc chạm |
| 🎹 **Plugin âm thanh** | [VST3 và CLAP](../../examples/audio-plugin/README.md), ngay trong cửa sổ của chính chương trình làm nhạc, với các núm gắn vào tham số của plugin |
| 📟 **Terminal** | [Dưới dạng chữ](../../examples/terminal/README.md), hoặc điểm ảnh thật trong những terminal hiển thị được hình, qua SSH cũng được |
| 👾 **Máy chơi game cầm tay** | [Nintendo DS](../../examples/nds/README.md), mỗi màn hình một trang và một cây bút, [Nintendo 3DS](../../examples/3ds/README.md), màn hình trên có chiều sâu thật, [PS Vita](../../examples/vita/README.md), bằng cảm ứng và bằng nút, [PSP](../../examples/psp/README.md), cùng [máy của Anbernic và các máy khác chạy Linux](../../examples/handheld/README.md), bằng chính các nút của máy, không cần desktop lẫn GPU |
| 🎛️ **Stream Deck** | [Một trang duy nhất phía sau mọi phím](../../examples/streamdeck/README.md): hình chạy liền từ phím này sang phím kia, và chỉ chỗ thay đổi mới được gửi qua USB |
| 🕹️ **Mấy thứ tí hon** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) và giấy điện tử, [ngủ bằng pin](../../examples/epaper/README.md) hoặc [chuyển động dưới ngón tay](../../examples/papers3/README.md). Trang được biên dịch từ trước, và cả chương trình chỉ nặng từ 46 đến 240 KB |

Ứng dụng điện thoại, TV, máy đọc sách, đồng hồ, ô tô, kính thực tế ảo, kính thông minh, máy chơi game cầm tay, Stream Deck và mấy thứ tí hon đến nay mới chỉ chạy trong trình giả lập và mô phỏng, điện thoại phím bấm thì mới chỉ trong một trình duyệt được đặt giống như thế, và chưa ai thử tay cầm thật hay Steam Deck. Bạn có không? [Kể cho chúng tôi nghe nó chạy thế nào](#tried-by-humans).

- ✍️ **Ba cách viết, trộn tùy ý.** HTML và CSS cho màn hình và menu, kiểu tức thời cho bảng gỡ lỗi và công cụ, widget được giữ lại cho ứng dụng, với macro `ui!` được kiểm tra khi biên dịch.
- 🔗 **Mã đánh dấu gọi được mã của bạn.** `{money(gold)}` hiển thị một giá trị, `{if ready}…{/if}` chọn những gì xuất hiện, và `on:activated="{buy(item.id)}"` gọi trình xử lý của bạn, bằng Rust, C, C#, Lua, Python, Godot hoặc script ([cách làm](../../docs/binding.md)).
- 📐 **Dàn trang theo chính tiêu chuẩn của web.** Flexbox, grid, float, định vị và văn bản trong dòng, được kiểm tra bằng bộ bài kiểm tra mà các hãng trình duyệt dùng chung. Ruin vượt qua gần ba phần tư trong số 21.317 bài kiểm tra CSS không cần JavaScript ([chúng kiểm tra những gì](#web-standards)).
- ⚡ **Nhanh, và nhanh ở mọi khung hình.** Kiểu dáng, dàn trang và vẽ chỉ làm lại ở nơi thay đổi chạm tới. Chuyển tiếp, keyframe và lật 3D chạy theo đồng hồ của GPU, hoàn toàn không phải dàn trang lại. Khung hình không có gì thay đổi tốn chưa đến một micro giây.
- 🎮 **Làm ra cho game.** Cửa sổ của chính Ruin [đọc được tay cầm](../../docs/guide.md#gamepads-in-the-window), và trang hiển thị đúng [các nút](../../docs/input.md#pictures-of-the-buttons) của tay cầm mà người chơi đang giữ. Khi chia màn hình, mỗi người chơi có con trỏ văn bản và bàn phím ảo riêng, còn `ruin check --deck` tìm ra chữ quá nhỏ trên Steam Deck. Trong engine của bạn, nó có thể dùng hệ thống job và trình kết xuất của bạn.
- 🛰️ **UI đứng ngay trong thế giới game.** Trong [mọi engine ở trên trừ macroquad](../../docs/world.md), một trang có thể treo trong cảnh 3D của bạn: được vẽ thẳng vào khung hình của cảnh mà không qua texture trung gian, nên sắc nét từ mọi khoảng cách, uốn cong quanh người đọc, với các lớp lơ lửng và đồ vật của game che phía trước. Trong Unreal, cần gạt hay đồng hồ đo có thể là [vật thể thật của thế giới đó](../../examples/unreal/README.md#controls-the-game-draws). [Cold Berth](../../examples/unreal/README.md#cold-berth) là một game không có HUD nào khác.
- 🏠 **Hệ điều hành nào cũng như ở nhà.** Một kiểu duy nhất, `ruin:native`, trông như Windows 11, macOS, GNOME, KDE, iOS hoặc Android tùy nơi nó chạy, và theo chế độ tối của người dùng. Trình đọc màn hình đọc được trang trong cửa sổ Ruin trên máy tính, và cả trên web. Hoặc cứ mặc kệ hệ điều hành và làm cho nó không giống bất cứ thứ gì.
- 🔌 **Không cần GPU.** Trình kết xuất CPU của Ruin vẽ cùng những trang đó và, giống như bản GPU, chỉ vẽ lại những gì thay đổi. Khi dựng mà bỏ mã GPU, nó hợp với các thiết bị Linux nhúng: ki-ốt, bảng điều khiển, bo mạch nhỏ.
- 🌍 **Chữ đúng nghĩa là chữ.** Chữ được tạo hình đúng, trang từ phải sang trái với cùng một stylesheet, emoji màu, công thức toán, chữ MSDF sắc nét ở mọi mức phóng, và chữ tự co lại hoặc lớn lên cho vừa khung trong mọi ngôn ngữ.
- ✨ **Toàn đồ ngon.** Làm mờ nền, bộ lọc, biến đổi 3D và khung nhìn 3D, viền bằng hình ảnh, SVG, Lottie, gradient, hiệu ứng GPU của riêng bạn viết bằng Rust và đặt từ CSS, ghép bảng (docking), bảng ảo 100.000 dòng, kéo và thả.
- 🔍 **Có sẵn trình kiểm tra và trình gỡ lỗi khung hình.** Nhấn Ctrl+Shift+W trong cửa sổ Ruin, hoặc ngay trong game ở bất kỳ engine nào ở trên, rồi chọn một phần tử để xem kiểu dáng, hoạt ảnh và dòng mã đánh dấu hay mã nguồn đã tạo ra nó. Ghi lại các khung hình quanh một lần giật và lùi từng khung để xem mỗi khung tốn bao nhiêu, hoặc chụp một khung và phát lại từng lệnh vẽ. Một bảng hiệu năng nhỏ hiển thị 120 khung hình gần nhất và phần tử đã gây ra lần dựng lại cuối cùng, còn `ruin capture` đọc lại khung hình hay bản ghi đã lưu ([cách làm](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Cách hoạt động, do một cái nút kể lại

<a href="https://azazel-labs.github.io/Ruin/film/#lang=vi"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Phát phim**](https://azazel-labs.github.io/Ruin/film/#lang=vi): 29 phút về việc một cái nút đi từ mã đánh dấu đến điểm ảnh ra sao, và một cú nhấp quay về trang thế nào. Đây không phải video: Ruin vẽ từng khung hình trong lúc bạn xem. Phim, người dẫn chuyện, âm thanh và trình phát là [một tệp HTML duy nhất](../../examples/film/player), không cần thêm thứ gì khác.

<a id="see-it-in-action"></a>

## Xem chạy thật

Mọi đoạn phim dưới đây đều do chính Ruin vẽ: một trang hoặc ứng dụng Rust được điều khiển như người dùng thật, bằng con trỏ, phím và gõ chữ, rồi được ghi lại từng khung hình.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>Dàn trang theo quy tắc của CSS</b>: ngắt dòng flex, grid và chữ, dàn lại ở mọi chiều rộng (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Lưới thích ứng</b>: media query, span và <code>order</code> đưa một bảng điều khiển sống từ bốn cột về một, trong khi các thanh vẫn chuyển động trên GPU (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100.000 dòng</b> theo kiểu tức thời, dựng từng màn hình một: sắp xếp, đổi chiều rộng, lọc, chọn (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>HUD game không bao giờ đứng yên</b>: thanh máu, thời gian hồi, radar với 2.400 chấm, kẻ địch và số sát thương. Ứng dụng ghi hàng nghìn phần tử mỗi khung hình qua đường nhanh của Ruin, menu tạm dừng điều khiển được bằng phím mũi tên hoặc D-pad, và thế giới bên dưới do chính game vẽ trên một canvas bằng một lượt shader (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14.400 hoạt ảnh cùng lúc</b>: 4.800 ô xoay, đổi màu và mờ dần theo đồng hồ của GPU, không có gì phải dàn lại trong lúc chạy (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ chạy thử</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Ô nhập và tiêu điểm</b>: rê chuột, nhấn, gõ chữ, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ chạy thử</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>Menu game</b>, bằng chuột và bằng phím như D-pad của tay cầm (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ chạy thử</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Kéo và thả</b> không cần mã: <code>draggable</code>, <code>dropzone</code>, <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ chạy thử</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Mọi điều khiển</b>, từ một stylesheet duy nhất dùng token (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>Từ phải sang trái</b> với cùng một stylesheet: các thuộc tính logic (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) đi theo <code>direction</code>, và chữ Ả Rập được tạo hình và sắp lại thứ tự (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>CSS hiện đại, không cần mã</b>: <code>:has(input:checked)</code> tạo kiểu cho thẻ, số đếm và nút theo những gì được chọn. Mọi màu đều là <code>oklch()</code> hoặc được tạo từ đó bằng <code>color-mix()</code> và màu tương đối, và các quy tắc lồng nhau (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container query</b>: một loại thẻ đơn vị, ba cách dàn, do <code>@container</code> chọn theo chiều rộng của bảng chứa nó chứ không phải của cửa sổ. <code>:has()</code> trên một ô đánh dấu gập danh sách lại bằng một chuyển tiếp <code>width</code>, và các thẻ đổi cách dàn ngay giữa đường (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Chuyển tiếp flex</b>: màn hình chọn anh hùng với các bóng hình SVG trong dòng phát sáng nhờ <code>drop-shadow</code>. Rê chuột làm <code>flex-grow</code> chuyển tiếp, và trong lúc bảng rộng ra, nó phóng to tên theo đơn vị <code>cqi</code> và hiện chỉ số nhờ <code>@container</code>, tất cả ngay giữa hoạt ảnh. Việc chọn anh hùng dùng nút radio và <code>:has()</code>, không cần mã (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Chuyển tiếp bố cục</b>: mỗi dòng giữ thứ hạng của mình trong từng kiểu sắp xếp dưới dạng thuộc tính tùy chỉnh, và <code>top</code> đi theo kiểu đang chọn. <code>top</code> có chuyển tiếp, nên trang được dàn lại ở mỗi khung hình và các dòng trượt tới chỗ mới. Chỉ nút radio và <code>:has()</code>, không cần mã (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Di chuyển bằng tay cầm</b>: <code>navkeys="dpad"</code> đi lên xuống danh sách cài đặt, qua các thanh trượt, nút radio và danh sách thả xuống vốn dùng trái phải, còn Enter đổi một công tắc. Phần xem trước và trợ giúp phản hồi nhờ <code>:has()</code>, không cần mã (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Bàn phím chia màn hình</b>: bốn người chơi tìm đồ trong kho của mình bằng tay cầm và bàn phím ảo riêng: QWERTY, AZERTY, lưới A đến Z, và một lưới xếp cho D-pad, tất cả cùng lúc, không cần bàn phím hệ thống. Bàn phím nào cũng ở yên trong màn hình của người chơi đó (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Định vị theo mỏ neo</b>: mọi chú giải và menu được <code>position-area</code> đặt cạnh ô của nó và lật sang bên kia ở mép nhờ <code>position-try-fallbacks</code>. Cuộn nhật ký, và một nhãn đi theo nhiệm vụ mà nó đánh dấu, rồi ẩn đi bằng <code>position-visibility</code> khi nhiệm vụ khuất tầm nhìn. Không cần mã (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Chữ vừa khít</b> trong mọi ngôn ngữ: <code>text-fit: shrink</code> thu nhỏ một nhãn vừa đủ để lọt vào nút, <code>text-fit: grow</code> phóng to tiêu đề cho đầy chiều rộng, và <code>text-fit: shrink box</code> của riêng Ruin ngắt dòng lại một gợi ý ở cỡ vừa với khung của nó (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ chạy thử</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Kiểu tức thời</b>, viết như trong ImGui (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ chạy thử</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Widget được giữ lại</b> với macro <code>ui!</code> và ràng buộc dữ liệu (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ chạy thử</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>Trình biên tập game</b> theo kiểu tức thời: cây, danh sách thả xuống, menu và một trình kiểm tra dựng <a href="../../docs/properties.md">từ struct của bạn</a> (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ chạy thử</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Keyframe và chuyển tiếp</b> theo đồng hồ của GPU, không có gì phải dàn lại (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Thuộc tính tùy chỉnh có đăng ký</b> (<code>@property</code>) có thể chuyển tiếp và làm hoạt ảnh, nên góc của gradient hay tiến độ của một vòng tròn chuyển động mượt mà (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>Biến đổi 3D</b> có phối cảnh, và các mặt quay đi khỏi bạn được ẩn (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Phối cảnh</b>: mỗi bìa được xoay trong 3D đều vẽ thẳng qua phép chiếu của nó, nên tiêu đề và hình vẽ sắc nét ở mọi độ sâu. <code>:has()</code> và các bộ kết hợp anh em quyết định mỗi bìa quay hướng nào theo vị trí của nó so với bìa đang chọn, và một chuyển tiếp <code>transform</code> trượt nó tới đó (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>Khung nhìn 3D</b>: khung của một phần tử với camera riêng, nơi vài dòng Rust vẽ vòng tròn, cung, đĩa và mũi tên ở mỗi khung hình, được chiếu chính xác từ mọi góc. Nhấp chuột chọn hình bên dưới, và các mật danh là mã đánh dấu bình thường được ghim vào một điểm trong cảnh (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Quả cầu và viên nang được chiếu sáng</b>: trong khung nhìn 3D, quả cầu là một đường viền chính xác được tô bằng gradient có bóng và điểm sáng từ một nguồn sáng, còn viên nang được tô bóng theo chiều ngang như một thanh. Một ứng dụng Rust nhỏ sắp các nguyên tử và liên kết của caffeine từ sau ra trước và vẽ chúng ở mỗi khung hình, và nhãn phía trên nguyên tử đang chọn là mã đánh dấu được ghim ở đó (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>Cả một hòn đảo trong một bản đồ</b>: một khung nhìn 3D duy nhất từ bờ biển xuống tận đường phố, không có màn hình tải. Ứng dụng Rust tạo ra hòn đảo và giao nó dưới dạng các mô hình mà GPU giữ, thô khi ở xa và chi tiết hơn khi lại gần. Tên và biểu tượng là mã đánh dấu được ghim xuống mặt đất, tự nhường chỗ cho nhau, và phần chỉ đường tìm lối khác khi bạn rẽ nhầm. Điều khiển bằng chuột, ngón tay hoặc tay cầm (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Mặt đất đào được</b>: địa hình voxel trong khung nhìn 3D, bề mặt được tìm bằng marching cubes, nên nó có hang động và vách nhô ra mà vẫn mượt. Đào, đắp và san phẳng chỉ dựng lại phần bị chạm tới (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Nhãn đồ rơi biết đứng yên</b>: mỗi cái tên là một nút mà ứng dụng tạo ra khi món đồ rơi xuống, đặt phía trên nó trong khung nhìn 3D. Nó chiếm chỗ trống gần nhất và giữ chỗ đó trong lúc camera theo anh hùng, và nhặt một món không làm xê dịch tên nào khác. Phần sắp chỗ nằm trong một tệp nhỏ riêng mà bạn có thể lấy dùng (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>Tiểu thuyết hình ảnh biết gõ chữ</b>: mỗi chữ cái hiện ra theo độ trễ hoạt ảnh của riêng nó, nên một dòng đang được gõ chỉ tốn đúng cái đồng hồ, và nhân vật phản ứng khi các chữ cái chạm tới từ khiến họ động lòng. Câu chuyện cũng là mã đánh dấu, bằng tiếng Anh, tiếng Đức và tiếng Ả Rập, với các câu trả lời để chọn và hai kết thúc. Một ứng dụng Rust nhỏ đọc nó (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Đường khuất, vẽ mờ</b>: trong khung nhìn 3D, quả cầu và viên nang đặc che các đường phía sau chúng. Ruin cắt các đường, vòng và quỹ đạo tại nơi chúng khuất khỏi tầm nhìn và vẽ phần đó mờ hơn, nên mặt sau của hành tinh và quỹ đạo đi phía sau nó vẫn đọc được. Tên các mặt trăng là chữ đặt trong 3D (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Hình clip-path</b>: <code>polygon()</code>, <code>circle()</code> và <code>inset()</code>, được shader tính chính xác ở từng điểm ảnh, nên sắc nét ở mọi kích thước và không cần mặt nạ. Mười hai đỉnh của huy hiệu nằm trong các thuộc tính tùy chỉnh có đăng ký, và một chuyển tiếp làm nó biến hình (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Ghép bảng</b>: kéo một thẻ tới mép bảng để chia đôi, vào giữa các thẻ để xếp chồng ở đó, hoặc vào trong chính bảng của nó để cho nổi thành một cửa sổ mà bạn di chuyển và đổi kích thước được. Bố cục là một giá trị do ứng dụng của bạn giữ, lưu thành một dòng chữ (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>Trình kiểm tra widget</b>: Ctrl+Shift+W trong bất kỳ cửa sổ Ruin nào, và qua API C thì cả trong cửa sổ game của bạn. Chọn một phần tử để xem khung, nơi nó được viết, kiểu dáng, cascade và hoạt ảnh của nó. Gắn nó vào một bên, hoặc để nó nổi như một cửa sổ mà bạn di chuyển và đổi kích thước được (<a href="../../docs/inspector.md">kiểm tra</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Nó biết mã của bạn.</b> Với UI dựng bằng Rust hoặc C, trình kiểm tra cho thấy dòng mã nào đã tạo ra từng widget. Chỉ vào ứng dụng và nó đi theo; nhấp vào một dòng để mở trong trình soạn thảo của bạn; lọc theo dòng để tìm mọi thứ mà dòng đó đã tạo (<a href="../../docs/inspector.md#where-code-built-a-widget">vị trí trong mã</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: một lệnh gọi đổi kiểu mọi điều khiển, từ một trình biên tập dày đặc đến HUD game phủ lên cảnh (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ chạy thử</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
Hoạt ảnh <b>Lottie</b> dưới dạng phần tử (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ chạy thử</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Bộ lọc nền</b>: làm mờ và độ bão hòa có hoạt ảnh (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Hiệu ứng viết bằng Rust</b>, đăng ký theo tên và đặt trong CSS: <code>effect: lightning</code>, với các thuộc tính tùy chỉnh cho màu, số lượng và tầm với của nó, được chuyển tiếp làm cho mượt (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ chạy thử</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Chế độ hòa trộn</b>: đủ mười sáu <code>mix-blend-mode</code> của CSS, từ multiply đến luminosity, trên GPU và CPU (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ chạy thử</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Viết theo cách của bạn

Bạn mới đến? [Bắt đầu](../../docs/start.md) có sẵn một chương trình hoàn chỉnh để sao chép cho mỗi cách này.

**HTML và CSS**, tự tải lại khi bạn sửa, với CSS theo tiêu chuẩn web trong phạm vi Ruin hỗ trợ:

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

Để xem nó, hãy lưu thành `menu.html` và mở bằng lệnh `ruin`. Cài lệnh này bằng [Rust](https://rustup.rs) 1.93 trở lên:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Trên Linux, trước tiên hãy cài các tệp header của libudev (`apt install libudev-dev` hoặc `dnf install systemd-devel`): cửa sổ dùng chúng để đọc tay cầm.

Hoặc sửa các trang [ngay trên trình duyệt](https://azazel-labs.github.io/Ruin/playground/), không phải cài gì cả. Trong ứng dụng Rust, chỉ cần một dòng:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Kiểu tức thời**, viết như trong Dear ImGui. Khung hình dựng ra cùng một UI thì không thay đổi gì cả:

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

**Widget được giữ lại**, đi theo dữ liệu của bạn, với lỗi được phát hiện khi biên dịch:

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

## Đưa vào engine của bạn

Với Unreal, Unity, Godot, Bevy, macroquad và Lumina, [mỗi bản phát hành](https://github.com/Azazel-Labs/Ruin/releases/latest) có một plugin để tải về: giải nén rồi chạy `setup.bat` hoặc `setup.sh` trong đó với thư mục game của bạn. Nó cài Rust nếu bạn cần, dựng từ mã nguồn, và đặt plugin vào nơi engine sẽ tìm.

- **Rust:** một crate duy nhất, `ruin`, với các feature cho cửa sổ, trình kết xuất GPU và từng cách viết. Không bật chúng thì hoàn toàn không có mã GPU hay cửa sổ nào được biên dịch.
- **Trình kết xuất của riêng bạn:** đọc display list của Ruin, hoặc các thay đổi của nó ở mỗi khung hình, rồi vẽ theo cách bạn muốn.
- **C và C++:** liên kết một thư viện, gọi nó một lần mỗi khung hình, và vẽ những gì nó trả về bằng một shader, như với Dear ImGui. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) được sinh tự động và kiểm tra trong CI.
- **C# và Unity:** liên kết P/Invoke cho toàn bộ API C, được sinh cùng với header và kiểm thử trong CI ([tài liệu](../../docs/csharp.md)), và một component Unity hiển thị một trang ([ví dụ](../../examples/unity/README.md)).
- **Lua:** các trang hiển thị bảng Lua bình thường, cho LuaJIT và LÖVE, với toàn bộ API C ([tài liệu](../../docs/lua.md)).
- **Swift:** một phần tử của trang là một giá trị mang theo mọi thứ của nó, dựa trên toàn bộ API C ([tài liệu](../../docs/swift.md)), và một [ứng dụng Apple Watch](../../examples/apple-watch/README.md).
- **Python:** cửa sổ và hình ảnh, với giá trị là list, dict và dataclass bình thường, và decorator trên những gì trang gọi tới ([tài liệu](../../docs/python.md)).
- **Các ngôn ngữ khác:** API C được mô tả trong một tệp JSON, từ đó có thể sinh ra lớp bọc ([hướng dẫn](../../docs/other-languages.md)).
- **Một cách viết của riêng bạn:** việc đối chiếu mỗi bản dựng với bản trước được mở công khai trong Rust và C, nên một trò chơi có thể có ngôn ngữ riêng. Ví dụ mẫu là HTML và CSS trộn với Lua ([hướng dẫn](../../docs/front-ends.md)).
- **Godot 4:** một node `RuinView`, do `RenderingDevice` của chính Godot vẽ lên trên cảnh 3D của bạn, và `RuinPage` làm điều tương tự từ C# ([ví dụ](../../examples/godot/README.md)).
- **Bevy 0.20:** một component `RuinPage`, vẽ trên thiết bị GPU của chính Bevy, với cú nhấp là event của Bevy ([ví dụ](../../examples/bevy/README.md)).
- **Unreal Engine 5:** một `URuinView`, viết bằng Rust với [Ferreal](https://github.com/Azazel-Labs/Ferreal), do shader của chính Ruin vẽ trên GPU của Unreal ([ví dụ](../../examples/unreal/README.md)). Plugin chỉ dùng C++ thì lấy một thư viện dựng sẵn thay vào đó, và không cần Rust ([cách làm](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** các trang phủ lên cửa sổ hoặc đứng trong thế giới game, do trình kết xuất Vulkan của chính engine C++ này vẽ qua API C, với shader viết bằng Slang ([ví dụ](../../examples/lumina/README.md)).
- **macroquad 0.4:** một `RuinPage` mà bạn cập nhật và vẽ trong vòng lặp game, trên máy tính, trình duyệt và điện thoại ([ví dụ](../../examples/macroquad/README.md)).
- **Plugin âm thanh:** một trang làm trình chỉnh của plugin VST3 hoặc CLAP, ngay trong cửa sổ của chính chương trình làm nhạc, với các núm gắn vào tham số của plugin ([ví dụ](../../examples/audio-plugin/README.md)).
- **Thiết bị nhúng:** trên Linux có X11 hoặc Wayland, feature `window-software` mở một cửa sổ chỉ vẽ bằng CPU, không có wgpu trong bản dựng. Nó cần thư viện chuẩn của Rust, nên hợp với các bo mạch chạy hệ điều hành, không phải vi điều khiển chạy trần. Canvas vẽ bằng shader GPU của riêng bạn thì vẫn cần GPU.
- **Linux không có màn hình nền:** trình cài đặt, ki-ốt và bảng điều khiển, không cần X11 hay Wayland. Với feature `linux-console-kms`, trang đi thẳng ra màn hình (KMS), còn bàn phím, chuột và màn hình cảm ứng do chính Ruin đọc ([ví dụ](../../examples/installer/README.md), [cách làm](../../docs/guide.md#on-linux-without-a-desktop)). Ở nơi khác, hãy vẽ vào bộ nhớ bằng `ruin::paint::cpu::Renderer` và chép các điểm ảnh RGBA8 ra màn hình của bạn.
- **Máy chơi game cầm tay retro chạy Linux:** một trình khởi chạy game cho các máy như của Anbernic, được CPU vẽ thẳng vào framebuffer của kernel và điều khiển bằng chính các nút của máy. Một máy ảo có cùng loại bộ xử lý chơi nó mỗi đêm, và nó chưa chạy trên máy thật nào ([ví dụ](../../examples/handheld/README.md)).
- **Điện thoại Linux:** vẫn cửa sổ ấy trên điện thoại dùng Phosh hoặc Plasma Mobile, mang giao diện của điện thoại đó và dùng bàn phím của nó. Nó chạy trên điện thoại ảo mỗi đêm, và chưa chạy trên máy thật nào ([ví dụ](../../examples/linux-phone/README.md), [cách làm](../../docs/guide.md#a-linux-phone-app)).
- **Terminal:** cùng những trang đó dưới dạng chữ, khung và ký tự khối, có chuột, qua SSH cũng được, hoặc điểm ảnh thật trong một terminal hiển thị được hình ([ví dụ](../../examples/terminal/README.md), [cách làm](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** một trang duy nhất phía sau cả mười lăm phím, phần nằm giữa các phím được ẩn đi, và chỉ chỗ thay đổi mới được gửi qua USB. Nó chạy với một thiết bị ảo mà Linux tưởng là đang cắm, chưa chạy trên máy thật ([ví dụ](../../examples/streamdeck/README.md)).
- **Nintendo DS:** một cây đàn xylophone, mỗi màn hình một trang, gõ bằng bút, các trang được [biên dịch từ trước](../../examples/small/README.md) còn 239 KB. Một trình giả lập chơi nó mỗi đêm, cả hình lẫn tiếng, máy thật thì chưa ([ví dụ](../../examples/nds/README.md)).
- **Nintendo 3DS:** toàn bộ Ruin, vẽ bằng CPU rồi được chip đồ họa của máy đưa lên cả hai màn hình, màn hình trên có chiều sâu. Một trình giả lập chơi nó mỗi đêm, máy thật thì chưa ([ví dụ](../../examples/3ds/README.md)).
- **PS Vita:** toàn bộ Ruin, vẽ bằng CPU, còn những hình trượt và lớn dần thì giao cho chip đồ họa của máy. Một trình giả lập chơi nó mỗi đêm, máy thật thì chưa ([ví dụ](../../examples/vita/README.md)).
- **Sony PSP:** toàn bộ Ruin trên một máy chơi game từ năm 2004. Một trình giả lập chơi nó mỗi đêm, máy thật thì chưa ([ví dụ](../../examples/psp/README.md)).
- **Kính thông minh:** trang hiện thành ánh sáng trên những gì bạn nhìn thấy, trên Meta Ray-Ban Display (tải về 70 KB) và Even Realities G2, loại kính hiển thị hình ảnh do Ruin vẽ trên điện thoại. Nó chạy trong Chrome ở kích thước của kính và trong trình mô phỏng của Even, chưa chạy trên kính thật ([ví dụ](../../examples/glasses/README.md)).
- **Playdate:** một máy chơi game quá nhỏ cho toàn bộ Ruin, nên [các trang được biên dịch từ trước](../../examples/small/README.md), rồi bộ dàn flexbox của Ruin và một trình vẽ nhỏ hiển thị chúng trong 66 KB. Nó chạy trong trình mô phỏng của Panic, chưa chạy trên Playdate thật ([ví dụ](../../examples/playdate/README.md)).
- **Game Boy Advance:** cũng theo cách đó, trong 91 KB ở 60 khung hình mỗi giây. Một trình giả lập chơi nó mỗi đêm, máy thật thì chưa ([ví dụ](../../examples/gba/README.md)).
- **Analogue Pocket:** cũng theo cách đó, 320 x 240 với màu 16 bit, trên openfpgaOS. Một trình giả lập chơi nó mỗi đêm, máy Pocket thật thì chưa ([ví dụ](../../examples/pocket/README.md)).
- **ESP32-C3:** một màn hình cảm ứng trên con chip có 400 KB bộ nhớ và không có hệ điều hành, cũng theo cách đó, khoảng 125 KB. Nó chạy mỗi đêm trong trình giả lập của Espressif, chưa chạy trên ESP32-C3 thật ([ví dụ](../../examples/esp32/README.md)).
- **ESP32:** vẫn bộ điều nhiệt đó trên một bo mạch thật, ESP32-2432S028R hay "màn hình vàng giá rẻ", từ ngày 29 tháng 12 năm 2026. Toàn bộ màn hình cảm ứng 320 x 240 của nó có thể được vẽ lại 61 lần mỗi giây, với màu 16 bit ([nó chạy trên gì, và đã đo những gì](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** cũng theo cách đó, trong chưa đến 64 KB, trong đó Ruin chiếm 29, trên một màn hình cắm thêm có bốn nút. Trình giả lập chip của nó chạy chương trình ở mỗi lần thay đổi, và nó chưa chạy trên một chiếc Pico thật ([ví dụ](../../examples/pico/README.md)).
- **Flipper Zero:** một trò xúc xắc trên 128 x 64 điểm ảnh chỉ có bật hoặc tắt, làm theo cùng cách đó trong 72 KB. Một trình giả lập chơi nó mỗi đêm, máy thật thì chưa ([ví dụ](../../examples/flipper/README.md)).
- **TI-89:** bảng tuần hoàn trên một máy tính đồ thị từ năm 1998, làm theo cùng cách đó cho bộ xử lý 68000 và 256 KB bộ nhớ của nó. Một trình giả lập chạy nó mỗi đêm, máy thật thì chưa ([ví dụ](../../examples/calculator/README.md)).
- **NumWorks:** bạn cần bao nhiêu điểm trong bài thi cuối kỳ, trên một máy tính đồ thị có màn hình màu, làm theo cùng cách đó trong 66 KB. Trình mô phỏng của chính NumWorks chạy nó mỗi đêm, máy thật thì chưa ([ví dụ](../../examples/numworks/README.md)).
- **Giấy điện tử:** một bảng thông tin gia đình trên tấm nền 7,5 inch, cũng theo cách đó, cho một ESP32-C3 chạy pin và ngủ giữa các lần làm mới. Ruin vẽ bằng vài màu mực ít ỏi của tấm nền và chỉ làm mới những gì thay đổi. Nó chạy trong trình mô phỏng, chưa chạy trên tấm nền thật ([ví dụ](../../examples/epaper/README.md), [cách làm](../../docs/guide.md#electronic-paper)).
- **Máy đọc sách:** một ứng dụng đọc sách cho reMarkable và các máy Kobo đời mới, lật trang chỉ trong một lần làm mới mà không nháy, và các nút phản hồi bằng đen trắng trước. Nó chạy trên một chiếc reMarkable 2 giả lập với hệ điều hành của chính hãng, chưa chạy trên máy thật. Với Kobo thì mới chỉ biên dịch được, vì máy này không có trình giả lập ([ví dụ](../../examples/ereader/README.md)).
- **Giấy điện tử biết chuyển động:** một danh sách mua sắm cho M5Stack PaperS3, cuộn dưới ngón tay bạn rồi tiếp tục trượt. Chương trình tự điều khiển tấm nền, nên mỗi chấm mực có thể quay đầu ngay tại chỗ, không phải chờ một lần làm mới. Nó chạy trên tấm nền mô phỏng, chưa chạy trên máy thật ([ví dụ](../../examples/papers3/README.md)).
- **Pebble Time 2:** một ứng dụng đồng hồ cũng theo cách đó, có cảm ứng, trong 57 KB. Nó chạy trong trình giả lập của Pebble, chưa chạy trên đồng hồ ([ví dụ](../../examples/pebble/README.md)).
- **Apple Watch:** một trang trong ứng dụng SwiftUI, vẽ bằng CPU vì Apple Watch không cho ứng dụng dùng Metal, và cuộn bằng núm xoay. Nó đã chạy trong trình mô phỏng của Apple, chưa chạy trên đồng hồ ([ví dụ](../../examples/apple-watch/README.md)).
- **Android TV và Google TV:** một ứng dụng cho biết đang có gì để xem rồi phát nó, bằng điều khiển từ xa. Nó chạy mỗi đêm trong trình giả lập TV của Google, chưa chạy trên TV thật ([ví dụ](../../examples/tv/README.md), [cách làm](../../docs/guide.md#a-tv)).
- **Apple TV:** vẫn ứng dụng đó, với các nút của điều khiển từ xa, và với thao tác vuốt, hất và xoay vòng trên mặt cảm ứng của nó. Mỗi đêm, các nút được bấm trong trình mô phỏng của Apple, nơi CPU vẽ ứng dụng. Việc vẽ bằng GPU của Apple TV và vuốt trên điều khiển thật thì vẫn chưa được thử ([ví dụ](../../examples/tv/README.md#on-an-apple-tv)).
- **Nền tảng:** CI kiểm thử Ruin trên Windows (x86-64 và ARM), macOS (Apple silicon và Intel), Linux (x86-64, ARM 64 bit và 32 bit, glibc và musl) và web. Mỗi đêm, nó còn chạy ứng dụng trong trình mô phỏng iPhone và Apple TV và trong trình giả lập đồng hồ, ô tô và TV của Android. Trên Linux RISC-V và FreeBSD, nó chỉ kiểm tra rằng Ruin biên dịch được. Ruin có thể vẽ cả một ứng dụng trên [Android](../../examples/android/README.md) và [iPhone](../../examples/ios/README.md) với dáng vẻ của chính điện thoại đó, cũng như trên [đồng hồ Wear OS](../../examples/wear/README.md) và [màn hình ô tô](../../examples/car/README.md). Ứng dụng iPhone cũng mở được trên iPad, và trong một cửa sổ trên [Apple Vision Pro](../../docs/guide.md#an-ios-app): ở đó nó đã chạy trong trình mô phỏng của Apple, chưa chạy trên máy thật.
- **HarmonyOS:** một ứng dụng đúng kiểu riêng của hệ thống, không có chút Android nào bên trong: trang nhận cảm ứng, dùng bàn phím của điện thoại, phông chữ, emoji và chế độ tối của nó. Nó chạy trong trình giả lập của OpenHarmony, hệ thống mã nguồn mở nằm dưới HarmonyOS, và chưa chạy trên điện thoại Huawei nào ([ví dụ](../../examples/harmony/README.md)).
- **Web:** cùng một trình kết xuất dưới dạng WebAssembly, trên WebGPU hoặc WebGL 2, hoặc trên CPU nếu không có cả hai ([sân chơi](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** máy tính tiền cho một quầy hàng ngoài chợ trên những chiếc điện thoại phím bấm giá rẻ, loại có ứng dụng chạy trong trình duyệt trên máy chủ và máy chủ gửi cho điện thoại những gì cần vẽ. Ruin giữ trang và các phím dưới dạng WebAssembly, còn chữ và khung của chính trình duyệt hiển thị chúng, ở 240 x 320 và 128 x 160. Nó chạy trong Chrome được đặt giống chiếc điện thoại, chưa chạy trên Cloud Phone ([ví dụ](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md) hướng dẫn từng bước đưa Ruin vào engine của riêng bạn, và [`docs/input.md`](../../docs/input.md) hướng dẫn nối phần nhập liệu.

Trong năm engine, Ruin vẽ trang và game lo phần còn lại:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, trên mẫu Third Person</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, trên Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, trên bản demo Third Person Shooter</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, trên Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, trang đứng trong thế giới game, phía sau mô hình hệ mặt trời mà nó theo dõi</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
Lại là <b>Lumina</b>, với HUD và menu tạm dừng của một trò chơi nhỏ</td></tr>
</table>

Bốn bản demo đầu tiên thuộc về tác giả của chúng. README của mỗi ví dụ ghi rõ nó là của ai, theo giấy phép nào, và trang được đặt lên trên ra sao.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Điều khiển giả vật thật làm từ mesh trong game của bạn

Điều khiển của một trang không nhất thiết phải nằm trên trang. Trong [Cold Berth](../../examples/unreal/README.md#cold-berth), ví dụ Unreal của chúng tôi, cửa hàng là một ảnh ba chiều, và hai điều khiển của nó là đồ vật trên quầy: một cần gạt làm nó tối đi, và một nút lớn để mua.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

Cần gạt và nút là mesh của chính Unreal, với ánh sáng và bóng đổ của Unreal. Đồng thời, trong HTML của cửa hàng, chúng chỉ là một thanh trượt bình thường và một nút bình thường:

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

- **Ruin giữ phần điều khiển.** `appearance: host(...)` bảo nó đừng vẽ gì ở đó. Nó vẫn giữ giá trị của thanh trượt, xử lý rê chuột, nhấn, tiêu điểm, chuột và tay cầm, và gọi game khi nút được nhấn.
- **Unreal giữ phần vật thể.** Cần gạt lắc theo khi giá trị thanh trượt thay đổi, và chuột có thể nắm thẳng vào mesh.
- **CSS giữ phần cảm giác.** Nút lún xuống nhanh thế nào, phát sáng ra sao khi được chọn, được nhấn hay quá đắt, đều là thuộc tính tùy chỉnh có chuyển tiếp, và Unreal đọc chúng trong lúc chúng thay đổi.

Dãy đèn dọc sống lưng của phi công cũng hoạt động y như vậy: các mesh trên bộ đồ, được thắp sáng bởi trang hiển thị máu của người đó. [Tự làm một cái](../../examples/unreal/README.md#controls-the-game-draws) chỉ cần một component và vài dòng C++, và [engine nào](../../docs/engines.md#controls-the-engine-draws) cũng làm được điều tương tự với API của Ruin.

<a id="on-devices-large-and-small"></a>

## Trên thiết bị lớn và nhỏ

Mấy thứ tí hon, điện thoại, đồng hồ, ô tô, TV, máy đọc sách, kính thực tế ảo và kính thông minh, mỗi thứ được ghi lại trong trình giả lập hoặc mô phỏng của nó, riêng kính của Meta và Cloud Phone thì trong Chrome ở đúng kích thước của chúng:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Máy cầm tay retro chạy Linux</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Giấy điện tử</b></td>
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
<b>Điện thoại Linux</b></td>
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
<b>Android TV và Google TV</b>, và vẫn ứng dụng đó chạy trên Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, mở nguyên xi ví dụ iPhone</td>
</tr>
</table>

Và trong terminal, đầu tiên dưới dạng chữ, rồi dưới dạng điểm ảnh, thứ mà một số terminal hiển thị được. Chương trình có thể nằm trên máy khác, qua SSH:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

Và trên Linux hoàn toàn không có màn hình nền, với cả màn hình, bàn phím và chuột thuộc về trang:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Để bắt đầu ứng dụng của riêng bạn:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitpost

Chẳng ai cần thứ nào trong số này. Vậy mà mỗi thứ vẫn bắt đầu từ một trang HTML và CSS, và ở đây không có gì là hình dựng giả.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>Con trùm bị bạn hạ ngay trong phần cài đặt của chính nó</b>: bạn là con trỏ chuột, còn gã khổng lồ là một cửa sổ tùy chọn có tay. Leo lên người nó, bỏ chọn <code>Armor</code> rồi đặt <code>Target</code> thành <code>Itself</code>. Nó chống trả bằng cách lắc mình để hoàn tác, nhưng sau ba cú đấm của chính nó, bạn được kéo <code>Size</code> của nó xuống cho đến khi nó chỉ to cỡ bạn. Mọi nút điều khiển trên người nó đều hoạt động, trong Unreal Engine 5, và người chơi là một con bot. Đây là một dự án làm cho vui, và không có bản tải về.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>Một menu lưu game mà bạn có thể vấp ngón chân vào</b>: đầu cassette, các cuộn băng và máy in nhãn đều là trang web, và Unreal biến từng phím, từng chữ và từng trục băng trên đó thành một vật đặc, có ánh sáng chiếu vào. Phím dày bao nhiêu và lún sâu đến đâu là các thuộc tính tùy chỉnh, <code>--depth</code> và <code>--lift</code>, còn nhấn phím chỉ đơn giản là <code>:active</code>. Gõ CSS khác vào tấm thẻ của nó, và các phím thay đổi ngay khi bạn gõ. Vâng, bạn phải tua lại băng (<a href="../../examples/unreal/README.md#magpie">ví dụ</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40.000 con đom đóm, một menu</b>: trang có nút, thanh trượt và kiểu hover như mọi trang khác, và nó không bao giờ được vẽ ra, kể cả dưới dạng ảnh. Unreal hỏi Ruin các chữ và đường nét của trang nằm ở đâu, rồi mỗi con đom đóm bay đến chỗ của mình trên đó (<a href="../../examples/unreal/README.md#fireflies">ví dụ</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ chạy thử</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox trên TI-89</b>, một máy tính đồ thị từ năm 1998. Mỗi lần bấm phím mất 1,2 giây. Tiết hóa còn lâu hơn.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Một trang sau mười lăm phím</b>: có người nhìn thấy một chiếc Stream Deck. Chúng tôi thấy một màn hình tí xíu sau song sắt.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS 3D không cần kính</b>: khi gạt thanh trượt của Nintendo 3DS lên, thứ bạn chọn đứng ngay trước bến cảng.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Cuộn mượt trên giấy điện tử</b>, thứ vốn chỉ muốn đứng yên. Chương trình tự đẩy từng chấm mực đi.</td></tr>
</table>

Bốn thứ cuối đến nay mới chỉ chạy trong trình giả lập và mô phỏng, và trên một chiếc Stream Deck ảo mà Linux tin là thật. Bạn có thứ nào trong số đó không? [Kể cho chúng tôi nghe nó chạy thế nào](#tried-by-humans). Còn nếu bạn từng phá thứ gì tệ hơn, [khoe với chúng tôi trên Discord](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## Giao diện cho mọi người

Một menu mà ai đó không thể đọc, với tới hay nghe được là một cánh cửa khóa. Đây là những gì mở được nó hôm nay, thứ nào cũng có kiểm thử đứng sau, và những gì thì chưa.

- 🔊 **Trình đọc màn hình.** Trang nào cũng nói ra những gì có trên nó: tên, vai trò, giá trị, bảng, và điều gì vừa thay đổi. Các bài kiểm thử tìm tất cả những thứ đó trong chính cây trợ năng của Chrome, và kiểm tra những gì Unity, Unreal và Bevy được báo cho biết. Orca, một trình đọc màn hình thật, đã đọc to các trang trong cửa sổ của Ruin trên Linux và trong Chrome.
- ⌨️ **Không cần chuột.** Tab, các phím mũi tên hoặc tay cầm đi từ điều khiển này sang điều khiển khác, và những người chơi chung một màn hình đều có tiêu điểm riêng.
- 🌍 **Ngôn ngữ của người chơi.** `{t('menu.start')}` trong một trang hỏi mã của bạn để lấy lời, và trang đổi ngôn ngữ ngay khi đang chạy. Cũng trang đó có thể đi từ phải sang trái, dòng chữ có thể đứng dọc, và chữ có thể co lại cho vừa một bản dịch dài hơn. [Cách làm](../../docs/localization.md)
- 🎚️ **Cài đặt của chính người chơi.** Ai đã yêu cầu hệ điều hành giảm chuyển động hay tăng tương phản đều được lắng nghe, như trong trình duyệt: `@media (prefers-reduced-motion: reduce)` hoạt động trong cửa sổ của Ruin và trên web. Cửa sổ cũng biết họ muốn chữ to cỡ nào.
- 🔎 **Kiểm tra trước khi phát hành.** `ruin check --access` tìm ra những điều khiển không có tên, chữ quá mờ và nút quá nhỏ.

**Chưa có:** trình đọc màn hình trong macroquad, Lumina, plugin âm thanh và trên máy console, số nhiều và ngày tháng trong bản dịch, ngắt dòng giữa các từ tiếng Thái, Lào, Khmer và Miến Điện, cùng các chủ đề tương phản của Windows.

**Chưa thử:** Orca là trình đọc màn hình duy nhất chúng tôi đã nghe. Trình đọc của Godot cũng được báo trên trang có gì, nhưng chưa có bài kiểm thử nào đọc trang ở đó. Nếu bạn dùng NVDA, Narrator, VoiceOver, TalkBack, công tắc hay màn hình chữ nổi, [kể cho chúng tôi nghe nó thế nào](#tried-by-humans). Chúng tôi thà nghe rằng nó dở còn hơn đoán rằng nó tốt.

<a id="tried-by-humans"></a>

## Người thật đã thử

Các bài kiểm tra cho ta biết Ruin chạy được ở đâu đó, nhưng không cho biết nó có thực sự tốt ở đó hay không. Vì thế con người chấm điểm nó. Bạn đã dùng nó ở một trong những nơi này? Nhấp vào dòng chữ xanh bên dưới và kể xem nó chạy thế nào. Bấm vào các ngôi sao của một nơi để mở các đánh giá về nơi đó:

<table>
<tr>
<td rowspan="2"><b>🖥️ Máy tính</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux không có màn hình nền<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Điện thoại và máy tính bảng</b></td>
<td nowrap>Ứng dụng Android<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>Ứng dụng iPhone hoặc iPad<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Điện thoại Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Ứng dụng HarmonyOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 Web</b></td>
<td nowrap>Trình duyệt trên máy tính<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Trình duyệt trên điện thoại hoặc máy tính bảng<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Engine game</b></td>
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
<td nowrap>Engine của riêng bạn<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Ngôn ngữ khác</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua hoặc LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# không cần engine<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 Bên trong chương trình khác</b></td>
<td nowrap>Plugin âm thanh<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Lớp phủ trong OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 TV</b></td>
<td nowrap>Android TV hoặc Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 Máy đọc sách</b></td>
<td nowrap>reMarkable hoặc Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Đồng hồ và ô tô</b></td>
<td nowrap>Đồng hồ Wear OS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Ô tô Android Automotive<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Kính thực tế ảo</b></td>
<td nowrap>Trình duyệt của kính VR<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Kính thông minh</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Máy chơi game cầm tay</b></td>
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
<td nowrap>Máy retro chạy Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Mấy thứ tí hon</b></td>
<td nowrap>Thiết bị Linux nhúng<br>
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
<td nowrap>Giấy điện tử<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (chưa có trên máy thật) nghĩa là ở đó Ruin nếu có chạy thì cũng mới chỉ trong trình giả lập, trình mô phỏng hoặc máy ảo. Người đầu tiên chấm điểm nó ở đó sẽ thay đổi điều này.

Mỗi tài khoản có một lượt chấm cho mỗi nơi, tính lượt mới nhất, và có hiệu lực trong sáu tháng. Đọc [mọi người đã nói gì](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), cả khen lẫn chê, hoặc [cùng bảng đó bằng chữ](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## Nhanh, và có đo đạc

Mất bao lâu để vẽ xong một khung hình? Ở **chế độ CPU**, với mỗi bản phát hành, CI chạy mọi cảnh trên cùng một máy Linux. Ruin và ThorVG vẽ trực tiếp trên CPU. Dear ImGui, egui và RmlUi dùng trình điều khiển đồ họa bằng phần mềm trên CPU đó. ThorVG vẽ một bố cục được đặt bằng tay. CPU của máy chạy có thể thay đổi giữa các bản phát hành.

Mỗi ô cho thấy trung vị mới nhất tính bằng micro giây và thời gian đó so với thời gian nhanh nhất trong hàng. **1× là nhanh nhất. 2× là lâu gấp đôi.** Các hệ số chuyển từ xanh lục sang vàng khi khoảng cách tăng lên. Đường bên dưới theo dõi thư viện đó qua các bản phát hành. Đi xuống là nhanh hơn. Dấu gạch ngang nghĩa là không có kết quả.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Chọn **Version** trong [lịch sử hiệu năng](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) để tra một bản phát hành, hoặc **Hardware** để so sánh các bản phát hành trên cùng một cấu hình. Xem thêm [cách đo từng cảnh](../../bench/README.md#completed-rendering-and-the-software-fallback) và [thời gian CPU để chuẩn bị một khung hình](../../bench/README.md#frame-preparation).

**Chế độ GPU sắp có.** Chúng tôi chưa lắp [máy Linux chuyên đo hiệu năng](../../bench/README.md#gpu-mode). Chúng tôi sẽ đo thời gian cập nhật và vẽ một khung hình ngoài màn hình, tách riêng với thời gian bạn chờ để thấy một thay đổi [trên màn hình](../../bench/README.md#comparing-pages-on-screen).

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Tiêu chuẩn web

Các hãng trình duyệt dùng chung một bộ bài kiểm tra cho các tiêu chuẩn web, [web-platform-tests](https://github.com/web-platform-tests/wpt). Ruin chạy những bài kiểm tra CSS trong đó không cần JavaScript: mỗi bài kiểm tra xem một trang có hiện ra giống hệt, đến từng điểm ảnh, một trang thứ hai viết bằng CSS đơn giản hơn hay không. Ngày 30 tháng 12 năm 2026, Ruin vượt qua **15.735 trên 21.317**, tức 74%: flexbox 815 trên 933, nền 394 trên 487 và grid 1.350 trên 1.678. Các bài kiểm tra bao phủ toàn bộ CSS, kể cả những thứ Ruin không có, như ngắt trang.

[Kết quả theo từng mảng CSS](https://azazel-labs.github.io/Ruin/conform/#standards) đến từ một lần chạy mới mỗi khi `main` thay đổi, và đợt kiểm tra hằng đêm sẽ báo lỗi nếu một bài từng đạt không còn đạt nữa.

[Báo cáo tương thích](https://azazel-labs.github.io/Ruin/conform/#compatibility) liệt kê mọi thuộc tính, bộ chọn, quy tắc at và hàm CSS mà W3C định nghĩa, cùng việc Ruin và mọi trình duyệt lớn có hỗ trợ nó hay không.

<a id="learn-more"></a>

## Tìm hiểu thêm

- [Bắt đầu](../../docs/start.md): từ một thư mục trống đến một cửa sổ có UI hoạt động, và nên chọn cách viết nào.
- [Tài liệu API](https://docs.rs/ruin): mọi kiểu và phương thức Rust, kèm ví dụ.
- [Toàn bộ tài liệu](../../docs/README.md), theo chủ đề.
- [Dùng Ruin](../../docs/guide.md): API Rust, kiểu tức thời, widget, ràng buộc dữ liệu, hiệu ứng, nhúng từ C, và các công cụ cho nhà phát triển.
- [Thiết kế](../../docs/design.md): kế hoạch, phần CSS được hỗ trợ, và hiện nay còn khác trình duyệt ở điểm nào.
- [Engine](../../docs/engines.md), [trang trong thế giới 3D](../../docs/world.md), [nhập liệu](../../docs/input.md), [luồng và job](../../docs/jobs.md), [trình kiểm tra](../../docs/inspector.md) và [bản địa hóa](../../docs/localization.md).
- [Nhật ký thay đổi](../../CHANGELOG.md).
- [Đóng góp](../../CONTRIBUTING.md), và [báo cáo vấn đề bảo mật](../../SECURITY.md) một cách riêng tư.
- Có câu hỏi, ý tưởng, hay thứ gì bạn đã làm ra? [Ghé Discord chào một tiếng](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Giấy phép

[MIT-0](../../LICENSE): dùng cho việc gì cũng được, không cần ghi công. Nếu bạn vẫn muốn nhắc đến Ruin trong phần ghi công của game, [bộ tài liệu báo chí](https://azazel-labs.github.io/Ruin/press/) có logo và đoạn chữ để dán vào.

Phông Inter có sẵn dùng SIL Open Font License ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), STIX Two Math dùng cho công thức toán cũng vậy ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). Các trang kiểm tra bố cục là của Taffy, theo giấy phép MIT của Taffy ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)); phông Ahem mà chúng dùng thuộc phạm vi công cộng ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). Phần còn lại được liệt kê trong [Notices.md](../../Notices.md).
