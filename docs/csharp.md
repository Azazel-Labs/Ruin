# Ruin from C#

Ruin's C API has C# bindings: `crates/ruin-capi/bindings/csharp/Ruin.g.cs` declares everything
[`ruin.h`](../crates/ruin-capi/include/ruin.h) does, as P/Invoke, and `Ruin.cs` beside it adds a document that frees
itself (and `Element.cs` with `Element.g.cs`, `Model.cs`, `ByName.cs`, `Follow.cs`, `View3D.cs`, `Show3D.cs`, `Charts3D.cs`, `Solids3D.cs`, `Curves3D.cs`, `Gizmos3D.cs`, `Drawing.cs`, `Narrator.cs` and `Translation.cs` what's below). They're C# 9 and .NET Standard 2.1, so they compile in Unity as well as on .NET 8 and later.
[examples/unity](../examples/unity/README.md) uses them.

For an app of your own, [`cargo xtask wrappers`](wrappers.md) puts together the library and the C# with only the features
the app needs, and a project to refer to. [examples/csharp](../examples/csharp/README.md) is one.

## How they're made

`cargo run -p ruin-capi-gen` writes `Ruin.g.cs` and `Element.g.cs` in the same run that writes `ruin.h`, from the same items in
`crates/ruin-capi/src`, so the two can't drift. (It goes by way of `ruin.abi.json`, which
[a wrapper for another language](other-languages.md) can be made from too.) ruin-capi's tests and the `c-api` CI job fail when the committed file
isn't what the generator writes; commit both with the header after changing the C API.

Its declarations are C's, with C's names, so the header's comments read the same in C#:

| C | C# |
|---|---|
| `uint32_t`, `size_t`, `float` and the rest | `uint`, `nuint`, `float` and the rest |
| `bool` parameter or result | `bool`, marshalled as one byte |
| `bool` struct field | `byte` (0 or 1), so every struct is blittable |
| `RuinStr`, `RuinText` | `RuinStr`: a `byte*` to UTF-8 and its length. `Utf8.Bytes` and `Utf8.View` make one of a `string` |
| `RuinDocument *` and the other handles | a pointer to an empty struct of that name |
| a `#[repr(C)]` struct | a `[StructLayout(LayoutKind.Sequential)]` struct, arrays as `fixed` buffers |
| a typedef with named values (`RuinStatus`, `RuinDamage`, `RuinBuffer`, ...) | an enum: `RuinStatus.ErrorRange` |
| any other typedef (`RuinNode`) | its integer (`ulong`) |
| `#define RUIN_...` | a constant of `RuinNative`: `RuinNative.RUIN_OUTCOME_ACTIVATED` |
| a callback typedef (`RuinEffectPaint`) | `IntPtr`, a function pointer; a delegate of that name has its signature |
| a function | `[DllImport("ruin_capi")] RuinNative.ruin_...` |

The functions of the experimental browser are inside `#if RUIN_FEATURE_BROWSER`, as they are in the header. Since
every struct is blittable, the declarations work as they are with `DllImport`, and turn into `LibraryImport`
declarations without changing a type.

## Elements

`doc.Element("play")` is the element with that id, and everything Ruin can do with an element is on it:

```csharp
var play = doc.Element("play");
play.Text = "Again";
play.SetClass("ready", true);
play.SetStyle("scale", "1.1");

var list = doc.Element("list");
foreach (var row in list.Children) Console.WriteLine(row.Text);
var potion = list.AddElement("li", attributes: new[] { ("class", "row") });
potion.Text = "Potion";
list.FirstChild.Remove();

foreach (var e in doc.Events())
    if (e.kind == RUIN_EVENT_ACTIVATED) Console.WriteLine(e.Element.Text);
```

A property reads what the page has (`Text`, `Value`, `Checked`, `Rect`, `Parent`, `Children`), and can be set where Ruin can
set it. A method that changes something returns `true` when that changed anything.

**An id that isn't there** is no error by itself: `doc.Element("shop").Exists` is `false`. Using it is one, and says which it
was: ``no element has the id `shop` ``. So does an element that was removed, one of a page that was disposed, and one that's
given to another page.

**It's a value,** the page and the element's number, so it takes no garbage and compares with `==`. It's that number wherever
a `ulong` is asked for, such as a raw call: `ruin_document_focus(doc.Raw, 1, play)`. `doc.Element(number)` is the way back.

**To keep one, keep an `ElementRef`.** An `Element` is one element of one page, and is gone once the page is loaded again. A
reference is its name, and finds it again. It remembers which one it was, so it searches only when that isn't there any more:

