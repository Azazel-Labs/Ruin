# Ruin in Unreal

An Unreal Engine 5.8 project that shows a page written in HTML and CSS over a game. Ruin lays the page out, and
Ruin's own paint shader draws it on Unreal's GPU. The page comes from `URuinView`, a `UCLASS` written in Rust
with [Ferreal](https://github.com/Azazel-Labs/Ferreal).

For a project with no Rust in it, or a platform that Ruin's library is built for elsewhere, the integration kit has [a
plugin in C++ alone](../../docs/consoles.md#in-unreal-engine) with the same renderer.

The project lives outside Ruin's cargo workspace, as `bench/` does: its crate has a `[workspace]` of its own.

## Layout

- `Plugins/RuinUnreal`: the plugin, in two modules.
  - `Source/RuinRender` is plain C++ and loads at `PostConfigInit`, before the engine compiles its global
    shaders. It holds two things:
    - Ruin's paint and effect shaders as global shaders. `Shaders/Private/RuinPaint.usf` and `RuinFx.usf`
      bind the shared records as byte-address buffers. `RuinPaintMath.ush`, `RuinWorldMath.ush` and `RuinFxMath.ush`
      come from `crates/ruin-capi/shaders`, copied at build time by `RuinRender.Build.cs`; all are generated from the
      WGSL the wgpu renderer runs. CI compiles the Unreal wrappers against that generated math.
    - The shaders of 3D views, `RuinView3D.usf`, and `RuinViews.cpp`, which adds a pass to the render graph for each view that
      changed: its buffers stay on the GPU, so a camera that moves sends a few vectors.
    - `FRuinRenderer`, a render-graph backend for `ruin::render::RenderCore`. It follows the contract in
      `crates/ruin-capi/src/records.rs`. Buffers and atlases stay on the GPU between frames, and each frame copies
      only the byte ranges and atlas rectangles that the core's writes name. Layers, masks and filters each draw
      into their own transient textures and composite back. A backdrop (`backdrop-filter`) splits its pass: the
      target under the box is copied out, filtered in late passes, and composited back over it.
  - `Source/RuinUnreal` holds `URuinViewBase`, the C++ parent of the Rust class, plus `SRuinView`, its Slate
    widget. The widget ticks the view at its size in pixels and can draw directly into Slate's surface. It also forwards the
    pointer, wheel, keys, gamepads, text and focus. Whatever the page doesn't take passes on to the game.
    `URuinPanelComponent` puts a page in the world, `URuinPointerComponent` points at it, and `URuinControlComponent` is
    a control of its that the game draws.
  - `Content/M_RuinHologram` is the material of a panel drawn [through a texture](#pages-in-the-world), made by
    `Scripts/make_hologram_material.py`.
  - `Rust/`: the `ruin-unreal` crate.
    - `src/lib.rs` defines `URuinView`. It owns a `Document`, turns Unreal's input into `ruin::Input`, and runs
      the demo's button.
    - `src/frame.rs` keeps a `RenderCore` up to date with `Damage`: it patches, splices or rebuilds as needed. It
      also hands each frame to the C++. Overlapping writes are merged first, because the render graph may reorder
      copies into the same buffer.
    - `src/files.rs` reads a page and what it links to through Unreal's file system, says when one changed, and cooks a page
      for `Source/RuinUnreal/Private/RuinCook.cpp`, which Unreal's cook calls.
    - `src/scenes.rs` has the 3D scenes the game puts in the page.
    - `src/data.rs` has the game's values for the page's markup, and the handlers it calls.
    - `src/controls.rs` has the elements the game draws itself, and `src/textures.rs` the game's textures.
    - `src/keys.rs` maps `FKey` names to UI Events names.
    - `src/inspector.rs` has the development inspector over the page.
    - `src/touch.rs` has the fingers, and what the page's touch controls hold.
    - `src/effects.rs` registers the sample's custom orbit effect and its typed inputs.
    - `src/selftest.rs` holds the selftest.
- `offline`: runs the selftest [without Unreal](#without-unreal).
- `Source/RuinUnrealGame`: the demo. `URuinDemo` is a world subsystem. It spins a cube and puts `Pages/demo.html`
  over the viewport. `URuinShop` is [a shop](#your-class-is-the-page).

## Your class is the page

A page over the game finds what it shows, and what it calls, in the object that opens it, by name. This is
[all of a shop](Source/RuinUnrealGame/Private/RuinShop.h):

```cpp
#include "RuinViewBase.h"  // and "RuinUnreal" in your module's dependencies

USTRUCT()
struct FShopItem
{
	GENERATED_BODY()

	UPROPERTY()
	FString Name;

	UPROPERTY()
	int32 Price = 0;
};

UCLASS()
class AShop : public AActor
{
	GENERATED_BODY()

public:
	UPROPERTY()
	int32 Gold = 25;

	UPROPERTY()
	TArray<FShopItem> Items;

	UFUNCTION()
	void Buy(int32 Row) { Gold -= Items[Row].Price; Items.RemoveAt(Row); }

	void Open() { URuinViewBase::ShowPage(this, TEXT("Pages/shop.html"), ERuinPage::Menu); }
};
```

```html
<b>{{gold}} gold</b>
{{for item, row in items}}<li>
  {{item.name}} {{item.price}} <button on:activated="{{buy(row)}}">Buy</button>
</li>{{/for}}
```

Nothing is registered, and nothing has to say that it changed: the page reads the object each frame and works out again only
what differs. The page's path is from your project's folder. It closes with the object or its level, or when you call `Close()` on what `ShowPage` returns. Saving the page's
file shows at once.

- **Any `UPROPERTY()` is a value,** and so is a `UFUNCTION()` that takes nothing and returns something. Case and underscores
  don't count, and neither does the `b` of `bOpen`.
- **Blueprints work the same way.** `Show Page` is a node, and a Blueprint's variables, functions and events are found by their
  names, without their spaces: `{{maxHealth}}` is `Max Health`.
- **`{{hero.name}}`** is a field of a struct or an object, and an enum is its name: `class:hurt="{{state == 'Hurt'}}"`.
- **`{{if canBuy(item.price)}}`** shows an element if your `UFUNCTION() bool CanBuy(int32 Price) const` says so. It can
  read the object's members: it's asked again each frame.
- **`TArray`, `TSet` and `TMap` are lists.** A map's entries have `{{entry.key}}` and `{{entry.value}}`.
- **`look(item)` gives the item itself,** in its own type: a number, a copy of a struct, the object of a `TObjectPtr`. To change
  a struct in a list, take its row: `{{for item, row in items}}` and `buy(row)`.
- **`value="{{volume}}"` goes both ways:** what's typed is set on `Volume`, through its `Setter` if it has one.
- **A wrong name is a warning in the log,** with its line and what to write:
  ``shop.html:3:4: `golds`: AShop has no Golds. Did you mean Gold?``
- **`ERuinPage::Menu`** shows the cursor and takes the mouse, the keyboard and the gamepad until it closes. `ERuinPage::Hud`, the
  default, leaves them to the game, and has a click only where it shows something. `ERuinPage::Watch` has not even that.

A page [in the world](#pages-in-the-world) binds the same way, `Panel->GetView()->Bind(this)`, and so does a view of your own. Bind another object
later, the next shop's say, and the page opens again with that one's values.
[docs/binding.md](../../docs/binding.md) has everything markup can say. To see the shop, play the project with `-RuinShop`.

## Several pages

A HUD can be as many pages as you like, over one another and over Unreal's own widgets, each as big as the screen. A click goes to
the one in front that shows something there, and through all of them to what's behind. `SetTakes` says what a page keeps:

- **`ERuinTakes::Shown`**, the default: the mouse and touches where it shows something, and all over it when its `html` or `body`
  has a background or a modal dialog is open. An element with `pointer-events: none` lets them by.
- **`ERuinTakes::Everywhere`**: the mouse and touches anywhere on it, and every key from the pages behind it, as a window does.
  It's a `Menu`'s.
- **`ERuinTakes::Nothing`**: it hears everything, and keeps none of it from what's behind it.

A button can have a key: `<button accesskey="m pad:select">Map</button>` is pressed with M and with Select. Any page on the screen
hears its keys while the game has the keyboard, so a HUD of three pages hears them as one page would, and the game doesn't get
a key that a page had a use for. They come through the viewport's `OnOverrideInputKey`: a handler of your own that's there
before the first page is asked first, and one that you bind later takes their place, so call the view's `AccessKey` from it.
[docs/input.md](../../docs/input.md#a-key-for-a-button-accesskey) has the names of the keys.

## Building

To put the plugin in a game or an engine of your own, download `ruin-unreal-X.Y.Z.zip` from [the newest
release](https://github.com/Azazel-Labs/Ruin/releases/latest), unpack it, and run its `setup.bat` (`setup.sh` on a Mac or
Linux) with your project's folder, or your engine's when you build that from source. It installs Rust if you say so, and
copies the plugin to where Unreal looks for it. Then build your editor as you always do.

This sample project needs Unreal Engine 5.8 and Rust (stable, Ruin's MSRV or newer). The plugin's `Build.cs` runs cargo,
which gets Ferreal from GitHub, and cargo's build script writes the generated C++. Here the plugin builds with the Ruin of
this repository, by [`.cargo/config.toml`](.cargo/config.toml), which also says how to use a Ferreal of your own. Anywhere
else it takes Ruin from crates.io.

```
"C:\Program Files\Epic Games\UE_5.8\Engine\Build\BatchFiles\Build.bat" RuinUnrealEditor Win64 Development -Project=%CD%\RuinUnreal.uproject
```

To open the project in the editor, run `RuinUnreal.uproject`. To play it without the editor:

```
"C:\Program Files\Epic Games\UE_5.8\Engine\Binaries\Win64\UnrealEditor.exe" %CD%\RuinUnreal.uproject -game -windowed -ResX=1280 -ResY=720
```

Emoji are drawn in Google's Noto Color Emoji, which is built in, unless a font of the page's has them. It
adds 5 MB; take `emoji` out of the features in `RuinUnreal.Build.cs` for a game without it. The font is under the SIL Open Font
License, whose text the build puts beside your game's program (`NotoColorEmoji-OFL.txt`).

It builds for Windows, Mac and Linux. On a phone, once Ferreal builds for one, the view will need to open the system's
keyboard for the page's fields (`FSlateApplication::ShowVirtualKeyboard`), and on a console
`Document::set_keyboard_mode` has them open Ruin's, which a gamepad types on.

An input method, such as those that Chinese, Japanese and Korean are typed with, composes in the page's text fields, with
its candidates by the caret, on Windows and Mac. A password has none. It sees what it composes, not what the field already
has, so it can't take back a word that's typed to write it another way. The selftest composes as Windows would; nobody has
typed with a real input method yet.

While the view has the keyboard's focus, a gamepad moves the page's focus, activates and scrolls, and
`<img src="pad:south">` shows [that button](../../docs/input.md#pictures-of-the-buttons) as it is on the gamepad in use, or its
key for the keyboard and mouse. A panel in the world shows them too. When your game keeps some buttons for itself, the shoulder
buttons say, the page isn't sent those: call the view's `UseGamepad()` when the player takes up the gamepad.

While you make the game, a page opens again when you save one of its files, with what the player did on it and the values
from `SetData`, `SetNumber` and the like. Set its elements' texts and classes again when the view's `OnReloaded` is
broadcast. A shipping build never looks.

Pages are read through Unreal's file system, so they can be in a packaged game's `.pak`: add their folder to "Additional
Non-Asset Directories to Package" in the project's packaging settings.

Unreal's cook reads the pages in those folders ahead, so the packaged game doesn't parse them: each gets a `menu.html.cooked`
beside it in the package, and the cook's log says what's wrong with a page, with its file and line. There's nothing to turn on.
The HTML and CSS are packaged too, and are what counts: a page that isn't the one that was cooked, or that another build of Ruin
cooked, is parsed as in the editor.

## Pages in the world

`URuinPanelComponent` is a page on a panel in the level, flat or curved. It's a hologram unless you say otherwise: it
glows through the camera's bloom, you see through what the page leaves transparent, and it has scan lines and a little
flicker. Things in front of it hide it. It's drawn straight into the frame, so its text is as sharp as the screen is from
any distance and side, and what the page lifts with `translateZ` stands off the panel ([world.md](../../docs/world.md)).

```cpp
Panel = CreateDefaultSubobject<URuinPanelComponent>(TEXT("Panel"));
Panel->Page = TEXT("Pages/shop.html");   // from the project's folder
Panel->PageSize = FIntPoint(1280, 720);  // CSS pixels
Panel->Width = 180;                      // cm
Panel->Curve = 40;                       // degrees, 0 for flat
Panel->ScanLines = 0;                    // and Brightness, Opacity, Flicker, Behind
Panel->Ghost = 0.2;                      // how much of its text shows through what hides it
```

The page can bend its panel itself, over `Curve`, and animate it: `:root { -ruin-host-bend: y 40deg; transition: -ruin-host-bend .5s }`.
`GetCurve()` says how far it's bent now. Side to side is one way: `Bend`, and `x` or `dome` in place of the `y`, has it go top to
bottom, or both ways as part of a ball; `GetBend()` says which.

It faces along its X axis.

**A panel nobody sees** keeps its page's time, but the page isn't laid out or drawn: what you set shows, and where its
elements and shapes are is up to date, once the panel is seen again. Call `Panel->KeepUp()` each frame if you use its page
without looking at it: for its shapes, say, or in a test with `-nullrhi`, where no panel is ever seen. A panel's first
frame and any that has input are always drawn.

**Through a texture.** With `bDirect` off, the page is drawn into a texture that the panel shows with a material. That's
flat and less sharp, and costs the same on any screen, so it can suit a panel that fills a 4K screen on a slow graphics
card. The console variable `ruin.DirectPanels 0` turns it on for every panel, and a device profile or a scalability level
can set it. Panels are drawn that way by themselves where there's no other: in the editor's viewports, with the mobile
and forward renderers, and with a `Material` of your own, which gets the page as the texture parameter `Page`,
premultiplied and sRGB-encoded. `Resolution` and `Fringe` are for these. `IsDirect()` says which way a panel goes.

**Pointing at it.** Put a `URuinPointerComponent` on the pawn. It finds the panel under the mouse, the middle of the
screen, or a ray you give it (a motion controller's, say), with nothing in the way, and moves that page's pointer: hover,
`Press`, `Wheel`. Where a page is see-through, the page or the control behind it gets the pointer: where it has no
element, or only ones with `pointer-events: none`, and neither `html` nor `body` has a background. `bTakesPointer = false`
on a panel has the pointer pass it by altogether, as you want for one on the player's own body that's only looked at.
**A gamepad** goes to the panel you choose: `Panel->KeyInput(Key, ERuinPress::Down)` and `Panel->AxisInput(Key,
Value)` take Unreal's own names, so the d-pad and the left stick move the focus, the right stick scrolls and the bottom
button presses. Meanwhile the mouse's `URuinPointerComponent` points at nothing, until the mouse moves; hide Unreal's own
cursor too (`bShowMouseCursor`).

## Touch controls

[Sticks, buttons and d-pads](../../docs/touch-controls.md) on a page in the viewport are a gamepad to the game, so Enhanced
Input's mappings hear them as they are: `Gamepad_LeftX`, `Gamepad_FaceButton_Bottom`, the triggers as buttons and as axes.
Each finger is its own, and what a finger does beside the controls stays the game's. `Page->SetTouchGamepad(false)` leaves
them out, for a game that reads the page itself.

```cpp
const FVector2D Moved = Page->TakeLook();   // the right thumb's `look`: a distance, not a stick
AddControllerYawInput(Moved.X * 0.15f);
AddControllerPitchInput(Moved.Y * 0.15f);
if (Page->TakeTouchTick()) { PlayerController->ClientPlayForceFeedback(Tick); }  // a control was pressed
```

Set **Default Touch Interface** to None in the project's input settings, or Unreal's own sticks show as well. In the editor,
**Use Mouse for Touch** there tries it with the mouse, one finger at a time.

It builds in Unreal 5.9, and nobody has played with it there or on a phone yet. A phone's keyboard doesn't open for a page's text field yet.

## Translation

A page's words are translated as the rest of your game's are, by Unreal's own localization. Write them in the page, with a key
beside each ([localization.md](../../docs/localization.md)):

```html
<button>{{t('repair', 'Repair all of it')}}</button>
<p>{{t('crew', '{count} hand', plural: '{count} hands', count: crew)}}</p>
```

**Gathering.** "Gather Text" in the Localization Dashboard finds them, with those of your C++: the target needs "Gather from Text
Files" on. They're in the namespace `Ruin`, by their keys: that of `t_attr('repair', 'title')` is `repair.title`. A translator sees
the page and the line each is from. The pages are those in "Additional Non-Asset Directories to Package", as for the cook. To do
it, the plugin writes them as C++ to `Intermediate/Ruin/Localization` each time; a target that shouldn't have them excludes that
folder.

**In the game.** Nothing to call: the page has the player's language when it opens, and changes with it, as `FText` does.
What has no translation shows the page's own words. `FText::Format` fills in the values, so Unreal's
[plurals and genders](https://dev.epicgames.com/documentation/en-us/unreal-engine/text-formatting-in-unreal-engine) work, and a
translator gets `{count}|plural(one="{count} hand",other="{count} hands")` for the example. A number is written the language's
way, 1,250 or 1.250. Give the page a year, or a number that's a name, as text.

**The words Ruin says itself,** such as Copy in a text field's menu and what a screen reader says of a checkbox, are gathered
too, in the namespace `RuinWords`, once the game has a page.

**`lang` and `dir`.** A page that has keys gets the language's `lang` on its `html` element, and `dir="rtl"` for Arabic or Hebrew, so
its layout turns around. While the game isn't translated to the player's language, it has its own. Put `dir="ltr"` on an element inside it that
should never turn.

In the editor, a page is in the language it's written in, until you turn on the game's localization preview.
[`localization_test.py`](localization_test.py) takes the sample's [`translated.html`](Pages/translated.html) through all of it.

## Screen readers

While a screen reader is on, the page's headings, text, buttons, fields, lists and tabs are in Unreal's own support for
them, which hands them to NVDA and JAWS on Windows and to VoiceOver on iOS. The reader follows the page's focus and says
what its live regions announce, and what the reader's user does is done on the page. There's nothing to call, but Unreal
leaves its support off until the game's `Config/DefaultEngine.ini` turns it on:

```ini
[SystemSettings]
Accessibility.Enable=1
```

Epic calls that support experimental, and it has less to say than a web browser: a heading or a tab is a text or a list's
item, with "heading level 2" or "tab" as its help text, and a table is its cells in order. It reaches what's in a Slate
widget: for a page on a panel in the world, or on a console, there's [a voice of the game's own](#a-voice-of-the-games-own).

The selftest goes through a page as a reader does. Nobody has listened to it with NVDA, JAWS or VoiceOver yet.

## A voice of the game's own

A player who has no screen reader can have the page read to them. After `SetReadAloud(true)`, `OnSpoken` gets each line that
a reader would say: what the focus comes to, what the player changes, and what the page announces. Unreal's own Text To Speech
plugin can say them. It cuts itself off with each new line, so keep the ones that wait:

```cpp
// Once, with "TextToSpeech" in your module's dependencies and the plugin on.
UTextToSpeechEngineSubsystem* Speech = GEngine->GetEngineSubsystem<UTextToSpeechEngineSubsystem>();
Speech->AddDefaultChannel("Ruin");
Speech->ActivateChannel("Ruin");
Page->SetReadAloud(true);
Page->OnSpoken.AddWeakLambda(this, [this, Speech](const FString& Text, bool bInterrupts, const FString& Language)
{
	if (bInterrupts) { Lines.Reset(); Speech->StopSpeakingOnChannel("Ruin"); }
	Lines.Add(Text);
});

// Each tick.
if (Lines.Num() && !Speech->IsSpeakingOnChannel("Ruin"))
{
	Speech->SpeakOnChannel("Ruin", Lines[0]);
	Lines.RemoveAt(0);
}
```

`ReadFocus()` says again where the player is, `ReadPage()` reads the page out, and `SetVoiceWord("button", "Schaltfläche")`
gives the voice's own words in another language.

## Controls the game draws

A control of the page can be a thing in the world: a lever, a button under a glass cover, a gauge. The page asks for that
with `appearance: host(...)`, and `URuinControlComponent` is what's seen and touched of it. Ruin paints nothing of the
element, and does the rest: its value, hover, press and focus, the keyboard and gamepad, `value` and the handlers.

```html
<style>
  @property --glow { syntax: "<number>"; inherits: false; initial-value: 0; }
  #throttle { appearance: host(brass-lever); --glow: 2; transition: --glow .15s; }
  #throttle:hover, #throttle:focus-visible { --glow: 9; }
</style>
<input id="throttle" type="range" value="{{throttle}}" aria-label="Throttle">
```

```cpp
Lever = CreateDefaultSubobject<URuinControlComponent>(TEXT("Lever"));
Lever->Element = TEXT("throttle");
Lever->Panel = Panel;                             // the owner's first panel when it isn't set; SetView for a page on no panel
Lever->Track = FRuinTrack::Arc(Knob, FVector::ZeroVector, FVector::RightVector, 70);  // where the knob is at 0, its hinge, how far it swings
Handle->SetupAttachment(Lever);                   // what's under it is its picture, and what the pointer hits

Lever->Carry(Handle);                             // goes along the track with the value (in BeginPlay)
Lever->DriveMaterial(TEXT("--glow"), TEXT("Strength"));  // a number is a scalar parameter, a color a vector
```

`Carry`, `DriveMaterial`, `DriveBone` (a poseable mesh's), `DriveSequence` (a Level Sequence is at its start at 0 and its end
at 1) and `Drive` (a function of yours) each follow `"value"`, which goes from 0 to 1, or a custom property, transitions and
animations included. So how a control answers, and how fast, stays in the CSS.

The same `URuinPointerComponent` finds it: a control is hit where the pointer's line trace hits a mesh under it. For
something simpler to hit than the mesh, put a box under it and give that the collision. One mesh with many controls on it
isn't under any: give each control `HitOn` and the `HitBone` that's its own. A pointer of the game's own calls
`PointerMove(Start, Direction)`, `PointerButton` and `PointerLeave`.

**With a gamepad there's no cursor.** Give the panel the gamepad's buttons and sticks, and the focus goes from the page's
own controls to those in the world by where they are around the panel: light the one that has it by `:focus-visible`. The
bottom button presses it, and the left stick pulls a lever along its track, by how far it's pushed (`PullSpeed`): the way
the lever goes seen from in front of the panel, and up for away. Any other way, and the d-pad, go on to the next control. An input of the game's own, a trigger or a lean, moves it
with `Lever->Slide(0.7f)`, wherever the focus is.

A gauge is an element with `role="meter"` and `aria-valuenow`. When its element leaves the page (`{{if …}}`), what's under the
control is hidden.

## The game's values in the page

When no one object has what a page shows, give the page values by name in place of [`Bind`](#your-class-is-the-page), and its
markup shows them, as [docs/binding.md](../../docs/binding.md) says:

```cpp
URuinView* Page = Panel->GetView();
Page->SetNumber(TEXT("gold"), Gold);          // {{gold}}, {{if gold > 100}}
Page->SetList(TEXT("shop"), Items);           // {{for item in shop}}: a TArray of any USTRUCT, {{item.price}}
Page->SetHandler(TEXT("buy"), FRuinHandler::CreateUObject(this, &AShop::Buy));  // on:activated="{{buy(item.id)}}"
```

Set them each frame if you like: a value that's the same costs next to nothing. A handler gets its arguments as JSON values
(add `Json` to your module's dependencies to read them) and can change anything, the page too. A struct's `Price` is `price`
in markup. Functions of your own, `{{money(gold)}}`, aren't there yet.

`Element` gives an element to keep in a variable, and `Row` a row of a list by its `data-key`:

```cpp
const FRuinElement Play = Page->Element(TEXT("play"));
Play.SetText(TEXT("Resume"));
Play.SetClass(TEXT("paused"));
const FRuinElement Potion = Page->Row(TEXT("shop"), TEXT("potion"));   // <ul id="shop">{{for item in shop key item.name}}<li>
if (Potion.Exists()) { Potion.SetStyle(TEXT("opacity"), TEXT("0.5")); }
```

It's a name that's looked up each time it's used: it's still good when the page was opened again, and a row is found wherever its item
is by now. What changes it returns false when the page has none. The view has the same methods by `id`, such as `SetElementText`, and a
row has a name there: its list's `id`, a space and its key, `"shop potion"`.

`GetElementRect` says where an element is on the page, and `Panel->PointInWorld` where that is in the level, to put
something of the game's there. `FocusElement` moves the focus.

## A page's letters and lines

`GetShapes` says what the page drew in its last frame as shapes, not pixels: every letter, box, border and vector path, with its
element, its place and its color at that moment of a transition. `GetOutline` has the curves around one. So anything in the
world can be made of the page, or follow it: meshes, splines, particles.

```cpp
for (const FRuinShape& Shape : Page->GetShapes())
{
	const FRuinOutline Curves = Page->GetOutline(Shape.Index);  // cubic curves; shapes with the same Key have the same ones
	const FVector Where = Panel->PointInWorld(Shape.At);        // its origin, in the level
	const TArray<float> Lift = Page->CustomValue(Shape.Id, TEXT("--lift"));  // what the CSS says of its element
}
```

Blueprints have the same: *Get Shapes*, *Get Outline*, and *Point on Page*, which says where a point of an outline is on the page.
`MakeSolid(Curves, Bevel)` gives an outline thickness, as triangles for a mesh. It takes up to a few milliseconds and needs no
page, so call it on a worker thread (`UE::Tasks::Launch`), and show the shape once it's there.
`Clip` is where a shape shows when a list that scrolls cuts it off. Shadows, pictures, emoji, effects and what's drawn in
perspective aren't among them.

## 3D scenes on the page

An element of the page can show a scene of its own, a map or a ship say, drawn by the graphics card with the page's corners,
masks and filters over it:

```cpp
Page->SetElementScene(TEXT("map"), Markup);  // <scene> ... </scene>, in place of the one it had
Page->SetElementCamera(TEXT("map"), FVector(0, 7, 13), FVector::ZeroVector, 38);  // eye, target, degrees from top to bottom
Page->PlaceSceneNode(TEXT("map"), TEXT("ship"), FVector(4, 0, 0), FVector::YAxisVector, 30, FVector::OneVector);
Page->SetSceneProperty(TEXT("map"), TEXT("ship"), TEXT("fill"), TEXT("gold"));
FString Name = Page->SceneNodeAt(TEXT("map"), X, Y);  // what's drawn there, in the page's CSS pixels
```

[The guide](../../docs/guide.md) has the markup. Places are in the scene's own space, not the level's: y is up, and a unit is
what you make it. The nodes are found by their `name`s. What's wrong in a scene goes to the log, and the rest of it shows. Views have
four samples a pixel. The plugin's selftest compares them with the CPU's drawing, in Unreal 5.9 on Windows so far.

## The game's textures on the page

Any 2D texture can be a picture on the page: a render target a scene capture draws into, a portrait, an icon from the game's
content.

```cpp
Page->SetImageTexture(TEXT("minimap"), MinimapTarget);  // <img src="minimap">, or url(minimap) in the page's styles
```

The page draws from the texture itself, which is never copied, so what the game draws into it shows each frame, with the
page's corners, fits, masks and filters. sRGB, float and block-compressed formats are read as they are, from the mip level
that fits. Say `ERuinAlpha::Transparent` for a render target whose alpha counts, premultiplied. It stays for the pages opened after this
one, and a null texture takes it back. Virtual textures, and those Unreal hasn't streamed in yet, show nothing.

## Cold Berth

<img src="cold-berth.webp" width="100%" alt="Aboard a dark ship, the count of rounds hangs over the pilot's rifle in a fight with a drone. Then a store unfolds as a hologram: the pilot buys and sells by gamepad, dims it with a lever on the counter and buys with the big button beside it">

A game with no HUD on the screen, in [`ColdBerth`](ColdBerth): every reading is a Ruin page in its world. Health is down the
suit's spine, the charge on its shoulder, and the rounds over the rifle while it's aimed. The store is a curved hologram,
with a lever and a button on its counter that are the page's own slider and button. Each gamepad button is shown on what it
presses.

```sh
python examples/unreal/ColdBerth/Scripts/setup.py
```

That copies Epic's Manny, rifle and animations from the templates that come with your engine, as they aren't in this
repository. Then build `ColdBerthEditor` with `ColdBerth/ColdBerth.uproject`, as [above](#building), and run it with `-game`.
Hold the left trigger to aim and pull the right one to fire (or the mouse's buttons), X or R to reload, and A or E at the store.

- [`Pages`](ColdBerth/Pages) has everything the pages look like and do; [`BerthKiosk.cpp`](ColdBerth/Source/ColdBerth/BerthKiosk.cpp)
  has what the store sells, and gives it to them.
- Each project here builds a copy of the plugin of its own, and Unreal stops when it finds two. Building Cold Berth,
  Fireflies or Magpie deletes the copy that `RuinUnreal.uproject` made, in `Plugins/RuinUnreal/Binaries`. Build that one again to go
  back to it, and the other again after that.

Manny, the rifle and their animations are Epic Games', under the [Unreal Engine EULA](https://www.unrealengine.com/eula).

## Fireflies

<img src="fireflies.webp" width="100%" alt="Fireflies over a night meadow fly together into a game's title and its menu. The one with the focus turns gold. A slider puts the moon out, another sends most of the swarm into the grass, and Begin scatters them all">

A menu that a Niagara particle system draws, in [`Fireflies`](Fireflies). The page is ordinary HTML and CSS and is never
shown, not even as a picture: Unreal asks it for its [letters and lines](#a-pages-letters-and-lines), and each of 40,000
fireflies has a place on one, flies there and glows in its color. Hover, focus, transitions and sliders are the page's own,
and the swarm follows them. `--lift: 70px` in [`menu.css`](Fireflies/Pages/menu.css) has a focused button come out of the page.

[**▶ Watch how it works**](https://azazel-labs.github.io/Ruin/fireflies/): three minutes, narrated, made inside Unreal.

Build `FirefliesEditor` with `Fireflies/Fireflies.uproject`, as [above](#building). Then make the particle system, once and
after each change to `Swarm.hlsl`, and run the project with `-game`:

```sh
UnrealEditor-Cmd Fireflies.uproject -run=pythonscript -script=Scripts/make_look.py -EnablePlugins=PythonScriptPlugin,EditorScriptingUtilities
```

- [`Swarm.hlsl`](Fireflies/Shaders/Swarm.hlsl) is what a firefly does. It knows nothing about the menu, so any page works.
- [`FireflyHomes.cpp`](Fireflies/Source/Fireflies/FireflyHomes.cpp) gives each firefly its place on a letter.
- [`FireflyMenu.cpp`](Fireflies/Source/Fireflies/FireflyMenu.cpp) has the page, on a hidden `URuinPanelComponent`, and passes it
  its input.
- [`SwarmMaker.cpp`](Fireflies/Source/FirefliesEditor/SwarmMaker.cpp) makes the Niagara module and system in code.
- [`MakingShapes.cpp`](Fireflies/Source/Fireflies/MakingShapes.cpp) makes the same menu of brass, of beads on Motion Design's
  cloners and of flowers, for [the film](https://azazel-labs.github.io/Ruin/fireflies/).

On a laptop's built-in graphics (Intel Arc) it runs at 32 frames a second at 1080p with Unreal's highest
settings, and at about 65 with a lower internal resolution and lighter shadows, fog and anti-aliasing. The fireflies are less
than 1 ms of the GPU's time. `-FireflyTimes=times.csv` measures yours.

## Magpie

<img src="magpie.webp" width="100%" alt="A game's save menu is a cream tape deck beside a shelf of cassettes, each a saved game. A red one slides into the bay, and Earlier goes back to an earlier save. The cassette turns over and three sliders come up out of the case, which dim and warm the room. A blank tape gets its name from a little label maker, and the Service switch takes the keys apart into curves, triangles and thick blocks. On a card with the keys' CSS, numbers and a color are typed anew, and the keys turn thick, round, teal and metal">

A game's save menu where every piece of the page is a solid thing, in [`Magpie`](Magpie). Each cassette is a saved game: put one in
and press Continue, hold Save to keep where you are, and wind back to an earlier save. A blank tape is a new game, named with a
label maker. Click the cassette in the deck to turn it over: its B side is the settings. A mouse, a keyboard and a gamepad all work.

The deck, the shelf, the label maker and each cassette are pages of HTML and CSS that are never shown. The game asks each for
its [letters and boxes](#a-pages-letters-and-lines) and stands a mesh where each one is. How thick a piece is, how far out it stands
and what it's made of are custom properties, so a key that sinks is a transition like any other:

```css
#keys button { --depth: 62; --bevel: 11; --lift: 0; transition: --lift .11s ease-out; }
#keys button:active { --lift: -42; }
```

Build `MagpieEditor` with `Magpie/Magpie.uproject`, as [above](#building), and run it with `-game`. The *Service* switch on the deck shows
how its meshes are made, a step on each key: the page, its curves, their triangles, thickness and bevel. Flip it again for a card with
the keys' CSS, and type on it: the keys change with each letter, as the card's text is a style sheet that `SetStylesheet` gives the
deck's page. Escape puts the card away.

- [`MagpiePage.cpp`](Magpie/Source/Magpie/MagpiePage.cpp) stands a page's pieces on each other, and finds the one under the pointer. Every
  box on a page is one instanced mesh, whose material gives it its size and corners.
- [`MagpieMeshes.cpp`](Magpie/Source/Magpie/MagpieMeshes.cpp) makes the letters' and icons' meshes with `MakeSolid` on worker threads, once
  each. No frame waits for one. The same function is in Ruin's C API, C# and Lua, for other engines.
- [`MagpieMenu.cpp`](Magpie/Source/Magpie/MagpieMenu.cpp) is the menu: the tapes, their saves (in `Saved/Tapes.txt`) and how they fly.
- [`Pages`](Magpie/Pages) has everything they look like. The card's letters are JetBrains Mono, under the SIL Open Font License.
- [`Sounds`](Magpie/Sounds) are recordings of a real cassette player's Play button, in the public domain.

## A HUD for the Third Person template

<img src="fight.webp" width="100%" alt="Manny fights three rivals at once: health bars drain, hits count up to a combo, and K.O. is stamped over the screen">

A page over the Combat variant of Unreal's Third Person template: health bars for Manny and who they fight, a name and
health over each enemy, combos, and a word where each blow lands. Make a C++ project from the template (Games, Third Person,
Combat), then:

```sh
python examples/unreal/ThirdPerson/install.py path/to/YourGame
```

It names Ruin's plugin in the project and adds the page and [`RuinFightHud`](ThirdPerson/RuinFightHud.cpp), a world
subsystem that reads the template's characters; the template's own code stays as it is, but for the modules in its
`Build.cs`. Build the project, open `Lvl_Combat` and press Play. `--film` adds the class that fought for the clip.

The game changes the page with `SetElementText`, `SetElementClass`, `SetElementStyle` and `SetElementAttribute`, each on
an element found by its `id`. The template, its level and Manny are Epic Games', under the
[Unreal Engine EULA](https://www.unrealengine.com/eula).

## Custom effects

Implement `ruin::fx::effect::Effect` in Rust and register it with `Document::register_effect` for each page
opened. The sample's `Rust/src/effects.rs` is the registration point called by `URuinView::open_page`; its
`Orbit` draws animated discs. CSS selects it with `effect: orbit` and supplies `--orbit-color`, `--orbit-radius`
and `--orbit-count`. The callback declares those input types and its maximum drawing reach. Hosts can change
inputs with `Document::set_effect_input` without rewriting CSS.

Callbacks run on the document/render-core owner and emit Ruin's antialiased shape records. The render thread
reads copied records, never callback pointers. Unreal draws six vertices per shape with the shared effect
shader, using the core's instance range, globals offset and scissor. It preserves painter order with page draws
and backdrop captures; transformed, clipped, masked and filtered effects use the core's layer passes. This is
Ruin shape drawing, not an arbitrary Unreal material or user shader API. Effects remain enabled in Shipping.

The core regenerates animated shapes when the clock advances, even when the document has no style/layout
damage. It uploads changed effect records; there is no CPU pixel rasterization in the GPU path. Empty effects
issue no draw, and buffers grow when callbacks emit more shapes.

## Direct Slate drawing

The demo uses `View->SetDirectSlate(true)` before its first frame. Ordinary rectangular SDR widgets then add
Ruin's paint, effect and canvas passes to Slate's own RDG graph through `ICustomSlateElement::Draw_RenderThread`.
They load the existing surface and draw at the widget's pixel origin, within its scissor. No page-sized
presentation texture or final textured quad is needed. Internal layers for masks, filters and composition still
use transient textures. This is UE 5.8's RDG interface, not its deprecated raw-RHI custom-draw callback.

Uploads stay ordered even when Slate skips painting. The renderer retains the latest pass metadata and canvas
provider for subsequent paints, and each immutable Slate draw request survives until render-fenced cleanup.
The inspector uses a separate retained slot and draws above the page in the same graph. `ReadPixels` explicitly
renders into a capture texture when requested; it is not part of ordinary direct presentation.

Slate render transforms that change scale/rotation, stencil clips, and HDR windows use the texture presentation
path so Slate can apply its own transformation, clipping and color conversion. Pure translation and the normal
DPI scale use direct drawing. `-RuinTexture` selects texture mode for the entire demo; library views default
to that mode until `SetDirectSlate(true)` is called. Choose the mode before submitting frames. Native surface
tests cover SDR RGBA8/BGRA8; HDR output remains a Slate fallback, not a tested native Ruin HDR pipeline.

Backdrop filters in direct mode can sample the engine/Slate drawing already in the surface. At a host clip's
edge, that can differ from cropping a page rendered previously into a transparent texture: pixels the page
was prevented from drawing still contain the host's content. Cross-format backdrop captures convert through
Unreal's draw-copy shader; matching formats copy directly.

For other native hosts, `FRuinRenderer::Upload` applies a frame's writes and retains its replay data;
`Draw` uses it in a caller's graph. `FRuinSurface` supplies a pixel origin and clip; set `bClear=false` to
preserve the host target. These calls are render-thread-only, with uploads ordered before their draws.

## Native canvas drawing

Put a `<canvas id="engine">` in the page and give it a CSS size. On the game thread, resolve its full node ID
with `View->FindElement(TEXT("engine"))`, then install an immutable `IRuinCanvasRenderer` snapshot using
`View->SetCanvasRenderer(0, Renderer)`. Add `RuinRender` to the consuming module's dependencies. The demo's
`MakeRuinDemoCanvasRenderer(Node)` is a small working example with a CPU reference pattern.

`Draw(GraphBuilder, Target, Place)` runs on the render thread during graph construction, at that canvas's
position in the page's drawing order. Add RDG passes loading `Target`, write premultiplied sRGB-encoded color,
and restrict writes to `Place.Scissor`. The placement supplies the full document-scoped node ID, target size,
page origin, content rectangle and corner radii. The host owns its shader, antialiasing, depth and resources;
Ruin composes rounded coverage, transforms, clips, masks, filters and opacity around the result. A transformed
canvas receives a rectangular drawing region; it does not automatically rotate the host's viewport.

Do not read live UObjects or game/document state in the renderer. Snapshot that data before submission and
copy any placement data captured by deferred graph lambdas. Each submitted frame retains its renderer through
graph execution, so replacing or removing it cannot invalidate earlier frames. The latest uploaded frame also
retains its provider for Slate replays until replaced or released. `ReleaseSlot` removes the
slot's provider; page reload requires resolving IDs again. Return `false` for an unhandled canvas, or `true`
when handled, including deliberately drawing nothing. A canvas that's unhandled, or has no renderer, is logged as
a warning, and the rest of the page still draws.

This draws engine content inside a Ruin page, with either direct Slate or texture presentation. What the game has in a
texture already needs none of it: see [the game's textures on the page](#the-games-textures-on-the-page).

## Development inspector

In non-Shipping builds, focus the Ruin view (click a page control), then press **Ctrl+Shift+W** to toggle the
[inspector](../../docs/inspector.md). The same shortcut, **Escape** or its **Close** button closes it. Select an element in
its tree or use **Pick** to inspect a page element without activating it. **Cost** records what frames cost and why, and
**Draw** captures a frame and steps through what it drew.

The overlay owns a separate document and renderer (slot 1; the page uses slot 0), drawn above the page in
Slate at the same DPI scale. Direct mode needs no overlay presentation texture; texture mode and captures
allocate one when needed. Input consumed by the panel or a picking gesture stays out of the page and game.
Closing releases the slot through render-thread retirement. It stays open, with what you picked, when the page's files
are saved; loading another page closes it. No overlay document or renderer exists before it is opened.

The plugin's `Build.cs` enables the Rust `inspector` feature and native `RUIN_INSPECTOR=1` for non-Shipping
configurations. Shipping passes `--no-default-features --features emoji` and sets `RUIN_INSPECTOR=0`, excluding the adapter,
shortcut, reflector and inspector widgets. Standalone Cargo builds enable the feature by default; pass
`--no-default-features` to omit it. Features are additive, so other dependencies must not re-enable the reflector.

Unreal builds place Rust libraries in `Rust/target/unreal/inspector` or `Rust/target/unreal/shipping`, followed by
the target triple and profile. `FERREAL_SKIP_CARGO=1` requires the correct flavor already built in that directory;
it does not reuse a development library for Shipping.

## The selftest

```
"C:\Program Files\Epic Games\UE_5.8\Engine\Binaries\Win64\UnrealEditor-Cmd.exe" %CD%\RuinUnreal.uproject -game -RenderOffscreen -ResX=1280 -ResY=720 -unattended -nosplash -nosound -stdout -FullStdOutLogOutput -RuinSelftest
```

Add `-RuinDirect` to test direct Slate presentation, including a check that the callback drew without a
presentation texture before readback tests allocate captures. The default selftest exercises texture presentation.
Add `-RuinSlateScale` with `-RuinDirect` to
exercise automatic texture fallback for a Slate render transform.

The game starts with a real RHI (Direct3D 12) and no window, then draws 40 frames. Next it renders Ruin's test
pages on the GPU through `FRuinRenderer` and compares each frame, pixel by pixel, with Ruin's CPU renderer. The
pages are:

- the pages every renderer of Ruin's is compared on, `ruin::test::PAGES`, at 1x and 1.5x: every kind of thing Ruin draws;
  filters; backdrops; a page edited frame after frame, where what was uploaded is patched, not sent again; and one whose
  shapes need more layers of the atlas than one once they show;
- custom effects at 1x and 1.5x, including lines, dashes, additive glow, discs, arcs, pies and rounded rectangles;
  transforms, clips, opacity, filters and backdrop ordering; clock-only changes, typed inputs, empty/growing/
  shrinking draw ranges and a fresh-core rebuild (12 CPU/GPU comparisons, plus byte-for-byte retained/fresh checks);
- a picture on a page in each way it can be there, from an RGBA file, BC1 to BC5 and BC7 ones, a texture of the game's with
  mip levels, and a render target drawn again between two frames;
- two 3D views, with a mesh, models as they are and faded, lines behind them and text, as the camera moves, one changes size
  inside a faded layer, and one goes and comes back. Their edges are smoothed in other places than the CPU's, so up to 1.8% of
  the pixels may differ;
- the live demo page, as the view last drew it;
- native canvases at 1x and 1.5x, with rounded corners, transforms, clipping, masks, opacity, filters and
  backdrop ordering; movement and radius mutations match fresh cores (eight CPU/GPU comparisons). The native
  harness also checks full node IDs and provider lifetime through submitted frames and retained replays;
- in inspector-enabled builds, four overlay frames covering opening, picking, changing/resizing the page and
  reopening. The test also checks shortcut repeats/releases, gesture ownership, selection and resource retirement.
  Before these comparisons, the demo drives the generated C++/Rust input bridge and checks the live overlay target.

Each frame is held to the bar Ruin's own GPU tests use: at most 0.1% of pixels may differ by more than 3 in any
channel. The test logs one line with each frame's numbers, `RUIN SELFTEST: PASS ...` or `RUIN SELFTEST: FAIL ...`.
The game leaves with 0 when all passed and 1 when not. A script does well to look for `RUIN SELFTEST: PASS` too: a game that's
stopped before its checks may leave with 0.

It binds a page to an object with a member and a function of every kind, points at pages on panels in the world, flat and curved,
and presses their buttons with the pointer and a gamepad, and works a lever, a button and a gauge that the game draws.
`-RuinPanels` does only that, and needs no graphics card: run it with `-nullrhi`, and look for `RUIN PANELS: PASS` and an exit
status of 0. Without `-nullrhi` it also lays pages over one another and over a widget of Unreal's, and clicks and presses keys to
see whose each is, and saves a page twice with the inspector open over it, which has to stay as it was.

`python localization_test.py "C:\Program Files\Epic Games\UE_5.8"` gathers a page's words with Unreal's own commandlet, translates them to
German and Arabic, and plays the page in both. It needs no graphics card either, and ends with `RUIN LOCALIZATION: PASS`.

All but the inspector's comparisons also replay each page into larger RGBA8 and BGRA8 surfaces with an offset, an interior
host clip and existing background pixels. They compare against a replay with the same clip/background at the
origin, and require every pixel outside the clip to remain unchanged. This checks placement, channel conversion,
loading and backdrop captures as well as the independent CPU/GPU comparisons.

A frame that fails names where its pixels are off and their colors there. `-RuinShot=shot.png` saves a
screenshot of the viewport, page and scene together, after 30 frames; without `-RuinSelftest` the game then quits.

`cargo test` in `Plugins/RuinUnreal/Rust` runs the crate's own tests without Unreal: write merging, pass
encoding, key names, the demo page and inspector input/resource ownership.

### Without Unreal

`python examples/unreal/offline/run.py` runs the selftest with no Unreal at all, and the nightly does so each night: every frame
above but the live page's and the inspector's, and a page in the world. The plugin's Rust runs as it is. Its C++ that draws,
`Source/RuinRender`, is compiled over `offline/standin/UnrealStandIn.h`, which has the containers, the render graph and the graphics
commands it uses, under the engine's names. [dxc](https://github.com/microsoft/DirectXShaderCompiler) compiles the shaders, and what
comes of it is drawn on any GPU, or on Mesa's lavapipe. It needs Rust, a C++20 compiler and dxc
(`cargo xtask sdks install dxc --to FOLDER` gets it; `DXC` names it). Give it a folder to keep the pictures.

The stand-in's graph is strict: a pass that reaches what its parameters don't name, reads what nothing wrote, or both reads and
writes a texture stops the run. So does a shader that isn't given a parameter. But it was written from how the plugin uses the
engine, not from the engine's source. These take Unreal:

- that the C++ compiles there, and that Unreal's shader compiler takes the shaders, with its own headers around them, for each
  platform;
- that `CM_CW` is the state that culls a triangle's back when it winds counterclockwise seen from the front, that
  `VET_PackedNormal` is four signed bytes with x first, and that a multisampled pass resolves at its end, on Direct3D 12, Vulkan
  and Metal;
- `RuinViewBase.cpp`, Slate and everything else in `Source/RuinUnreal`, but for its check of surfaces;
- where the engine draws a page in the world among its own passes: its scene's depth, exposure and antialiasing;
- and what it costs on a real graphics card.
