//! What an editor says about the names that every file has: Rune's words and methods, the hooks, and the fields of events
//! and elements. Each table has a line for a name: `name(what, it, takes) what it gives: about it`.

/// A line of one of the tables.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Word {
    pub name: &'static str,
    /// What's between its parentheses, when it's called.
    pub args: Option<&'static str>,
    /// See [`super::infer`]: nothing where that's not known.
    pub gives: &'static str,
    pub about: &'static str,
}

/// What `table` has, in its order.
pub(super) fn words(table: &'static str) -> impl Iterator<Item = Word> {
    table.lines().filter(|l| !l.is_empty()).map(|line| {
        let (code, about) = line.split_once(": ").unwrap_or((line, ""));
        let (name, args, gives) = match (code.split_once('('), code.rsplit_once(')')) {
            (Some((name, _)), Some((all, gives))) => (name, Some(&all[name.len() + 1..]), gives),
            _ => {
                let (name, gives) = code.split_once(' ').unwrap_or((code, ""));
                (name, None, gives)
            }
        };
        Word {
            name,
            args,
            gives: gives.trim(),
            about,
        }
    })
}

pub(super) fn word(table: &'static str, name: &str) -> Option<Word> {
    words(table).find(|w| w.name == name)
}

/// What a `use_…` and the rest that every file has are called with. Those that wait are made of `async` code.
pub(super) const HOOKS: &str = "
use_state(first) state: A value that the component remembers. Giving it another, `n.value = 1`, shows the component again.
use_reducer(change, first) reducer: A value that only changes as `change(state, action)` says, when `dispatch(action)` is called.
use_ref(first) ref: Something to remember that shows nothing again when it changes. With `ref={it}`, `current` is the element.
use_memo(make, [depends_on]) call: What `make` returns, made again only when something in the list is another.
use_effect(run, [depends_on]): Runs once it's in the page, and again when something in the list is another. A function that it returns runs before that, and when the component leaves.
use_context(name) context: What the nearest `<Provide name={…}>` around this component gives. A second argument is for when there's none.
use_id() text: A name that no other element of the page has, for an `id`.
use_event(name, run): Calls `run` with each event of this name that nothing in the page stopped, such as `\"onkeydown\"`.
use_frame(run): Calls `run` on each frame, with the seconds since the one before it.
use_timeout(run, seconds): Calls `run` once, so many seconds after the component is there. `()` in place of the seconds pauses it.
use_interval(run, seconds): Calls `run` again and again, each time after so many seconds. `()` in place of them pauses it.
use_resource(load, [depends_on]) resource: What `load` has once it's done, which may be `async`, and whether that's still on its way.
after(seconds, run) timer: Calls `run` once, so many seconds from now.
every(seconds, run) timer: Calls `run` again and again, each time after so many seconds.
spawn(run): Goes on with `async` code beside the rest.
sleep(seconds): Waits, in `async` code: `sleep(0.5).await`.
";

pub(super) const STATE: &str = "
value it: What it is now. Giving it another shows the component again.
set(to): The same as `value = to`, for where a function is needed.
toggle(): Makes `true` of `false`, and the other way around.
update(change): Gives it what `change(value)` returns.
";

pub(super) const REDUCER: &str = "
value it: What it is now.
dispatch(action): Changes it, as its function does with this.
";

pub(super) const REF: &str = "
current it: The element that has this as its `ref`, or what was put here. It's `()` without one.
";

pub(super) const RESOURCE: &str = "
value it?: What was loaded, which stays while it's loaded again.
loading bool: Whether it's still on its way.
error it?: The `Err` that it ended with.
reload(): Loads it again.
set(to): Puts this there instead, such as what the user just changed.
";

pub(super) const TIMER: &str = "
stop(): It isn't called any more.
is_running bool: Whether it's still to be called.
";

/// What the function in an `<ErrorBoundary fallback={|e| …}>` is given.
pub(super) const CAUGHT: &str = "
message text: What went wrong.
value: What the `Err` had.
reset(): Tries again.
";

/// What every event has.
pub(super) const EVENT: &str = "
stop(): Nothing around the element hears of it, and it does nothing of its own.
name text: What it's called, such as `onclick`.
target node: The element it happened to.
current_target node: The element whose handler this is.
shift bool: Whether the key was down.
ctrl bool: Whether the key was down.
alt bool: Whether the key was down.
meta bool: Whether the Windows or Command key was down.
";