```csharp
static readonly ElementRef Play = ElementRef.Id("play");
static readonly ElementRef Potion = ElementRef.Row("shop", "potion"); // in the list #shop, the row whose data-key is potion

Play.In(doc).Text = "Resume";
if (Potion.In(doc).Exists) { … }
```

A row's key is what the list's [`data-key`](binding.md#lists-and-records) gives it.

`Children` and `ChildNodes` make an array each time, so a list can change while you go through it. In a loop that runs every
frame, `FirstChild` and `NextSibling` make none.

## Values in markup

`Model.cs` gives a page's markup what it reads and calls, over `ruin_model_*`:

```csharp
using var model = new Model(doc);
model.Set("gold", 25);
model.SetList("shop", items, ("name", i => i.Name), ("price", i => i.Price));
model.Function("money", 1, args => $"{args[0]} g");
model.Handler("buy", 1, args => Buy((int)args[0].Number));
model.Bind();

// Each frame, after the input and before the update.
model.TakeEvents(); // what was typed, then the handlers
model.Set("gold", gold);
model.Flush();
```

[binding.md](binding.md) has what markup can say.

### By name

`ByName.cs` finds all that in an object of yours. The page says which names it uses, and each is a field, a property or a
method, public or private:

```csharp
class Shop
{
    public int Gold = 25;
    public List<Item> Items = new();
    void Buy(Item item) { Gold -= item.Price; Items.Remove(item); }
}

using var model = Model.Of(doc, shop); // {{gold}}, {{for item in items}}, on:activated="{{buy(item)}}"
```

Then `TakeEvents` and `Flush` each frame, as above: `Flush` compares what the page uses with what it shows, so there's
nothing to call when a value changes. `buy(item)` gives your method the object itself, and what's typed in
`value="{{item.count}}"` is set on it. When `shop` doesn't have a name of
the page's, `Of` throws, with its line and what to write, or tells `problem:` if you give it that. Unity's and Godot's `RuinPage` do this for you.

### A view model

An app that has its state in a view model (`INotifyPropertyChanged`, `ObservableCollection`, `ICommand`) needn't set
anything. With `Follow.cs`, a page follows it, and what's typed goes into it:

```csharp
using var model = Model.Follow(doc, shop); // then TakeEvents and Flush each frame, as above
```

[wrappers.md](wrappers.md#mvvm-for-c) says what it does with each kind of property.

## Translation

What a page asks for by key ([localization.md](localization.md)) is answered by a function of yours, whatever your translations
come from:

```csharp
model.Translate(asked => strings.TryGetValue(asked.Name, out var words) ? asked.Fill(words) : null);
doc.SetLanguage("fr");
```

`asked.Name` is the key, with an attribute after a dot (`search.placeholder`), and `asked.Args` has the message's values. Null
shows the page's own words, which are in `asked.Source` and `asked.Plural` for a library that finds a translation by those. When
the player picks another language, call `model.LocaleChanged()`. `model.FindMessages()`, before `Bind`, lists what the page asks
for, for a tool that gathers it. In Unity all of this is done for you: see
[Translation](../examples/unity/README.md#translation).

## 3D views

`View3D.cs` draws an element as a 3D view, over `ruin_view3d_*`, with the meshes, models and voxels it keeps:

```csharp
var view = new View3D(doc, doc.Element("map"), View3D.LookAt(new RuinVec3(0, 40, 60), default));
using var hills = new Mesh3D(points, indices, colors, normals, matte: true);
using var tile = view.Record(d => { d.Fill(0xffffffff); d.Mesh(hills); }); // once
using var ground = new Voxels(96, 32, 96, 0.5f, new RuinVec3(-24, -8, -24), walls: true);
ground.Write(ground.All, depths, colors);

// Each frame:
view.Draw(d =>
{
    d.Model(tile, RuinTransform3d.At(new RuinVec3(64, 0, 0)));
    d.Voxels(ground, RuinTransform3d.At(default));
});

// A click digs where it lands:
view.Ray(x, y, out var from, out var way);
if (ground.Hit(from, way, out var hit)) ground.Dig(hit.at, 4);
```

Ruin's axes are right-handed. `Axes.FromUnity` turns Unity's points and transforms into them. [The guide](guide.md#3d-views) says what
models and voxels are for.

`Show3D.cs` has the rest of what `Drawing3D` draws, from rings and text to pictures of [what can't be seen](guide.md#showing-what-cant-be-seen): a
light's cone, a skeleton, a field of arrows, a slice through a volume. `ColorScale` turns amounts into colors, a `Trail3D` keeps
where something has been, and `view.Orbit` turns the camera by the page's input:

```csharp
var orbit = new RuinOrbit3d(default, yaw: 30, pitch: 25, distance: 12);
var heat = new ColorScale(20, 90);
using var path = new Trail3D(seconds: 5);

// Each frame:
if (gizmos.Busy) view.LeaveOrbit();
else if (view.Orbit(ref orbit) is { Clicked: true } did) picked = view.Pick(did.x, did.y);
path.Add(time, RuinTransform3d.At(drone));
view.Draw(d =>
{
    d.Stroke(0xffffffff, RuinLength3d.Px(1));
    d.LightCone(lamp);
    d.Slice(cut, heat, at => TemperatureAt(at));
    d.Trail(path, 0.1f, ColorScale.Lines(0, 12));
});
```

`Charts3D.cs` draws many points, amounts and land. What takes a while to work out is a mesh or a model, made once:

```csharp
using var most = Model3D.Shells(hits, new[] { 0.5f, 0.9f });        // where half of them are, and 9 in 10
using var land = Model3D.Terrain(new Terrain3D(heights, 257, -32, -24, 32, 24) { Water = 1.5f, Lines = 1 });
var visits = Towers3D.Count(places, new RuinVec3(-32, 0, -24), new RuinVec3(32, 6, 24), 16, 12);

view.Draw(d =>
{
    d.Model(land, RuinTransform3d.At(default));
    d.Model(most, RuinTransform3d.At(default));
    d.Towers(visits);
});
```

`Gizmos3D.cs` has a level editor's handles, over `ruin_gizmos_*` ([what they do](guide.md#gizmos-and-handles)). Keep one
`Gizmos3D` for each view, and draw with it instead of `view.Draw`:

```csharp
using var gizmos = new Gizmos3D();
var tool = new RuinTransformGizmo { tool = RuinNative.RUIN_GIZMO_TOOL_ROTATE }; // the toolbar sets it

// Each frame, once the page is laid out:
gizmos.Draw(view, view.GizmoInput(), d =>
{
    DrawLevel(d);
    if (gizmos.Transform(1, ref crate, tool).Ended) undo.Push((gizmos.Before()[0], crate));
    gizmos.Radius(2, lamp, ref reach, out float was);
    gizmos.LightCone(3, ref spot, out _);
    gizmos.Prism(4, place, corners, new RuinVec3(0, 1, 0), ref height); // a perimeter volume: `corners` is a List<RuinVec3>
});
```

`style.locked` and `RuinPrismGizmo.off` limit what a drag may change, and `gizmos.PickedCorner(4)` is the corner for a Delete key.

A viewport that isn't a page's own fills in the `RuinGizmoInput` itself. `Axes.Flip` turns a transform the gizmo changed back into
Unity's axes.

## A voice for the page

A `Narrator` says what a screen reader would, for a console or a player who has no reader ([how](engines.md#a-voice-of-the-games-own)).
Call it after each update, and give its lines to whatever speaks in your game:

```csharp
using var narrator = new Narrator();

// Each frame, after the page's update:
foreach (var line in narrator.Update(page))
{
    if (line.Interrupts) voice.Stop();
    voice.Say(line.Text, line.Language);
}
```

`ReadFocus(page)` says again where the player is, and `ReadPage(page)` reads the page out. In another language, it says the
words given to its page with `page.SetWord("button", "Schaltfläche")`, unless its own `SetWord` gave it others.

## Testing a renderer of your own

`Drawing.cs` compares what your renderer drew with Ruin's CPU renderer ([how](engines.md#checking-what-you-draw)). `pixels` are
the page's last frame, read back from the GPU:

```csharp
var compared = Drawing.Compare(doc, pixels, width, height);
if (compared.matches == 0) Console.WriteLine(compared.off + " pixels are off, the worst at " + compared.x + ", " + compared.y);
```

## A page's shapes

`Shapes()` lists each letter, box, border and vector path the page drew, and `Outline(i)` the curves around one, to make
something else of them than a picture ([the guide](guide.md#a-pages-shapes) says what's in them):

```csharp
var shapes = doc.Shapes(); // after the update
for (int i = 0; i < shapes.Length; i++)
{
    // Shapes with the same key have the same outline: make a letter's mesh once, and move it each frame.
    if (!meshes.TryGetValue(shapes[i].key, out var mesh))
    {
        meshes[shapes[i].key] = mesh = Upload(doc.Outline(i).Solid(0.02f));
    }
    Draw(mesh, shapes[i].ToTarget, shapes[i].Color);
}
```

`Solid` gives an outline thickness, as triangles for a mesh, with its front's edge sloped by as much as you say. It takes up to a
few milliseconds for a hundred curves and longer for more, and needs no document, so call it on a thread that no frame waits
for. An outline with far more in it than a letter or an icon has no triangles.

Points, places and colors are `System.Numerics`' `Vector2`, `Matrix3x2` and `Vector4`.

## The library

Build it with `cargo build -p ruin-capi`, or `cargo library` for a game, which is faster and in `target/release`: `target/debug/ruin_capi.dll` on Windows,
`libruin_capi.so` on Linux and `libruin_capi.dylib` on macOS. Put it where the runtime looks for native libraries:
beside the program, in a NuGet package's `runtimes/<rid>/native`, or in Unity's `Plugins`. Call
`Document.CheckVersion()` once at startup: it throws unless the library's `ruin_abi_version()` is the
`RUIN_ABI_VERSION` the bindings were generated with.

## Using it

Compile `Ruin.g.cs`, `Element.g.cs`, `Ruin.cs` and `Element.cs` into the program, with unsafe code allowed (or reference
`crates/ruin-capi/bindings/csharp/Ruin.csproj`, or [your app's own](wrappers.md)). `Document` covers what a host does every frame; anything else is a
`RuinNative` call with `doc.Raw`:

```csharp
using Ruin;
using static Ruin.RuinNative;

Document.CheckVersion();
using var doc = Document.Open("ui/menu.html");
doc.SetEventLog(true);

// Each frame: the clock, the input, the update, then the drawing.
doc.SetTime(seconds);
doc.PointerMove(mouseX, mouseY);
if (clicked) { doc.PointerDown(mouseX, mouseY); doc.PointerUp(mouseX, mouseY); }
foreach (var e in doc.Events())
{
    if (e.kind == RUIN_EVENT_ACTIVATED && e.node == doc.Element("play")) StartGame();
}
var damage = doc.Update(width, height, scale);
if (damage != RuinDamage.None) pixels = doc.RenderCpu(out _, out _, pixels);
```

A game changes what the page shows with `SetText`, `SetClass`, `SetStyle` and `SetAttribute`, on an element that
[`Element`](#elements) finds by its id: `doc.Element("bar").SetStyle("scale", "0.4 1")` moves a health bar. The same again costs next to nothing.

Each input returns a `RuinResponse`: `taken` is 1 when the page used it, so a game passes on what wasn't taken.
Strings in and out are UTF-8: `Document`'s methods take and return `string`, a `RuinStr` from Ruin becomes one with
`ToString()`, and `Utf8.Bytes` makes the bytes for a raw call. A `RuinStr` from Ruin is valid only as long as its
function says (usually until the next call on the document), so copy it first.

`Document.RenderCpu` draws with Ruin's CPU reference renderer, straight-alpha RGBA8 with rows top to bottom. For the
GPU, drive a `RuinCore` (`ruin_core_new`, `ruin_core_update`, the writes and the passes) and draw its records with
Ruin's paint shader, as [engines.md](engines.md) describes: the HLSL is `ruin_shader_hlsl()`, or
`crates/ruin-capi/shaders`.

A callback is a function pointer. On .NET 5 and later, give Ruin a static method marked
`[UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]`:

```csharp
IntPtr paint = (IntPtr)(delegate* unmanaged[Cdecl]<RuinFx*, RuinEffectFrame*, void*, RuinStatus>)&Paint;
```

In Unity (Mono or IL2CPP), use a static method of the callback's delegate type marked `[MonoPInvokeCallback]` and
`Marshal.GetFunctionPointerForDelegate`, and keep the delegate alive while Ruin may call it. Ruin may call an effect's
callbacks from its worker threads.

## Tests

```sh
dotnet run --project crates/ruin-capi/bindings/csharp/tests
```

It builds the library with `cargo build -p ruin-capi`, loads it from the target directory (or `RUIN_CAPI_LIB`), and
checks the version, that every declared function is exported, the structs' sizes against those the Rust sources
assert, a click on a button and its activation event, text set and read back, typing in a field, the CPU renderer,
an effect painted through C# callbacks, the render core's passes, and the Unity sample's page. It needs only the
.NET SDK (8 or later); CI runs it on Linux.
