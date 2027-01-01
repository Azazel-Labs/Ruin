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
  <b>Bahasa Indonesia</b> ·
  <a href="README.vi.md">Tiếng Việt</a> ·
  <a href="README.af.md">Afrikaans</a> ·
  <a href="README.am.md">አማርኛ</a>
</p>
<!-- /languages -->

> Halaman ini adalah terjemahan mesin dari [README berbahasa Inggris](../../README.md) tanggal 2027-01-01. Jika berbeda, versi bahasa Inggris yang benar. Menemukan kesalahan? [Beri tahu kami](https://github.com/Azazel-Labs/Ruin/issues) atau perbaiki halaman ini.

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

<h3 align="center">UI untuk game, aplikasi, dan gawai: GPU, CPU, tinyU. Hanya menggambar ulang yang berubah. Tulis seperti untuk web, seperti imgui, atau seperti Slate (kurang lebih). Tidak harus berjalan di thread game atau thread utama, digambar oleh GPU, atau oleh CPU kalau cuma itu yang ada. Kencangnya bukan main.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Coba di browser</b></a> ·
  <a href="#how-it-works-by-a-button">Cara kerjanya, dalam film</a> ·
  <a href="#see-it-in-action">Lihat aksinya</a> ·
  <a href="#write-it-your-way">Tulis sesukamu</a> ·
  <a href="#put-it-in-your-engine">Pasang di engine-mu</a> ·
  <a href="#ui-for-everybody">UI untuk semua orang</a> ·
  <a href="#tried-by-humans">Dicoba manusia</a> ·
  <a href="#fast-and-measured">Kecepatan</a> ·
  <a href="#web-standards">Standar web</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Press kit</a>
</p>

**Ruin** adalah sistem UI untuk game dan aplikasi. Tulis dengan HTML dan CSS, dengan Rust mode langsung (immediate mode), dengan widget yang menetap, atau ketiganya dalam satu halaman. Ruin menata halaman menurut aturan CSS, menggambarnya di GPU, lalu hanya mengerjakan apa yang dibutuhkan sebuah perubahan: hover menggambar ulang satu tombol, penghitung menyusun ulang satu baris teks, dan frame yang tidak mengubah apa pun hanya memakan sepersekian mikrodetik.

Ruin juga memberi tahu persis apa yang tidak bisa ia lakukan. Setiap properti yang diabaikan dan setiap nilai yang tidak bisa dibaca menjadi diagnostik lengkap dengan baris, kolom, dan cara memperbaikinya. Jadi kamu (atau [agen coding-mu](../../llms.txt)) tahu apa yang berfungsi tanpa harus menebak.

<a id="who-and-why"></a>

## Siapa, dan Kenapa???

Halo, saya [Nick](https://www.nickdarnell.com/), saya manusia, dan saya ingin *Ruin* (menghancurkan) UI-mu. Saya sudah sekitar 20 tahun di industri game, menulis perangkat lunak (dengan tangan), dan sebagian besar waktu itu habis untuk menulis UI yang banyaknya minta ampun. Setidaknya satu dekade saya di Epic Games, dan sebagian besar waktu di sana saya pakai untuk mengembangkan Slate dan menciptakan UMG. Kalau kamu pernah mengerjakan proyek serumit game, kamu tahu ujung-ujungnya pasti ada paling sedikit 2 sistem UI atau lebih. Unreal punya Slate + SlateIM + UMG, Canvas UI, Motion Graphics, dan WebView. Banyak sekali sistem UI yang berbeda-beda. Kebanyakan game akhirnya memakai sesuatu untuk UI game dan dear imgui untuk UI debug atau editor. Aplikasi ceritanya mirip, tapi agak lain: harus jalan di mana saja dan terasa native.

Saya membuat beberapa prototipe untuk proyek ini, dan beberapa bagian kecilnya tetap saya pakai, seperti [Glyphux](https://github.com/Azazel-Labs/Glyphux), tapi akhirnya saya memutuskan memakai HTML/CSS sebagai dasar styling. HTML/CSS bisa dikembangkan, dan jujur saja, hampir tidak ada hal lain yang mendapat sebanyak ini tenaga dan perdebatan manusia dalam mencari cara menyampaikan semua informasi di web secara visual. Apa pun yang lain hanya akan jadi versi yang lebih buruk dan lebih keras kepala.

Tapi kalau saya *cuma* membuatnya seperti webview, atau libRocket, kita hanya akan dapat satu lagi mesin UI yang ujung-ujungnya harus ditemani sistem UI lain untuk keperluan lain.

Jadi beginilah hasilnya: saya mau mencoba membuat sistem UI terakhir yang dibutuhkan game atau aplikasimu. Butuh UI debug? Tenang, beres. Minimap 3D? Tenang, beres. UI dengan gaya mewah? Tenang, beres. Harus bisa dibawa ke mana saja? Tenang, beres. Cepat? Tenang, beres. Dalam bahasa apa pun di dunia? Tenang, beres. Mau alat debug bawaan yang ampuh, penelusur widget, debugger gaya, perekam linimasa untuk mengusut frame? Tenang, beres. UI perangkat tertanam? Pembaca ebook? VR? UI mobil? Tenang, beres.

Ayo, ikut saya, mari kita *Ruin* UI selamanya.

Tunggu, satu lagi. Jangan perbaiki di UI, *Ruin* saja.

**Yang baru**, dalam gambar. Tiga yang terbaru, dan [semua catatan rilis](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Kenapa Ruin

Satu sistem UI untuk HUD, panel debug, editor, dan aplikasimu, di mana pun kamu merilisnya:

| | Tempat ia berjalan |
|---|---|
| 🖥️ **Komputer** | Windows, macOS, dan Linux, bahkan [Linux tanpa desktop sama sekali](../../examples/installer/README.md) untuk kios dan program instalasi |
| 📱 **Ponsel dan tablet** | [Android](../../docs/guide.md#an-android-app) dan [iOS](../../docs/guide.md#an-ios-app), dengan papan ketik, papan klip, font, dan ukuran teks milik sistem, [HarmonyOS](../../examples/harmony/README.md), sejauh ini dengan semuanya kecuali papan klip, serta [ponsel yang menjalankan Linux itu sendiri](../../examples/linux-phone/README.md), dengan Phosh atau Plasma Mobile |
| 🌐 **Web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), di WebGPU atau WebGL 2, atau di CPU kalau keduanya tidak ada, serta [ponsel bertombol](../../examples/cloud-phone/README.md) yang mendapat aplikasinya dari server Cloud Phone |
| 🎮 **Game engine** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md), atau [engine buatanmu sendiri](../../docs/engines.md), dari Rust atau C |
| 📺 **TV** | [Android TV, Google TV](../../examples/tv/README.md), dan [Apple TV](../../examples/tv/README.md#on-an-apple-tv), dari sofa, dengan remote |
| 📖 **E-reader** | [reMarkable dan Kobo](../../examples/ereader/README.md), dengan sentuhan, dalam 16 tingkat abu-abu tintanya |
| ⌚ **Jam tangan dan mobil** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md), dan [Android Automotive](../../examples/car/README.md), lewat sentuhan, crown, atau kenop mobil |
| 🥽 **Headset** | [VR di browser](../../docs/guide.md#in-a-headset), dengan kontroler, tangan, atau gerakan kepala, dan [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro), dengan aplikasi iPad di dalam jendela, lewat mata dan cubitan jari |
| 👓 **Kacamata pintar** | [Meta Ray-Ban Display dan Even Realities G2](../../examples/glasses/README.md), dalam garis cahaya tipis tanpa apa pun di belakangnya, dengan usapan dan cubitan atau ketukan |
| 🎹 **Plugin audio** | [VST3 dan CLAP](../../examples/audio-plugin/README.md), di jendela program musiknya sendiri, dengan kenop yang terhubung ke parameter plugin |
| 📟 **Terminal** | [Sebagai teks](../../examples/terminal/README.md), atau piksel sungguhan di terminal yang bisa menampilkan gambar, juga lewat SSH |
| 👾 **Konsol genggam** | [Nintendo DS](../../examples/nds/README.md), dengan satu halaman di tiap layar dan stylus, [Nintendo 3DS](../../examples/3ds/README.md), dengan kedalaman sungguhan di layar atas, [PS Vita](../../examples/vita/README.md), dengan sentuhan dan tombol, [PSP](../../examples/psp/README.md), serta [buatan Anbernic dan lainnya yang menjalankan Linux](../../examples/handheld/README.md), dengan tombolnya sendiri, tanpa desktop dan tanpa GPU |
| 🎛️ **Stream Deck** | [Satu halaman di balik semua tombolnya](../../examples/streamdeck/README.md): gambarnya berlanjut dari tombol ke tombol, dan hanya yang berubah yang dikirim lewat USB |
| 🕹️ **Yang mungil-mungil** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md), dan kertas elektronik, yang [tidur dengan tenaga baterai](../../examples/epaper/README.md) atau [bergerak di bawah jari](../../examples/papers3/README.md). Halamannya dikompilasi lebih dulu, dan seluruh programnya hanya 46 sampai 240 KB |

Aplikasi ponsel, TV, e-reader, jam tangan, mobil, headset, kacamata pintar, konsol genggam, Stream Deck, dan yang mungil-mungil sejauh ini baru berjalan di emulator dan simulator, ponsel bertombol baru di browser yang diatur seperti ponsel itu, dan belum ada yang mencoba gamepad sungguhan atau Steam Deck. Kamu punya? [Ceritakan hasilnya](#tried-by-humans).

- ✍️ **Tiga cara menulis, campur sesukamu.** HTML dan CSS untuk layar dan menu, mode langsung untuk panel debug dan alat bantu, widget yang menetap untuk aplikasi, dengan makro `ui!` yang diperiksa saat kompilasi.
- 🔗 **Markup yang memanggil kodemu.** `{money(gold)}` menampilkan sebuah nilai, `{if ready}…{/if}` memilih apa yang muncul, dan `on:activated="{buy(item.id)}"` memanggil handler-mu, di Rust, C, C#, Lua, Python, Godot, atau skrip ([caranya](../../docs/binding.md)).
- 📐 **Tata letak menurut standar web sendiri.** Flexbox, grid, float, pemosisian, dan teks inline, diperiksa dengan tes yang dipakai bersama oleh para pembuat browser. Ruin lulus hampir tiga perempat dari 21.317 tes CSS yang tidak butuh JavaScript ([apa saja isinya](#web-standards)).
- ⚡ **Cepat, dan cepat di setiap frame.** Gaya, tata letak, dan penggambaran hanya dikerjakan ulang di tempat yang terkena perubahan. Transisi, keyframe, dan pembalikan 3D berjalan mengikuti jam GPU tanpa tata letak ulang sama sekali. Frame yang tidak mengubah apa pun memakan kurang dari satu mikrodetik.
- 🎮 **Dibuat untuk game.** Jendela Ruin sendiri [membaca gamepad](../../docs/guide.md#gamepads-in-the-window), dan halaman menampilkan [tombol](../../docs/input.md#pictures-of-the-buttons) dari gamepad yang sedang dipegang pemain. Di layar terbagi, setiap pemain punya kursor teks dan papan ketik di layar sendiri, dan `ruin check --deck` menemukan teks yang terlalu kecil untuk Steam Deck. Di engine-mu, Ruin bisa memakai sistem job dan renderer milikmu.
- 🛰️ **UI yang berdiri di dalam dunia.** Di [semua engine di atas kecuali macroquad](../../docs/world.md), halaman bisa digantung di adegan 3D-mu: digambar langsung ke frame adegan tanpa tekstur perantara, jadi tajam dari jarak berapa pun, melengkung mengelilingi pembacanya, dengan lapisan yang melayang dan benda-benda game di depannya. Di Unreal, tuas atau meteran bisa menjadi [benda sungguhan di dunia itu](../../examples/unreal/README.md#controls-the-game-draws). [Cold Berth](../../examples/unreal/README.md#cold-berth) adalah game yang tidak punya HUD lain.
- 🏠 **Serasa di rumah di setiap sistem.** Satu gaya, `ruin:native`, tampil seperti Windows 11, macOS, GNOME, KDE, iOS, atau Android sesuai tempatnya berjalan, dan mengikuti mode gelap pengguna. Pembaca layar membacakan halaman di jendela Ruin di komputer, dan juga di web. Atau abaikan sistemnya dan tampil beda dari apa pun.
- 🔌 **Tidak perlu GPU.** Renderer CPU milik Ruin menggambar halaman yang sama dan, seperti versi GPU, hanya menggambar ulang yang berubah. Kalau dibangun tanpa kode GPU, ia cocok untuk perangkat Linux tertanam: kios, panel kendali, papan kecil.
- 🌍 **Teks sungguhan.** Pembentukan huruf yang benar, halaman kanan ke kiri dari stylesheet yang sama, emoji berwarna, matematika, teks MSDF yang tajam di zoom berapa pun, dan teks yang mengecil atau membesar supaya pas dengan kotaknya dalam bahasa apa pun.
- ✨ **Yang enak-enak.** Blur latar, filter, transformasi 3D dan tampilan 3D, bingkai gambar, SVG, Lottie, gradien, efek GPU buatanmu sendiri yang ditulis dengan Rust dan diatur dari CSS, docking, tabel virtual 100.000 baris, seret dan lepas.
- 🔍 **Inspektor dan debugger frame bawaan.** Tekan Ctrl+Shift+W di jendela Ruin, atau di dalam game di engine mana pun di atas, dan pilih sebuah elemen untuk melihat gayanya, animasinya, dan baris markup atau kode yang membuatnya. Rekam frame di sekitar momen tersendat dan mundur satu per satu untuk melihat biayanya masing-masing, atau tangkap satu frame dan putar ulang gambar demi gambar. Panel kinerja kecil menampilkan 120 frame terakhir dan elemen yang memicu pembangunan ulang terakhir, dan `ruin capture` membaca frame atau rekaman yang disimpan setelahnya ([caranya](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Cara kerjanya, diceritakan oleh sebuah tombol

<a href="https://azazel-labs.github.io/Ruin/film/#lang=id"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Putar filmnya**](https://azazel-labs.github.io/Ruin/film/#lang=id): 29 menit tentang bagaimana sebuah tombol berubah dari markup menjadi piksel, dan bagaimana sebuah klik kembali ke halaman. Ini bukan video: Ruin menggambar setiap frame selagi kamu menonton. Film, narator, suara, dan pemutarnya adalah [satu file HTML](../../examples/film/player) yang tidak butuh apa-apa lagi.

<a id="see-it-in-action"></a>

## Lihat aksinya

Setiap klip di bawah ini digambar Ruin sendiri: halaman atau aplikasi Rust yang dijalankan seperti oleh pengguna, dengan penunjuk, tombol, dan ketikan, lalu direkam frame demi frame.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>Tata letak menurut aturan CSS</b>: pembungkusan flex, grid, dan teks, ditata ulang di setiap lebar (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Grid responsif</b>: media query, span, dan <code>order</code> mengubah dasbor hidup dari empat kolom menjadi satu, sementara batang-batangnya terus bergerak di GPU (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
<b>100.000 baris</b> dalam mode langsung, dibangun satu layar demi satu layar: urutkan, ubah lebar, saring, pilih (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>HUD game yang tidak pernah diam</b>: bilah, cooldown, radar dengan 2.400 titik, musuh, dan angka kerusakan. Aplikasinya menulis ribuan elemen setiap frame lewat jalur cepat Ruin, menu jedanya bisa dijalankan dengan tombol panah atau D-pad, dan dunia di bawahnya digambar oleh game itu sendiri di sebuah canvas dengan satu pass shader (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>14.400 animasi sekaligus</b>: 4.800 petak berputar, berganti warna, dan memudar mengikuti jam GPU, tanpa ada yang ditata ulang selama diputar (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ langsung</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Kolom isian dan fokus</b>: hover, tekan, ketik, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ langsung</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>Menu game</b>, dengan mouse dan dengan tombol seperti D-pad di gamepad (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ langsung</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
<b>Seret dan lepas</b> tanpa kode: <code>draggable</code>, <code>dropzone</code>, <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ langsung</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Semua kontrol</b>, dari satu stylesheet berisi token (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
<b>Kanan ke kiri</b> dari stylesheet yang sama: properti logis (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) mengikuti <code>direction</code>, dan teks Arab dibentuk dan diurutkan ulang (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>CSS modern, tanpa kode</b>: <code>:has(input:checked)</code> menata kartu, jumlah, dan tombol sesuai apa yang dicentang. Setiap warna adalah <code>oklch()</code> atau dibuat darinya dengan <code>color-mix()</code> dan warna relatif, dan aturannya bersarang (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container query</b>: satu kartu unit, tiga tata letak, dipilih <code>@container</code> berdasarkan lebar panel tempatnya berada, bukan lebar jendela. <code>:has()</code> pada kotak centang melipat daftar pasukan lewat transisi <code>width</code>, dan kartunya berganti tata letak di tengah jalan (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Transisi flex</b>: layar pilih hero berisi siluet SVG inline yang bersinar dengan <code>drop-shadow</code>. Hover mentransisikan <code>flex-grow</code>, dan sambil melebar panel membesarkan namanya dalam satuan <code>cqi</code> dan menampilkan statistik lewat <code>@container</code>, semuanya di tengah animasi. Memilih hero memakai tombol radio dan <code>:has()</code>, tanpa kode (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Transisi tata letak</b>: setiap baris menyimpan peringkatnya untuk tiap urutan sebagai properti kustom, dan <code>top</code> mengikuti urutan yang dicentang. <code>top</code> bertransisi, jadi halaman ditata ulang setiap frame dan baris-barisnya meluncur ke tempat baru. Tombol radio dan <code>:has()</code>, tanpa kode (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Navigasi gamepad</b>: <code>navkeys="dpad"</code> menyusuri daftar pengaturan ke atas dan ke bawah, melewati slider, tombol radio, dan dropdown yang memakai kiri dan kanan, dan Enter mengubah sakelar. Pratinjau dan bantuannya menjawab lewat <code>:has()</code>, tanpa kode (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Papan ketik layar terbagi</b>: empat pemain mencari di gudang masing-masing dengan gamepad dan papan ketik di layar milik sendiri: QWERTY, AZERTY, kisi A sampai Z, dan kisi yang disusun untuk D-pad, semuanya bersamaan, tanpa papan ketik sistem. Setiap papan ketik tetap di dalam layar pemiliknya (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Pemosisian jangkar</b>: setiap tooltip dan menu ditempatkan di samping kotaknya oleh <code>position-area</code> dan membalik di tepi dengan <code>position-try-fallbacks</code>. Gulir jurnalnya, dan sebuah label mengikuti misi yang ditandainya, lalu bersembunyi dengan <code>position-visibility</code> begitu misinya tak terlihat. Tanpa kode (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
<b>Teks yang pas</b> dalam bahasa apa pun: <code>text-fit: shrink</code> mengecilkan label secukupnya supaya muat di tombolnya, <code>text-fit: grow</code> membesarkan judul sampai memenuhi lebarnya, dan <code>text-fit: shrink box</code> khas Ruin membungkus ulang petunjuk pada ukuran yang muat di kotaknya (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ langsung</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
<b>Mode langsung</b>, ditulis seperti di ImGui (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ langsung</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<b>Widget yang menetap</b> dengan makro <code>ui!</code> dan pengikatan data (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ langsung</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
<b>Editor game</b> dalam mode langsung: pohon, dropdown, menu, dan inspektor yang dibangun <a href="../../docs/properties.md">dari struct-mu</a> (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ langsung</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
<b>Keyframe dan transisi</b> mengikuti jam GPU, tanpa ada yang ditata ulang (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Properti kustom terdaftar</b> (<code>@property</code>) bisa bertransisi dan dianimasikan, jadi sudut gradien atau kemajuan cincin bergerak mulus (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
<b>Transformasi 3D</b> dengan perspektif, dan sisi yang membelakangimu disembunyikan (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Perspektif</b>: setiap sampul yang diputar dalam 3D digambar langsung melalui proyeksinya, jadi judul dan gambarnya tajam di kedalaman mana pun. <code>:has()</code> dan kombinator saudara menentukan arah putarnya dari letaknya terhadap sampul yang dicentang, dan transisi <code>transform</code> meluncurkannya ke sana (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>Tampilan 3D</b>: kotak sebuah elemen dengan kameranya sendiri, tempat beberapa baris Rust menggambar cincin, busur, cakram, dan panah setiap frame, terproyeksi tepat dari sudut mana pun. Klik memilih bentuk di bawahnya, dan nama panggilannya adalah markup biasa yang disematkan pada titik di adegan (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Bola dan kapsul bercahaya</b>: di tampilan 3D, bola adalah garis tepi yang tepat dan diisi gradien berbayang dengan kilau dari satu sumber cahaya, dan kapsul diberi bayangan melintang seperti batang. Aplikasi Rust kecil mengurutkan atom dan ikatan kafein dari belakang ke depan dan menggambarnya setiap frame, dan label di atas atom yang dipilih adalah markup yang disematkan di sana (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>Satu pulau utuh dalam satu peta</b>: satu tampilan 3D dari garis pantai sampai ke jalanan, tanpa layar pemuatan. Aplikasi Rust membuat pulaunya dan menyerahkannya sebagai model yang disimpan GPU, kasar dari jauh dan lebih rinci dari dekat. Nama dan ikonnya adalah markup yang disematkan di tanah, saling memberi ruang, dan navigasinya mencari jalan lain kalau kamu salah belok. Jalankan dengan mouse, jari, atau gamepad (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Tanah yang bisa digali</b>: medan voxel di tampilan 3D, permukaannya dicari dengan marching cubes, jadi punya gua dan tebing menggantung tapi tetap mulus. Menggali, menimbun, dan meratakan hanya membangun ulang bagian yang tersentuh (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Label jarahan yang diam di tempat</b>: setiap nama adalah tombol yang dibuat aplikasi saat barangnya jatuh, diletakkan di atasnya di tampilan 3D. Ia mengambil tempat kosong terdekat dan tetap di sana selagi kamera mengikuti hero, dan mengambil satu barang tidak menggeser nama lain. Penempatannya ada di file kecil terpisah yang boleh kamu ambil (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>Novel visual yang mengetik</b>: setiap huruf muncul menurut jeda animasinya sendiri, jadi biaya baris yang sedang diketik hanyalah jamnya, dan para tokoh bereaksi saat huruf-hurufnya sampai pada kata yang memicunya. Ceritanya juga markup, dalam bahasa Inggris, Jerman, dan Arab, dengan jawaban yang bisa dipilih dan dua akhir cerita. Aplikasi Rust kecil membacanya (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Garis tersembunyi, redup</b>: di tampilan 3D, bola dan kapsul berisi menyembunyikan garis di belakangnya. Ruin memotong garis, cincin, dan orbit di tempat mereka menghilang dari pandangan dan menggambar bagian itu lebih redup, jadi sisi jauh planet dan orbit yang lewat di belakangnya masih terbaca. Nama-nama bulannya adalah teks yang ditempatkan dalam 3D (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Bentuk clip-path</b>: <code>polygon()</code>, <code>circle()</code>, dan <code>inset()</code>, dihitung tepat di setiap piksel oleh shader, jadi tajam di ukuran berapa pun dan tanpa mask. Dua belas titik emblemnya ada di properti kustom terdaftar, dan sebuah transisi mengubah bentuknya (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Docking</b>: seret tab ke tepi panel untuk membaginya, ke antara tab untuk menumpuknya di sana, atau ke dalam panelnya sendiri untuk mengambangkannya sebagai jendela yang bisa kamu pindah dan ubah ukurannya. Tata letaknya adalah nilai yang disimpan aplikasimu, tersimpan sebagai satu baris teks (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>Inspektor widget</b>: Ctrl+Shift+W di jendela Ruin mana pun, dan lewat API C juga di jendela game-mu. Pilih elemen untuk melihat kotaknya, tempat ia ditulis, gayanya, cascade-nya, dan animasinya. Tempelkan di sisi, atau biarkan mengambang sebagai jendela yang bisa kamu pindah dan ubah ukurannya (<a href="../../docs/inspector.md">memeriksa</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Ia mengenal kodemu.</b> Untuk UI yang dibangun dengan Rust atau C, inspektor menampilkan baris yang membuat setiap widget. Tunjuk aplikasinya dan ia mengikuti; klik sebuah baris untuk membukanya di editormu; saring menurut baris untuk menemukan semua yang dibuatnya (<a href="../../docs/inspector.md#where-code-built-a-widget">lokasi kode</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: satu panggilan mengganti gaya semua kontrol, dari editor yang padat sampai HUD game di atas adegan (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ langsung</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
Animasi <b>Lottie</b> sebagai elemen (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ langsung</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Filter latar</b>: blur dan saturasi yang dianimasikan (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Efek yang ditulis dengan Rust</b>, didaftarkan dengan nama dan diatur di CSS: <code>effect: lightning</code>, dengan properti kustom untuk warna, jumlah, dan jangkauannya, yang diperhalus oleh transisi (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ langsung</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Mode campuran</b>: keenam belas <code>mix-blend-mode</code> CSS, dari multiply sampai luminosity, di GPU dan CPU (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ langsung</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Tulis sesukamu

Baru di sini? [Memulai](../../docs/start.md) punya program utuh untuk disalin bagi setiap cara ini.

**HTML dan CSS**, dimuat ulang selagi kamu mengedit, dengan CSS standar web sejauh yang didukung Ruin:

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

Untuk melihatnya, simpan sebagai `menu.html` dan buka dengan perintah `ruin`. Pasang perintahnya dengan [Rust](https://rustup.rs) 1.93 atau yang lebih baru:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Di Linux, pasang dulu header libudev (`apt install libudev-dev` atau `dnf install systemd-devel`): jendelanya memakainya untuk membaca gamepad.

Atau edit halaman [di browser](https://azazel-labs.github.io/Ruin/playground/), tanpa memasang apa pun. Di aplikasi Rust, cukup satu baris:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

**Mode langsung**, ditulis seperti di Dear ImGui. Frame yang membangun UI yang sama tidak mengubah apa pun:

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

**Widget yang menetap**, yang mengikuti datamu, dengan kesalahan ketahuan saat kompilasi:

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

## Pasang di engine-mu

Untuk Unreal, Unity, Godot, Bevy, macroquad, dan Lumina, [setiap rilis](https://github.com/Azazel-Labs/Ruin/releases/latest) punya plugin untuk diunduh: ekstrak, lalu jalankan `setup.bat` atau `setup.sh` di dalamnya dengan folder game-mu. Ia memasang Rust kalau kamu membutuhkannya, membangun dari kode sumber, dan menaruh plugin di tempat engine mencarinya.

- **Rust:** satu crate, `ruin`, dengan feature untuk jendela, renderer GPU, dan setiap cara menulis. Tanpa semua itu, tidak ada kode GPU atau jendela yang dikompilasi.
- **Renderer-mu sendiri:** baca display list Ruin, atau perubahannya di setiap frame, dan gambar sesukamu.
- **C dan C++:** tautkan satu library, panggil sekali per frame, dan gambar yang dikembalikannya dengan satu shader, seperti Dear ImGui. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) dibuat otomatis dan diperiksa di CI.
- **C# dan Unity:** binding P/Invoke untuk seluruh API C, dibuat bersama header-nya dan diuji di CI ([dokumentasi](../../docs/csharp.md)), dan komponen Unity yang menampilkan halaman ([contoh](../../examples/unity/README.md)).
- **Lua:** halaman yang menampilkan tabel Lua biasa, untuk LuaJIT dan LÖVE, dengan seluruh API C ([dokumentasi](../../docs/lua.md)).
- **Swift:** elemen halaman sebagai nilai yang memuat segala sesuatunya, di atas seluruh API C ([dokumentasi](../../docs/swift.md)), dan [aplikasi Apple Watch](../../examples/apple-watch/README.md).
- **Python:** jendela dan gambar, dengan nilai berupa list, dict, dan dataclass biasa, dan dekorator pada apa yang dipanggil halaman ([dokumentasi](../../docs/python.md)).
- **Bahasa lain:** API C dijelaskan dalam satu file JSON, yang bisa dipakai untuk membuat pembungkusnya ([panduan](../../docs/other-languages.md)).
- **Cara menulis milikmu sendiri:** pencocokan setiap versi dengan versi sebelumnya terbuka di Rust dan C, jadi sebuah game bisa punya bahasanya sendiri. Contohnya adalah HTML dan CSS yang dicampur dengan Lua ([panduan](../../docs/front-ends.md)).
- **Godot 4:** node `RuinView`, digambar oleh `RenderingDevice` milik Godot sendiri di atas adegan 3D-mu, dan `RuinPage` yang melakukan hal yang sama dari C# ([contoh](../../examples/godot/README.md)).
- **Bevy 0.20:** komponen `RuinPage`, digambar di perangkat GPU milik Bevy sendiri, dengan klik sebagai event Bevy ([contoh](../../examples/bevy/README.md)).
- **Unreal Engine 5:** `URuinView`, ditulis dengan Rust memakai [Ferreal](https://github.com/Azazel-Labs/Ferreal), digambar oleh shader Ruin sendiri di GPU Unreal ([contoh](../../examples/unreal/README.md)). Plugin yang hanya memakai C++ mengambil library siap pakai sebagai gantinya, dan tidak butuh Rust ([caranya](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** halaman di atas jendela atau berdiri di dalam dunia, digambar oleh renderer Vulkan milik engine C++ itu sendiri lewat API C, dengan shader-nya dalam Slang ([contoh](../../examples/lumina/README.md)).
- **macroquad 0.4:** `RuinPage` yang diperbarui dan digambar di game loop-mu, di komputer, browser, dan ponsel ([contoh](../../examples/macroquad/README.md)).
- **Plugin audio:** halaman sebagai editor plugin VST3 atau CLAP, di jendela program musiknya sendiri, dengan kenop yang terhubung ke parameter plugin ([contoh](../../examples/audio-plugin/README.md)).
- **Perangkat tertanam:** di Linux dengan X11 atau Wayland, feature `window-software` membuka jendela yang hanya digambar oleh CPU, tanpa wgpu di build-nya. Ia butuh pustaka standar Rust, jadi cocok untuk papan yang menjalankan sistem operasi, bukan mikrokontroler bare-metal. Canvas yang digambar dengan shader GPU buatanmu sendiri tetap butuh GPU.
- **Linux tanpa desktop:** program instalasi, kios, dan panel kendali, tanpa X11 atau Wayland. Dengan feature `linux-console-kms`, halaman langsung tampil ke layar (KMS), dan Ruin membaca sendiri papan ketik, mouse, dan layar sentuhnya ([contoh](../../examples/installer/README.md), [caranya](../../docs/guide.md#on-linux-without-a-desktop)). Di tempat lain, gambar ke memori dengan `ruin::paint::cpu::Renderer` dan salin piksel RGBA8 ke layarmu.
- **Konsol genggam retro Linux:** peluncur game untuk konsol seperti buatan Anbernic, digambar CPU langsung ke framebuffer kernel dan dimainkan dengan tombol konsol itu sendiri. Mesin virtual dengan prosesor yang sama memainkannya setiap malam, dan ia belum pernah berjalan di konsol sungguhan ([contoh](../../examples/handheld/README.md)).
- **Ponsel Linux:** jendela yang sama di ponsel dengan Phosh atau Plasma Mobile, dengan tampilan ponsel itu dan papan ketiknya sendiri. Ia berjalan di ponsel virtual setiap malam, dan belum pernah berjalan di ponsel sungguhan ([contoh](../../examples/linux-phone/README.md), [caranya](../../docs/guide.md#a-linux-phone-app)).
- **Terminal:** halaman yang sama sebagai teks, bingkai, dan karakter blok, dengan mouse, juga lewat SSH, atau piksel sungguhan di terminal yang bisa menampilkan gambar ([contoh](../../examples/terminal/README.md), [caranya](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** satu halaman di balik kelima belas tombolnya, dengan bagian di antaranya tersembunyi, dan hanya yang berubah yang dikirim lewat USB. Ia berjalan dengan yang virtual, yang oleh Linux dikira terpasang, dan belum berjalan di yang sungguhan ([contoh](../../examples/streamdeck/README.md)).
- **Nintendo DS:** gambang dengan satu halaman di tiap layar, diketuk dengan stylus, halamannya [dikompilasi lebih dulu](../../examples/small/README.md) menjadi 239 KB. Emulator memainkannya setiap malam, gambar dan suaranya, belum konsol sungguhan ([contoh](../../examples/nds/README.md)).
- **Nintendo 3DS:** seluruh Ruin, digambar di CPU lalu ditampilkan di kedua layar oleh chip grafis konsolnya, layar atas dengan kedalaman. Emulator memainkannya setiap malam, belum konsol sungguhan ([contoh](../../examples/3ds/README.md)).
- **PS Vita:** seluruh Ruin, digambar di CPU, sedangkan gambar yang bergeser dan membesar diserahkan ke chip grafis konsolnya. Emulator memainkannya setiap malam, belum konsol sungguhan ([contoh](../../examples/vita/README.md)).
- **Sony PSP:** seluruh Ruin di konsol dari tahun 2004. Emulator memainkannya setiap malam, belum konsol sungguhan ([contoh](../../examples/psp/README.md)).
- **Kacamata pintar:** halaman sebagai cahaya di atas apa yang kamu lihat, di Meta Ray-Ban Display (unduhan 70 KB) dan Even Realities G2, yang menampilkan gambar yang digambar Ruin di ponsel. Ia berjalan di Chrome seukuran kacamatanya dan di simulator Even, belum di kacamata sungguhan ([contoh](../../examples/glasses/README.md)).
- **Playdate:** konsol genggam yang terlalu kecil untuk seluruh Ruin, jadi [halamannya dikompilasi lebih dulu](../../examples/small/README.md), lalu tata letak flexbox Ruin dan penggambar kecil menampilkannya dalam 66 KB. Ia berjalan di simulator Panic, belum di Playdate sungguhan ([contoh](../../examples/playdate/README.md)).
- **Game Boy Advance:** dengan cara yang sama, dalam 91 KB pada 60 frame per detik. Emulator memainkannya setiap malam, belum konsol sungguhan ([contoh](../../examples/gba/README.md)).
- **Analogue Pocket:** dengan cara yang sama, 320 kali 240 dalam warna 16-bit, di openfpgaOS. Emulator memainkannya setiap malam, belum Pocket sungguhan ([contoh](../../examples/pocket/README.md)).
- **ESP32-C3:** layar sentuh pada cip dengan memori 400 KB dan tanpa sistem operasi, dengan cara yang sama, sekitar 125 KB. Ia berjalan setiap malam di emulator Espressif, belum di ESP32-C3 sungguhan ([contoh](../../examples/esp32/README.md)).
- **ESP32:** termostat yang sama di papan sungguhan, ESP32-2432S028R alias "layar kuning murah", sejak 29 Desember 2026. Seluruh layar sentuhnya yang berukuran 320 kali 240 bisa digambar ulang 61 kali per detik, dalam warna 16-bit ([dijalankan di apa, dan apa yang diukur](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** dengan cara yang sama, dalam kurang dari 64 KB, 29 di antaranya Ruin, di layar tancap dengan empat tombol. Emulator chipnya menjalankannya pada setiap perubahan, dan ia belum berjalan di Pico sungguhan ([contoh](../../examples/pico/README.md)).
- **Flipper Zero:** permainan dadu di 128 kali 64 piksel yang hanya menyala atau mati, dibuat dengan cara yang sama dalam 72 KB. Emulator memainkannya setiap malam, belum alat sungguhan ([contoh](../../examples/flipper/README.md)).
- **TI-89:** tabel periodik di kalkulator grafik dari tahun 1998, dibuat dengan cara yang sama untuk prosesor 68000 dan memori 256 KB miliknya. Emulator menjalankannya setiap malam, belum kalkulator sungguhan ([contoh](../../examples/calculator/README.md)).
- **NumWorks:** nilai yang kamu perlukan di ujian akhir, di kalkulator grafik berlayar warna, dibuat dengan cara yang sama dalam 66 KB. Simulator NumWorks sendiri menjalankannya setiap malam, belum kalkulator sungguhan ([contoh](../../examples/numworks/README.md)).
- **Kertas elektronik:** dasbor rumah di panel 7,5 inci, dengan cara yang sama, untuk ESP32-C3 bertenaga baterai yang tidur di antara penyegaran. Ruin menggambar dengan tinta panel yang hanya beberapa dan hanya menyegarkan yang berubah. Ia berjalan di simulator, belum di panel sungguhan ([contoh](../../examples/epaper/README.md), [caranya](../../docs/guide.md#electronic-paper)).
- **E-reader:** aplikasi membaca untuk reMarkable dan Kobo yang lebih baru, yang halamannya berganti dalam satu penyegaran tanpa kedipan dan tombolnya lebih dulu menjawab dalam hitam putih. Ia berjalan di reMarkable 2 yang diemulasikan dengan sistem buatan pabriknya, belum di alat sungguhan. Untuk Kobo baru dikompilasi saja, karena tidak ada emulatornya ([contoh](../../examples/ereader/README.md)).
- **Kertas elektronik yang bergerak:** daftar belanja untuk M5Stack PaperS3 yang bergulir di bawah jarimu dan terus meluncur. Programnya menggerakkan panel sendiri, jadi setiap titik tinta bisa berbalik di mana pun ia berada, tanpa menunggu penyegaran. Ia berjalan di panel simulasi, belum di yang sungguhan ([contoh](../../examples/papers3/README.md)).
- **Pebble Time 2:** aplikasi jam tangan dengan cara yang sama, dengan sentuhan, dalam 57 KB. Ia berjalan di emulator Pebble, belum di jam tangan ([contoh](../../examples/pebble/README.md)).
- **Apple Watch:** halaman di aplikasi SwiftUI, digambar di CPU karena Apple Watch tidak memberi aplikasi akses ke Metal, dan digulir dengan crown. Ia sudah berjalan di simulator Apple, belum di jam tangan ([contoh](../../examples/apple-watch/README.md)).
- **Android TV dan Google TV:** aplikasi yang menampilkan apa yang bisa ditonton dan memutarnya, dengan remote. Ia berjalan setiap malam di emulator TV Google, belum di TV sungguhan ([contoh](../../examples/tv/README.md), [caranya](../../docs/guide.md#a-tv)).
- **Apple TV:** aplikasi yang sama, dengan tombol remote, serta dengan usapan, jentikan, dan gerakan melingkar di permukaan sentuhnya. Tombolnya ditekan setiap malam di simulator Apple, tempat CPU yang menggambarnya. Menggambar dengan GPU Apple TV dan mengusap di remote sungguhan masih perlu dicoba ([contoh](../../examples/tv/README.md#on-an-apple-tv)).
- **Platform:** CI menguji Ruin di Windows (x86-64 dan ARM), macOS (Apple silicon dan Intel), Linux (x86-64 serta ARM 64-bit dan 32-bit, glibc dan musl), dan web. Setiap malam CI juga menjalankan aplikasi di simulator iPhone dan Apple TV serta di emulator jam tangan, mobil, dan TV Android. Di Linux RISC-V dan FreeBSD, CI hanya memeriksa apakah Ruin bisa dikompilasi. Ruin bisa menggambar seluruh aplikasi di [Android](../../examples/android/README.md) dan [iPhone](../../examples/ios/README.md) dengan tampilan khas ponselnya, serta di [jam tangan Wear OS](../../examples/wear/README.md) dan [layar mobil](../../examples/car/README.md). Aplikasi iPhone juga terbuka di iPad, dan di jendela pada [Apple Vision Pro](../../docs/guide.md#an-ios-app): di sana ia sudah berjalan di simulator Apple, belum di perangkat sungguhan.
- **HarmonyOS:** aplikasi dari jenis milik sistem itu sendiri, tanpa Android sama sekali: halamannya menerima sentuhan, serta memakai papan ketik ponsel, font, emoji, dan mode gelapnya. Ia berjalan di emulator OpenHarmony, sistem sumber terbuka di balik HarmonyOS, dan belum pernah berjalan di ponsel Huawei ([contoh](../../examples/harmony/README.md)).
- **Web:** renderer yang sama sebagai WebAssembly, di WebGPU atau WebGL 2, atau di CPU kalau keduanya tidak ada ([playground](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** kasir untuk lapak pasar di ponsel murah bertombol, yang aplikasinya berjalan di browser pada server yang mengirimi ponsel apa yang harus digambar. Ruin memegang halaman dan tombolnya sebagai WebAssembly, lalu teks dan kotak milik browser itu sendiri yang menampilkannya, pada 240 kali 320 dan 128 kali 160. Ia berjalan di Chrome yang diatur seperti ponsel itu, belum di Cloud Phone ([contoh](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md) memandu langkah demi langkah memasang Ruin di engine-mu sendiri, dan [`docs/input.md`](../../docs/input.md) menjelaskan cara menyambungkan inputnya.

Di lima engine, dengan Ruin menggambar halamannya dan game mengerjakan sisanya:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, di atas templat Third Person</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, di atas Boat Attack</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, di atas demo Third Person Shooter</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, di atas Alien Cake Addict</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, halamannya berdiri di dalam dunia, di belakang model tata surya yang dilacaknya</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
<b>Lumina</b> lagi, dengan HUD dan menu jeda sebuah game kecil</td></tr>
</table>

Empat demo pertama adalah milik pembuatnya masing-masing. README setiap contoh menyebutkan milik siapa, dengan lisensi apa, dan bagaimana halamannya diletakkan di atasnya.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Kontrol skeuomorfik dari mesh game-mu

Kontrol sebuah halaman tidak harus berada di halamannya. Di [Cold Berth](../../examples/unreal/README.md#cold-berth), contoh Unreal kami, tokonya adalah hologram, dan dua kontrolnya adalah benda di atas konter: tuas yang meredupkannya, dan tombol besar untuk membeli.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

Tuas dan tombol itu adalah mesh Unreal sendiri, dengan cahaya dan bayangan Unreal. Di HTML tokonya, keduanya juga slider biasa dan tombol biasa:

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

- **Ruin memegang kontrolnya.** `appearance: host(...)` memberitahunya supaya tidak menggambar apa pun di sana. Ruin tetap menyimpan nilai slider, menangani hover, penekanan, fokus, mouse, dan gamepad, serta memanggil game saat tombolnya ditekan.
- **Unreal memegang bendanya.** Tuasnya berayun saat nilai slider berubah, dan mouse bisa langsung memegang mesh-nya.
- **CSS memegang rasanya.** Seberapa cepat tombolnya masuk, dan bagaimana ia menyala saat difokus, ditekan, atau terlalu mahal, adalah properti kustom dengan transisi, yang dibaca Unreal selagi berubah.

Lampu di sepanjang tulang punggung sang pilot bekerja dengan cara yang sama: mesh pada bajunya, dinyalakan oleh halaman yang menampilkan nyawanya. [Membuatnya sendiri](../../examples/unreal/README.md#controls-the-game-draws) hanya butuh satu komponen dan beberapa baris C++, dan [engine mana pun](../../docs/engines.md#controls-the-engine-draws) bisa melakukan hal yang sama dengan API Ruin.

<a id="on-devices-large-and-small"></a>

## Di perangkat besar dan kecil

Yang mungil-mungil, ponsel, jam tangan, mobil, TV, e-reader, headset, dan kacamata, masing-masing direkam di emulator atau simulatornya, atau di Chrome sesuai ukurannya untuk kacamata Meta dan Cloud Phone:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Konsol genggam retro Linux</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Kertas elektronik</b></td>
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
<b>Ponsel Linux</b></td>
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
<b>Android TV dan Google TV</b>, dan aplikasi yang sama berjalan di Apple TV</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, membuka contoh iPhone apa adanya</td>
</tr>
</table>

Dan di terminal, mula-mula sebagai teks, lalu sebagai piksel, yang bisa ditampilkan sebagian terminal. Programnya boleh berada di mesin lain, lewat SSH:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

Dan di Linux tanpa desktop sama sekali, dengan seluruh layar, papan ketik, dan mouse milik halaman:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Untuk memulai aplikasimu sendiri:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitpost

Tak seorang pun butuh semua ini. Meski begitu, masing-masing tetap berawal dari halaman HTML dan CSS, dan tak ada yang cuma mock-up di sini.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>Bos yang kamu kalahkan di pengaturannya sendiri</b>: kamu adalah penunjuk mouse, dan si raksasa adalah jendela preferensi yang punya lengan. Panjat dia, hapus centang <code>Armor</code>, dan setel <code>Target</code> ke <code>Itself</code>. Dia melawan dengan mengguncang diri untuk membatalkan, tetapi setelah tiga pukulannya sendiri kamu boleh menarik <code>Size</code> miliknya turun sampai kira-kira sebesar kamu. Setiap kontrol di tubuhnya berfungsi, di Unreal Engine 5, dan yang bermain adalah bot. Ini proyek sampingan yang seru, dan tidak ada unduhannya.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>Menu simpan yang bisa bikin jari kakimu tersandung</b>: pemutar kaset, kaset, dan pembuat labelnya adalah halaman web, dan Unreal menjadikan setiap tombol, huruf, dan gulungan di atasnya benda padat yang kena cahaya. Setebal apa sebuah tombol dan sedalam apa ia turun adalah properti kustom, <code>--depth</code> dan <code>--lift</code>, dan menekannya cukup <code>:active</code> biasa. Ketik CSS lain di kartunya, dan tombolnya berubah selagi kamu mengetik. Ya, kamu harus memutar balik kasetnya (<a href="../../examples/unreal/README.md#magpie">contohnya</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40.000 kunang-kunang, satu menu</b>: halamannya punya tombol, penggeser, dan gaya hover seperti halaman lain, dan ia tidak pernah digambar, sebagai gambar pun tidak. Unreal bertanya kepada Ruin di mana huruf dan garisnya, lalu setiap kunang-kunang terbang ke tempatnya sendiri di salah satunya (<a href="../../examples/unreal/README.md#fireflies">contohnya</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ langsung</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>Flexbox di TI-89</b>, kalkulator grafik dari tahun 1998. Satu tombol butuh 1,2 detik. Pelajaran kimia lebih lama lagi.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>Satu halaman di balik lima belas tombol</b>: sebagian orang melihat Stream Deck. Kami melihat monitor sangat kecil di balik jeruji.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>CSS 3D tanpa kacamata</b>: saat penggeser Nintendo 3DS dinaikkan, yang kamu pilih berdiri di depan pelabuhan.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Gulir mulus di kertas elektronik</b>, yang sebenarnya lebih suka diam. Programnya sendiri yang mendorong setiap titik tinta.</td></tr>
</table>

Empat yang terakhir sejauh ini baru berjalan di emulator dan simulator, serta di Stream Deck virtual yang dikira asli oleh Linux. Kamu punya salah satunya? [Ceritakan hasilnya](#tried-by-humans). Dan kalau kamu pernah merusak sesuatu yang lebih parah, [tunjukkan kepada kami di Discord](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## UI untuk semua orang

Menu yang tidak bisa dibaca, dijangkau, atau didengar seseorang adalah pintu yang terkunci. Inilah yang membukanya hari ini, masing-masing dengan tes di belakangnya, dan yang belum.

- 🔊 **Pembaca layar.** Setiap halaman mengatakan apa isinya: nama, peran, nilai, tabel, dan apa yang baru saja berubah. Tes mencari semuanya di pohon aksesibilitas milik Chrome sendiri, dan memeriksa apa yang diberitahukan kepada Unity, Unreal, dan Bevy. Orca, pembaca layar sungguhan, sudah membacakan halaman di jendela Ruin di Linux dan di Chrome.
- ⌨️ **Tidak perlu mouse.** Tab, tombol panah, atau gamepad berpindah dari kontrol ke kontrol, dan pemain yang berbagi layar masing-masing punya fokusnya sendiri.
- 🌍 **Bahasa para pemainmu.** `{t('menu.start')}` di halaman meminta kata-katanya dari kodemu, dan halaman berganti bahasa selagi berjalan. Halaman yang sama bisa dari kanan ke kiri, barisnya bisa tegak, dan teksnya bisa mengecil supaya terjemahan yang lebih panjang muat. [Caranya](../../docs/localization.md)
- 🎚️ **Pengaturan pemain sendiri.** Orang yang meminta sistemnya mengurangi gerakan atau menambah kontras didengarkan, seperti di browser: `@media (prefers-reduced-motion: reduce)` berfungsi di jendela Ruin dan di web. Jendelanya juga tahu ukuran teks yang mereka mau.
- 🔎 **Pemeriksaan sebelum rilis.** `ruin check --access` menemukan kontrol tanpa nama, teks yang terlalu pudar, dan tombol yang terlalu kecil.

**Belum ada:** pembaca layar di macroquad, Lumina, plugin audio, dan konsol, bentuk jamak dan tanggal dalam terjemahan, pergantian baris di antara kata dalam bahasa Thai, Lao, Khmer, dan Burma, serta tema kontras Windows.

**Belum dicoba:** Orca satu-satunya pembaca layar yang sudah kami dengarkan. Pembaca layar di Godot juga diberi tahu isi halaman, tetapi belum ada tes yang membacanya di sana. Kalau kamu memakai NVDA, Narator, VoiceOver, TalkBack, sakelar, atau layar braille, [ceritakan hasilnya](#tried-by-humans). Kami lebih suka mendengar bahwa hasilnya buruk daripada menebak bahwa hasilnya bagus.

<a id="tried-by-humans"></a>

## Dicoba manusia

Tes memberi tahu kita bahwa Ruin berjalan di suatu tempat, tapi bukan apakah ia benar-benar bagus di sana. Jadi manusialah yang menilainya. Pernah memakainya di salah satu tempat ini? Klik kata-kata biru di bawahnya dan ceritakan hasilnya. Bintang suatu tempat membuka ulasannya:

<table>
<tr>
<td rowspan="2"><b>🖥️ Komputer</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Linux tanpa desktop<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Ponsel dan tablet</b></td>
<td nowrap>Aplikasi Android<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>Aplikasi iPhone atau iPad<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Ponsel Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Aplikasi HarmonyOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 Web</b></td>
<td nowrap>Browser di komputer<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Browser di ponsel atau tablet<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Game engine</b></td>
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
<td nowrap>Engine buatanmu sendiri<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Bahasa lain</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua atau LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>C# tanpa engine<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 Di dalam program lain</b></td>
<td nowrap>Plugin audio<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>Overlay di OBS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 TV</b></td>
<td nowrap>Android TV atau Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 E-reader</b></td>
<td nowrap>reMarkable atau Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Jam tangan dan mobil</b></td>
<td nowrap>Jam tangan Wear OS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Mobil Android Automotive<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Headset</b></td>
<td nowrap>Browser di headset VR<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Kacamata pintar</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 Konsol genggam</b></td>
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
<td nowrap>Konsol genggam retro Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Yang mungil-mungil</b></td>
<td nowrap>Perangkat Linux tertanam<br>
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
<td nowrap>Kertas elektronik<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (belum di yang sungguhan) berarti di sana Ruin, kalaupun pernah, baru berjalan di emulator, simulator, atau mesin virtual. Orang pertama yang menilainya di sana akan mengubah itu.

Satu penilaian per akun untuk setiap tempat, yang terbaru, dan berlaku enam bulan. Baca [apa kata orang](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating), baik maupun buruk, atau [tabel yang sama dalam kata-kata](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md).

<a id="fast-and-measured"></a>

## Cepat, dan terukur

Berapa lama sampai satu frame selesai digambar? Dalam **mode CPU**, CI menjalankan semua adegan di satu mesin Linux yang sama untuk setiap rilis. Ruin dan ThorVG menggambar langsung di CPU. Dear ImGui, egui, dan RmlUi memakai driver grafis perangkat lunak di CPU itu. ThorVG menggambar tata letak yang ditempatkan dengan tangan. CPU runner bisa berganti dari rilis ke rilis.

Setiap sel menampilkan median terbaru dalam mikrodetik dan berapa lama waktunya dibandingkan dengan yang tercepat di baris itu. **1× paling cepat. 2× butuh waktu dua kali lipat.** Warna angka pengalinya berubah dari hijau ke kuning seiring melebarnya selisih. Garis di bawahnya mengikuti pustaka itu dari rilis ke rilis. Turun berarti lebih cepat. Tanda hubung berarti tidak ada hasil.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Pilih **Version** di [riwayat kinerja](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) untuk mencari sebuah rilis, atau **Hardware** untuk membandingkan rilis di satu konfigurasi. Lihat juga [bagaimana setiap adegan diukur](../../bench/README.md#completed-rendering-and-the-software-fallback) dan [waktu CPU untuk menyiapkan satu frame](../../bench/README.md#frame-preparation).

**Mode GPU segera hadir.** Kami belum merakit [PC Linux untuk profiling](../../bench/README.md#gpu-mode). Waktu untuk memperbarui dan menggambar satu frame di luar layar akan kami ukur terpisah dari berapa lama kamu menunggu sampai melihat perubahan [di layar](../../bench/README.md#comparing-pages-on-screen).

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Standar web

Para pembuat browser berbagi satu set tes untuk standar web, [web-platform-tests](https://github.com/web-platform-tests/wpt). Ruin menjalankan tes CSS-nya yang tidak butuh JavaScript: masing-masing memeriksa apakah sebuah halaman tampil persis, sampai piksel terakhir, seperti halaman kedua yang ditulis dengan CSS lebih sederhana. Pada 30 Desember 2026, Ruin lulus **15.735 dari 21.317**, yaitu 74%: flexbox 815 dari 933, latar 394 dari 487, dan grid 1.350 dari 1.678. Tesnya mencakup seluruh CSS, termasuk hal yang tidak dimiliki Ruin, seperti pemisah halaman.

[Hasil per bidang CSS](https://azazel-labs.github.io/Ruin/conform/#standards) berasal dari pengujian baru setiap kali `main` berubah, dan pemeriksaan malam gagal kalau tes yang tadinya lulus berhenti lulus.

[Laporan kompatibilitas](https://azazel-labs.github.io/Ruin/conform/#compatibility) mendaftar setiap properti, selektor, at-rule, dan fungsi CSS yang ditetapkan W3C, serta apakah Ruin dan semua browser besar mendukungnya.

<a id="learn-more"></a>

## Selengkapnya

- [Memulai](../../docs/start.md): dari folder kosong sampai jendela dengan UI yang berfungsi, dan cara menulis mana yang sebaiknya dipilih.
- [Dokumentasi API](https://docs.rs/ruin): setiap tipe dan metode Rust, dengan contoh.
- [Semua dokumentasi](../../docs/README.md), menurut topik.
- [Memakai Ruin](../../docs/guide.md): API Rust, mode langsung, widget, pengikatan data, efek, penyematan dari C, dan alat pengembang.
- [Rancangan](../../docs/design.md): rencananya, bagian CSS yang didukung, dan apa yang sekarang masih berbeda dari browser.
- [Engine](../../docs/engines.md), [halaman di dunia 3D](../../docs/world.md), [input](../../docs/input.md), [thread dan job](../../docs/jobs.md), [inspektor](../../docs/inspector.md), dan [pelokalan](../../docs/localization.md).
- [Catatan perubahan](../../CHANGELOG.md).
- [Berkontribusi](../../CONTRIBUTING.md), dan [melaporkan masalah keamanan](../../SECURITY.md) secara pribadi.
- Ada pertanyaan, ide, atau sesuatu yang kamu buat? [Mampir dan sapa kami di Discord](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Lisensi

[MIT-0](../../LICENSE): pakai untuk apa saja, tanpa perlu mencantumkan nama. Kalau tetap ingin mencantumkan Ruin di kredit game-mu, [press kit](https://azazel-labs.github.io/Ruin/press/) punya logonya dan teks yang tinggal ditempel.

Font Inter bawaan memakai SIL Open Font License ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), begitu juga STIX Two Math yang dipakai untuk matematika ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). Halaman tes tata letaknya milik Taffy, di bawah lisensi MIT Taffy ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)); font Ahem yang dipakainya berada di domain publik ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). Selebihnya tercantum di [Notices.md](../../Notices.md).