/// What only some events have, and which ones: see [`of_event`].
pub(super) const EVENT_FIELDS: [(&str, &str); 22] = [
    (
        "x float: Where the pointer is, in the page.",
        "click dblclick pointerdown pointermove pointerup pointerenter pointerleave contextmenu wheel gesture drop",
    ),
    (
        "y float: Where the pointer is, in the page.",
        "click dblclick pointerdown pointermove pointerup pointerenter pointerleave contextmenu wheel gesture drop",
    ),
    (
        "count int: 2 for the second click in a row, and 0 when it's a key's or a gamepad's.",
        "click dblclick",
    ),
    (
        "value text: What the control has now, or the answer that a dialog was closed with.",
        "input change submit close",
    ),
    ("checked bool: Whether the box is ticked now.", "input change"),
    ("data: What's in the form, by the `name` of each control.", "submit"),
    ("submitter node: The button that sent it.", "submit"),
    (
        "related_target node: Where the focus or the pointer was before, or goes.",
        "focus blur pointerenter pointerleave",
    ),
    (
        "key text: What the key writes, or its name: `\"a\"`, `\"Enter\"`, `\"ArrowUp\"`.",
        "keydown keyup navblocked",
    ),
    (
        "code text: Which key of the keyboard it is, whatever it writes: `\"KeyA\"`.",
        "keydown keyup",
    ),
    ("repeat bool: Whether it's again because the key is held.", "keydown"),
    ("dx float: How far it went to the right.", "wheel gesture"),
    ("dy float: How far it went down.", "wheel gesture"),
    ("scale float: How much further apart the fingers are.", "gesture"),
    ("rotation float: How far the fingers turned.", "gesture"),
    ("dropped bool: Whether something took it.", "dragend"),
    ("open bool: Whether it's open now.", "toggle"),
    ("width float: The element's new width.", "resize"),
    ("height float: The element's new height.", "resize"),
    (
        "animation text: The name of its `@keyframes`.",
        "animationstart animationiteration animationend animationcancel",
    ),
    (
        "property text: The CSS property.",
        "transitionrun transitionstart transitionend transitioncancel",
    ),
    ("detail: What it was sent with.", ":"),
];

/// What the event of handler `name` has besides what they all do. All of them, when it isn't known which it is.
pub(super) fn of_event(name: &str) -> impl Iterator<Item = Word> {
    let short = name.strip_prefix("on").unwrap_or(name).to_owned();
    let is_custom = name.starts_with("on:");
    EVENT_FIELDS.iter().filter_map(move |(line, of)| {
        let is_its = short.is_empty() || of.split(' ').any(|n| n == short) || (is_custom && *of == ":");
        words(line).next().filter(|_| is_its)
    })
}

/// What runs an `on…`, for each name of `events::NAMES`.
pub(super) fn when(name: &str) -> &'static str {
    match name {
        "onclick" => "It's clicked or tapped, or a button is pressed with a key or a gamepad.",
        "ondblclick" => "It's clicked twice.",
        "oninput" => "A control has another value, with each letter.",
        "onchange" => "A control has another value, and the user is done with it.",
        "onsubmit" => "A form is sent, or Enter is pressed in a field.",
        "onfocus" => "The focus comes.",
        "onblur" => "The focus goes.",
        "onkeydown" => "A key goes down.",
        "onkeyup" => "A key goes up.",
        "onpointerdown" => "A mouse's button, a finger or a pen goes down.",
        "onpointermove" => "A mouse, a finger or a pen moves.",
        "onpointerup" => "A mouse's button, a finger or a pen goes up.",
        "onpointerenter" => "The pointer comes over it. Only this element hears.",
        "onpointerleave" => "The pointer leaves it. Only this element hears.",
        "oncontextmenu" => "A right click, or a long press.",
        "onwheel" => "The wheel turns over it.",
        "ongesture" => "Two fingers move on it.",
        "onscroll" => "It has scrolled. Only this element hears.",
        "onresize" => "It has another size, and once as it begins. Only this element hears.",
        "ondragstart" => "It starts to be dragged.",
        "ondragenter" => "Something is dragged over it.",
        "ondragleave" => "Something that's dragged leaves it.",
        "ondrop" => "Something is dropped on it.",
        "ondragend" => "It was dragged, and was let go of.",
        "ontoggle" => "A `<details>` or a popover opens or closes. Only this element hears.",
        "oncancel" => "A dialog is about to close, because of Escape. Only this element hears.",
        "onclose" => "A dialog has closed. Only this element hears.",
        "onanimationstart" => "A CSS animation starts.",
        "onanimationiteration" => "A CSS animation starts over.",
        "onanimationend" => "A CSS animation is done.",
        "onanimationcancel" => "A CSS animation ends before it's done.",
        "ontransitionrun" => "A CSS transition is about to start, before its delay.",
        "ontransitionstart" => "A CSS transition starts.",
        "ontransitionend" => "A CSS transition is done.",
        "ontransitioncancel" => "A CSS transition ends before it's done.",
        "onnavblocked" => "A gamepad or the arrow keys have nowhere further to go.",
        _ => "An event of your own, or an HTML component's.",
    }
}

