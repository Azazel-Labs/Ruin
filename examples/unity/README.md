# Ruin in Unity

> **Untested.** This sample was written without Unity at hand and has never been opened in the editor. The C#
> bindings it uses are tested (`dotnet run --project crates/ruin-capi/bindings/csharp/tests`, in CI too), its page
> is checked by those tests, and its scripts were compiled once against a hand-written stand-in for the parts of
> UnityEngine they use, but nothing here has run in Unity. Expect to fix small things the first time it's opened, and please report them.

A Unity project skeleton that shows a page written in HTML and CSS over the game: `RuinOverlay`, a component that
owns a Ruin document loaded from `StreamingAssets`, sends it Unity's input, updates it every frame, and draws it. It
uses Ruin's C API through the generated C# bindings ([docs/csharp.md](../../docs/csharp.md)).

## Layout

- `Packages/com.azazel-labs.ruin`: an embedded package, `Ruin.Runtime` (unsafe code allowed).
  - `Runtime/RuinOverlay.cs`: the component. Its `Document` is the page; `PageEvent` hands over the page's event
    log after each update (activations, presses, keys); `PointerTaken` and `KeyboardTaken` say whether the page
    took the last input, so the game leaves it alone.
  - `Runtime/RuinKeys.cs`: Unity's `KeyCode` as the UI Events names Ruin takes.
  - `Runtime/Bindings` and `Runtime/Plugins`: Ruin's C# bindings and native library, copied in by `sync.py`
    (git ignores both, as they're made from Ruin's sources).
- `Assets/StreamingAssets/Ruin/hud.html`: the page, a panel with a button, a field and a scrolling log.
- `Assets/RuinDemo/RuinDemo.cs`: the game's side. It adds a `RuinOverlay` to any scene that has none, counts the
  button's clicks into the page, and logs clicks the page didn't take.

## Running it

