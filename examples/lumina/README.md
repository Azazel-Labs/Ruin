# Ruin in Lumina

<img src="orrery.webp" width="100%" alt="A brass orrery turns in a dark round room, lit by the lamp in its middle. A glowing almanac bends around it: its dial follows the planets, which pass in front of it, and the planet that crosses the sun steps out of its list">

Ruin drawn by a C++ engine's own renderer: [Lumina](https://github.com/MrDrElliot/LuminaEngine) (Vulkan, Slang,
a bindless "no graphics API" RHI). No wgpu: the host takes Ruin's draw data through the C API (`ruin.h`),
uploads it with `RHI::Malloc` and draws it with Ruin's own paint math (`ruin_shader_hlsl`, HLSL that Slang
compiles) and `RuinPaint.slang`, which binds it in Lumina's model. Each draw points to an immutable root block
of device addresses and heap slots, with no vertex buffers or per-draw descriptor sets.

Press **Ctrl+Shift+W** for the widget inspector; Escape closes it. Pick selects a page element without clicking
it. The inspector's tree, computed properties, attributes, diagnostics and highlight are a separate C document,
drawn through a separate instance of the same backend. Closing releases its CPU and GPU scene; borrowed overlay
handles are fetched each frame. The self-test opens, closes and reopens it and compares its GPU output against
the CPU, writing `inspector-gpu.ppm` and `inspector-cpu.ppm`.

