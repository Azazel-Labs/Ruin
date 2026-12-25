# Touch game controls

Sticks, buttons, d-pads and areas for a game on a phone or a tablet, put on the page as any element is. This is
milestone G22 of [design.md](design.md): a prototype on a branch, with [where it stands](#where-it-stands) at the end.

```html
<link rel="stylesheet" href="ruin:touch">

<div class="move" touch-control="left-stick" touch-origin="floating"></div>
<div class="look" touch-control="look gestures"></div>
<button class="jump" touch-control="south"><img src="icons/jump.svg" alt="Jump"></button>
<button class="fire" touch-control="right-trigger look">Fire</button>
```

```css
.move { position: fixed; left: 0; bottom: 0; width: 45%; height: 70% }
.look { position: fixed; right: 0; top: 0; width: 55%; height: 100% }
.jump { position: fixed; right: max(24px, env(safe-area-inset-right)); bottom: 40px; --touch-size: 72px }
```

## The idea

- **An attribute, not a widget.** `touch-control` turns any element into a control. Its box is where it takes touches,
  its CSS is how it looks, and what's in it is yours. So placing, resizing and theming are what they are for the rest of
  the page: `position`, media queries, `env(safe-area-inset-*)`, `:active`, transitions.
- **What it does is named as a gamepad's parts are,** by the names `<img src="pad:south">` has. A game that plays with a
  gamepad plays with these, without code of its own: they come in as a gamepad's buttons and sticks do.
- **Each finger is its own.** A finger that goes down on a control belongs to it until it lifts, wherever it goes. Two
  thumbs on two sticks aren't a pinch, and a third finger can still press a button of the page's.

## What a control does

`touch-control` is a list. It may have one of these, which follow the finger:

| Name | What it does |
|---|---|
| `left-stick`, `right-stick` | A stick: an axis each way, from -1 to 1, right and down positive |
| `dpad` | The d-pad's four buttons, by which way the finger is from the middle: two at once on the diagonals |
| `look` | A camera: how far the finger moved, in CSS pixels, however fast. Nothing in it returns to a middle |
| `gestures` | Taps (counted), long presses, swipes and pinches, as events. It may go with `look` |

and any number of these, held down while a finger is on it:

| Name | What it does |
|---|---|
| `south`, `east`, `west`, `north`, `left-bumper`, `right-bumper`, `left-trigger`, `right-trigger`, `select`, `start`, `home`, `left-stick-press`, `right-stick-press`, `dpad-up`, `dpad-down`, `dpad-left`, `dpad-right` | That button of the gamepad |
| `button` | A button of the game's own, told by the element |

So `right-trigger look` fires while it's held and turns the camera as the thumb drags, as shooters on phones do, and
`left-bumper right-bumper` presses both, for what a gamepad needs two fingers for.

| Attribute | |
|---|---|
| `touch-origin` | Where a stick's middle is. `fixed` (the default): the box's. `floating`: where the finger goes down, anywhere in the box. `follow`: the same, and it's pulled along by a finger that goes past its edge |
| `touch-dead-zone` | How far from the middle a stick starts, from 0 to 0.9 of the way. `0.1` when it's left out. Past it the stick starts from 0, not from there |
| `touch-curve` | How a stick answers past its dead zone, from 1 to 4. `1` (when it's left out): evenly. `2`: half the way is a quarter of the speed, for care in the middle with the edge as fast as before |
| `touch-lock` | A stick pushed well past the top of its ring stays there when it's let go, for a long run with the thumb free. The next finger on it takes it back |
| `touch-axis` | `x` or `y`: a stick that goes one way only, for steering or a throttle |
| `touch-ways` | `4`: a d-pad with no diagonals. `8` when it's left out |
| `touch-toggle` | A tap holds the button down, and another lets go: for what's held long (crouching, running) |
| `touch-slide` | On an element around several buttons: a finger slides from one to the next without lifting, and between two holds both |
| `disabled` | It takes no touches, and lets go of the one it has |

## How it looks

A control is styled like the rest of the page. What it's doing is in:

- `:active` while it's held (or toggled on), each control by itself.
- `:state(up)`, `:state(down)`, `:state(left)` and `:state(right)` on a d-pad, and `:state(full)` on a stick at its edge,
  where a game may start a sprint.
- `:state(lock)` on a stick with `touch-lock` that would stay where it is if it were let go now, and `:state(locked)` once
  it has been.
- `--touch-x` and `--touch-y`, where the stick is, from -1 to 1, and `--touch-origin-x` and `--touch-origin-y`, how far
  its middle is from the box's, as lengths. All are 0 at rest: a stick let go glides back there in a tenth of a second,
  though the game hears 0 at once.

`ruin:touch` is a look to start from, with no markup inside the controls: `::before` is a stick's ring or a d-pad's cross,
`::after` the thumb. `--touch-size` is how big a control is (and how far a stick goes: half of it), `--touch-color` and
`--touch-ink` its colors. Leave the sheet out to draw it all yourself: any element in the control can move by
`translate: calc(var(--touch-x) * 50%) calc(var(--touch-y) * 50%)`.

### Put away for a gamepad

When a player picks up a gamepad or a keyboard, thumbs aren't on the glass any more, and the controls are in the way. The
page's root then matches `:state(touch-away)`, and `ruin:touch` fades the controls out. A finger anywhere brings them back,
and works the control it lands on at once. To hide something of your own with them, or show a gamepad's hints instead:

```css
:root:state(touch-away) .thumbs { opacity: 0 }
```

It stays as it is while a thumb is on a control, for keys that type into a text field, and for a phone's own keys (back,
volume). The mouse doesn't put them away, but doesn't work them while they're away either. So on a computer
with no touch screen, a key puts them away until the page is loaded again.

## What the game reads

In Ruin's window, nothing new: `frame.is_pad_down(user, PadButton::South)` and `frame.pad_axis(user, PadAxis::LeftX)` have
the touch controls in them, and `AppInput::PadButton` and `PadAxis` tell of them.

Elsewhere, ask the document each frame, or take what happened:

```rust
let pad = doc.touch_pad(User::FIRST);           // held buttons, axes and how far a finger looked around
if pad.is_down(PadButton::South) { jump() }
let (dx, dy) = doc.take_look(User::FIRST);      // since it was last asked
while let Some(e) = doc.take_touch_event() {   // in order, kept until they're taken
    match e.kind {
        TouchEventKind::Tap { x, y, .. } => select_at(x, y),
        TouchEventKind::Down => click(e.node), // each control as it's pressed
        _ => {}
    }
}
```

A phone ticks under the thumb as a control is pressed: Ruin's window does it on Android and iOS
(`window::Options::touch_haptics` turns it off), and Ruin's pages on the web do where the browser can vibrate. Elsewhere,
`doc.take_touch_tick()` says when to.

In UI with a `player` attribute the controls are that player's, so two can play on one tablet.

From C, `ruin_document_touch_pad`, `ruin_document_take_look`, `ruin_document_take_touch_event`,
`ruin_document_take_touch_tick` and `ruin_document_touch_away` do the same, and a host
gives the document its touches with `ruin_document_pointer_event`, as it does already.

### In an engine

- **[Godot](../examples/godot/README.md)** plays the project's input actions with them.
- **[Bevy](../examples/bevy/README.md)** has them as a `Gamepad`, with a `RuinTouchPad` on its entity.
- **[Unity](../examples/unity/README.md)** has them as a gamepad of the Input System's.

## Players arranging them

Thumbs differ, so games let players move the controls. While `doc.set_touch_editing(true)` is on, a finger drags any stick,
d-pad or button that has an `id`, a second finger anywhere resizes it (from half to two and a half times its size), and
nothing plays. The controls match `:state(editing)` meanwhile, and the page's own buttons still work, for a Done button.
`doc.touch_places()` is what to save, and `doc.set_touch_places(&saved)` puts it back in another run (`&[]` starts over).

A control that was moved matches `:state(moved)`. Its place is a `translate` and its size a `scale`, so the layout doesn't
change, and a control can't be lost: its middle stays on the screen. Places are in the page's pixels, so save a set for each
shape of screen.

## How others do it

| | What it has | What Ruin takes from it |
|---|---|---|
| [Apple's Touch Controller](https://developer.apple.com/documentation/touchcontroller) (iOS 26) | Buttons, sticks, d-pads, switches, throttles and touchpads, which the game reads as a `GCController`. Nine anchors and an offset place them; a collider can be half the screen | They come in as a gamepad. The box that takes touches is bigger than what's drawn. A touchpad, not a stick, for the camera |
| [Apple's guidelines](https://developer.apple.com/design/human-interface-guidelines/game-controls) | 44 pt for what's used often and 28 pt at least; a press shows from under the finger; icons of what a button does, not A and B; hide what can't be used now; a stick wherever the thumb lands | The default sizes, `:active` glowing past the finger, `floating` |
| [Unity's on-screen controls](https://docs.unity3d.com/Packages/com.unity.inputsystem@1.9/api/UnityEngine.InputSystem.OnScreen.OnScreenStick.Behaviour.html) | A component on any UI element feeds a control path of a virtual device. A stick's origin is relative, exact and fixed, or exact and dynamic | A property of any element, not a widget. `fixed` and `floating` are its two exact ones |
| [Godot 4.7's VirtualJoystick](https://godotengine.org/article/dev-snapshot-godot-4-7-dev-1/) | Fixed, dynamic and following | `follow` |
| [Unreal's touch interface](https://dev.epicgames.com/documentation/en-us/unreal-engine/python-api/class/TouchInterface) | Up to a few sticks with images, a size that's seen and a size that's touched, opacity for idle and in use | Both of these are CSS here |
| [Xbox's Touch Adaptation Kit](https://learn.microsoft.com/en-us/gaming/gdk/docs/reference/system/touchadaptationkit/touchadaptationkit-reference) | Layouts for streamed games: wheels of buttons around a stick, throttles, layers a button opens, dead zones and response curves | Several buttons from one press. Its layers are a class on the page |

In [one study](https://www.yorku.ca/mack/hcii2022a.html) of steering through a maze, four buttons beat a soft stick: a
tenth of the wall hits against four tenths, and a comfort of 8.8 against 4.7 of 10. So the d-pad is as much a part of this
as the stick, and slides between directions without lifting.

## Choices made

Each is easily changed:

- **The controls go away for a gamepad and keys, not for the mouse,** which is how a page is tried on a computer. They fade
  and keep working, so the finger that brings them back isn't wasted.
- **A run locks past the ring (1.6 times its reach), upward only,** as shooters do it. A stick that locked any way, or at the
  ring's edge, would run off when nobody meant it to.
- **`touch-curve` is an exponent, 1 when it's left out,** so a game's own curve isn't bent twice.
- **Attributes for what a control does, CSS for its size and look.** `--touch-size` is both the drawn size and how far a
  stick goes, so that they can't disagree.
- **`fixed` is the default,** as the plainest. Apple recommends `floating` for moving, and the examples use it.
- **The names are a gamepad's,** though an icon should say what the button does. The name is for the game; the element's
  content is for the player.
- **A button keeps its finger** when the thumb drifts off it. Sliding between buttons is asked for with `touch-slide`.
- **The controls don't move the page's focus** or press its buttons, as a real gamepad's do: a finger does that itself.
- **The mouse works them too,** so a page can be tried on a computer.
- **A player's places are `translate` and `scale`,** not a new layout, so a control that uses those itself loses them once
  it's moved: put them on something inside it.

## Where it stands

**Played on a real phone:** Nick played `examples/touch-controls.html` on an iPhone, in the browser, on December 25, 2026:
"The touch controls work pretty good". That was before the curve, the locked run, the controls that go away and the
vibration, which thumbs haven't tried.

**Works, with tests:** everything above, in the document, in Ruin's window (`is_pad_down`, `pad_axis` and `AppInput`), from
C and from C#. The smoke page has a tile with two fingers on it. `examples/touch-controls.html` is a small 3D game that uses
most of it: `ruin view examples/touch-controls.html` plays it with a mouse, one finger at a time.

| Engine | Where its touch controls are |
|---|---|
| Godot | Done: they play the project's own input actions. Its self-tests run it in Godot 4.7.2 |
| Bevy | Done: a `Gamepad` with a `RuinTouchPad`. A test runs it in a Bevy app with no window |
| Unity | Written, and compiled against stand-ins for Unity's types: a gamepad of the Input System's. **Not run in Unity.** `HudTests.TouchControlsAreAGamepad` is its test |
| Unreal | [Worked out](#unreal), not written |
| Lumina | Not looked at |

**Not tried:**

- Android, a tablet, and an app of Ruin's own on either phone. The code compiles for both. Whether the vibration feels
  right needs a phone: iPhones have it in an app only, as Safari gives pages none.
- A real gamepad picked up in the middle of a game, for the controls that go away. Tests send its presses.
- Windows, macOS and a real graphics card. The smoke test draws the same on the CPU and on a software Vulkan driver.

**Next, roughly in order:**

1. Play the new parts on a phone: is `touch-curve="1.4"` better than none, does the run lock when it shouldn't, and is a
   tick for each press too many?
2. Run the Unity test in Unity, and write Unreal's.
3. Turn the camera from a phone's gyroscope. Several games offer it beside `look`. Android has it through `jni`, which Ruin
   uses already; iOS needs Core Motion's crate, a new dependency to agree on first. Browsers ask the player for it.

### Unreal

The page is a Slate widget (`SRuinView`), and it's sent a finger as if it were the mouse's left button, so two thumbs are
one pointer to it. It takes three steps, none of them tried:

1. **Fingers.** Override `OnTouchStarted`, `OnTouchMoved` and `OnTouchEnded` in `SRuinView`, and pass
   `FPointerEvent::GetPointerIndex()` on through a new `URuinViewBase::TouchInput(Phase, Finger, X, Y)`, which the Rust side
   gives the document as a touch pointer. Slate captures each pointer by itself, so `CaptureMouse` in each reply stays.
2. **The game.** After the page's update, send what changed in `touch_pad` to `FSlateApplication`'s `OnControllerAnalog` and
   `OnControllerButtonPressed` and `Released`, the way in that a real gamepad has, so Enhanced Input's mappings hear it. A
   page with the focus would hear it too, so it has to leave out what it sent itself.
3. **Looking around.** `take_look` is a distance, not an axis: give it to Blueprints and C++ as `TakeLook()`, for the game to
   add to its controller's rotation, as Unity's is.