You need Unity 2022.3 or later (C# 9 and .NET Standard 2.1), Rust, and Python 3.

1. `python examples/unity/sync.py` builds `ruin_capi` (release) and copies it and the bindings into the package.
   Run it again after changing Ruin, with Unity closed: the editor keeps a native library it has loaded until it
   quits.
2. Open `examples/unity` in Unity Hub (Add project from disk). Unity makes the project's settings and `.meta`
   files the first time it opens it.
3. In Project Settings > Player, set Active Input Handling to "Input Manager (Old)" or "Both": the component reads
   `UnityEngine.Input` and IMGUI's key events.
4. Press Play in any scene. The page draws over the top-left corner; click Play, type a name, scroll the log.

To use it in a game of your own, copy `Packages/com.azazel-labs.ruin` (after `sync.py`) into its `Packages`, add a
`RuinOverlay` to a GameObject, set its page (a path under `StreamingAssets`), and handle `PageEvent`:

```csharp
overlay.PageEvent += e =>
{
    if (e.kind == RuinNative.RUIN_EVENT_ACTIVATED && e.node == overlay.Document.Element("play")) StartGame();
};
```

Anything else in the C API is a `RuinNative` call with `overlay.Document.Raw`.

## Input

- The mouse: moves, the left, right and middle buttons, and the wheel (in notches, `ruin_document_wheel_lines`).
- Touches, as touches, each finger its own pointer; Unity's mouse simulation of them is turned off.
- Keys and text, through IMGUI's events, which carry repeats and the characters the user's layout types. Copy and
  cut put the page's selection on `GUIUtility.systemCopyBuffer`; paste types it in.
- A gamepad's buttons, from the legacy Input Manager's joystick buttons (Unity's Xbox numbering on Windows, mapped
  to the standard mapping Ruin takes: south activates, east goes back, the bumpers step through the Tab order). The
  d-pad and sticks are axes there, which a default project doesn't define for the joystick alone: set
  `padHorizontalAxis` and `padVerticalAxis` to axes of your own and they move the focus. With the Input System
  package, read `Gamepad.current` and call `PadButton` and `PadAxis` the same way.
- Losing the window's focus blurs the page, so what was pressed is let go unclicked.

Not yet: IME composition (`ruin_document_compose`), the system keyboard on phones (`ruin_document_text_input` says
when a field wants one), and the mouse cursor the page asks for (`ruin_document_cursor`).

## Drawing: the CPU path, and the GPU path still to write

Today the page is drawn by Ruin's CPU reference renderer (`ruin_document_render_cpu`) into a `Texture2D`, only
when the update changed something or an animation runs, and the texture is drawn over the screen with
`GUI.DrawTextureWithTexCoords` (flipped, as Ruin's rows run top to bottom). That works in every render pipeline
and on every platform the library builds for, and its pixels are the ones every GPU backend is checked against.
Its cost is a full-screen CPU draw and upload whenever the page changes, which is fine for menus and slow for a
HUD that animates every frame. The texture is sRGB with straight alpha, as IMGUI blends it.

The next step is drawing Ruin's render records on Unity's GPU with Ruin's own paint shader, as the Unreal sample
(`examples/unreal`, `FRuinRenderer`) does, following the contract in `crates/ruin-capi/src/records.rs` (the
"records" section of `ruin.h`):

1. Keep a `RuinCore` (`ruin_core_new`) and call `ruin_core_update(core, doc.Raw)` after each document update.
2. Keep nine `GraphicsBuffer`s (raw, `Target.Raw`, at least `ruin_core_capacity` bytes each; a grown one is
   written whole again), an R8 mask atlas and an RGBA8 image atlas (`ruin_core_atlas_size`,
   `ruin_core_image_atlas_size`, cleared to zero when made). Copy `ruin_core_writes` with
   `GraphicsBuffer.SetData` from a `NativeArray` over the write's bytes, the atlas writes into the atlases (a
   texture region: `Texture2D.SetPixelData` of a staging texture and `Graphics.CopyTexture`, or a compute shader),
   then `ruin_core_clear_writes`.
3. A `RenderTexture` (RGBA8, not sRGB) for each of `ruin_core_targets`.
4. A shader whose HLSL includes `crates/ruin-capi/shaders/ruin_paint.hlsl` (copied in, as `sync.py` copies the
   bindings) and defines its accessors (`ruin_globals`, `ruin_clip`, `ruin_stop`, `ruin_xform`, `ruin_cold`,
   `ruin_atlas`, `ruin_image`, `ruin_layer`, `ruin_mask_layer`) over `ByteAddressBuffer`s and `Texture2D.Load`,
   as `examples/unreal/Plugins/RuinUnreal/Shaders/Private/RuinPaint.usf` does. Premultiplied blending (`Blend One
   OneMinusSrcAlpha`), no depth, no culling, no sRGB conversion.
5. A `CommandBuffer` that draws the targets from the last to the first, then the screen (or a camera's target),
   each pass's items in order: `DrawProcedural` with 4 vertices (or `RUIN_RING_VERTICES` from
   `RUIN_RING_FIRST_VERTEX`) per instance as a triangle strip, passing the item's `first` instance in a constant,
   since Unity's `SV_InstanceID` doesn't include a base instance. Layers, masks, backdrops and effects are the
   items `ruin.h` lists, each with its own textures.
6. Check it against `ruin_document_render_cpu`, as the Unreal and Lumina self-tests do, on the sample pages.

## Platforms

`sync.py` copies the library built for the machine it runs on: `ruin_capi.dll` (Windows), `libruin_capi.so`
(Linux) or `libruin_capi.dylib` (macOS). For another platform, build `ruin-capi` for its target and put the library
in `Runtime/Plugins` with the platform set in its import settings. iOS links the static library
(`libruin_capi.a`, built for `aarch64-apple-ios`), and the bindings call `__Internal` there (`RuinNative.Library`
is that when `UNITY_IOS` is defined outside the editor).
On Android and WebGL, `StreamingAssets` isn't a folder, so the component reads the page's text with
`UnityWebRequest`; a page there should keep its CSS in its own `<style>` elements.