/// An element of the page.
pub(super) const NODE: &str = "
focus(): Gives it the focus.
blur(): Takes the focus from it.
click(): Clicks it.
rect() rect: Its place and size in the page.
value text: What a control has. It can be set.
checked bool: Whether a box is ticked. It can be set.
is_valid bool: Whether a control or form is filled in as it asks.
text text: The text in it.
id text: Its `id`.
tag text: The name of its tag.
attr(name) text?: What its attribute has.
contains(other) bool: Whether the other element is in it, or is it.
is_in_page() bool: Whether it's in the page still.
is_focused bool: Whether it has the focus.
is_open bool: Whether a dialog, popover or `<details>` is open.
show_modal(): Opens a dialog over the rest of the page.
show(): Opens a dialog beside the rest of the page.
close(answer): Closes a dialog, whose `return_value` is then this.
return_value text: What a dialog was closed with.
show_popover(): Opens a popover.
hide_popover(): Closes a popover.
toggle_popover(): Opens a popover, or closes it.
scroll_into_view(): Scrolls what's around it, until it can be seen.
scroll_to(x, y): Scrolls to there.
scroll_by(dx, dy): Scrolls so far.
scroll_left float: How far it has scrolled. It can be set.
scroll_top float: How far it has scrolled. It can be set.
scroll_width float: How wide what's in it is.
scroll_height float: How high what's in it is.
client_width float: How wide it is, without its border.
client_height float: How high it is, without its border.
select_all(): Selects all of a field's text.
select_range(from, to): Selects a part of a field's text.
selection_start int: Where the selection of a field starts.
selection_end int: Where the selection of a field ends.
set_style(name, value): Gives it a style of its own, or takes that back with `()`.
emit(name, detail): Sends an event, which an `on:name` around it hears.
restart_animations(): Starts its CSS animations over.
";

/// What an element's `rect()` has.
pub(super) const RECT: &str = "
x float: Its left edge.
y float: Its top edge.
width float
height float
left float
top float
right float
bottom float
";

pub(super) const TEXT: &str = "
len() int: How many bytes it is.
is_empty() bool: Whether there's nothing in it.
contains(other) bool: Whether the other is somewhere in it.
starts_with(other) bool
ends_with(other) bool
trim() text: Without the spaces around it.
trim_end() text: Without the spaces after it.
to_lowercase() text
to_uppercase() text
replace(from, to) text: With `to` for each `from`.
split(at) iter text: The parts between each `at`.
split_once(at) pair?: What's before and after the first `at`.
chars() iter char: Its letters.
char_at(byte) char?: The letter at that place.
get(range) text?: A part of it, as `name.get(0..3)`.
push(letter): Adds a letter at its end.
push_str(other): Adds the other at its end.
clear(): Takes everything out.
parse(type): The number it says, as `text.parse::<i64>()`.
clone() same: Another that's the same.
";

pub(super) const LIST: &str = "
len() int: How many there are.
is_empty() bool: Whether there are none.
iter() iter it: Each of them, for `map`, `filter` and the like.
get(index) it?: The one at that place.
push(one): Adds one at the end.
pop() it?: Takes the last one out.
insert(index, one): Puts one there, before what's there.
remove(index) it: Takes that one out.
extend(more): Adds each of the others at the end.
clear(): Takes all of them out.
sort(): Puts them in order.
sort_by(compare): Puts them in order, as `|a, b| a.price.cmp(b.price)` says.
resize(length, one): Makes it that long, with copies of `one`.
clone() same: Another that's the same.
";

pub(super) const OBJECT: &str = "
get(name) any?: What it has by that name.
contains_key(name) bool: Whether it has something by that name.
insert(name, value): Gives it that.
remove(name) any?: Takes that out.
keys() iter text
values() iter any
iter() iter any: Each name with what it has.
len() int: How many it has.
is_empty() bool: Whether it has nothing.
clear(): Takes everything out.
clone() same: Another that's the same.
";

pub(super) const OPTION: &str = "
is_some() bool: Whether there's something in it.
is_none() bool: Whether there's nothing in it.
unwrap() it: What's in it. It's a mistake when there's nothing.
unwrap_or(other) it: What's in it, or the other.
unwrap_or_else(make) it: What's in it, or what `make()` returns.
expect(message) it: What's in it. When there's nothing, it's a mistake that says this.
map(change) call?: With `change(it)` instead, when there's something.
and_then(change) call: What `change(it)` returns, when there's something.
ok_or(error) result: `Ok` with what's in it, or `Err` with this.
take() same: Takes it out, and leaves `None`.
iter() iter it: What's in it, for where several are needed.
";