There are two samples. [`World`](#a-page-in-a-world), above, is a Lumina project with a page standing in its world,
[a small game with a HUD and a menu](#a-hud-and-a-menu), and [a shop](#your-class-is-the-page). `RuinDemo`
is a program with a page over its window, which checks itself against Ruin's CPU renderer. Both draw with
[`Source/RuinBackend.h`](Source/RuinBackend.h), which is what a Lumina game needs to show pages, with the two headers beside
it that it includes and `RuinPaint.slang` (and `RuinFx.slang` for effects).

## Your class is the page

A page over the game finds what it shows, and what it calls, in the class that opens it, by name. This is
[all of a shop](World/Source/Shop.h):

```cpp
#include "RuinPage.h"

REFLECT()
struct SShopItem
{
    GENERATED_BODY()

    PROPERTY()
    FString Name;

    PROPERTY()
    int32 Price = 0;
};

REFLECT()
class CShop : public CWorldSubsystem
{
    GENERATED_BODY()

public:

    PROPERTY()
    int32 Gold = 25;

    PROPERTY()
    TVector<SShopItem> Items;

    FUNCTION()
    void Buy(int32 Row) { Gold -= Items[Row].Price; Items.RemoveAt(Row); }

    void OnWorldReady() override { Page.Open(this, "Source/shop.html", RuinLumina::ERuinPage::Menu); }

private:

    RuinLumina::FRuinPage Page;
};
```

```html
<b>{{gold}} gold</b>
<li data-for="item, row in items">
  {{item.name}} {{item.price}} <button data-on-activated="buy(row)">Buy</button>
</li>
```

Nothing is registered, and nothing has to say that it changed: the page reads the object each frame and works out again only
what differs. It closes with the object. Saving the page's file shows at once.

- **Any `PROPERTY()` is a value,** and so is a `FUNCTION()` that takes nothing and returns something. Case and underscores
  don't count, and neither does the `b` of `bOpen`. `PROPERTY(Bind = "title")` gives one another name.
- **`{{hero.name}}`** is a field of a struct or an object, and an enum is its name: `data-class-hurt="state == 'Hurt'"`.
- **`data-if="canBuy(item.price)"`** shows an element if your `FUNCTION() bool CanBuy(int32 Price) const` says so. It can read
  the object's members: it's asked again each frame.
- **`TVector` and `THashMap` are lists.** A map's entries have `{{entry.key}}` and `{{entry.value}}`, in the order of their keys.
- **`look(item)` gives the item itself,** in its own type: a number, a copy of a struct, the object of a `TStrongObjectPtr`.
  To change a struct in a list, take its row: `data-for="item, row in items"` and `buy(row)`.
- **`data-value="volume"` goes both ways:** what's typed is set on `Volume`, through its setter if it has one, and then
  `PROPERTY(Bind, Change = VolumeChanged)` is called, as in Lumina's own UI.
- **A wrong name is a warning in the log,** with its line and what to write:
  ``shop.html:3:4: `golds`: CShop has no Golds. Did you mean Gold?``
- **`ERuinPage::Hud`,** the default, leaves the mouse and the keyboard to the game. A `Menu` shows the cursor and takes the
  mouse, the keyboard and the gamepad, which the game reads still: pause it, or push a layer of actions that blocks its own.
- **A `Hud` can be clicked** while the cursor shows, where it shows something, and what's behind it has the rest: another page, or
  the game. `FRuinPage::HasPointer()` says whether the mouse is on a page. Several pages work together, the one opened last in
  front. `ERuinPage::Watch` is a page that keeps no click from what's behind it.
- **A button can have a key.** `<button accesskey="m pad:select">Map</button>` is pressed with M and with Select, on any page that's
  open, unless a menu is in front of it: a HUD of three pages hears its keys as one page would.
  [docs/input.md](../../docs/input.md#a-key-for-a-button-accesskey) has their names.

[docs/binding.md](../../docs/binding.md) has everything markup can say. To put it in your game, add [`Source`](Source) to your
module's `PrivateIncludePaths`, and Ruin's library as in [`RuinWorld.Build.cs`](World/Source/RuinWorld.Build.cs). A page that
stands in the world binds the same way: give `ruin::ByName` a `RuinLumina::FLuminaReflection` ([`RuinPage.h`](Source/RuinPage.h)
shows how).

To see the shop, build `RuinWorld` as below and run it with `-shop`. `-server -checkbinding` checks every kind of member and
function without a window ([`BindingCheck.cpp`](World/Source/BindingCheck.cpp)).

## A HUD and a menu

Wickfall is a small game in the same project, with the ordinary UI of one: keep a fire burning until dawn, while wisps come
out of the wood to put it out. Build `RuinWorld` as below and run it with `-wickfall`.

<img src="wickfall.webp" width="100%" alt="A small game at night: a fire in a ring of standing stones, with a compass, the time until dawn, the fire's strength and the flares left around the screen. A pause menu opens over it, and its settings change the field of view and the size of the HUD as they're moved">

- **The HUD,** [`wickfall-hud.html`](World/Source/wickfall-hud.html), is over the game while it's played: a compass with the
  wisps on it, the time until dawn, the crosshair, the fire, the flares in the gun, numbers that float up from what's hit, and
  a prompt that stays by the fire.
- **The menu,** [`wickfall-menu.html`](World/Source/wickfall-menu.html), opens over both with Escape or Start, and pauses the
  world. The HUD makes room for it, all but the gun, and its settings show in the game behind it as they're changed: the
  field of view, the brightness, the size of the HUD.
  It works with the mouse, with the arrow keys and Enter, and with a gamepad.

Both are pages of one class, [`CWickfall`](World/Source/Wickfall.h), and all the C++ there is for them is this:

```cpp
void CWickfall::OnWorldReady()
{
    Hud.Open(this, "Source/wickfall-hud.html");
    Menu.OnBack = [this] { bSettings ? CloseSettings() : Resume(); };
}

void CWickfall::OpenMenu()
{
    GetWorld()->SetPaused(true);
    bPaused = true;
    Menu.Open(this, "Source/wickfall-menu.html", RuinLumina::ERuinPage::Menu);
    Menu.Focus("resume");
}

void CWickfall::Resume()
{
    Menu.Close();
    GetWorld()->SetPaused(false);
    bPaused = false;
}
```

- **`OnBack`** is called for Escape, B and Start in a menu, when nothing on the page had a use for them. It's called while the
  world is paused too, when a subsystem's `OnUpdate` isn't.
- **`Focus("resume")`** gives an element the focus, for the arrow keys and the d-pad to go on from. It may be one that a
  `data-if` is about to show.
- **`<img src="pad:west?key=R">`** is the button of the gamepad in the player's hands, or the key while they use the keyboard. In
  a HUD too: `FRuinPage` tells the page which of them was used last.
- **A page on top is one that's opened later.** The HUD is under the menu, and both follow the same settings.

## A page in a world

[`World`](World) is an orrery in a dark room, made of Lumina's own meshes and lit by the lamp in its middle, with a page bent
around the back of it: [`almanac.html`](World/Source/almanac.html). The planets hide what's behind them on the page, and
their shadows go around the room. The page's dial and bars follow them, and the planet that crosses the sun, as its reader
sees it, steps out of its list. Pick a planet with the mouse, and its arm lights up in the room.

No texture of the page is made. [`RuinWorldPanel.h`](Source/RuinWorldPanel.h) and `RuinWorld.slang` draw it straight into the
frame, after the scene's light and before bloom and the tone mapper, so it's sharp from anywhere and what `translateZ` lifts
stands off it ([how](../../docs/world.md)):

```cpp
Handle = World->AddRenderCallback(ERenderStage::AfterTranslucency, [this](FRenderContext& Context)
{
    RuinWorldView View = PanelView(Context, Place, WidthInMeters, PageWidth, PageHeight);
    ruin_document_curve(Page, &View.curve, &View.bend);
    Panel.DrawInWorld(Context, Core, Page, View);
});
```

`PanelPoint`, over `ruin_world_trace`, says which point of the page the mouse is over, however it bends.

1. In Ruin, build the C library: `cargo library --features emoji`. The feature is Google's Noto
   Color Emoji, for the emoji of every page: 5 MB, under the SIL Open Font License, so ship
   [its text](../../crates/ruin-emoji/OFL.txt) with your game.
2. In a Lumina checkout that `Setup.bat` has set up, build the project and Lumina's player with it:
   `LuminaBuild.bat Build RuinWorld -Project=C:\path\to\Ruin\examples\lumina\World\RuinWorld.lproject -TargetType=Game -Configuration=Development`
3. Run `Binaries\Windows64\Lumina-Development.exe --Project=C:\path\to\Ruin\examples\lumina\World\RuinWorld.lproject`.

The page and the shaders are read from this folder, so an edit shows on the next start.

If the log says that `RuinWorld-Development.dll` can't be loaded (error 127), an older `ruin_capi.dll` is in the engine's
`Binaries\Windows64`, from `RuinDemo`, and is found first: copy the new one there.

The sun's light flickers a little each frame for a reason: Lumina (December 2026) sends a light to the GPU when it changes,
and drops what a frame with nothing to draw yet was to send. A light that never changes can then stay dark.

## A page over the window

What `RuinDemo` shows:

- A page laid out and animated by Ruin, drawn over the engine's frame (a backdrop and a spinning triangle).
- The page's `<canvas>` with Lumina drawing inside it, between Ruin's passes, clipped to its rounded corners.
- Layers, a mask, gradients, text, a hover transition and a keyframe animation, all through the one pipeline.
- Lumina's window input forwarded to the page: pointer, wheel, keys and text. Density comes from the OS.
- A C immediate-mode panel mounted beside the markup, using the same document, input and renderer.
- A custom C++ effect registered through the C API, with typed CSS inputs, antialiased shapes, gradients,
  dashes and glow. It draws at the root and inside a clipped, filtered opacity layer; the button uses lightning.
- Triangle antialiasing, enabled by default: switch between hard edges and analytic coverage, and adjust its
  transition width from 0.5 to 2 target pixels. This applies to the host's background triangle and its canvas.
- An engine render target sampled by a rounded markup image through a 64-bit texture key, with no atlas copy
  or readback during normal rendering. The same scene updates on the GPU every frame.
- Optional bindless batching: adjacent engine/atlas images and unmasked composites share instanced draws
  on capable devices. Without it, instances that opaque ones drawn after them hide in part are drawn scissored
  to the rectangles of them that show (`ruin_core_pass_items_trimmed`): a page's background around a panel,
  not under it.
- Direct typed effect inputs: the AA width control also sets the custom effect's radius without editing CSS.

`Source/Scene.slang` draws the host's triangle. The AA mode draws a padded quad, computes signed distances
to the triangle edges in target pixels, and blends premultiplied coverage over the backdrop. Padding lets
the outside half of the edge contribute, unlike fading only the fragments inside a rasterized triangle.
It needs no multisampled targets and works inside Ruin's rounded canvas layers. Ruin's own UI edges
already use its paint shader's antialiasing; this switch controls only the host's drawing.

`-selftest` renders at two fixed times offscreen and compares both with Ruin's CPU renderer, including
time-only effect updates. It writes the last frame's
`ruin-gpu.ppm`, `ruin-cpu.ppm` and `ruin-shot.ppm`, and exits non-zero if the frames differ.
It also compares hard triangles and 0.5/2-pixel AA against a CPU reference, writing `triangle-hard.ppm`,
`triangle-aa-half.ppm` and `triangle-aa-wide.ppm`. A mismatch or a missing AA fringe fails the self-test.
The UI comparison draws over opaque black in both renderers, preserving additive light that a transparent
straight-alpha image cannot encode, and requires both root and offscreen effect draws. `CustomEffect.h`
shows the registration, reach and paint callbacks. `RuinFx.slang` binds Ruin's shared effect math to Lumina;
effect draws restore the paint pipeline and scissor before later UI items.
The self-test also compares the engine image against an independent CPU scene reference and requires an
external texture draw. A picture bigger than an icon has a texture of its own, which `FRuinBackend::Pictures` keeps by
Ruin's id until Ruin says it's no longer drawn. `FRuinBackend::TextureSources` maps keys to borrowed bindless slots; the host keeps
the texture alive and finishes rendering it before Ruin samples it.

`DrawRoots.h` reuses a paint or effect root when its complete address/texture tuple repeats within one
`FRuinBackend::Draw` invocation. It preserves every draw, scissor, pipeline switch and pass boundary. The CPU
hash table retains its allocation between invocations, but invalidates every stored GPU address: transient
memory belongs to Lumina's current frame slot and is recycled only after its completion fence. Root blocks
are never rewritten after upload. Buffer growth, different pass globals and changes to any texture slot
produce different keys.

The self-test also renders with reuse disabled, requires byte-identical output, and prints root requests,
copies, reuse count and copied payload bytes (excluding allocator alignment). These are functional counters,
not timing measurements. `tests/draw_roots.cpp` tests complete keys, collisions, table growth, invalidation,
upload failures and bypass mode without Lumina or a GPU; CI compiles it as C++17.

`ruin_core_pass_items_bindless` merges adjacent, contiguous image/instance/unmasked-composite ranges. The
adapter resolves `ruin_core_texture_sources` picture ids and layer pass targets into an immutable per-instance
heap-slot buffer and uses Slang's `NonUniformResourceIndex`. LAYER, BLUR and HOST kinds select their layer;
MASKED keeps per-draw layer/mask bindings, and distance-field glyphs keep the atlas. Host callbacks, effects,
masks, backdrop copies and pass boundaries remain ordered. Late backdrop passes still run at the copy site.
When `RUIN_ABI_VERSION` changes, rebuild the C library, generated header, shared math and shader wrappers together.
The 88-byte paint root includes the selector buffer address and the slot of the draw's picture; the portable GPU records are unchanged.
`ImageSelectors.h` retains the complete
resolved table in a persistent, immutable allocation. Identical tables reuse its address across draws and
frame slots without uploading. Changed instance counts, ordering, atlas slots, layer target slots or borrowed
image slots create a new allocation; `RHI::Retire` protects the old one through submitted and still-recording
command lists. Shutdown and removal of all external images and composites retire the retained table.
When batching is enabled, the adapter still resolves and compares the table on the CPU for each invocation,
and changes upload the whole table (four bytes per global instance),
not a sparse patch. Borrowed texture lifetime remains the host's responsibility.

`tests/image_selectors.cpp` covers reuse across frames, replacement, empty scenes, allocation failures and
retirement without a GPU. The native self-test forces fresh copies for the independent rendering, checks that
repeated draws upload zero selector bytes, and rebinds slots between draws on one command list. Both old and new
generations must match their unbatched references. These are functional checks, not GPU timing measurements.

`-selftest` also requires fewer pass items than image-only batching and byte-identical batched/unbatched pixels
with layer/blur/mask/backdrop content and two distinct engine images interleaved with an atlas image, host slot
rebinding on the second frame, and fewer draws when batching is enabled. `-selftest -uniform-images` compiles
and runs the fallback shader without requiring non-uniform indexing. That path does not enumerate or resolve
selector tables. The normal capability check reads the feature actually
enabled on the Vulkan device. Borrowed slots/textures and selector allocations must live until GPU completion.

### Building it

`ruin-lumina-X.Y.Z.zip` of [the newest release](https://github.com/Azazel-Labs/Ruin/releases/latest) has a `setup.bat` that does
steps 1, 3 and 4 with Ruin from crates.io: run it with the engine's folder. From a checkout of Ruin:

1. In Ruin, build the C library: `cargo library --features inspector,emoji`.
2. Apply `nonuniform-capability.patch` at the Lumina root (`git apply path/to/nonuniform-capability.patch`)
   if its `FDeviceCaps` does not yet expose `bNonUniformSampledImages`. This reports the feature Lumina enables.
3. Copy this folder, without `World`, to `Engine/Applications/RuinDemo` in a Lumina checkout that `Setup.bat` has set
   up.
4. Set `RUIN_ROOT` to the Ruin checkout. Without it, the build looks for a folder `Ruin` in the demo's own, then beside the
   engine's.
5. Run `LuminaBuild.bat Build RuinDemo -Configuration=Development`, then
   `Binaries\Windows64\RuinDemo-Editor-Development.exe [-selftest]`.

For iteration with `cargo build -p ruin-capi --features inspector,emoji`, set `RUIN_PROFILE=debug` before building the demo. The default
is `release`. `Scene.slang`, `RuinPaint.slang` and `RuinFx.slang` are copied beside the executable by the build rules.

For a shipping configuration, build the C library with `--features emoji` alone and set
`RUIN_INSPECTOR=0` before building RuinDemo. This compiles out the sample's inspector adapter and excludes the
reflector/widgets from the C library. Its capability query remains available and returns false. Keep separate
build artifacts if development and shipping variants are needed at once.

## What integrating took

See [docs/engines.md](../../docs/engines.md): what a foreign renderer has to do, and what Ruin changed to make
it easier.
