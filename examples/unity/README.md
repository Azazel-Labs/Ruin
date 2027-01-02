# Ruin in Unity

A Unity 6 project that shows a page written in HTML and CSS over the game: `RuinOverlay`, a component that
owns a Ruin document loaded from `StreamingAssets`, sends it Unity's input, updates it every frame, and draws it. It
uses Ruin's C API through the generated C# bindings ([docs/csharp.md](../../docs/csharp.md)).

## Layout

- `Packages/com.azazel-labs.ruin`: an embedded package, `Ruin.Runtime` (unsafe code allowed).
  - `Runtime/RuinOverlay.cs`: the component. Its `Document` is the page; `PageEvent` hands over the page's event
    log before each update (activations, presses, keys); its `Model` gives the page's markup its values;
    `PointerTaken` and `KeyboardTaken` say whether the page
    took the last input, so the game leaves it alone.
    `RuinOverlay.Pages.cs` says which of several pages an input is for, and `UI/RuinRaycaster.cs` keeps Unity's own UI from a
    page's clicks.
    `RuinOverlay.InputSystem.cs` reads Unity's Input System package, and `RuinOverlay.InputManager.cs` the old Input
    Manager.
  - `Runtime/RuinPainter.cs`: draws a page on the GPU (see [Drawing](#drawing)), with the shaders in
    `Runtime/Resources/Ruin`. `Runtime/RuinViews.cs` draws the page's 3D views for it.
  - `Runtime/RuinPanel.cs`: a page that stands in the world (see [Pages in the world](#pages-in-the-world)).
    `RuinPanels.cs` draws them all, with `Universal` and `HighDefinition` for those pipelines' cameras.
  - `Runtime/RuinOverlay.Inspector.cs`: Ruin's inspector over the page (see [Inspector](#inspector)).
  - `Runtime/RuinOverlay.Touch.cs`: the page's touch controls as a gamepad
  - `Runtime/PageReader.cs`: the page for screen readers (see [Screen readers](#screen-readers)).
  - `Runtime/RuinVoice.cs`: the page read aloud (see [A voice of the game's own](#a-voice-of-the-games-own)).
  - `Runtime/RuinTranslator.cs`, `Runtime/Localization` and `Runtime/LocalizationPackage`: the page in the player's language (see
    [Translation](#translation)).
  - `Runtime/VirtualInput.cs`: a mouse, keyboard, touch screen and gamepad that aren't there, for tests of a game's UI
    (see [Testing](#testing)).
  - `Runtime/RuinKeys.cs`: Unity's keys as the UI Events names Ruin takes.
  - `Runtime/Bindings`, `Runtime/Plugins` and `Runtime/Shaders`: Ruin's C# bindings, native library and shader math,
    copied in by `sync.py` (git ignores them, as they're made from Ruin's sources).
- `Assets/StreamingAssets/Ruin/hud.html`: the page, a panel with a button, a field and a scrolling log.
- `Assets/RuinDemo/RuinDemo.cs`: the game's side. It adds a `RuinOverlay` to any scene that has none, counts the
  button's clicks into the page, and logs clicks the page didn't take.
- `Assets/PanelDemo`: a scene with a page in its world, whose buttons lift parcels.
- `Assets/Tests`: the page played through `VirtualInput`, and the GPU's frames checked against the CPU's, in Unity's Test
  Runner.
- `offline`: draws the pages [without Unity](#without-unity).
- `Assets/PlayerTests` and `player_tests.py`: the tests of a built game (see [Testing](#testing)).
- `translation_test.py`: the test of a page in Unity's localization.

## Running it

You need Unity 6, Rust, and Python 3. The project was made with Unity 6000.7. The package's code is C# 9 and .NET
Standard 2.1, which Unity has had since 2022.3, but it has only run in Unity 6.

1. `python examples/unity/sync.py` builds `ruin_capi` (release) and copies it, the bindings and the shaders into the package.
   Run it again after changing Ruin, with Unity closed: the editor keeps a native library it has loaded until it
   quits.
2. Open `examples/unity` in Unity Hub (Add project from disk).
3. Press Play in any scene. The page draws over the top-left corner; click Play, type a name, scroll the log. In
   `Assets/PanelDemo/PanelDemo.unity` a page stands in the world instead.

Emoji are drawn in Google's Noto Color Emoji, which is built in, unless a font of the page's has them. It
adds 5 MB, and `sync.py --no-emoji` leaves it out. The font is under the SIL Open Font License: ship [its text](../../crates/ruin-emoji/OFL.txt) with your game
(`sync.py` puts it beside the library).

With the Input System package installed and on (Project Settings > Player > Active Input Handling), as in this project,
the component reads that. Otherwise it reads the old Input Manager and IMGUI's key events, which compiles in Unity 6 but
hasn't been played: the tests need the Input System.

### A HUD for Boat Attack

<img src="boat-attack.webp" width="100%" alt="Four boats race between cliffs: the countdown ends, the order of the race changes as they overtake, and the map and the speedometer follow">

A page over [Boat Attack](https://github.com/Unity-Technologies/BoatAttack), Unity's demo of its Universal Render Pipeline:
your place, laps and time, the order of the race, a map drawn from the level's own waypoints, a speedometer, and a name
over each rival. Clone the game's `release/6000.3` branch, then:

```sh
python examples/unity/BoatAttack/install.py path/to/BoatAttack
```

It adds Ruin's package, the page and [`RaceHud.cs`](BoatAttack/RaceHud.cs), which reads the game's `RaceManager`; the
game's own scripts stay as they are. `--film` adds the script that raced for the clip.

That branch is made for Unity 6000.3. The clip was recorded in 6000.7, which needs two changes to the game: in its four
scripts that call `GetInstanceID()`, `GetEntityId().GetHashCode()` instead, and in `Skybox-Procedural-Universal.shader`,
an `#include` of the Universal Render Pipeline's `Core.hlsl` before its `Lighting.hlsl`.

Boat Attack is © 2018 Unity Technologies ApS, under the
[Unity Companion License](https://unity.com/legal/licenses/unity-companion-license).

### In your own game

To use it in a game of your own, download `ruin-unity-X.Y.Z.zip` from [the newest
release](https://github.com/Azazel-Labs/Ruin/releases/latest), unpack it, close Unity, and run its `setup.bat` (`setup.sh` on
a Mac or Linux) with your project's folder. It installs Rust if you say so, builds Ruin's library with [Ruin from
crates.io](https://crates.io/crates/ruin), and puts the package in the project's `Packages`. From a checkout of Ruin, copy
`Packages/com.azazel-labs.ruin` there yourself, after `sync.py`.

It puts a first page in the project too: open the scene `Assets/FirstPage/FirstPage` and press Play. That's `first_page.html`
with its script `FirstPage.cs` beside it. Press its button, and change the HTML while the game runs. For the page over a game of
yours, add the script to any GameObject: the page fills the screen, and clicks go to it where it shows something and by it
everywhere else.

### Your class is the page

Inherit `RuinPage`, and the page beside your script shows its fields and calls its methods, by their names:

<!-- examples/unity/Assets/Shop/Shop.cs -->
```csharp
public class Shop : RuinPage
{
    public int gold = 25;
    public List<Item> items = new List<Item>
    {
        new Item { name = "Lamp", price = 12 },
        new Item { name = "Rope", price = 3 },
        new Item { name = "Map", price = 40 },
    };

    void Buy(Item item)
    {
        gold -= item.price;
        items.Remove(item);
    }
}
```

<!-- examples/unity/Assets/Shop/shop.html -->
```html
<h1>{{gold}} gold</h1>
{{for item in items}}<div class="item">
  <span>{{item.name}}, {{item.price}} gold</span>
  <button on:activated="{{buy(item)}}" disabled="{{item.price > gold}}">Buy</button>
</div>{{/for}}
{{if !items}}<p>Sold out</p>{{/if}}
```

Add the script to a GameObject and press Play. That's all of it.

- **The page is found by the class's name.** `PauseMenu.cs` shows `PauseMenu.html`, `pause_menu.html` or `pause-menu.html` in the
  same folder. It needn't be in `StreamingAssets`: a build takes it along, with the style sheets, pictures and fonts it names.
- **Saving the page shows at once,** while the game plays.
- **An ordinary field is enough,** or a property, private ones too. `{{max_health}}` and `{{maxHealth}}` are both `MaxHealth`.
  Each frame, Ruin reads the ones the page uses and compares them with what it shows, so there's nothing to call when one
  changes, and `bool Low => health < 20` works. Set in the inspector, a value shows while the game plays.
- **`Start`, `Update` and the rest are yours,** with no `base` to call.
- **Lists** are anything C# can go through: a `List<T>`, an array, a LINQ query. `{{item.name}}` is the object's `name`.
- **`buy(item)` gives your method the object itself,** out of your list. Numbers, texts and bools go as they are.
- **`buy(row)` gives its place,** an `int`: `{{for item, row in items}}` names it. It's the place of what was pressed, even if
  the list has changed since it was drawn, and nothing is called for an item that's gone.
- **A `Dictionary`** is a list of its entries: `{{for entry in prices}}`, then `{{entry.key}}`, and `{{entry.value}}` or
  `{{entry.value.price}}`. `buy(entry.key)` gives the key.
- **`{{percent(health, max)}}`** shows what your `Percent` returns.
- **`value="{{volume}}"`** goes both ways: a slider moves, and `volume` is set.
- **A wrong name is an error** in the console, with its line: ``hud.html:3:4: `helth`: Hud has no Helth. Did you mean Health?``
- **In the world,** add a [`RuinPanel`](#pages-in-the-world) to the object, and the page stands there instead of over the screen.
- **A build parses the pages,** those in `StreamingAssets` too, so the game doesn't: it puts `page.html.cooked` beside each in the
  build, never in your project, and says in the console what's wrong with a page, with its file and line. There's nothing to
  turn on.
- **Stripping** keeps what your pages' classes have, their items', and that of every class that derives from those, as the
  build writes a `link.xml` for them. Tried in Windows games with the highest stripping, with Mono and with IL2CPP, which
  phones and consoles use; not on a phone or a console yet.

Reading a list of a thousand rows every frame takes time and makes garbage, so page through one that long.
[docs/binding.md](../../docs/binding.md) has everything markup can say.

### A page without a class

A `RuinOverlay` on a GameObject shows the page you set, a path under `StreamingAssets`, and `PageEvent` says what happened on it:

```csharp
overlay.PageEvent += e =>
{
    if (e.kind == RuinNative.RUIN_EVENT_ACTIVATED && e.node == overlay.Document.Element("play")) StartGame();
};
```

Its `Model` takes values one by one. Give every value, function and handler the page names in the frame you first ask for
it (it's null until the page is open), and after that whenever they may have changed:

```csharp
overlay.Model.Set("gold", player.Gold);
overlay.Model.SetList("shop", shop.Items, ("name", i => i.Name), ("price", i => i.Price));
overlay.Model.Handler("buy", 1, args => shop.Buy(args[0].ToString()));
```

### Pictures, shapes and the rest

A texture of the game's can be a picture on the page, a camera's `RenderTexture` among them:

```csharp
overlay.SetImageTexture("minimap", minimapTarget);  // <img src="minimap">, or url(minimap) in the page's styles
```

The page draws from the texture itself, which is never copied, so what the camera draws shows each frame, with the page's corners,
fits, masks and filters. Say `RuinAlpha.Transparent` for a render texture whose alpha counts. It stays for the pages opened after this one, and
`null` takes it back. For a document of your own, a `RuinTextures` does the same.

`overlay.Document.Shapes()` lists each letter, box, border and vector path the page drew, with its place and color, and
`Outline(i)` the curves around one: make meshes, particles or splines of them that
[follow the page](../../docs/csharp.md#a-pages-shapes).

Anything else in the C API is a `RuinNative` call with `overlay.Document.Raw`.

## Pages in the world

<img src="panel.webp" width="100%" alt="A curved panel lists three parcels, one of them picked and lifted off the panel, and that parcel floats in front of it, over its shadow">

Add a `RuinPanel` to an object, and its page stands there:

```csharp
var panel = wall.AddComponent<RuinPanel>();
panel.page = "Ruin/shop.html";
panel.pageSize = new Vector2Int(1280, 720);
panel.width = 1.8f;    // the world's units
panel.curve = 40;      // degrees
panel.PageEvent += OnPageEvent;
```

Each camera draws it straight into its frame, with no texture of the page between. So it's as sharp as the screen from any
distance, what's in front hides it, and what the page lifts with `translateZ` stands off it.
[Pages in a 3D world](../../docs/world.md) says how to write one, and `Assets/PanelDemo` is the example in the picture.

| Field | Meaning |
|---|---|
| `page`, `pageSize` | The page, and the size it's laid out at, in CSS pixels. |
| `width` | How wide the panel is, along its curve. Its height follows from `pageSize`. |
| `curve` | How far it goes around its reader, in degrees; less than 0 bulges toward them. The page's own `-ruin-host-bend` comes first. |
| `bend` | Which way it goes: `SideToSide`, `TopToBottom`, or both ways as a `Dome`. |
| `resolution` | Pixels to a CSS pixel in its blurs, masks and faded groups. The rest needs none. |
| `brightness` | How bright its white is. Over 1, bright parts glow through the camera's bloom. |
| `opacity` | How much of it shows. |
| `ghost` | How much of its text shows through what's in front. |
| `behind` | How much shows from behind, mirrored. |
| `scanLines`, `fade` | Scan lines over it, and how far behind something it fades rather than ends. |
| `showPointer`, `pointerColor` | A mark where the player points. |

It's read as Unity's own text is, looking along the object's Z axis. `Document`, `Model`, `PageEvent` and `SetImageTexture`
are as `RuinOverlay` has them.

The game says who points at it, as only it knows whether that's the mouse, the middle of the screen or a hand. `Trace` finds the
point of the page a ray meets:

```csharp
if (panel.Trace(ray, out Vector2 point, out float distance) && !Physics.Raycast(ray, distance))
{
    panel.PointerMove(point);
    if (pressed) panel.PointerButton(RuinPress.Down);
}
else
{
    panel.PointerLeave();
}
```

It works in the built-in pipeline, URP and HDRP, with nothing to add to them: every game camera with a perspective draws the
panels on its layers. A panel is lit by nothing, as a screen is, and is drawn after the scene's transparent things, which don't
cover it, and before bloom and tonemapping. In a pipeline of your own, call `RuinPanels.Draw`. Where the GPU can't draw a page
([Drawing](#drawing)), there's no panel, and the console says why.

## Input

`takesInput` on the overlay says what the page keeps from what's behind it: the game, Unity's own UI and other pages.

- **`Shown`**, the default: the mouse and touches where the page shows something, and all over it when its `html` or `body` has a
  background or a modal dialog is open.
- **`Everywhere`**: the mouse and touches anywhere, and every key from the pages behind it, for a page that's a window.
- **`Nothing`**: the page hears everything and keeps none of it, for one that only watches.

An element that lets clicks by has `pointer-events: none`. A heading is as wide as what it's in, so a HUD wants that on `body`,
and `pointer-events: auto` on its panels.

A button of Unity's own UI isn't pressed through a page, and `EventSystem.current.IsPointerOverGameObject()` is true over one:
each overlay tells Unity's `EventSystem` where it is. UI Toolkit hears of it from there too, in a scene that has an
`EventSystem`. For your own scripts, `RuinOverlay.AnyPointerTaken` and `AnyKeyboardTaken` say whether any page took the last input,
and `overlay.Covers(position)` whether one would take a click there. Unity's `OnMouseDown` asks nobody, so check in it.

**Several pages** share the player's input. The one in front has the mouse, by `Gui Depth` and then the newest. Keys go to the page
with the player's focus, and what it has no use for presses the other pages' buttons with an `accesskey`:
`<button accesskey="m pad:select">Map</button>` is pressed with M and with Select. So a HUD made of three pages hears its keys as one
would, with nothing to set up. With `Gamepad` off, a page still hears those. [docs/input.md](../../docs/input.md#a-key-for-a-button-accesskey)
has the names of the keys.

- The mouse: moves, the left, right and middle buttons, and the wheel (in notches, `ruin_document_wheel_lines`).
- Touches, as touches, each finger its own pointer. The old Input Manager's mouse simulation of them is turned off.
- Keys and text, with the characters the user's layout types. Copy and cut put the page's selection on
  `GUIUtility.systemCopyBuffer`, and paste types it in: set `ReadClipboard` and `WriteClipboard` to use another.
- Chinese, Japanese and Korean, through the system's input method: what's being composed shows in the field as it goes, and
  the candidates open under the caret. It's on only while a field is typed into, and never for a password. The tests
  send compositions as Unity would; nobody has typed one with a real input method yet.
- Gamepads: south activates, east goes back, the bumpers step through the Tab order, and the d-pad and left stick move
  the focus. In the old Input Manager the d-pad and sticks are axes, which a default project doesn't define for the
  joystick alone: set `padHorizontalAxis` and `padVerticalAxis` to axes of your own there.
- `<img src="pad:south">` shows [that button](../../docs/input.md#pictures-of-the-buttons) as it is on the gamepad in use, or
  its key for the keyboard and mouse. A page that leaves the gamepad to the game (`gamepad` off) is told with
  `Document.SetPlayingWith`.
- [Touch controls](../../docs/touch-controls.md), the page's elements with a `touch-control`, are a gamepad of the Input
  System's, "Ruin touch controls", from the first touch on one: the game's actions and `Gamepad.current` have them, a frame
  after the touch, as Unity's own on-screen controls are. `overlay.TakeLook()` is what a camera turns by, and the `TouchTick`
  event is when to tick the phone's motor. The old Input Manager can't be given input: read `overlay.TouchPad` there. They
  hide while the player uses a gamepad or a keyboard. Tried with the tests' touches and one button in the editor, not on a
  phone, and neither `TakeLook` nor `TouchTick` has been.
- Losing the window's focus blurs the page, so what was pressed is let go unclicked.

- A text field opens the system's own keyboard on a phone or a tablet, of the kind the field asks for, and its Done key
  submits the field. On a console it opens Ruin's keyboard, on the page, which a gamepad types on. The component's
  `keyboard` setting chooses one of them for every device.

Not yet: the mouse cursor the page asks for (`ruin_document_cursor`).

## Inspector

Ctrl+Shift+W opens [Ruin's inspector](../../docs/inspector.md) over the page: what each element is and where its styles
come from, a recording of what frames cost and why, and what one frame draws, one draw at a time. The same shortcut,
Escape or its Close button closes it. With several overlays, it opens for the one under the mouse, and the others get no
input until it closes. A line it names opens in the script editor Unity uses. It stays open when you save the page of a
`RuinPage`.

It works in the editor and in development builds; a release build never opens it. The component's `inspector` setting
turns it off, and `overlay.InspectorShown = true` opens it from a debug menu, or on a phone. The library `sync.py` builds
has the inspector in it: `python examples/unity/sync.py --no-inspector` leaves it out, for the game you ship.

## Screen readers

From Unity 6000.3, a screen reader that the user has on reads the page and uses it: Narrator on Windows, VoiceOver on macOS
and iOS, and TalkBack on Android. There's nothing to turn on, and it costs nothing while no reader is. The component's
`screenReaders` setting turns it off.

- The reader hears each control's name, value and state, headings, pictures' `alt` text, and a paragraph as one line. What
  `aria-live` announces is announced. A button it presses, a slider it steps and an option it chooses are the user's own
  input, page events included.
- What the reader is on scrolls into view, and on a computer it has the page's focus, so that keys go to it. Tab moves
  the reader.
- The page's nodes go into your game's own `AssistiveSupport.activeHierarchy` when it has one, after what's there, and else
  into one that's made for them. Two overlays share it.
- To see what a reader would find, play the page in the editor and open Window > Accessibility > Hierarchy
  Viewer.

Unity has no role for landmarks, tables, trees and progress bars, and no levels for headings: a progress bar is a name and a
value, and a table is its cells in order. A page in world space isn't read: its nodes would need places on the screen.

In Unity's editor, tests find a page's nodes in its hierarchy (6000.7), and the C# bindings' tests press, step and choose through a
stand-in for Unity's API. No reader has read it yet, nor has it run on a phone.

## A voice of the game's own

A player who has no screen reader can have the page read to them, and so can one on a platform that has none. Set `readAloud`
on a `RuinOverlay` or a `RuinPanel`, and `Spoken` is raised with each line a reader would say: what the focus comes to, what
the player changes, and what the page announces. Unity has no speech of its own, so the lines go to whichever voice your game
has:

```csharp
overlay.readAloud = true;
overlay.Spoken += line =>
{
    if (line.Interrupts) { voice.Stop(); }   // the player has moved on
    voice.Queue(line.Text, line.Language);   // "pt-BR", or empty when the page doesn't say
};
```

`ReadFocus()` says again where the player is, `ReadPage()` reads the page out, and
`Narrator.SetWord("button", "Schaltfläche")` gives the voice's own words in another language.

## Translation

Unity's own localization translates a page, as it does the rest of the game: the one built into Unity 6000.7 and later, or the
package `com.unity.localization` before that. Write the words in the page, with a key beside each
([localization.md](../../docs/localization.md)):

```html
<button>{{t('repair', 'Repair all of it')}}</button>
<p>{{t('crew', '{count} hand', plural: '{count} hands', count: crew)}}</p>
```

**For translators.** Once the project has Localization Settings with its languages and a project locale, the one your pages are
written in, pick **Tools > Ruin > Gather Words**. It makes two table collections:

- **Ruin** has the words of your `RuinPage` classes' pages and of the pages in `StreamingAssets`, by their keys. That of
  `t_attr('repair', 'title')` is `repair.title`. A text with values in it is a Smart String, so a translator writes as many plurals as
  their language has: `{count:plural:{count} Mann|{count} Leute}`.
- **Ruin Words** has what Ruin says itself, such as Copy in a text field's menu.

Pick it again when the pages change: what a page says now replaces what it said, and translations stay.

**In the game.** Nothing to call: a `RuinOverlay` or a `RuinPanel` shows the language of `LocalizationSettings.SelectedLocale`, and
changes with it. In the project locale, and where there's no translation, the page's own words show, so an edit to a page is seen
before anybody gathers it. A key that has no words in the page can have them in the project locale's table, which is also how to
write one in a language with more than two plurals.

**`lang` and `dir`.** A page that has keys gets the language's `lang` on its `html` element, and `dir="rtl"` for Arabic or
Hebrew, so its layout turns around. Put `dir="ltr"` on an element inside it that should never turn.

**Another system.** Write a `RuinTranslator` over it, and put it in `RuinTranslator.Current`. `RuinWords.Find()`, in the editor,
lists the pages' words for it.

```csharp
sealed class MyWords : RuinTranslator
{
    public override string Language => Lang.Current; // "pt-BR"; call Changed() when it's another
    public override string Translate(Translation asked) => Lang.Has(asked.Name) ? asked.Fill(Lang.Get(asked.Name)) : null;
}
```

## Testing

`VirtualInput` plays a page as a person would, with devices of its own in Unity's Input System. What they do goes the
way real input goes after the operating system, so the page, the component and the game's own scripts and actions all
see it. The computer's cursor, keyboard and clipboard aren't touched, and the window needs no focus, so tests run while
you work in another window. It needs the Input System package.

```csharp
[UnityTest]
public IEnumerator PlayGreetsThePlayer()
{
    using (var input = new VirtualInput(overlay))
    {
        input.Click("name");
        input.Type("Nick");
        input.Click("play");
        yield return input.Done();
        var doc = overlay.Document;
        Assert.AreEqual("Played once, Nick", doc.TextContent(doc.Element("clicks")));
    }
}
```

An element is named by its `id`, and pressed in the middle; when it isn't drawn, or something covers it there, that's a
logged error, which fails a Unity test. Besides `Click` there are `Move`, `Down`, `Up`, `Drag` and `Wheel` for the
mouse, `Type`, `Press`, `KeyDown`, `KeyUp` and `Compose` for the keyboard, `Tap`, `Swipe`, `TouchDown`, `TouchMove` and `TouchUp`
for fingers, and `PadPress`, `PadDown`, `PadUp` and `Sticks` for the gamepad. Each step takes a frame, and `Done` waits
for the page to have seen them all. The real devices are off for the game until the `VirtualInput` is disposed.

The sample's tests are in `Assets/Tests`. Run them in Window > General > Test Runner, or with no window at all:

```sh
Unity -batchmode -projectPath examples/unity -runTests -testPlatform PlayMode -testResults results.xml
```

What only goes wrong in a built game is tested in one, on Windows: what Unity strips, IL2CPP, and the pages a build cooks.
This builds the sample with Mono and with IL2CPP, plays `Assets/PlayerTests` in each, and compares their pictures:

```sh
python examples/unity/player_tests.py
```

It needs Unity installed, with a license and its Windows Build Support (IL2CPP), so CI doesn't run it: run it by hand before
a release that touches the Unity package or the C# bindings. The first run takes a quarter of an hour, for the shaders.

## Drawing

`RuinPainter` draws the page on the GPU: it keeps Ruin's render records in `GraphicsBuffer`s, its masks in one texture, icons in
another and each bigger image in a texture of its own, copies in what each update changed, and replays the passes with Ruin's own shaders, following the contract in
`crates/ruin-capi/src/records.rs` (the "records" section of `ruin.h`). It's plain Unity C#, with no native code per
graphics API. `RuinOverlay` uses it by itself; for a page of your own, call `Draw(document)` after each update and
read `Texture` when it returns true.

- The page is drawn into a texture of its own, only when an update changed something or an animation runs. A page that
  stands still costs one textured quad over the screen.
- That quad is drawn in `OnGUI`, after everything the cameras drew, so no render pipeline has to know about it.
- Colors blend in sRGB, as in a browser, in the page's texture whatever the project's color space is.
- The shaders are in `Runtime/Resources/Ruin`, and bind Ruin's math (`Runtime/Shaders`, copied in by `sync.py`). Unity
  compiles them for each graphics API when it builds the game: in seconds for Direct3D 12 and Vulkan, where they
  ask for the DXC compiler, and in minutes for the others, whose FXC is slow. It keeps what it compiled, so only the
  first build waits.
- In the editor each shader compiles in the background when a page first needs it, and the CPU draws that page until it's
  done. On Direct3D 11 that's two or three minutes for a usual page after the first import, and about as long again the
  first time one has an SVG path, a filter or a curved `clip-path`. `RuinPainter.IsReady` starts them all.

3D views ([docs/csharp.md](../../docs/csharp.md#3d-views)) are drawn on the GPU too, by `RuinViews`: what's in a view stays in
buffers there, so a camera that moves sends a few vectors and no picture. Each is drawn into a texture of its own, with depth
and as many samples as the view asks for, before the page that shows it. `RuinPainter.DrawsViews` says whether it is: until the
editor has compiled the shader, or where it can't run, Ruin draws each view on the CPU whenever it changes.

Where the GPU can't draw a page (WebGL 2, OpenGL ES, or no graphics device), Ruin's CPU renderer
(`ruin_document_render_cpu`) draws it into a `Texture2D`, and the console says why. It looks the same and costs a
full-screen CPU draw and upload whenever the page changes. `drawOnCpu` picks it anywhere, and `DrawnOnGpu` says which
drew the last frame.

Not drawn yet: canvases the game draws (`RUIN_ITEM_HOST`), of which a warning says so, and a `backdrop-filter` over the
game's own picture (over the rest of the page it works). Where the CPU draws the page, the game's textures show nothing.

`Assets/Tests/PainterTests.cs` checks the GPU's frames against the CPU's on every page in `examples`, and on pages with
compressed images and the game's own textures. They pass
on Windows with Direct3D 11, Direct3D 12 and Vulkan. A built game's page has been looked at in gamma and linear projects,
and in the built-in pipeline, URP and HDRP. `PanelTests.cs` checks what a camera sees of a page in the world, and
has passed in all three pipelines, in Unity 6000.7 on Windows. Metal, consoles and phones haven't been tried.

### Without Unity

`python examples/unity/offline/run.py` draws with `RuinPainter` and `RuinViews` with no Unity at all, and the nightly does so
each night. Their C# is compiled over classes of the same names that write down what's asked of the graphics card, and their
shaders by [dxc](https://github.com/microsoft/DirectXShaderCompiler). A small player then carries it out on any GPU, or on Mesa's
lavapipe, and compares the pictures with the CPU renderer's: pages, pages in the world, 3D views and the game's own textures. It
needs the .NET SDK, Rust and dxc (`cargo xtask sdks install dxc --to FOLDER` gets it; `DXC` names it) but no license. Give it a
folder to keep the pictures.

It only knows what the package asks for. What Unity makes of it takes Unity:

- that `ZTest`, and the depth a texture is cleared to, turn around on the graphics APIs where near is 1, as its manual says;
- that a `ResolveAntiAliasedSurface` from a temporary texture of several samples works on each graphics API;
- that a buffer can be `Index` and `Raw` at once on each;
- FXC, for Direct3D 11, and the translations of the shaders for Metal, OpenGL and consoles;
- High Definition and linear projects, and `RuinPanel`, which hands pages in the world to the cameras;
- and what it costs: a frame's garbage, and its time on a real graphics card.

`PainterTests` and `PanelTests` cover all but the last on the machine they're run on.

## Platforms

`sync.py` copies the library built for the machine it runs on: `ruin_capi.dll` (Windows), `libruin_capi.so`
(Linux) or `libruin_capi.dylib` (macOS). For another platform, build `ruin-capi` for its target and put the library
in `Runtime/Plugins` with the platform set in its import settings. iOS links the static library
(`libruin_capi.a`, built for `aarch64-apple-ios`), and the bindings call `__Internal` there (`RuinNative.Library`
is that when `UNITY_IOS` is defined outside the editor).
On Android and WebGL, `StreamingAssets` isn't a folder, so the component reads the page's text with
`UnityWebRequest`; a page there should keep its CSS in its own `<style>` elements.
