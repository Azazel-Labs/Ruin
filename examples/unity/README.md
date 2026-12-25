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
    `RuinOverlay.InputSystem.cs` reads Unity's Input System package, and `RuinOverlay.InputManager.cs` the old Input
    Manager.
  - `Runtime/RuinPainter.cs`: draws a page on the GPU (see [Drawing](#drawing)), with the shaders in
    `Runtime/Resources/Ruin`. `Runtime/RuinViews.cs` draws the page's 3D views for it.
  - `Runtime/RuinOverlay.Inspector.cs`: Ruin's inspector over the page (see [Inspector](#inspector)).
  - `Runtime/PageReader.cs`: the page for screen readers (see [Screen readers](#screen-readers)).
  - `Runtime/RuinOverlay.Touch.cs`: the page's touch controls as a gamepad
  - `Runtime/VirtualInput.cs`: a mouse, keyboard, touch screen and gamepad that aren't there, for tests of a game's UI
    (see [Testing](#testing)).
  - `Runtime/RuinKeys.cs`: Unity's keys as the UI Events names Ruin takes.
  - `Runtime/Bindings`, `Runtime/Plugins` and `Runtime/Shaders`: Ruin's C# bindings, native library and shader math,
    copied in by `sync.py` (git ignores them, as they're made from Ruin's sources).
- `Assets/StreamingAssets/Ruin/hud.html`: the page, a panel with a button, a field and a scrolling log.
- `Assets/RuinDemo/RuinDemo.cs`: the game's side. It adds a `RuinOverlay` to any scene that has none, counts the
  button's clicks into the page, and logs clicks the page didn't take.
- `Assets/Tests`: the page played through `VirtualInput`, and the GPU's frames checked against the CPU's, in Unity's Test
  Runner.

## Running it

You need Unity 6, Rust, and Python 3. The project was made with Unity 6000.7. The package's code is C# 9 and .NET
Standard 2.1, which Unity has had since 2022.3, but it has only run in Unity 6.

1. `python examples/unity/sync.py` builds `ruin_capi` (release) and copies it, the bindings and the shaders into the package.
   Run it again after changing Ruin, with Unity closed: the editor keeps a native library it has loaded until it
   quits.
2. Open `examples/unity` in Unity Hub (Add project from disk).
3. Press Play in any scene. The page draws over the top-left corner; click Play, type a name, scroll the log.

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

To use it in a game of your own, copy `Packages/com.azazel-labs.ruin` (after `sync.py`) into its `Packages`, add a
`RuinOverlay` to a GameObject, set its page (a path under `StreamingAssets`), and handle `PageEvent`:

```csharp
overlay.PageEvent += e =>
{
    if (e.kind == RuinNative.RUIN_EVENT_ACTIVATED && e.node == overlay.Document.Element("play")) StartGame();
};
```

A page can say what it shows, and the game give it the values, lists included
([docs/binding.md](../../docs/binding.md)):

```html
<p>{{gold}} gold</p>
<li data-for="item in shop">{{item.name}}: {{item.price}}
  <button data-on-activated="buy(item.name)">Buy</button></li>
```
```csharp
overlay.Model.Set("gold", player.Gold);
overlay.Model.SetList("shop", shop.Items, ("name", i => i.Name), ("price", i => i.Price));
overlay.Model.Handler("buy", 1, args => shop.Buy(args[0].ToString()));
```

Give every value, function and handler the page names in the frame you first ask for `Model` (it's null until the page is
open): the page is bound to them at the next update. After that, set the values whenever they may have changed: the same
value again costs next to nothing.

A texture of the game's can be a picture on the page, a camera's `RenderTexture` among them:

```csharp
overlay.SetImageTexture("minimap", minimapTarget);  // <img src="minimap">, or url(minimap) in the page's styles
```

The page draws from the texture itself, which is never copied, so what the camera draws shows each frame, with the page's corners,
fits, masks and filters. Say `transparent: true` for a render texture whose alpha counts. It stays for the pages opened after this one, and
`null` takes it back. For a document of your own, a `RuinTextures` does the same.

Anything else in the C API is a `RuinNative` call with `overlay.Document.Raw`.

## Input

- The mouse: moves, the left, right and middle buttons, and the wheel (in notches, `ruin_document_wheel_lines`).
- Touches, as touches, each finger its own pointer. The old Input Manager's mouse simulation of them is turned off.
- Keys and text, with the characters the user's layout types. Copy and cut put the page's selection on
  `GUIUtility.systemCopyBuffer`, and paste types it in: set `ReadClipboard` and `WriteClipboard` to use another.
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
  hide while the player uses a gamepad or a keyboard. (Not yet run in Unity.)
- Losing the window's focus blurs the page, so what was pressed is let go unclicked.

- A text field opens the system's own keyboard on a phone or a tablet, of the kind the field asks for, and its Done key
  submits the field. On a console it opens Ruin's keyboard, on the page, which a gamepad types on. The component's
  `keyboard` setting chooses one of them for every device.

Not yet: IME composition (`ruin_document_compose`), and the mouse cursor the page asks for (`ruin_document_cursor`).

## Inspector

Ctrl+Shift+W opens [Ruin's inspector](../../docs/inspector.md) over the page: what each element is and where its styles
come from, a recording of what frames cost and why, and what one frame draws, one draw at a time. The same shortcut,
Escape or its Close button closes it. With several overlays, it opens for the one under the mouse, and the others get no
input until it closes. A line it names opens in the script editor Unity uses.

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

This has run against a stand-in for Unity's API in the tests of the C# bindings, and not in Unity or with a reader yet.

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
mouse, `Type`, `Press`, `KeyDown` and `KeyUp` for the keyboard, `Tap`, `Swipe`, `TouchDown`, `TouchMove` and `TouchUp`
for fingers, and `PadPress`, `PadDown`, `PadUp` and `Sticks` for the gamepad. Each step takes a frame, and `Done` waits
for the page to have seen them all. The real devices are off for the game until the `VirtualInput` is disposed.

The sample's tests are in `Assets/Tests`. Run them in Window > General > Test Runner, or with no window at all:

```sh
Unity -batchmode -projectPath examples/unity -runTests -testPlatform PlayMode -testResults results.xml
```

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
  compiles them for each graphics API when it builds the game: in seconds for Direct3D 12, whose DXC compiler they ask
  for, and in minutes for the others, whose FXC is slow. It keeps what it compiled, so only the first build waits.
- In the editor each shader compiles in the background when a page first needs it, and the CPU draws that page until it's
  done. On Direct3D 11 that's two or three minutes for a usual page after the first import, and about as long again the
  first time one has an SVG path, a filter or a curved `clip-path`. `RuinPainter.IsReady` starts them all.

3D views ([docs/csharp.md](../../docs/csharp.md#3d-views)) are drawn on the GPU too, by `RuinViews`: what's in a view stays in
buffers there, so a camera that moves sends a few vectors and no picture. Each is drawn into a texture of its own, with depth
and as many samples as the view asks for, before the page that shows it. `RuinPainter.DrawsViews` says whether it is: until the
editor has compiled the shader, or where it can't run, Ruin draws each view on the CPU whenever it changes. **This part is new
and hasn't run in Unity yet**: see [Without Unity](#without-unity) for how it was checked.

Where the GPU can't draw a page (WebGL 2, OpenGL ES, or no graphics device), Ruin's CPU renderer
(`ruin_document_render_cpu`) draws it into a `Texture2D`, and the console says why. It looks the same and costs a
full-screen CPU draw and upload whenever the page changes. `drawOnCpu` picks it anywhere, and `DrawnOnGpu` says which
drew the last frame.

Not drawn yet: canvases the game draws (`RUIN_ITEM_HOST`), of which a warning says so, and a `backdrop-filter` over the
game's own picture (over the rest of the page it works). Where the CPU draws the page, the game's textures show nothing.

`Assets/Tests/PainterTests.cs` checks the GPU's frames against the CPU's on every page in `examples`, and on pages with
compressed images and the game's own textures. They pass
on Windows with Direct3D 11, Direct3D 12 and Vulkan. A built game's page has been looked at in gamma and linear projects,
and in the built-in pipeline, URP and HDRP. Metal, consoles and phones haven't been tried.

### Without Unity

`python examples/unity/offline/run.py` runs `RuinPainter` and `RuinViews` with no Unity at all. Their C# is compiled over classes
of the same names that write down what's asked of the graphics card, their shaders are compiled by
[dxc](https://github.com/microsoft/DirectXShaderCompiler) (set `DXC` to it), and a small player carries it out on any GPU, or on
Mesa's lavapipe, and compares the pictures with the CPU renderer's. It's quick, and needs no license, but it only knows what
the package asks for. What Unity makes of it takes Unity:

- that `ZTest`, and the depth a texture is cleared to, turn around on the graphics APIs where near is 1, as its manual says;
- that a `ResolveAntiAliasedSurface` from a temporary texture of several samples works on each graphics API;
- that a buffer can be `Index` and `Raw` at once on each;
- FXC, for Direct3D 11, and the translations for Metal, OpenGL and consoles, of `RuinView3D.shader`;
- the editor's change from the CPU's pictures to the GPU's once that shader is compiled;
- and what it costs: a frame's garbage, and its time on a real graphics card.

`PainterTests.ViewsInThreeDimensionsAreDrawnTheSame` covers the first four on the machine it's run on.

## Platforms

`sync.py` copies the library built for the machine it runs on: `ruin_capi.dll` (Windows), `libruin_capi.so`
(Linux) or `libruin_capi.dylib` (macOS). For another platform, build `ruin-capi` for its target and put the library
in `Runtime/Plugins` with the platform set in its import settings. iOS links the static library
(`libruin_capi.a`, built for `aarch64-apple-ios`), and the bindings call `__Internal` there (`RuinNative.Library`
is that when `UNITY_IOS` is defined outside the editor).
On Android and WebGL, `StreamingAssets` isn't a folder, so the component reads the page's text with
`UnityWebRequest`; a page there should keep its CSS in its own `<style>` elements.