pub(super) const RESULT: &str = "
is_ok() bool: Whether it went well.
is_err() bool: Whether it went wrong.
ok() it?: What it has if it went well.
unwrap() it: What it has. It's a mistake when it went wrong.
unwrap_or(other) it: What it has, or the other when it went wrong.
unwrap_or_else(make) it: What it has, or what `make(error)` returns.
expect(message) it: What it has. When it went wrong, it's a mistake that says this.
map(change) result: With `change(it)` instead, when it went well.
and_then(change) call: What `change(it)` returns, when it went well.
";

pub(super) const ITERATOR: &str = "
map(change) iter call: What `change(it)` returns, for each.
filter(is_wanted) iter it: Those that `is_wanted(it)` is true of.
filter_map(change) iter inner: What's in the `Some` that `change(it)` returns, for each that has one.
flat_map(change) iter any: Each of what `change(it)` returns, one after another.
collect(type) [it]: All of them as a list, with `collect::<Vec>()`.
enumerate() iter counted: Each with its number: `for (i, boat) in boats.iter().enumerate()`.
rev() iter it: The last one first.
take(count) iter it: Only the first so many.
skip(count) iter it: Without the first so many.
chain(more) iter it: These, and then those.
find(is_it) it?: The first that `is_it(it)` is true of.
any(is_it) bool: Whether `is_it(it)` is true of one.
all(is_it) bool: Whether `is_it(it)` is true of each.
fold(first, add) any: What `add(sum, it)` makes of all of them.
sum(type) any: All of them together, as `sum::<i64>()`.
count() int: How many there are.
next() it?: The next one.
";

pub(super) const INT: &str = "
to_string() text
abs() int: Without its minus.
min(other) int: The smaller of the two.
max(other) int: The larger of the two.
pow(by) int: It times itself, so many times.
signum() int: 1, 0 or -1.
clone() same
cmp(other) any: How the two compare, for `sort_by`.
";

pub(super) const FLOAT: &str = "
round() float: The nearest whole number.
floor() float: The whole number below it.
ceil() float: The whole number above it.
abs() float: Without its minus.
min(other) float: The smaller of the two.
max(other) float: The larger of the two.
sqrt() float: Its square root.
powf(by) float: It to that power.
powi(by) float: It to that whole power.
is_nan() bool: Whether it's no number, as `0.0 / 0.0` isn't.
";

pub(super) const CHAR: &str = "
is_alphabetic() bool
is_alphanumeric() bool
is_numeric() bool
is_uppercase() bool
is_lowercase() bool
is_whitespace() bool
to_digit(radix) int?: The number that it writes.
";

pub(super) const MACROS: &str = "
format!(text, values) text: The text with a value in each `{}`. A text in backquotes does the same: `${boat.name}`.
println!(text, values): Writes a line to the terminal.
print!(text, values): Writes to the terminal.
dbg!(value): Writes the value to the terminal.
panic!(text, values): Stops here, as a mistake that says this.
assert!(is_so): It's a mistake when this isn't true.
assert_eq!(a, b): It's a mistake when these aren't the same.
";

/// The components that every file has.
pub(super) const COMPONENTS: &str = "
Provide(name): Gives each of its attributes to the components in it, which have it with `use_context(\"name\")`.
Fragment(key): What's in it, without an element around it: `<>…</>`, when it needs a `key`.
Portal(to): Puts what's in it at the end of the page, over the rest, or in the element `to`.
ErrorBoundary(fallback): Shows its `fallback` when something in it goes wrong, and the rest of the page goes on.
";

/// Rune's own words, where a value or a statement can be.
pub(super) const KEYWORDS: &str = "
let: A variable: `let name = value;`. What's given can be another later.
if: `if it_is { … } else { … }`, which is a value too.
else
match: `match value { \"a\" => …, _ => … }`, which is a value too.
for: `for boat in boats { … }`. In markup, each is an element, which has a `key`.
while
loop: Goes on until a `break`.
break
continue
return
in
async: Code that can wait: `async { … }`.
await
move
true
false
Some(it) any?: A value, where there may be none.
None: No value, where there could be one.
Ok(it) any: It went well, with this.
Err(why) any: It went wrong, because of this.
self
crate: The main file.
";

/// The types that a `type` and a prop are written with.
pub(super) const TYPES: &str = "
String: A text.
i64: A whole number.
u64: A whole number, from 0.
f64: A number.
bool: `true` or `false`.
Fn: A function, such as what's called on a click.
Element: Something to show: markup, a text, a list of them.
Object: An object with any fields.
Vec: A list: `Vec<String>` has texts.
Option: A value or `None`. `note?: String` is the same.
";
