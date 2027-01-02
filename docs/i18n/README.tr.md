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
  <b>Türkçe</b> ·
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

> Bu sayfa, [İngilizce README](../../README.md) dosyasının 2027-01-01 tarihli hâlinin makine çevirisidir. Farklılık varsa İngilizcesi geçerlidir. Hata mı gördünüz? [Bize bildirin](https://github.com/Azazel-Labs/Ruin/issues) ya da bu sayfayı düzeltin.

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

<h3 align="center">Oyunlar, uygulamalar ve cihazlar için UI. GPU, CPU, tinyU. Yalnızca değişen yer yeniden çizilir. Web yazar gibi, imgui ile ya da (aşağı yukarı) Slate ile yazar gibi yazın. Oyunun iş parçacığında ya da ana iş parçacığında çalışması gerekmez, onu GPU çizer, elinizde bir tek CPU varsa CPU çizer, ve deli gibi hızlıdır.</h3>

<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/playground/"><b>Tarayıcınızda deneyin</b></a> ·
  <a href="#how-it-works-by-a-button">Nasıl çalışır, filmi</a> ·
  <a href="#see-it-in-action">İş başında görün</a> ·
  <a href="#write-it-your-way">Kendi tarzınızda yazın</a> ·
  <a href="#put-it-in-your-engine">Motorunuza ekleyin</a> ·
  <a href="#ui-for-everybody">Herkes için arayüz</a> ·
  <a href="#tried-by-humans">İnsanlar denedi</a> ·
  <a href="#fast-and-measured">Hızlı</a> ·
  <a href="#web-standards">Web standartları</a> ·
  <a href="https://azazel-labs.github.io/Ruin/press/">Basın kiti</a>
</p>

**Ruin**, oyunlar ve uygulamalar için bir UI sistemidir. HTML ve CSS yazarsınız, ya da anlık modda (immediate mode) Rust, ya da kalıcı widget’lar, ya da üçünü birden tek sayfada. Ruin sayfayı CSS kurallarına göre yerleştirir, GPU’da çizer ve ondan sonra yalnızca değişikliğin gerektirdiği işi yapar: imleç üzerine gelince tek bir düğme yeniden boyanır, bir sayaç tek bir metin satırını yeniden dizer, hiçbir şeyin değişmediği bir kare ise mikrosaniyenin çok küçük bir kısmına mal olur.

Neyi yapamadığını da size açıkça söyler. Yok saydığı her özellik ve okuyamadığı her değer; satırı, sütunu ve düzeltmesi olan bir tanı iletisidir. Yani siz (ya da [kodlama ajanınız](../../llms.txt)) neyin çalıştığını tahmin ederek değil, size söylendiği için öğrenirsiniz.

<a id="who-and-why"></a>

## Kim ve neden???

Selam, ben [Nick](https://www.nickdarnell.com/), insanım ve UI’ınızı *mahvetmek* istiyorum (İngilizcesi: ruin). Yaklaşık 20 yıldır oyun sektöründe yazılım yazıyorum (ellerimle). Bu sürenin çoğu UI yazarak geçti, hem de çok ama çok UI. En az on yılını Epic Games’te geçirdim, bunun da epeyce bir kısmında Slate üzerinde çalıştım ve UMG’yi yarattım. Bakın, oyun gibi karmaşık bir proje yaptıysanız sonunda elinizde en az iki UI sistemi olur. Unreal’da Slate + SlateIM + UMG, Canvas UI, Motion Graphics ve bir WebView var. Bu bir sürü farklı UI sistemi demek. Çoğu oyun, oyun içi UI için ne kullanıyorsa onunla, bir de hata ayıklama ya da editör UI’ı için dear imgui ile kalır. Uygulamalarda hikâye benzer ama farklı: her yerde çalışsın, yerli gibi hissettirsin.

Bu proje için birkaç prototip yaptım ve [Glyphux](https://github.com/Azazel-Labs/Glyphux) gibi daha küçük bazı parçaları sakladım, ama sonunda stil için temel olarak HTML/CSS kullanmaya karar verdim. Genişletilebilir ve kabul edelim, web’deki bütün bilgiyi görsel olarak aktarmanın bir yolunu bulmak için ona harcanan insan emeği ve tartışma neredeyse başka hiçbir şeye harcanmadı. Başka her şey, bunun daha kötü ve daha dayatmacı bir sürümü olurdu.

Ama tasarımı YALNIZCA bir webview ya da libRocket tarzı bir şey olarak bıraksaydım, bu da eninde sonunda yanına başka işler için başka bir UI sistemi koymanız gereken bir UI motoru daha olurdu.

İşte buradayız. Oyununuz ya da uygulamanız için ihtiyaç duyacağınız son UI sistemini yapmaya çalışacağım. Hata ayıklama UI’ı mı lazım? O iş bende. 3B mini haritalar mı? O iş bende. Havalı, stilize bir UI mı? O iş bende. Çok taşınabilir mi olsun? O iş bende. Hızlı mı? O iş bende. Dünyanın bütün dillerinde mi çalışsın? O iş bende. Güçlü yerleşik hata ayıklama araçları, widget yansıtıcıları, stil hata ayıklayıcıları, kareleri incelemek için zaman çizelgesi kaydediciler mi istiyorsunuz? O iş bende. Gömülü cihaz UI’ı mı? E-kitap okuyucu mu? VR mı? Araba UI’ı mı? O iş bende.

Gelin, bana katılın, UI’ı sonsuza dek *mahvedelim*.

Durun, bir tane daha: Onu UI’da düzeltmeyin, *Ruin* it.

**Yenilikler**, resimlerle. En yeni üçü ve [bütün sürüm notları](https://azazel-labs.github.io/Ruin/notes/).

<!-- The site makes these three from the newest release notes (scripts/menu.py), so nobody changes them here. -->
<p align="center">
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/1/"><img alt="The newest release notes" src="https://azazel-labs.github.io/Ruin/notes/newest/1.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/2/"><img alt="The release notes before those" src="https://azazel-labs.github.io/Ruin/notes/newest/2.svg" width="32%"></a>
  <a href="https://azazel-labs.github.io/Ruin/notes/newest/3/"><img alt="The release notes before those two" src="https://azazel-labs.github.io/Ruin/notes/newest/3.svg" width="32%"></a>
</p>

<a id="why-ruin"></a>

## Neden Ruin

HUD, hata ayıklama panelleri, editör ve uygulama için tek bir UI sistemi, ürününüzü nerede yayımlıyorsanız orada:

| | Nerede çalışır |
|---|---|
| 🖥️ **Bilgisayarlar** | Windows, macOS ve Linux, ayrıca kiosklar ve kurulum programları için [hiç masaüstü olmayan Linux](../../examples/installer/README.md) |
| 📱 **Telefonlar ve tabletler** | [Android](../../docs/guide.md#an-android-app) ve [iOS](../../docs/guide.md#an-ios-app), sistemin kendi klavyesi, panosu, yazı tipleri ve metin boyutuyla; [HarmonyOS](../../examples/harmony/README.md), şimdilik pano dışında hepsiyle; bir de Phosh ya da Plasma Mobile kullanan, [doğrudan Linux çalıştıran telefonlar](../../examples/linux-phone/README.md) |
| 🌐 **Web** | [WebAssembly](https://azazel-labs.github.io/Ruin/playground/), WebGPU ya da WebGL 2 üzerinde, ikisi de yoksa CPU’da; bir de uygulamalarını Cloud Phone’un sunucularından alan [tuşlu telefonlar](../../examples/cloud-phone/README.md) |
| 🎮 **Oyun motorları** | [Unreal](../../examples/unreal/README.md), [Unity](../../examples/unity/README.md), [Godot](../../examples/godot/README.md), [Bevy](../../examples/bevy/README.md), [Lumina](../../examples/lumina/README.md), [macroquad](../../examples/macroquad/README.md) ya da [kendi motorunuz](../../docs/engines.md), Rust’tan veya C’den |
| 📺 **Televizyonlar** | [Android TV, Google TV](../../examples/tv/README.md) ve [Apple TV](../../examples/tv/README.md#on-an-apple-tv), koltuktan, kumandayla |
| 📖 **E-okuyucular** | [reMarkable ve Kobo](../../examples/ereader/README.md), dokunarak, mürekkeplerinin 16 gri tonunda |
| ⌚ **Saatler ve arabalar** | [Wear OS](../../examples/wear/README.md), [Apple Watch](../../examples/apple-watch/README.md) ve [Android Automotive](../../examples/car/README.md), dokunarak, kurma koluyla ya da arabanın kendi düğmesiyle |
| 🥽 **Başlıklar** | [Tarayıcıda VR](../../docs/guide.md#in-a-headset), kumandayla, elle ya da başı çevirerek, ve [Apple Vision Pro](../../examples/ios/README.md#on-an-apple-vision-pro) üzerinde bir pencerede iPad uygulaması, gözle ve parmak kıstırarak |
| 👓 **Akıllı gözlükler** | [Meta Ray-Ban Display ve Even Realities G2](../../examples/glasses/README.md), arkasında hiçbir şey olmayan ince ışık çizgileriyle, kaydırarak ve parmakları birleştirerek ya da dokunarak |
| 🎹 **Ses eklentileri** | [VST3 ve CLAP](../../examples/audio-plugin/README.md), müzik programının kendi penceresinde, eklentinin parametrelerine bağlı düğmelerle |
| 📟 **Terminaller** | [Karakterlerle](../../examples/terminal/README.md), ya da terminal görüntü gösterebiliyorsa gerçek piksellerle, SSH üzerinden de |
| 👾 **El konsolları** | [Nintendo DS](../../examples/nds/README.md), her ekranda bir sayfa ve bir kalemle; [Nintendo 3DS](../../examples/3ds/README.md), üsttekinde gerçek derinlikle; [PS Vita](../../examples/vita/README.md), dokunarak ve düğmelerle; [PSP](../../examples/psp/README.md); bir de [Anbernic’inkiler ve Linux çalıştıran diğerleri](../../examples/handheld/README.md), kendi düğmeleriyle, masaüstü ve GPU olmadan |
| 🎛️ **Stream Deck** | [Bütün tuşlarının arkasında tek bir sayfa](../../examples/streamdeck/README.md): üzerindekiler tuştan tuşa sürer, USB’den yalnızca değişen yer gönderilir |
| 🕹️ **Minik şeyler** | [Playdate](../../examples/playdate/README.md), [Game Boy Advance](../../examples/gba/README.md), [Analogue Pocket](../../examples/pocket/README.md), [ESP32](../../examples/esp32/README.md), [Raspberry Pi Pico](../../examples/pico/README.md), [Flipper Zero](../../examples/flipper/README.md), [Pebble](../../examples/pebble/README.md), [TI-89](../../examples/calculator/README.md), [NumWorks](../../examples/numworks/README.md) ve elektronik kâğıt, [pille uykuda](../../examples/epaper/README.md) ya da [parmağın altında](../../examples/papers3/README.md): sayfa önceden derlenir ve programın tamamı 46 ile 240 KB arasındadır |

Telefon uygulamaları, televizyonlar, e-okuyucular, saatler, arabalar, başlıklar, akıllı gözlükler, el konsolları, Stream Deck ve minik şeyler şimdiye kadar yalnızca emülatör ve simülatörlerde çalıştı, tuşlu telefonlar ise yalnızca öyle ayarlanmış bir tarayıcıda; gerçek bir oyun kolunu ya da Steam Deck’i de henüz kimse denemedi. Sizde var mı? [Nasıl gittiğini anlatın](#tried-by-humans).

- ✍️ **Yazmanın üç yolu, dilediğiniz gibi karışık.** Ekranlar ve menüler için HTML ve CSS, hata ayıklama panelleri ve araçlar için anlık mod, uygulamalar için de derlemede denetlenen `ui!` makrosuyla kalıcı widget’lar.
- 🔗 **Kodunuzu çağıran işaretleme.** `{money(gold)}` bir değer gösterir, `{if ready}…{/if}` neyin görüneceğini seçer, `on:activated="{buy(item.id)}"` ise işleyicinizi çağırır; Rust, C, C#, Lua, Python, Godot ya da bir betikte ([nasıl](../../docs/binding.md)).
- 📐 **Web’in kendi standartlarına göre yerleşim.** Flexbox, grid, float, konumlandırma ve satır içi metin, tarayıcı üreticilerinin paylaştığı testlerle sınanır. Ruin, JavaScript gerektirmeyen 21.317 CSS testinin neredeyse dörtte üçünü geçiyor ([neleri kapsıyorlar](#web-standards)).
- ⚡ **Hızlı, hem de her karede.** Yalnızca değişikliğin ulaştığı yerin stili, yerleşimi ya da boyası yenilenir. Geçişler, anahtar kareler ve 3B dönüşler GPU’nun saatiyle işler, hiçbir şey yeniden yerleştirilmez. Hiçbir şeyin değişmediği bir kare bir mikrosaniyeden az sürer.
- 🎮 **Oyunlar için yapıldı.** Ruin’in kendi penceresi [oyun kollarını okur](../../docs/guide.md#gamepads-in-the-window), sayfalar da oyuncunun elindekinin [düğmelerini](../../docs/input.md#pictures-of-the-buttons) gösterir. Bölünmüş ekranda her oyuncunun kendi metin imleci ve kendi ekran klavyesi olur, `ruin check --deck` ise Steam Deck için fazla küçük metinleri bulur. Motorunuzda Ruin, sizin iş sisteminizi ve sizin çizicinizi kullanabilir.
- 🛰️ **Dünyanın içinde duran UI.** [macroquad dışında yukarıdaki her motorda](../../docs/world.md) bir sayfa 3B sahnede asılı durabilir, arada bir doku olmadan doğrudan sahnenin karesine çizilir: her mesafeden keskin, okuyanın çevresinde kıvrılmış, katmanları öne çıkmış ve oyunun nesneleri önünde. Unreal’da kolu ya da göstergesi [oradaki gerçek bir nesne](../../examples/unreal/README.md#controls-the-game-draws) olabilir: [Cold Berth](../../examples/unreal/README.md#cold-berth), başka HUD’ı olmayan bir oyundur.
- 🏠 **Her sistemde kendi evinde.** Tek bir stil, `ruin:native`, nerede çalışıyorsa ona göre Windows 11, macOS, GNOME, KDE, iOS ya da Android gibi görünür ve kullanıcının koyu modunu izler. Ekran okuyucular sayfayı bilgisayarlarda Ruin’in penceresinde, ayrıca web’de okur. Ya da sistemi boş verin, hiçbir şeye benzemeyen bir görünüm verin.
- 🔌 **GPU gerekmez.** Ruin’in CPU çizicisi aynı sayfaları çizer ve GPU’nunki gibi yalnızca değişeni yeniden çizer. GPU kodu olmadan derlendiğinde gömülü Linux cihazlarına da uyar: kiosklar, kontrol panelleri, küçük kartlar.
- 🌍 **Gerçek metin.** Doğru dizilen metin, aynı stil sayfasından sağdan sola sayfalar, renkli emoji, matematik, her ölçekte keskin kalan MSDF metin ve her dilde kutusuna sığmak için küçülen ya da büyüyen metin.
- ✨ **Güzel şeyler.** Arka plan bulanıklığı, filtreler, 3B dönüşümler ve 3B görünümler, görselli kenarlıklar, SVG, Lottie, gradyanlar, Rust’ta yazılıp CSS’ten ayarlanan özel GPU efektleri, yanaştırılabilir paneller, 100.000 satırlık sanallaştırılmış tablolar ve sürükle bırak.
- 🔍 **Yerleşik denetleyici ve kare hata ayıklayıcısı.** Bir Ruin penceresinde ya da yukarıdaki motorların herhangi birinde oyununuzun içinde Ctrl+Shift+W tuşlarına basın, bir öğe seçin ve stillerini, animasyonlarını ve onu oluşturan işaretleme ya da kod satırını görün. Bir takılmanın çevresindeki kareleri kaydedip geriye doğru adımlayarak her birinin neye mal olduğunu görün, ya da birini yakalayıp çizim çizim oynatın. Küçük bir performans göstergesi son 120 kareyi gösterir ve son yeniden kurulumun arkasındaki öğeyi söyler, `ruin capture` ise kaydedilmiş bir kareyi ya da kaydı sonradan okur ([nasıl](../../docs/inspector.md)).

<a id="how-it-works-by-a-button"></a>

## Nasıl çalışır, bir düğmenin ağzından

<a href="https://azazel-labs.github.io/Ruin/film/#lang=tr"><img src="../../docs/readme/film.webp" width="100%" alt="A film in a player with a seek bar. Its cover reads The secret life of a button, over a red Play button with eyes and legs that hops. Then moments of it: a button hatches from an egg labeled with its HTML, bare buttons on a tree are dressed by a style rule, four buttons spread out evenly in a row, a line of them waits to be painted in order, a letter is made of distances, a mouse, a key and a gamepad each send the button a letter, and a sunset closes over the word Ruin"></a>

[**▶ Filmi oynatın**](https://azazel-labs.github.io/Ruin/film/#lang=tr): bir düğmenin işaretlemeden piksellere nasıl geldiğine ve bir tıklamanın sayfaya nasıl geri döndüğüne dair yirmi dokuz dakika. Bu bir video değil. Siz izlerken her kareyi Ruin çizer; film, anlatıcısı, sesleri ve oynatıcı, başka hiçbir dosyaya ihtiyaç duymayan [tek bir HTML dosyasıdır](../../examples/film/player).

<a id="see-it-in-action"></a>

## İş başında görün

Aşağıdaki her klipte çizen Ruin’dir: bir kullanıcının yapacağı gibi imleçle, tuşlarla ve yazarak kullanılan bir sayfa ya da Rust uygulaması, kare kare kaydedilmiştir.

<table>
<tr><td colspan="2"><img src="../../docs/readme/layout.webp" width="100%" alt="Three profile cards side by side; the page narrows and they wrap to two in a row, then stack one above another at a phone's width, and widen back into a row, their text wrapping again at each width"><br>
<b>CSS kurallarına göre yerleşim</b>: flex kaydırma, ızgaralar ve metin her genişlikte yeniden yerleştirilir (<a href="../../examples/flex-cards.html"><code>flex-cards.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#flex-cards.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dashboard.webp" width="100%" alt="A dark dashboard of stat tiles, a page list and a bar chart whose bars rise and fall live; the window narrows and the grid goes from four columns to two, then to one at a phone's width with the chart moved to the top, and widens back"><br>
<b>Duyarlı ızgaralar</b>: medya sorguları, yayılmalar ve <code>order</code> canlı bir panoyu dört sütundan bire indirir, çubukları da bu sırada GPU’da canlanmaya devam eder (<a href="../../examples/grid-dashboard.html"><code>grid-dashboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#grid-dashboard.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/table.webp" width="100%" alt="A table of 100,000 assets: the rows fling past and back, a click on Size sorts them ascending and another descending, the Name column is dragged wider, typing glacier_peak filters them to 761 rows, and a row is picked; the status bar counts the rows and names the sort and the pick"><br>
Anlık modda <b>100.000 satır</b>, her seferinde bir ekran dolusu kurulur: sıralayın, sütunları boyutlandırın, süzün ve seçin (<a href="../../examples/rust/table_demo.rs"><code>table_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#table.rs">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/hud.webp" width="100%" alt="A game's HUD over a dusk battlefield with a glowing rift: health, shield and mana bars drain and refill behind trailing damage, the boss bar ticks down, eight ability slots sweep through their cooldowns, a radar full of red blips turns with the player, damage numbers pop over drifting foes, kills slide into a feed and a combat log scrolls. The x4 and x16 buttons fill the radar, the field and the air with ever more foes, blips and embers while a performance panel graphs each frame and counts thousands of elements changed in it. Esc opens a pause menu over a blurred, dimmed game; the arrow keys walk its settings, nudging the field of view, turning V-Sync off and moving to the Controls tab, and Esc resumes the game"><br>
<b>Hiç yerinde durmayan bir oyun HUD’ı</b>: çubuklar, bekleme süreleri, 2.400 noktalı bir radar, düşmanlar ve hasar sayıları, uygulamanın her karede Ruin’in hızlı yollarından yazdığı binlerce öğe ve oyunun tek bir gölgelendirici geçişiyle kendi canvas’ına çizdiği dünyanın üzerinde ok tuşları ya da yön tuşlarıyla gezilen bir duraklatma menüsü (<a href="../../examples/rust/hud_demo.rs"><code>hud_demo.rs</code></a>, <a href="../../examples/rust/hud_world.wgsl"><code>hud_world.wgsl</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#hud.rs">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/stress.webp" width="100%" alt="A field of 4,800 small tiles, each turning, scaling, changing color and fading in waves across the grid"><br>
<b>Aynı anda 14.400 animasyon</b>: GPU’nun saatiyle dönen, renk değiştiren ve solan 4.800 karo, oynarken hiçbir şey yeniden yerleştirilmez (<a href="../../examples/stress.html"><code>stress.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#stress.html">▶ canlı</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/input.webp" width="100%" alt="Buttons light up under the pointer and press, a name and an email address are typed into fields, Tab moves between them"><br>
<b>Alanlar ve odak</b>: üzerine gelme, basma, yazma, Tab (<a href="../../examples/input.html"><code>input.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#input.html">▶ canlı</a>).</td>
<td width="50%"><img src="../../docs/readme/menu.webp" width="100%" alt="A game's main menu: the pointer moves over Continue, New game and Quit, then the arrow keys move the focus into the settings"><br>
<b>Bir oyun menüsü</b>, fareyle ve tuşlarla, bir oyun kolunun yön tuşlarının yapacağı gibi (<a href="../../examples/menu.html"><code>menu.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#menu.html">▶ canlı</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/drag.webp" width="100%" alt="A board of To do, Doing and Done columns: a card is dragged to Done, an urgent card is refused by Done and dropped in Doing, and a card is reordered"><br>
Kodsuz <b>sürükle bırak</b>: <code>draggable</code>, <code>dropzone</code> ve <code>drop-action="move"</code> (<a href="../../examples/drag.html"><code>drag.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#drag.html">▶ canlı</a>).</td>
<td width="50%"><img src="../../docs/readme/gallery.webp" width="100%" alt="A gallery of every control: a button counts clicks, a checkbox, toggle and radio buttons flip, a slider is dragged, tabs switch, a name is typed, a tree folds"><br>
<b>Bütün denetimler</b>, token’lardan oluşan tek bir stil sayfası (<a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/directions.webp" width="100%" alt="A messages app with a sidebar, a chat and Archive and Reply buttons; a checkbox is clicked and the whole page turns to Arabic, right to left, the sidebar moving to the right, avatars and times swapping sides and the buttons moving left; clicking it again turns it back to English"><br>
Aynı stil sayfasından <b>sağdan sola</b>: mantıksal özellikler (<code>margin-inline</code>, <code>border-inline-start</code>, <code>border-start-end-radius</code>) <code>direction</code> değerini izler, Arapça metin de biçimlenip yeniden sıralanır (<a href="../../examples/directions.html"><code>directions.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#directions.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loadout.webp" width="100%" alt="A game's loadout screen of eight item cards in four rarities, each colored from one oklch tier color; cards are clicked and each checked card lifts, glows and fills with its tier's color, the count below reads up to 4 of 4 slots, and the Equip button turns blue, then gold while a legendary item is picked, and back to blue when it's unchecked"><br>
<b>Modern CSS, kod yok</b>: <code>:has(input:checked)</code> her kartı, sayacı ve düğmeyi neyin işaretli olduğuna göre biçimler, her renk <code>oklch()</code> ile verilir ya da <code>color-mix()</code> ve göreli renklerle ondan türetilir, kurallar da iç içedir (<a href="../../examples/loadout.html"><code>loadout.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loadout.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/squad.webp" width="100%" alt="A game's squad screen with a roster panel and a mission panel holding the same unit card; when Fold roster is checked the roster slides narrower and, as it goes, its cards turn into compact portraits while the mission board's cards spread into two columns of full cards with stats and descriptions, and as the window narrows the mission cards drop to a compact layout while the roster's keep theirs"><br>
<b>Container sorguları</b>: tek bir birlik kartı, üç yerleşim; her birini <code>@container</code>, pencerenin değil, kartın içinde durduğu panelin genişliğine göre seçer. Bir onay kutusundaki <code>:has()</code> ile açılıp kapanan katlama, kadroyu <code>width</code> geçişiyle kaydırır ve kartlar yolun ortasında yerleşim değiştirir (<a href="../../examples/squad.html"><code>squad.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#squad.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/heroes.webp" width="100%" alt="A hero select screen with five tall character panels, each a glowing vector silhouette (a horned knight with a tower shield, a hooded mage with a lightning staff, a ranger with a bow and arrows, a masked rogue with crossed blades, a haloed cleric with a sun staff) over a spinning sigil; the pointer moves across them and each hovered panel swells while its neighbors give way, its name and class growing with it and a stat block appearing once it is wide enough; clicking Wren keeps that panel wide and lit, and the Lock In button lights up"><br>
<b>Flex geçişleri</b>: <code>drop-shadow</code> parıltılı satır içi SVG siluetlerinden bir kahraman seçimi; üzerine gelmek <code>flex-grow</code> için geçiş başlatır, her panel adını <code>cqi</code> birimleriyle ölçekler ve genişledikçe istatistiklerini <code>@container</code> ile gösterir, hepsi hareket halindeyken; kahraman seçmek bir radyo düğmesi ve <code>:has()</code>, kod yok (<a href="../../examples/heroes.html"><code>heroes.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#heroes.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/leaderboard.webp" width="100%" alt="A season leaderboard of eight players with gold, silver and bronze medals on the first three places; the pointer clicks Kills, Win rate, Time played and Score in turn, and each time the rows slide up and down past each other to their new places while the medals and rank numbers stay put, the sorted column turning gold and the player's own highlighted row, Nyx, climbing to first by win rate and dropping to seventh by time played"><br>
<b>Yerleşim geçişleri</b>: her satır, her sıralamadaki yerini özel bir özellik olarak tutar ve <code>top</code> değeri seçileni izler; <code>top</code> geçişlidir, bu yüzden sayfa her karede yeniden yerleştirilir ve satırlar yeni yerlerine kayar, bir radyo düğmesi ve <code>:has()</code> ile, kodsuz (<a href="../../examples/leaderboard.html"><code>leaderboard.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#leaderboard.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/settings.webp" width="100%" alt="A game's options screen driven by a pad: the highlight walks down the rows with up and down while left and right change each one, from difficulty radio buttons to sliders, a subtitles switch, subtitle size, a language drop-down, a color filter and a minimap switch; a preview scene beside the list answers each change, its subtitles growing, its foes recoloring and its minimap disappearing, while a help box describes the focused row"><br>
<b>Oyun koluyla gezinme</b>: <code>navkeys="dpad"</code>, ayar listesinde yukarı ve aşağıyla gezer; solu ve sağı kullanan kaydırıcılar, radyo düğmeleri ve bir açılır liste arasından geçer, Enter da bir anahtarı açıp kapatır; önizleme ve yardım <code>:has()</code> ile yanıt verir, kod yok (<a href="../../examples/settings.html"><code>settings.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#settings.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/splitscreen.webp" width="100%" alt="Four players share one screen split into quarters, each over their own scene: desert dunes at dusk, a lighthouse by the sea, snowy pines under stars and a night forest of glowing mushrooms. Each player opens their own on-screen keyboard inside their quarter with a pad and spells a search into their stash, one key at a time, and the list beside it narrows as they type: Rook on QWERTY finds iron, deletes it and finds copper; Wren on French AZERTY finds tonics; Moth on an A to Z grid finds shards; Juno on a D-pad grid finds glow caps, then salt. All four type at once and each keyboard stays in its own view"><br>
<b>Bölünmüş ekran klavyeleri</b>: dört oyuncu kendi oyun kolu ve kendi ekran klavyesiyle kendi zulasında arama yapar; QWERTY, AZERTY, A’dan Z’ye bir ızgara ve yön tuşlarına göre düzenlenmiş bir ızgarada, hepsi aynı anda ve sistem klavyesi olmadan; her klavye kendi oyuncusunun görünümünde kalır (<a href="../../examples/splitscreen.html"><code>splitscreen.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#splitscreen.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/anchors.webp" width="100%" alt="A game's inventory of item slots beside a scrolling quest log. The pointer moves to slots at each corner and the item's tooltip opens beside its slot, above and to the right in the open, below near the top edge, to the left near the right edge; clicking a slot opens its menu of Equip, Compare, Mark as junk and Drop the same way. The quest log scrolls and a gold Tracked tag stays beside the tracked quest as it moves, vanishing once the quest scrolls out of the log and coming back with it"><br>
<b>Çapayla konumlandırma</b>: her ipucu ve menü <code>position-area</code> ile kendi yuvasının yanına yerleşir ve kenarlarda <code>position-try-fallbacks</code> ile ters döner; bir etiket, günlük kayarken işaretlediği görevi izler ve görev gözden çıkınca <code>position-visibility</code> ile gizlenir, kod yok (<a href="../../examples/anchors.html"><code>anchors.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#anchors.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/text-fit.webp" width="100%" alt="A game's pause menu shown twice, side by side; a checkbox switches it to German: on the left the long labels are cut short with an ellipsis, on the right each label shrinks just enough to fit its button and the title grows to fill its width, and the long tip below wraps again at a smaller size that fits its box where the left one is cut off; switching back to English, the labels return to full size"><br>
Her dilde <b>sığan metin</b>: <code>text-fit: shrink</code> her etiketi düğmesine tam sığacak kadar küçültür, <code>text-fit: grow</code> başlığı genişliği kadar büyütür, Ruin’in kendi <code>text-fit: shrink box</code> değeri ise ipucunu kutusuna sığan boyutta yeniden satırlara böler (<a href="../../examples/text-fit.html"><code>text-fit.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#text-fit.html">▶ canlı</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/im.webp" width="100%" alt="A party panel: Heal and Cast buttons move health and mana bars, a potion is bought, the log fills, a volume slider is dragged and a name is typed into a settings window"><br>
ImGui gibi yazılan <b>anlık mod</b> (<a href="../../examples/rust/im_demo.rs"><code>im_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#im.rs">▶ canlı</a>).</td>
<td width="50%"><img src="../../docs/readme/widgets.webp" width="100%" alt="A quest board: quests are completed and struck through, gold and the progress bar rise, a new quest is typed and posted, finished ones are hidden and cleared, and the accent color is picked from a color picker"><br>
<code>ui!</code> makrosu ve veri bağlamayla <b>kalıcı widget’lar</b> (<a href="../../examples/rust/widgets_demo.rs"><code>widgets_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#widgets.rs">▶ canlı</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/editor.webp" width="100%" alt="A dark game editor with a hierarchy, viewport, inspector and console; the inspector's divider is dragged and every row follows it, Glass is picked as the material, a tint goes back to its default, a search leaves only the shadow properties, of a crate and then of the sun, and the File menu opens"><br>
Anlık modda <b>bir oyun editörü</b>: ağaç, açılır listeler, menüler ve <a href="../../docs/properties.md">bir struct’tan</a> kurulan bir denetleyici (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ canlı</a>).</td>
<td width="50%"><img src="../../docs/readme/animation.webp" width="100%" alt="Keyframe animations: a spinner, a sliding bar, a bouncing ball, a pulsing dot, a ticking clock hand and color-changing squares"><br>
GPU’nun saatinde <b>anahtar kareler ve geçişler</b>, hiçbir şey yeniden yerleştirilmez (<a href="../../examples/animation.html"><code>animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#animation.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/property.webp" width="100%" alt="Three ability slots whose cooldown rings sweep round, a loot badge whose gradient border spins, a Shield low alert pulsing red, and three stat meters; the pointer hovers Power, Speed and Armor in turn and each meter's bar fills smoothly toward full, then drains back as the pointer leaves"><br>
<b>Kayıtlı özel özellikler</b> (<code>@property</code>) geçiş ve animasyon alır, böylece bir gradyanın açısı ya da bir halkanın ilerlemesi akıcı biçimde değişir (<a href="../../examples/property.html"><code>property.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#property.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/cards-3d.webp" width="100%" alt="Four game cards flip over in perspective one after another, each showing its name and stats on the back, beside a quest log panel turned toward them that sways a little"><br>
Perspektifli <b>3B dönüşümler</b>, arkasını dönünce gizlenen yüzlerle (<a href="../../examples/cards-3d.html"><code>cards-3d.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#cards-3d.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/library.webp" width="100%" alt="A game library's cover flow of seven game covers (a volcano at sunset, a lighthouse over waves, a ringed planet, a moonlit pine forest, a neon sun over a grid road, snowy peaks, desert dunes with a pyramid) over a dark reflective floor; the picked cover faces front while the others turn away in perspective on either side, their reflections glowing below; clicks pick covers to the right and to the far left, and every cover glides and turns to its new place at once, a glint sweeps the front cover, and its title, playtime, achievements and Play button show beneath"><br>
<b>Perspektif</b>: 3B döndürülen her kapak doğrudan kendi izdüşümünden çizilir, böylece başlıklar ve resimler her derinlikte keskin kalır; her birinin nereye döneceği, <code>:has()</code> ve kardeş birleştiricileri aracılığıyla seçilenin yanındaki yerinden gelir, oraya da <code>transform</code> geçişiyle kayarlar (<a href="../../examples/library.html"><code>library.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#library.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/radar.webp" width="100%" alt="A tactical radar game screen: a teal scope seen at an angle, with dashed range rings, a rotating sweep trailing a fading wedge, and five contacts floating above it on dashed stalks, each with a heading arrow and a small callsign label riding over it; a drag turns the whole scope round, clicks on Bandit A and Unknown in the contact list ring the picked contact and fill the track readout with its range, bearing, altitude and heading, TOP swings the camera up to look straight down, LOW drops it near the horizon and ORBIT brings it back, while an axis gizmo in the corner turns with the view"><br>
<b>3B görünümler</b>: bir öğenin kutusu kendi kamerasını alır ve birkaç satır Rust, her karede içine halkalar, yaylar, diskler ve oklar çizer, her açıdan tam izdüşümle; tıklamalar altındaki şekli seçer, çağrı adları ise sahnedeki noktalara iğnelenmiş düz işaretlemedir (<a href="../../examples/radar.html"><code>radar.html</code></a>, <a href="../../examples/rust/radar_demo.rs"><code>radar_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#radar.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/molecule.webp" width="100%" alt="A molecule viewer showing caffeine in ball and stick: glossy blue nitrogen, red oxygen, gray carbon and white hydrogen balls joined by two-tone rods, double bonds drawn as pairs, all lit from the upper left with a soft shadow below, turning slowly; a drag turns it round, a click on an oxygen and then a carbon rings it, pins its name over it and fills the panel with its element, ring and bonds, then Space filling swells every atom to its full size, Sticks thins them to rods and Ball and stick brings it back"><br>
<b>Işıklandırılmış küreler ve kapsüller</b>: 3B görünümde bir küre, onu tek bir ışıktan parlamasıyla birlikte gölgelendiren bir gradyanla doldurulmuş tam dış çizgisidir, kapsül de bir çubuk gibi enlemesine gölgelenir; küçük bir Rust uygulaması kafeinin atomlarını ve bağlarını arkadan öne sıralayıp her karede çizer, seçilen atomun üstündeki etiket de ona iğnelenmiş işaretlemedir (<a href="../../examples/molecule.html"><code>molecule.html</code></a>, <a href="../../examples/rust/molecule_demo.rs"><code>molecule_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#molecule.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/city.webp" width="100%" alt="A game's map of a whole island, Saltmere: a gray port city on a bay, farmland and pine woods round it, snowy mountains, a red desert, a salt marsh and a chain of keys in pale water, with names, icons and a legend over it. The wheel zooms in on the desert, and as it nears the map tilts and red mesas rise out of it over a small town; a drag on the compass turns it. The legend lists the safehouses, and picking one flies to a beach resort of pastel hotels, draws an orange route to it and lists the turns. Then the camera drops behind the car, which drives over a red suspension bridge across the bay, with the next turn and a small tilted map, and back up to the whole island"><br>
<b>Tek bir haritada koca bir ada</b>: tek bir 3B görünüm, arada yükleme olmadan kıyıdan sokaklara kadar iner. Bir Rust uygulaması adayı oluşturur ve GPU’nun sakladığı modeller olarak verir, uzaktakiler kaba, yakındakiler daha ince; adlar ve simgeler zemine iğnelenmiş, birbirine yer açan işaretlemedir, navigasyon da yanlış bir dönüşten sonra başka bir yol bulur. Fareyle, parmakla ya da oyun koluyla çalışır (<a href="../../examples/city.html"><code>city.html</code></a>, <a href="../../examples/rust/city_demo.rs"><code>city_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#city.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/voxels.webp" width="100%" alt="An island cut out of the sea as a block, with a snowy peak, pine trees, caves, and layers of soil, rock and gold showing in its cut sides. The pointer drags a trench across the meadow, down through brown soil to the water; a drag on the sky turns the island, a lump of gold is dug out of its side, and two smooth hills of gold are built up on the grass, the trees riding up on them"><br>
<b>Kazabileceğiniz zemin</b>: 3B görünümde voksel arazi; yüzeyi marching cubes ile bulunur, bu yüzden mağaraları ve çıkıntıları vardır ve pürüzsüz kalır. Kazmak, inşa etmek ve düzleştirmek yalnızca dokundukları kısmı yeniden oluşturur (<a href="../../examples/voxels.html"><code>voxels.html</code></a>, <a href="../../examples/rust/voxels_demo.rs"><code>voxels_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#voxels.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/loot.webp" width="100%" alt="An action RPG's vault seen from above: two piles of loot on a dark tiled floor by torchlight, each item's name on a small dark label over it in its rarity's color, none covering another. The pointer clicks the orange Crown of the Drowned King and the hero walks over and takes it, the other names staying over their items; then the hero fells a pack of red foes and the names of what they drop find room of their own. The camera zooms out and turns with the names still apart, then Off drops them all into an unreadable heap and Steady spreads them out again"><br>
<b>Yerinde duran ganimet etiketleri</b>: her ad, bir eşya düştüğünde uygulamanın oluşturduğu ve 3B görünümde onun üzerine koyduğu bir düğmedir. En yakın boş yeri alır ve kamera kahramanı izlerken orayı korur; bir eşyayı almak başka hiçbir adı kıpırdatmaz. Yerleştirme, ödünç alabileceğiniz küçük, ayrı bir dosyadır (<a href="../../examples/loot.html"><code>loot.html</code></a>, <a href="../../examples/rust/loot_labels.rs"><code>loot_labels.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loot.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/visual-novel.webp" width="100%" alt="A visual novel in a railway station's lost property office at night, a train passing in the arched window. Wren, the clerk, stands on the left as a paper luggage tag along the bottom types out: Lost Property. We close in five minutes. A click brings in Dame Ottoline, a big knight in polished armor; the word WAIT! shakes in red and Wren jumps, hands to cheeks, an exclamation mark popping over their head. A click on Arabic partway turns the tag round and goes on typing from the same place, right to left, and English turns it back"><br>
<b>Daktilo gibi yazılan bir görsel roman</b>: her harf kendi animasyon gecikmesiyle belirir, yani yazılmakta olan bir satır saatten başka bir şeye mal olmaz; karakterler de yazı onları harekete geçiren kelimeye ulaşınca tepki verir. Hikâye de işaretlemedir; İngilizce, Almanca ve Arapça, seçilecek yanıtlar ve iki sonla; küçük bir Rust uygulaması onu okur (<a href="../../examples/visual-novel.html"><code>visual-novel.html</code></a>, <a href="../../examples/rust/novel_demo.rs"><code>novel_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#visual-novel.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/orbits.webp" width="100%" alt="A ringed blue planet named Veyra with four moons, its latitude and longitude grid turning, golden rings round it and dashed orbits looping out to the moons, each moon's name set over it; where the grid, rings and orbits pass behind the planet they show through faintly. A click on the orange moon Corvo rings it in gold, brightens its orbit and fills the panel with its orbit, period and tilt; a drag tips the view over the poles, then Hidden leaves the lines behind the planet out, X-ray draws them whole, and Faded brings back the default"><br>
<b>Gizli çizgiler, soluk</b>: 3B görünümde dolu küreler ve kapsüller arkalarındaki çizgileri gizler; Ruin her çizgiyi, halkayı ve yörüngeyi gözden kaybolduğu yerde böler ve o kısmı soluk çizer, böylece gezegenin öbür yüzü ve arkasından geçen yörüngeler hâlâ okunur; uyduların adları 3B’ye yerleştirilmiş metindir (<a href="../../examples/orbits.html"><code>orbits.html</code></a>, <a href="../../examples/rust/orbits_demo.rs"><code>orbits_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#orbits.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/achievements.webp" width="100%" alt="An achievements screen of twelve gilt badges cut as hexagons, diamonds, six-pointed stars, a triangle and a scalloped seal, beside a large emblem; an Achievement unlocked toast slides in as its badge's flame irises open in a circle and the progress bar fills from 8 to 9 of 12; clicking Crowned, Deathless and Night Owl morphs the big emblem from a hexagon into a star, a triangle and a seal, its points sweeping round one after another while the new badge's art irises open over the old; the pointer passes over three locked badges and a colored star, heart and compass iris open under it and close again; then Hoarder, Stormborn and Dragonfall morph it into a diamond, a star and back to a hexagon"><br>
<b>Clip-path şekilleri</b>: <code>polygon()</code>, <code>circle()</code> ve <code>inset()</code> gölgelendiricide her piksel için tam olarak hesaplanır, her boyutta keskindir, maske yoktur; amblemin on iki noktası kayıtlı özel özelliklerdedir, bu yüzden geçişle şekilden şekle dönüşür (<a href="../../examples/achievements.html"><code>achievements.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#achievements.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/dock.webp" width="100%" alt="The game editor's panels rearranged by dragging their tabs: Stats dropped on the inspector's bottom edge goes under it, the inspector dropped under the hierarchy, the log dropped on the viewport's tabs joins them and is dragged in front, a splitter is dragged wider, and View, Reset layout puts everything back; a hint shows where each tab will land"><br>
<b>Yanaştırma</b>: bir sekmeyi bölmek için bir panelin kenarına, oraya eklemek için sekmelerinin arasına ya da taşıyıp boyutlandırabildiğiniz bir pencerede yüzdürmek için kendi paneline sürükleyin; düzen, uygulamanın tuttuğu ve tek satır metin olarak kaydettiği bir değerdir (<a href="../../examples/rust/editor_demo.rs"><code>editor_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#editor.rs">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/inspector.webp" width="100%" alt="Ctrl+Shift+W opens the widget inspector docked at the right of the README's poster; it opens picking, and the pointer glides to the 'Immediate, like ImGui' label and clicks it, which outlines it and shows its box, source line and styles; the panel's title bar is dragged and it comes off as a floating window, the PLAY button under where it was is picked, the window is sized larger by its corner and moved by its bar, then Dock puts it back and Escape closes it"><br>
<b>Widget denetleyicisi</b>: herhangi bir Ruin penceresinde ya da C API’siyle bir oyununkinde Ctrl+Shift+W. Bir öğe seçin; kutusunu, nerede yazıldığını, stillerini, basamaklamasını ve animasyonlarını görün. Kenara yanaşık durur ya da taşıyıp boyutlandırabildiğiniz bir pencere olarak yüzer (<a href="../../docs/inspector.md">denetleme</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/code-inspector.webp" width="100%" alt="The inspector over the game editor, which is built in Rust: it opens picking, and the pointer glides over Main camera, Crate A, the File menu and Crate B, and the outline opens to each widget as it's pointed at, its row lit and the line of editor_demo.rs that built it shown; a click keeps Crate B, then typing editor_demo.rs:533 in the filter leaves just the tree rows that line built, and pointing at those rows outlines each item in the hierarchy, dashed"><br>
<b>Kodunuzu tanır.</b> Rust ya da C ile kurulmuş bir UI’da denetleyici, her widget’ı oluşturan satırı gösterir. Uygulamaya işaret edin, sizi izlesin; bir satırı editörünüzde açmak için tıklayın ya da oluşturduğu her şeyi bulmak için ona göre süzün (<a href="../../docs/inspector.md#where-code-built-a-widget">koddaki yerler</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/flavors.webp" width="100%" alt="The control gallery restyled from its Flavor menu: Editor light, App, App dark, then HUD with large bold type, square corners and amber accents over a dusky game scene, and back to the dense dark Editor flavor"><br>
<b>Flavors</b>: tek bir çağrı, sık dizilmiş bir editörden sahnenin üzerindeki bir oyun HUD’ına kadar bütün denetimlerin stilini değiştirir (<code>set_flavor</code>, <a href="../../examples/rust/gallery_demo.rs"><code>gallery_demo.rs</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#gallery.rs">▶ canlı</a>).</td></tr>
<tr><td width="50%"><img src="../../docs/readme/lottie.webp" width="100%" alt="A Lottie animation of a glowing orb with a ring, drawn at three sizes"><br>
Bir öğe olarak <b>Lottie</b> animasyonları (<a href="../../examples/loader.html"><code>loader.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#loader.html">▶ canlı</a>).</td>
<td width="50%"><img src="../../docs/readme/glass.webp" width="100%" alt="A frosted glass panel slides back and forth over sharp diagonal stripes and labels; only what is behind it blurs and fades, more as it goes, while its own text stays sharp"><br>
<b>Arka plan filtreleri</b>: canlanan bulanıklık ve doygunluk (<a href="../../examples/backdrop-animation.html"><code>backdrop-animation.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#backdrop-animation.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/effects.webp" width="100%" alt="Cards ringed by animated lightning in blue, amber, green and violet, and cards circled by orbiting comets; the pointer hovers a card and its lightning eases in"><br>
<b>Rust’ta yazılmış efektler</b>, adla kaydedilir ve CSS’ten ayarlanır: <code>effect: lightning</code>; renk, sayı ve erişim için, geçişlerin yumuşattığı özel özelliklerle (<a href="../../examples/effects.html"><code>effects.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#effects.html">▶ canlı</a>).</td></tr>
<tr><td colspan="2"><img src="../../docs/readme/blend.webp" width="100%" alt="A four by four grid of tiles, each the same sunset over a striped sea with two glowing rings, cyan and magenta, and the letters Aa drifting across it; each tile mixes the rings and letters into the sunset by a different blend mode, from normal, multiply and screen to difference, hue and luminosity, and tiles lift as the pointer passes over them"><br>
<b>Karışım modları</b>: CSS’in on altı <code>mix-blend-mode</code> değerinin hepsi, multiply’dan luminosity’ye, GPU’da da CPU’da da (<a href="../../examples/blend.html"><code>blend.html</code></a>, <a href="https://azazel-labs.github.io/Ruin/playground/#blend.html">▶ canlı</a>).</td></tr>
</table>

<a id="write-it-your-way"></a>

## Kendi tarzınızda yazın

Yeni misiniz? [Başlarken](../../docs/start.md) sayfasında bu yolların her biri için kopyalanacak eksiksiz bir program var.

Siz düzenledikçe canlı yenilenen **HTML ve CSS**, Ruin’in desteklediği yerlerde standart web CSS’iyle:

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

Görmek için `menu.html` olarak kaydedin ve [Rust](https://rustup.rs) 1.93 ya da sonrasının kurduğu `ruin` komutuyla açın:

```sh
cargo install ruin --features cli,inspector
ruin view menu.html    # opens it in a window, drawn again each time you save
ruin check menu.html   # lists what Ruin can't use in it: the line, and what to write instead
```

Linux’ta önce libudev başlık dosyalarını kurun (`apt install libudev-dev` ya da `dnf install systemd-devel`): pencere oyun kollarını onunla okur.

Ya da hiçbir şey kurmadan bir sayfayı [tarayıcınızda](https://azazel-labs.github.io/Ruin/playground/) düzenleyin. Bir Rust uygulamasında tek satırdır:

```rust
ruin::window::run(std::path::Path::new("menu.html"), ruin::window::Options::default())?;
```

Dear ImGui gibi yazılan **anlık mod**. Aynı UI’ı kuran bir kare hiçbir şeyi değiştirmez:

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

Verilerinizi izleyen **kalıcı widget’lar**, hataları derlemede yakalanır:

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

## Motorunuza ekleyin

Unreal, Unity, Godot, Bevy, macroquad ve Lumina için [her sürümde](https://github.com/Azazel-Labs/Ruin/releases/latest) indirilecek bir eklenti var: arşivi açın ve içindeki `setup.bat` ya da `setup.sh` dosyasını oyununuzun klasörüyle çalıştırın. Gerekiyorsa Rust’ı kurar, kaynak koddan derler ve eklentiyi motorun baktığı yere koyar.

- **Rust:** tek bir crate, `ruin`; pencere, GPU çizicisi ve her yazım biçimi ayrı bir feature’ın arkasında. Onlar olmadan hiç GPU ya da pencere kodu derlemez.
- **Kendi çiziciniz:** Ruin’in display list’ini ya da her karenin farkını okuyun ve kendi yönteminizle çizin.
- **C ve C++:** tek bir kitaplık bağlayın, karede bir kez çağırın ve geri verdiğini, Dear ImGui’de yapacağınız gibi tek bir gölgelendiriciyle çizin. [`ruin.h`](../../crates/ruin-capi/include/ruin.h) üretilir ve CI’da denetlenir.
- **C# ve Unity:** bütün C API’sinin, başlık dosyasıyla birlikte üretilen ve CI’da test edilen P/Invoke bağlamaları ([belgeler](../../docs/csharp.md)) ve bir sayfa gösteren bir Unity bileşeni ([örnek](../../examples/unity/README.md)).
- **Lua:** LuaJIT ve LÖVE için, düz bir Lua tablosunu gösteren bir sayfa, bütün C API’si üzerinde ([belgeler](../../docs/lua.md)).
- **Swift:** bir sayfanın öğesi, her şeyi üzerinde olan bir değer olarak, bütün C API’si üzerine kurulu ([belgeler](../../docs/swift.md)), ve bir [Apple Watch uygulaması](../../examples/apple-watch/README.md).
- **Python:** değerleri sıradan listeler, sözlükler ve dataclass’lar olan pencereler ve görüntüler, sayfanın çağırdıkları için dekoratörlerle ([belgeler](../../docs/python.md)).
- **Başka herhangi bir dil:** C API’si, içinden sarmalayıcı üretilsin diye hazırlanmış tek bir JSON dosyasında anlatılır ([kılavuz](../../docs/other-languages.md)).
- **Kendinize özgü bir yazma yolu:** her yeni hâli bir öncekiyle eşleştirme Rust ve C’de herkese açık, yani bir oyunun kendi dili olabilir. Örnek, Lua ile karışık HTML ve CSS’tir ([kılavuz](../../docs/front-ends.md)).
- **Godot 4:** 3B sahnenizin üzerinde Godot’nun kendi `RenderingDevice`’ının çizdiği bir `RuinView` düğümü ve aynısının C# hâli olan `RuinPage` ([örnek](../../examples/godot/README.md)).
- **Bevy 0.20:** Bevy’nin kendi GPU aygıtında çizilen bir `RuinPage` bileşeni, tıklamalar Bevy olayları olarak gelir ([örnek](../../examples/bevy/README.md)).
- **Unreal Engine 5:** [Ferreal](https://github.com/Azazel-Labs/Ferreal) ile Rust’ta yazılmış bir `URuinView`, Unreal’ın GPU’sunda Ruin’in kendi gölgelendiricisiyle çizilir ([örnek](../../examples/unreal/README.md)). Yalnızca C++ ile yazılmış bir eklenti ise bunun yerine hazır derlenmiş bir kütüphane kullanır ve Rust gerektirmez ([nasıl](../../docs/consoles.md#in-unreal-engine)).
- **Lumina 0.1:** pencerenin üzerinde ya da bir dünyanın içinde duran bir sayfa; bir C++ motorunun kendi Vulkan çizicisi onu C API’siyle, Slang ile yazılmış gölgelendiricilerle çizer ([örnek](../../examples/lumina/README.md)).
- **macroquad 0.4:** oyun döngünüzde güncelleyip çizdiğiniz bir `RuinPage`; bilgisayarlarda, tarayıcılarda ve telefonlarda ([örnek](../../examples/macroquad/README.md)).
- **Ses eklentileri:** müzik programının kendi penceresinde, VST3 ya da CLAP eklentisinin düzenleyicisi olarak bir sayfa, eklentinin parametrelerine bağlı düğmelerle ([örnek](../../examples/audio-plugin/README.md)).
- **Gömülü cihazlar:** X11 ya da Wayland’lı Linux’ta `window-software` feature’ı, derlemede wgpu olmadan, yalnızca CPU’nun çizdiği bir pencere açar. Rust’ın standart kitaplığını gerektirir, yani çıplak mikrodenetleyiciler için değil, işletim sistemi çalıştıran kartlar içindir. Kendi gölgelendiricinizin çizdiği bir canvas için yine GPU gerekir.
- **Masaüstüsüz Linux:** X11 ya da Wayland olmadan bir kurulum programı, kiosk ya da kontrol paneli. `linux-console-kms` feature’ıyla sayfa doğrudan ekrana gider (KMS), klavyeyi, fareyi ve dokunmatik ekranı da Ruin kendisi okur ([örnek](../../examples/installer/README.md), [nasıl](../../docs/guide.md#on-linux-without-a-desktop)). Başka her yerde `ruin::paint::cpu::Renderer` ile belleğe çizin ve RGBA8 pikselleri ekranınıza kopyalayın.
- **Linux’lu retro el konsolları:** Anbernic’inkiler gibi cihazlar için bir oyun başlatıcı. CPU onu doğrudan çekirdeğin kare arabelleğine çizer, konsolun kendi düğmeleriyle yönetilir. Aynı işlemciye sahip bir sanal makine onu her gece oynuyor, gerçek bir konsolda ise henüz çalışmadı ([örnek](../../examples/handheld/README.md)).
- **Linux’lu telefonlar:** aynı pencere, Phosh ya da Plasma Mobile kullanan bir telefonda, o telefonun görünümüyle ve kendi klavyesiyle. Her gece sanal telefonlarda çalışıyor, gerçek bir telefonda ise henüz çalışmadı ([örnek](../../examples/linux-phone/README.md), [nasıl](../../docs/guide.md#a-linux-phone-app)).
- **Bir terminal:** aynı sayfa metin, kenarlık ve blok karakterleriyle çizilir, fareyle çalışır, SSH üzerinden de; ya da terminal görüntü gösterebiliyorsa gerçek piksellerle ([örnek](../../examples/terminal/README.md), [nasıl](../../docs/guide.md#in-a-terminal)).
- **Stream Deck:** on beş tuşun hepsinin arkasında tek bir sayfa, tuşların arasında kalanlar gizli, USB’den yalnızca değişen yer gönderilir. Linux’un takılı sandığı sanal bir aygıtla çalışıyor, gerçeğinde henüz çalışmadı ([örnek](../../examples/streamdeck/README.md)).
- **Nintendo DS:** her ekranında bir sayfa olan, kalemle çalınan bir ksilofon; sayfaları 239 KB’ye [önceden derlenir](../../examples/small/README.md). Her gece bir emülatör onu görüntüsü ve sesiyle çalıyor, konsolun kendisinde henüz çalışmadı ([örnek](../../examples/nds/README.md)).
- **Nintendo 3DS:** Ruin’in tamamı; CPU’da çizilir, konsolun grafik yongası onu iki ekrana da yansıtır, üsttekine derinlikle. Her gece bir emülatör onu oynuyor, konsolun kendisinde henüz çalışmadı ([örnek](../../examples/3ds/README.md)).
- **PS Vita:** Ruin’in tamamı; CPU’da çizilir, kayan ve büyüyen resimler konsolun grafik yongasına bırakılır. Her gece bir emülatör onu oynuyor, konsolun kendisinde henüz çalışmadı ([örnek](../../examples/vita/README.md)).
- **Sony PSP:** 2004’ten kalma bir konsolda Ruin’in tamamı. Her gece bir emülatör onu oynuyor, konsolun kendisinde henüz çalışmadı ([örnek](../../examples/psp/README.md)).
- **Akıllı gözlükler:** gördüğünüzün üzerinde ışık olarak duran sayfa; Meta Ray-Ban Display’de (indirmesi 70 KB) ve Ruin’in telefonda çizdiği resimleri gösteren Even Realities G2’de. Chrome’da gözlüğün boyutunda ve Even’ın simülatöründe çalışıyor, gerçek bir gözlükte henüz çalışmadı ([örnek](../../examples/glasses/README.md)).
- **Playdate:** Ruin’in tamamı için fazla küçük bir konsol, bu yüzden [sayfa önceden derlenir](../../examples/small/README.md), Ruin’in flexbox yerleşimi ve küçük bir çizici onu 66 KB’de gösterir. Panic’in simülatöründe çalışıyor, henüz bir Playdate’te çalışmadı ([örnek](../../examples/playdate/README.md)).
- **Game Boy Advance:** aynı yolla, 91 KB’de, saniyede 60 kareyle. Her gece bir emülatör onu oynuyor, konsolun kendisinde henüz çalışmadı ([örnek](../../examples/gba/README.md)).
- **Analogue Pocket:** aynı yolla, 320’ye 240 ve 16 bit renkle, openfpgaOS üzerinde. Her gece bir emülatör onu oynuyor, gerçek bir Pocket’ta henüz çalışmadı ([örnek](../../examples/pocket/README.md)).
- **ESP32-C3:** 400 KB belleği olan, işletim sistemsiz bir çipte dokunmatik ekran, aynı yolla yaklaşık 125 KB’de yapıldı. Her gece Espressif’in emülatöründe çalışıyor, gerçek bir ESP32-C3’te henüz çalışmadı ([örnek](../../examples/esp32/README.md)).
- **ESP32:** aynı termostat, 29 Aralık 2026’dan beri gerçek bir kartta: ESP32-2432S028R, yani “ucuz sarı ekran”. 320’ye 240’lık dokunmatik ekranının tamamı, 16 bit renkte saniyede 61 kez yeniden çizilebiliyor ([neyin üzerinde çalıştı, neler ölçüldü](../../examples/esp32/README.md#an-esp32-with-a-screen-of-its-own)).
- **Raspberry Pi Pico:** aynı yolla, 64 KB’nin altında (bunun 29’u Ruin), dört düğmeli takılabilir bir ekranda. Yongasının emülatörü onu her değişiklikte çalıştırıyor, gerçek bir Pico’da henüz çalışmadı ([örnek](../../examples/pico/README.md)).
- **Flipper Zero:** ya açık ya kapalı olan 128’e 64 pikselde bir zar oyunu, aynı yolla 72 KB’de yapıldı. Her gece bir emülatör onu oynuyor, gerçek bir cihazda henüz çalışmadı ([örnek](../../examples/flipper/README.md)).
- **TI-89:** 1998’den kalma bir grafik hesap makinesinde periyodik tablo; makinenin 68000 işlemcisi ve 256 KB belleği için aynı yolla yapıldı. Her gece bir emülatör onu çalıştırıyor, gerçek bir makinede henüz çalışmadı ([örnek](../../examples/calculator/README.md)).
- **NumWorks:** renkli ekranlı bir grafik hesap makinesinde, final sınavında kaç almanız gerektiği; aynı yolla 66 KB’de yapıldı. Her gece NumWorks’ün kendi simülatörü onu çalıştırıyor, gerçek bir makinede henüz çalışmadı ([örnek](../../examples/numworks/README.md)).
- **Elektronik kâğıt:** 7,5 inçlik bir panelde ev panosu; yenilemeler arasında uyuyan, pille çalışan bir ESP32-C3 için aynı yolla yapıldı. Ruin, panelin birkaç mürekkebiyle çizer ve yalnızca değişeni yeniler. Bir simülatörde çalışıyor, gerçek bir panelde henüz çalışmadı ([örnek](../../examples/epaper/README.md), [nasıl](../../docs/guide.md#electronic-paper)).
- **E-okuyucular:** reMarkable ve Kobo’nun yeni modelleri için bir okuma uygulaması; sayfaları tek bir yenilemede, yanıp sönmeden çevrilir, düğmeleri önce siyah beyaz yanıt verir. Üreticisinin kendi sistemiyle öykünülen bir reMarkable 2’de çalışıyor, gerçeğinde henüz çalışmadı. Kobo için ise emülatörü olmadığından yalnızca derlendi ([örnek](../../examples/ereader/README.md)).
- **Hareket eden elektronik kâğıt:** M5Stack PaperS3 için, parmağın altında kayan ve süzülmeye devam eden bir alışveriş listesi. Program çıplak paneli kendisi sürer ve her mürekkep noktası, yenileme beklemeden, nerede olursa olsun geri döner. Simüle edilmiş bir panelde çalışıyor, gerçeğinde henüz çalışmadı ([örnek](../../examples/papers3/README.md)).
- **Pebble Time 2:** aynı yolla, 57 KB’de dokunmatik bir saat uygulaması. Pebble’ın emülatöründe çalışıyor, bir saatte henüz çalışmadı ([örnek](../../examples/pebble/README.md)).
- **Apple Watch:** bir SwiftUI uygulamasındaki sayfa; Apple Watch uygulamalara Metal vermediği için CPU çizer, kurma koluyla kaydırılır. Apple’ın simülatöründe çalıştı, ama henüz bir saatte çalışmadı ([örnek](../../examples/apple-watch/README.md)).
- **Android TV ve Google TV:** izlenecekleri gösteren ve oynatan, kumandayla kullanılan bir uygulama. Her gece Google’ın TV emülatöründe çalışıyor, gerçek bir televizyonda henüz çalışmadı ([örnek](../../examples/tv/README.md), [nasıl](../../docs/guide.md#a-tv)).
- **Apple TV:** aynı uygulama; kumandanın düğmeleriyle ve dokunmatik yüzeyinde kaydırma, fiske ve daire hareketleriyle kullanılır. Düğmelerine her gece Apple’ın simülatöründe basılıyor, orada CPU çiziyor. Bir Apple TV’nin GPU’suyla çizim ve gerçek bir kumandada kaydırma henüz denenmedi ([örnek](../../examples/tv/README.md#on-an-apple-tv)).
- **Platformlar:** CI, Ruin’i Windows (x86-64 ve ARM), macOS (Apple çipleri ve Intel), Linux (x86-64, 64 bit ve 32 bit ARM, glibc ve musl) ve web üzerinde test eder. Her gece ayrıca iPhone ve Apple TV simülatörlerinde ve Android’in saat, araba ve TV emülatörlerinde uygulamalar çalıştırır. RISC-V Linux ve FreeBSD için yalnızca Ruin’in derlendiğini denetler. Ruin, [Android](../../examples/android/README.md) ve [iPhone](../../examples/ios/README.md) üzerinde telefonun kendi görünümüyle, [bir Wear OS saatinde](../../examples/wear/README.md) ve [bir arabanın kendi ekranında](../../examples/car/README.md) koca bir uygulama çizebilir. iPhone uygulaması iPad’de ve [Apple Vision Pro](../../docs/guide.md#an-ios-app) üzerinde bir pencerede de açılır. Orada Apple’ın simülatöründe çalıştı, ama henüz gerçek bir Vision Pro’da çalışmadı.
- **HarmonyOS:** sistemin kendi türünden, içinde hiç Android olmayan bir uygulama: sayfa dokunmaya yanıt verir, telefonun klavyesini, yazı tipini, emojilerini ve koyu modunu kullanır. HarmonyOS’un altındaki açık kaynaklı sistem olan OpenHarmony’nin bir emülatöründe çalışıyor, henüz bir Huawei telefonda çalışmadı ([örnek](../../examples/harmony/README.md)).
- **Web:** WebAssembly olarak aynı çizici, WebGPU ya da WebGL 2 üzerinde, ikisi de yoksa CPU’da ([deneme alanı](https://azazel-labs.github.io/Ruin/playground/)).
- **Cloud Phone:** ucuz tuşlu telefonlarda bir pazar tezgâhının kasası. Bu telefonların uygulamaları, telefona ne çizeceğini gönderen bir sunucudaki tarayıcıda çalışır. Sayfa ve tuşlar WebAssembly olarak Ruin’de; onları 240’a 320 ve 128’e 160’ta tarayıcının kendi metni ve kutuları gösteriyor. Telefon gibi ayarlanmış Chrome’da çalışıyor, Cloud Phone’da henüz çalışmadı ([örnek](../../examples/cloud-phone/README.md)).

[`docs/engines.md`](../../docs/engines.md), Ruin’i kendi motorunuza koymayı adım adım anlatır, [`docs/input.md`](../../docs/input.md) ise girdisini bağlamayı.

Beş motorda. Sayfayı Ruin çizer, gerisini oyun yapar:

<table>
<tr><td width="50%"><a href="../../examples/unreal/README.md"><img src="../../examples/unreal/fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen"></a><br>
<b>Unreal Engine 5</b>, Third Person şablonunun üzerinde</td>
<td width="50%"><a href="../../examples/unity/README.md"><img src="../../examples/unity/boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow"></a><br>
<b>Unity 6</b>, Boat Attack’ın üzerinde</td></tr>
<tr><td width="50%"><a href="../../examples/godot/README.md"><img src="../../examples/godot/shooter.webp" width="100%" alt="The player's robot fights red ones in a reactor hall: each has its health over its head, hits and kills are marked, and the radar turns with the camera"></a><br>
<b>Godot 4</b>, Third Person Shooter demosunun üzerinde</td>
<td width="50%"><a href="../../examples/bevy/README.md"><img src="../../examples/bevy/cake.webp" width="100%" alt="An alien crosses a board of tiles to a cake before its tag counts down to nothing: the score pops up, the sugar bar fills, and the minimap follows both"></a><br>
<b>Bevy</b>, Alien Cake Addict’in üzerinde</td></tr>
<tr><td width="50%"><a href="../../examples/lumina/README.md#a-page-in-a-world"><img src="../../examples/lumina/orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list"></a><br>
<b>Lumina</b>, sayfa dünyanın içinde, izlediği mekanik gezegen modelinin arkasında duruyor</td>
<td width="50%"><a href="../../examples/lumina/README.md#a-hud-and-a-menu"><img src="../../examples/lumina/wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved"></a><br>
Yine <b>Lumina</b>, küçük bir oyunun HUD’u ve duraklatma menüsüyle</td></tr>
</table>

İlk dört demo kendi yapımcılarınındır: her örneğin README’si kimin olduğunu, hangi lisansta olduğunu ve sayfanın üzerine nasıl konacağını söyler.

<a id="skeuomorphic-controls-made-of-your-games-meshes"></a>

## Oyununuzun mesh’lerinden yapılmış skeuomorfik denetimler

Bir sayfanın denetimleri sayfada olmak zorunda değil. Bir Unreal örneği olan [Cold Berth](../../examples/unreal/README.md#cold-berth)’te mağaza bir hologramdır ve denetimlerinden ikisi tezgâhın üzerindeki nesnelerdir: onu karartan bir kol ve satın alan büyük bir düğme.

<a href="../../examples/unreal/README.md#cold-berth"><img src="../../examples/unreal/cold-berth-counter.webp" width="100%" alt="A pilot in a dark ship walks up to a counter and a store opens over it as a hologram. By gamepad, the lever on the counter lights up and is pulled one way and the other, and the hologram brightens and dims with it; then the big yellow button is pressed: it sinks, turns green, and the rounds are bought"></a>

Kol ve düğme, üzerlerinde Unreal’ın ışıkları ve gölgeleriyle, Unreal’ın kendi mesh’leridir. Aynı zamanda mağazanın HTML’inde düz bir kaydırıcı ve düz bir düğmedirler:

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

- **Denetim Ruin’dedir.** `appearance: host(...)`, oraya hiçbir şey boyamamasını söyler. Ruin yine de kaydırıcının değerini tutar; üzerine gelmeyi, basmayı, odağı, fareyi ve oyun kolunu yönetir, düğmeye basılınca da oyunu çağırır.
- **Nesne Unreal’dadır.** Kaydırıcının değeri değiştikçe kol sallanır, fare de mesh’in kendisini tutabilir.
- **His CSS’tedir.** Düğmenin ne kadar hızlı battığı ve odaktayken, basılıyken ya da fazla pahalıyken nasıl parladığı, Unreal’ın değiştikçe okuduğu, geçişli özel özelliklerdir.

Pilotun sırtı boyunca uzanan ışıklar da aynı şekilde çalışır: giysinin üzerindeki mesh’lerdir ve onları sağlığı gösteren bir sayfa yakar. [Kendinizinkini yapmak](../../examples/unreal/README.md#controls-the-game-draws) bir bileşen ve birkaç satır C++ ister, [her motor](../../docs/engines.md#controls-the-engine-draws) da aynısını Ruin’in API’siyle yapabilir.

<a id="on-devices-large-and-small"></a>

## Büyük ve küçük cihazlarda

Minikler, telefonlar, saatler, bir araba, bir televizyon, bir e-okuyucu, bir başlık ve gözlükler, her biri kendi emülatöründe ya da simülatöründe, Meta’nın gözlüğü ile Cloud Phone ise Chrome’da kendi boyutlarında kaydedildi:

<table>
<tr><td width="27%"><a href="../../examples/playdate/README.md"><img src="../../examples/playdate/lantern-bay.webp" width="100%" alt="The menu in the simulator: the crank scrolls to the end of the list, White on black is turned on and off, and the crank scrolls back"></a><br>
<b>Playdate</b></td>
<td width="24%"><a href="../../examples/gba/README.md"><img src="../../examples/gba/lantern-bay.webp" width="100%" alt="The menu in the emulator: the focus moves down the list, the difficulty goes to Hard, Easy and back to Normal, tips are turned off and on, the music goes up and down, and the list scrolls to its end and back"></a><br>
<b>Game Boy Advance</b></td>
<td width="22%"><a href="../../examples/handheld/README.md"><img src="../../examples/handheld/handheld.webp" width="100%" alt="The launcher on a handheld's screen: the buttons move between games, and Snake, a puzzle of merging tiles and a game of bricks are played, each opening from the menu and going back to it"></a><br>
<b>Linux’lu retro el konsolu</b></td>
<td width="27%"><a href="../../examples/epaper/README.md"><img src="../../examples/epaper/dashboard.webp" width="100%" alt="A home dashboard on a simulated panel through a day: it flashes, then only what changed moves, leaving faint ghosts, until another flash clears them"></a><br>
<b>Elektronik kâğıt</b></td>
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
<b>Linux’lu telefonlar</b></td>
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
<b>Android TV ve Google TV</b>; aynı uygulama Apple TV’de de çalışır</td>
<td width="46%"><a href="../../examples/ios/README.md#on-an-apple-vision-pro"><img src="../../examples/ios/vision.webp" width="100%" alt="The iPhone's settings in a window in a living room, in the simulator: each row lights up as it's looked at, pinches turn two of them on and off, and the volume is dragged"></a><br>
<b>Apple Vision Pro</b>, iPhone örneği burada olduğu gibi açılır</td>
</tr>
</table>

Ve bir terminalde, önce karakterlerle, sonra bazı terminallerin gösterebildiği piksellerle. Program, SSH üzerinden başka bir makinede olabilir:

<a href="../../examples/terminal/README.md"><img src="../../examples/terminal/noodles.webp" width="100%" alt="A noodle counter in Windows Terminal: a mouse picks the broth and the toppings, which land in the bowl, a name is typed, and the order is cooked and called out; on the way the page goes from characters to pixels and back"></a>

Ve hiç masaüstü olmayan Linux’ta, ekranın tamamı, klavye ve fare sayfanındır:

<a href="../../examples/installer/README.md"><img src="../../examples/installer/installer.webp" width="100%" alt="An operating system's installer in a virtual machine: from a text sign-in prompt to the page, where a mouse picks the German keyboard and a disk, a name and a password are typed, a bar fills as it installs, and the sign-in prompt is back"></a>

Kendi uygulamanıza başlamak için:

```sh
cargo add ruin --features window,im,widgets
```

<a id="shitposts"></a>

## Shitpost’lar

Bunların hiçbirine kimsenin ihtiyacı yoktu. Yine de her biri HTML ve CSS ile yazılmış bir sayfa olarak başlıyor ve burada hiçbir şey maket değil.

<table>
<tr><td colspan="2"><img src="../../docs/readme/giant.webp" width="100%" alt="A game under a pink sky where everything is made of UI. The player is a white mouse pointer with a blue text cursor for a hammer. It hits a green play button, and a giant climbs out of the ground: a settings window named giant.prefs for a body, a slider for an arm, a screen for a face and the Terms of Use for legs. The pointer climbs to its chest, unchecks Armor, and gray plates fly off; it sets Target to Itself, and the giant punches itself. The giant shakes, and a message says Shake to undo. At the end the pointer drags its Size slider down, confetti flies, and the giant is no bigger than the pointer"><br>
<b>Kendi ayarlarında yendiğiniz bir boss</b>: siz bir fare imlecisiniz, dev ise kolları olan bir tercihler penceresi. Üstüne tırmanın, <code>Armor</code> işaretini kaldırın ve <code>Target</code> ayarını <code>Itself</code> yapın. Sallanıp geri alarak karşı koyuyor, ama kendi yumruklarından üçünü yedikten sonra <code>Size</code> ayarını aşağı çekip onu aşağı yukarı kendi boyunuza indirebiliyorsunuz. Üzerindeki her denetim Unreal Engine 5’te gerçekten çalışıyor, oynayan ise bir bot. Eğlencelik bir yan projeydi, indirilecek bir şey yok.</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#magpie"><img src="../../examples/unreal/magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal"></a><br>
<b>Ayak parmağınızı çarpabileceğiniz bir kayıt menüsü</b>: kasetçalar, kasetler ve etiket makinesi birer web sayfası; Unreal da üzerlerindeki her tuşu, harfi ve makarayı katı, ışık alan bir nesneye dönüştürüyor. Bir tuşun ne kadar kalın olduğu ve ne kadar battığı <code>--depth</code> ve <code>--lift</code> özel özellikleri, basmak ise düpedüz <code>:active</code>. Kartına başka bir CSS yazın, siz yazdıkça tuşlar değişsin. Evet, geri sarmanız gerekiyor (<a href="../../examples/unreal/README.md#magpie">örnek</a>).</td></tr>
<tr><td colspan="2"><a href="../../examples/unreal/README.md#fireflies"><img src="../../examples/unreal/fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all"></a><br>
<b>40.000 ateş böceği, bir menü</b>: sayfada her sayfadaki gibi düğmeler, kaydırıcılar ve hover stilleri var, ama hiç çizilmiyor, resim olarak bile. Unreal, Ruin’e harflerinin ve çizgilerinin nerede olduğunu soruyor, her ateş böceği de bunların birinde kendi yerine uçuyor (<a href="../../examples/unreal/README.md#fireflies">örnek</a>, <a href="https://azazel-labs.github.io/Ruin/fireflies/">▶ canlı</a>).</td></tr>
<tr><td width="50%"><a href="../../examples/calculator/README.md"><img src="../../examples/calculator/ti89.webp" width="100%" alt="A periodic table on the calculator's screen: the arrows go from hydrogen to beryllium and down its column, typing 79 shows gold and typing 92 uranium"></a><br>
<b>TI-89’da Flexbox</b>, 1998’den kalma bir grafik hesap makinesinde. Bir tuş 1,2 saniye sürüyor. Kimya dersi daha uzun sürüyor.</td>
<td width="50%"><a href="../../examples/streamdeck/README.md"><img src="../../examples/streamdeck/going-live.webp" width="100%" alt="A page on a virtual Stream Deck: a light slides from one key to the next, Go live floods all fifteen keys with red and counts 3, 2, 1 across them, and the deck turns from night to sunrise"></a><br>
<b>On beş tuşun ardında tek sayfa</b>: kimileri bir Stream Deck görür. Biz parmaklıklar ardında çok küçük bir ekran gördük.</td></tr>
<tr><td width="50%"><a href="../../examples/3ds/README.md"><img src="../../examples/3ds/satchel.webp" width="320" alt="An inventory on both screens in the emulator: the D-pad goes through it and a tonic is used, a finger picks a pearl and sells it for 60 coins, bread is eaten, and a lantern is taken in hand"></a><br>
<b>Gözlüksüz 3D CSS</b>: Nintendo 3DS’in kaydırıcısı yukarıdayken seçtiğiniz şey limanın önünde duruyor.</td>
<td width="50%"><a href="../../examples/papers3/README.md"><img src="../../examples/papers3/shopping.webp" width="216" alt="A shopping list on simulated electronic paper: a finger ticks three things off, the list follows it and glides on, smearing until it stops, and Start over unticks them"></a><br>
<b>Elektronik kâğıtta akıcı kaydırma</b>; oysa kâğıt kıpırdamamayı yeğlerdi. Program her mürekkep noktasını kendisi itip duruyor.</td></tr>
</table>

Son dördü şimdiye kadar yalnızca emülatör ve simülatörlerde, bir de Linux’un gerçek sandığı sanal bir Stream Deck’te çalıştı. Sizde biri var mı? [Nasıl gittiğini anlatın](#tried-by-humans). Daha beterini berbat ettiyseniz de [Discord’da bize gösterin](https://discord.gg/utUp8xXV9e).

<a id="ui-for-everybody"></a>

## Herkes için arayüz

Birinin okuyamadığı, erişemediği ya da duyamadığı bir menü, kilitli bir kapıdır. Onu bugün nelerin açtığı, her birinin arkasında testlerle, ve henüz nelerin açmadığı burada.

- 🔊 **Ekran okuyucular.** Her sayfa üzerinde ne olduğunu söyler: adlar, roller, değerler, tablolar ve az önce ne değiştiği. Testler bunların hepsini Chrome’un kendi erişilebilirlik ağacında arar ve Unity, Unreal ile Bevy’ye ne söylendiğini denetler. Gerçek bir ekran okuyucu olan Orca, Linux’ta Ruin’in penceresinde ve Chrome’da sayfaları sesli okudu.
- ⌨️ **Fare gerekmez.** Tab, ok tuşları ya da oyun kolu denetimden denetime geçer; aynı ekranı paylaşan oyuncuların her birinin kendi odağı vardır.
- 🌍 **Oyuncularınızın dilleri.** Bir sayfadaki `{t('menu.start')}` sözcükleri kodunuza sorar, sayfa da çalışırken dil değiştirir. Aynı sayfa sağdan sola gider, satırlar dik durabilir, metin de daha uzun bir çeviri sığsın diye küçülebilir. [Nasıl](../../docs/localization.md)
- 🎚️ **Oyuncunun kendi ayarları.** Sisteminden daha az hareket ya da daha çok kontrast isteyenin sözü, tarayıcıdaki gibi dinlenir: `@media (prefers-reduced-motion: reduce)` Ruin’in penceresinde ve web’de çalışır. Pencere, metni hangi boyutta istediklerini de bilir.
- 🔎 **Yayımlamadan önce bir denetim.** `ruin check --access` adı olmayan denetimleri, fazla soluk metni ve fazla küçük düğmeleri bulur.

**Henüz yok:** macroquad, Lumina, ses eklentileri ve konsollarda ekran okuyucular, çevirilerde çoğullar ve tarihler, Tayca, Laoca, Kmerce ve Birmancada sözcükler arasında satır sonları ve Windows’un karşıtlık temaları.

**Henüz denenmedi:** Orca, dinlediğimiz tek ekran okuyucu. Godot’nunkine de sayfada ne olduğu söyleniyor, ama orada bir sayfa okuyan test yok. NVDA, Ekran Okuyucusu, VoiceOver, TalkBack, anahtar denetimi ya da braille ekran kullanıyorsanız [nasıl gittiğini anlatın](#tried-by-humans). İyi olduğunu varsaymaktansa kötü olduğunu duymayı yeğleriz.

<a id="tried-by-humans"></a>

## İnsanlar denedi

Testler Ruin’in bir yerde çalıştığını söyleyebilir, ama orada iyi olup olmadığını söyleyemez. Bu yüzden onu insanlar puanlıyor. Bu yerlerden birinde kullandınız mı? Altındaki mavi sözcüklere tıklayıp nasıl gittiğini anlatın. Bir yerin yıldızları, oranın yorumlarını açar:

<table>
<tr>
<td rowspan="2"><b>🖥️ Bilgisayarlar</b></td>
<td nowrap>Windows<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Windows%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars-dark.svg"><img alt="Rating for Windows" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Windows&amp;place=Windows"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/windows-rate.svg"></picture></a></td>
<td nowrap>macOS<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20macOS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars-dark.svg"><img alt="Rating for macOS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20macOS&amp;place=macOS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/macos-rate.svg"></picture></a></td>
<td nowrap>Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars-dark.svg"><img alt="Rating for Linux" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux&amp;place=Linux"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>Masaüstü olmayan Linux<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20with%20no%20desktop%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars-dark.svg"><img alt="Rating for Linux with no desktop" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20with%20no%20desktop&amp;place=Linux%20with%20no%20desktop"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-console-rate.svg"></picture></a></td>
<td nowrap>Steam Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Steam%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars-dark.svg"><img alt="Rating for Steam Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Steam%20Deck&amp;place=Steam%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/steam-deck-rate.svg"></picture></a></td>
<td nowrap>Elgato Stream Deck<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Elgato%20Stream%20Deck%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars-dark.svg"><img alt="Rating for Elgato Stream Deck" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Elgato%20Stream%20Deck&amp;place=Elgato%20Stream%20Deck"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/stream-deck-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="2"><b>📱 Telefonlar ve tabletler</b></td>
<td nowrap>Android uygulaması<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars-dark.svg"><img alt="Rating for Android app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20app&amp;place=Android%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/android-rate.svg"></picture></a></td>
<td nowrap>iPhone ya da iPad uygulaması<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20iPhone%20or%20iPad%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars-dark.svg"><img alt="Rating for iPhone or iPad app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20iPhone%20or%20iPad%20app&amp;place=iPhone%20or%20iPad%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ios-rate.svg"></picture></a></td>
<td nowrap>Linux’lu telefon<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars-dark.svg"><img alt="Rating for Linux phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20phone&amp;place=Linux%20phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/linux-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td nowrap>HarmonyOS uygulaması<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20HarmonyOS%20app%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars-dark.svg"><img alt="Rating for HarmonyOS app" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20HarmonyOS%20app&amp;place=HarmonyOS%20app"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/harmony-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🌐 Web</b></td>
<td nowrap>Bilgisayarda tarayıcı<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20computer%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars-dark.svg"><img alt="Rating for Browser on a computer" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20computer&amp;place=Browser%20on%20a%20computer"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-rate.svg"></picture></a></td>
<td nowrap>Telefonda ya da tablette tarayıcı<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Browser%20on%20a%20phone%20or%20tablet%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars-dark.svg"><img alt="Rating for Browser on a phone or tablet" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Browser%20on%20a%20phone%20or%20tablet&amp;place=Browser%20on%20a%20phone%20or%20tablet"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/web-phone-rate.svg"></picture></a></td>
<td nowrap>Cloud Phone<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Cloud%20Phone%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars-dark.svg"><img alt="Rating for Cloud Phone" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Cloud%20Phone&amp;place=Cloud%20Phone"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/cloud-phone-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="3"><b>🎮 Oyun motorları</b></td>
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
<td nowrap>Kendi motorunuz<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Your%20own%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars-dark.svg"><img alt="Rating for Your own engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Your%20own%20engine&amp;place=Your%20own%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/c-api-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>🧩 Diğer diller</b></td>
<td nowrap>Python<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Python%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars-dark.svg"><img alt="Rating for Python" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Python&amp;place=Python"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/python-rate.svg"></picture></a></td>
<td nowrap>Lua ya da LÖVE<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Lua%20or%20L%C3%96VE%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars-dark.svg"><img alt="Rating for Lua or LÖVE" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Lua%20or%20L%C3%96VE&amp;place=Lua%20or%20L%C3%96VE"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/lua-rate.svg"></picture></a></td>
<td nowrap>Motorsuz C#<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20C%23%20without%20an%20engine%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars-dark.svg"><img alt="Rating for C# without an engine" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20C%23%20without%20an%20engine&amp;place=C%23%20without%20an%20engine"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/csharp-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🪟 Başka programların içinde</b></td>
<td nowrap>Ses eklentisi<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Audio%20plugin%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars-dark.svg"><img alt="Rating for Audio plugin" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Audio%20plugin&amp;place=Audio%20plugin"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/audio-plugin-rate.svg"></picture></a></td>
<td nowrap>Terminal<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Terminal%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars-dark.svg"><img alt="Rating for Terminal" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Terminal&amp;place=Terminal"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/terminal-rate.svg"></picture></a></td>
<td nowrap>OBS’te katman<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Overlay%20in%20OBS%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars-dark.svg"><img alt="Rating for Overlay in OBS" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Overlay%20in%20OBS&amp;place=Overlay%20in%20OBS"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/obs-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>📺 Televizyonlar</b></td>
<td nowrap>Android TV ya da Google TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20TV%20or%20Google%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars-dark.svg"><img alt="Rating for Android TV or Google TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20TV%20or%20Google%20TV&amp;place=Android%20TV%20or%20Google%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/tv-rate.svg"></picture></a></td>
<td nowrap>Apple TV<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20TV%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars-dark.svg"><img alt="Rating for Apple TV" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20TV&amp;place=Apple%20TV"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-tv-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>📖 E-okuyucular</b></td>
<td nowrap>reMarkable ya da Kobo<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20reMarkable%20or%20Kobo%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars-dark.svg"><img alt="Rating for reMarkable or Kobo" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20reMarkable%20or%20Kobo&amp;place=reMarkable%20or%20Kobo"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ereader-rate.svg"></picture></a></td>
<td></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>⌚ Saatler ve arabalar</b></td>
<td nowrap>Wear OS saat<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Wear%20OS%20watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars-dark.svg"><img alt="Rating for Wear OS watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Wear%20OS%20watch&amp;place=Wear%20OS%20watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/wear-rate.svg"></picture></a></td>
<td nowrap>Apple Watch<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Watch%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars-dark.svg"><img alt="Rating for Apple Watch" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Watch&amp;place=Apple%20Watch"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/apple-watch-rate.svg"></picture></a></td>
<td nowrap>Android Automotive araba<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Android%20Automotive%20car%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars-dark.svg"><img alt="Rating for Android Automotive car" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Android%20Automotive%20car&amp;place=Android%20Automotive%20car"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/car-rate.svg"></picture></a></td>
</tr>
<tr>
<td rowspan="1"><b>🥽 Başlıklar</b></td>
<td nowrap>VR başlığının tarayıcısı<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20VR%20headset%27s%20browser%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars-dark.svg"><img alt="Rating for VR headset's browser" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20VR%20headset%27s%20browser&amp;place=VR%20headset%27s%20browser"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vr-rate.svg"></picture></a></td>
<td nowrap>Apple Vision Pro<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Apple%20Vision%20Pro%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars-dark.svg"><img alt="Rating for Apple Vision Pro" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Apple%20Vision%20Pro&amp;place=Apple%20Vision%20Pro"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/vision-pro-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="1"><b>👓 Akıllı gözlükler</b></td>
<td nowrap>Meta Ray-Ban Display<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Meta%20Ray-Ban%20Display%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars-dark.svg"><img alt="Rating for Meta Ray-Ban Display" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Meta%20Ray-Ban%20Display&amp;place=Meta%20Ray-Ban%20Display"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/ray-ban-display-rate.svg"></picture></a></td>
<td nowrap>Even Realities G2<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Even%20Realities%20G2%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars-dark.svg"><img alt="Rating for Even Realities G2" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Even%20Realities%20G2&amp;place=Even%20Realities%20G2"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/even-g2-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="2"><b>👾 El konsolları</b></td>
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
<td nowrap>Linux’lu retro konsol<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Linux%20retro%20handheld%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars-dark.svg"><img alt="Rating for Linux retro handheld" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Linux%20retro%20handheld&amp;place=Linux%20retro%20handheld"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/handheld-rate.svg"></picture></a></td>
<td></td>
</tr>
<tr>
<td rowspan="4"><b>🕹️ Minik şeyler</b></td>
<td nowrap>Gömülü Linux cihazı<br>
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
<td nowrap>Elektronik kâğıt<br>
<a href="https://github.com/Azazel-Labs/Ruin/issues?q=is%3Aissue%20label%3Arating%20label%3A%22tried%3A%20Electronic%20paper%22"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars-dark.svg"><img alt="Rating for Electronic paper" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-stars.svg"></picture></a><a href="https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml&amp;title=Rating%3A%20Electronic%20paper&amp;place=Electronic%20paper"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate-dark.svg"><img alt="Rate it" src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/ratings/epaper-rate.svg"></picture></a></td>
<td></td>
</tr>
</table>

*Not on a real one yet* (henüz gerçeğinde değil), Ruin’in orada çalıştıysa bile yalnızca bir emülatörde, simülatörde ya da sanal makinede çalıştığı anlamına gelir. Orada ilk puan veren kişi bunu değiştirir.

Her hesap, her yer için bir kez, en yeni puanıyla, altı ay boyunca sayılır. İyisiyle kötüsüyle [insanların ne dediğini](https://github.com/Azazel-Labs/Ruin/issues?q=label%3Arating) ya da [aynı tabloyu yazıyla](https://github.com/Azazel-Labs/Ruin/blob/ratings/README.md) okuyun.

<a id="fast-and-measured"></a>

## Hızlı ve ölçülmüş

Bir kareyi çizip bitirmek ne kadar sürer? **CPU modunda** CI, her sürümde bütün sahneleri tek bir Linux makinesinde çalıştırır. Ruin ve ThorVG doğrudan CPU’da çizer. Dear ImGui, egui ve RmlUi o CPU’da yazılımsal grafik sürücüleri kullanır. ThorVG, elle yerleştirilmiş bir düzeni çizer. Makinenin CPU’su sürümden sürüme değişebilir.

Her hücre, mikrosaniye cinsinden en son ortanca değeri ve bunun o satırdaki en hızlı süreye göre ne kadar sürdüğünü gösterir. **1× en hızlısıdır. 2× iki kat uzun sürer.** Fark büyüdükçe çarpanlar yeşilden sarıya döner. Alttaki çizgi o kütüphaneyi sürümler boyunca izler. Aşağısı daha hızlıdır. Kısa çizgi, sonuç olmadığı anlamına gelir.

<a href="https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&amp;suite=software-1x&amp;measure=complete_us"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed-dark.svg"><img alt="CPU mode. Median time to finish drawing a frame in Ruin, Dear ImGui, egui, RmlUi and ThorVG by release from 0.219.0 on Linux x64. Lower is better." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/completed.svg"></picture></a>

Bir sürüme bakmak için [performans geçmişinde](https://azazel-labs.github.io/Ruin/history/?setup=linux-x64@*&suite=software-1x&measure=complete_us#detail-title) **Version**, sürümleri tek bir donanımda karşılaştırmak için **Hardware** seçin. [Her sahnenin nasıl ölçüldüğüne](../../bench/README.md#completed-rendering-and-the-software-fallback) ve [bir kareyi hazırlamanın CPU süresine](../../bench/README.md#frame-preparation) de bakın.

**GPU modu yakında geliyor.** [Linux’lu profil çıkarma bilgisayarını](../../bench/README.md#gpu-mode) henüz kurmadık. Bir kareyi güncelleyip ekran dışında çizme süresini, bir değişikliği [ekranda](../../bench/README.md#comparing-pages-on-screen) görmek için ne kadar beklediğinizden ayrı ölçeceğiz.

<a href="../../bench/README.md#gpu-mode"><picture><source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu-dark.svg"><img alt="Planned GPU comparisons on a Core i5-14400F and GeForce GTX 1650. Ruin, Dear ImGui, egui, RmlUi and ThorVG offscreen. Chrome, Firefox, WebKitGTK, Flutter with Impeller and Dioxus on screen, plus Safari on a Mac." src="https://raw.githubusercontent.com/Azazel-Labs/Ruin/bench-data/gpu.svg"></picture></a>

<a id="web-standards"></a>

## Web standartları

Tarayıcı üreticileri web standartları için ortak bir test takımı paylaşır: [web-platform-tests](https://github.com/web-platform-tests/wpt). Ruin, bunun JavaScript gerektirmeyen CSS testlerini çalıştırır: her biri, daha basit CSS ile yazılmış ikinci bir sayfayla pikseli pikseline aynı çıkması gereken bir sayfadır. 30 Aralık 2026’da Ruin **21.317 testin 15.735’ini**, yani %74’ünü geçti. Bu, flexbox’ta 933’te 815, arka planlarda 487’de 394 ve grid’de 1.678’de 1.350 demektir. Testler CSS’in tamamını kapsar, dolayısıyla sayfa sonları gibi Ruin’de olmayanları da.

[CSS’in her bölümünün sonuçları](https://azazel-labs.github.io/Ruin/conform/#standards), `main` her değiştiğinde yapılan yeni bir çalıştırmadan gelir; geçen bir test artık geçmediğinde gece denetimi başarısız olur.

[Uyumluluk raporu](https://azazel-labs.github.io/Ruin/conform/#compatibility), W3C’nin tanımladığı her CSS özelliğini, seçicisini, at-kuralını ve fonksiyonunu, Ruin’in bunu destekleyip desteklemediğini ve bütün büyük tarayıcılarda olup olmadığını listeler.

<a id="learn-more"></a>

## Daha fazlası

- [Başlarken](../../docs/start.md): boş bir klasörden, UI’si çalışan bir pencereye; ve hangi yazma yolunu seçmeli.
- [API belgeleri](https://docs.rs/ruin): her Rust türü ve metodu, örneklerle.
- [Bütün belgeler](../../docs/README.md), konularına göre.
- [Ruin’i kullanmak](../../docs/guide.md): Rust API’si, anlık mod, widget’lar, veri bağlama, efektler, C’den gömme ve geliştirme araçları.
- [Tasarım](../../docs/design.md): plan, CSS alt kümesi ve bugün tarayıcıdan farklı olanlar.
- [Motorlar](../../docs/engines.md), [3B dünyada sayfalar](../../docs/world.md), [girdi](../../docs/input.md), [iş parçacıkları ve işler](../../docs/jobs.md), [denetleyici](../../docs/inspector.md) ve [yerelleştirme](../../docs/localization.md).
- [Değişiklik günlüğü](../../CHANGELOG.md).
- [Katkıda bulunma](../../CONTRIBUTING.md) ve [bir güvenlik sorununu](../../SECURITY.md) özel olarak bildirme.
- Sorular, fikirler ya da bununla yaptığınız bir şey: [Discord’a gelip selam verin](https://discord.gg/utUp8xXV9e).

<a id="license"></a>

## Lisans

[MIT-0](../../LICENSE): istediğiniz her şey için kullanın, kaynak göstermeniz gerekmez. Yine de oyununuzun jeneriğinde Ruin’den söz etmek isterseniz [basın kitinde](https://azazel-labs.github.io/Ruin/press/) logo ve yapıştırılacak satırlar var.

Yerleşik Inter yazı tipi SIL Open Font License altındadır ([`crates/ruin/fonts/Inter-OFL.txt`](../../crates/ruin/fonts/Inter-OFL.txt)), formüllerin dizildiği STIX Two Math da öyle ([`crates/ruin/fonts/STIXTwoMath-OFL.txt`](../../crates/ruin/fonts/STIXTwoMath-OFL.txt)). Yerleşim test sayfaları Taffy’nindir, onun MIT lisansı altındadır ([`conform/taffy/LICENSE`](../../conform/taffy/LICENSE)), Ahem yazı tipleri ise kamu malıdır ([`conform/fonts/COPYING`](../../conform/fonts/COPYING)). Gerisi [Notices.md](../../Notices.md) dosyasında listelenir.
