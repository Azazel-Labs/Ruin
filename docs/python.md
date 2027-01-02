# Ruin from Python

A page shows ordinary Python values, and calls your functions. This is [the shop](../examples/python/shop.py) of
[Values in markup](binding.md), in a window:

```python
import ruin

page = ruin.open("examples/binding/shop.html")
page["name"] = "Ada"
page["gold"] = 25
page["shop"] = [Item("Lamp", 12), Item("Map", 40)]  # a dataclass, or a dict

@page.function
def money(gold):  # {money(gold)} shows what this returns.
    return f"{gold} g"

@page.handler
def buy(i):  # on:activated="{{buy(i)}}" calls this.
    item = page["shop"].pop(i)
    page["gold"] -= item.price

page.run("Shop", size=(400, 300))
```

`pop` changes the list in place, and the page follows: there's nothing to tell it.

- [Installing it](#installing-it)
- [Values](#values)
- [Functions and handlers](#functions-and-handlers)
- [One element](#one-element)
- [A window](#a-window)
- [Without a window](#without-a-window)
- [When something is wrong](#when-something-is-wrong)
- [How it's made](#how-its-made)

## Installing it

It isn't on PyPI yet. From the repository's root, with Rust and Python 3.10 or newer:

```sh
python crates/ruin-app/bindings/python/build.py
pip install crates/ruin-app/bindings/python
```

On Linux, building it also takes libudev's headers, as the window reads gamepads: `apt install libudev-dev` on Debian and
Ubuntu, `dnf install systemd-devel` on Fedora.

The package has type hints and needs no other package.

## Values

`page["gold"] = 25` names a value for the markup, `{{gold}}`. Name every value the page uses before you first show it.

| Python | On the page |
|---|---|
| `str`, `int`, `float`, `bool` | A value. A whole number has no `.0` |
| `None` | Nothing |
| `dict`, a dataclass, a named tuple, an object of your own | A record: `{{hero.name}}`. An object shows its public attributes and properties |
| `list`, `tuple`, any other sequence | A list, for `{{for item in shop}}` |
| An `Enum` member | Its value |

Read a value with `page["gold"]`: it's the object you gave, or what the user has made of it since. What they type into a
field with `value="{{name}}"` is in `page["name"]`, and with `value="{{item.count}}"` it's set on your own object or dict. One
that can't be changed, such as a tuple or a frozen dataclass, stays as it was, with a `PageWarning`.

[Values in markup](binding.md) has everything that markup can say.

## Functions and handlers

- **`@page.function`** names a function that works out what the page shows. The page calls it again when one of its
  arguments changes, so pass it everything it goes by. It can't change the page.
- **`@page.handler`** names a function for what the user does. It may change anything.

The name in the markup is the function's own, or the one you give: `@page.handler("buy")`. Both have to take as many
arguments as the markup passes.

What they get is your own object, not a copy, so a handler can change an item and the page follows:

```python
# {{for book in books}}<li>{{book.title}} <button on:activated="{{finish(book)}}">Done</button></li>{{/for}}
@page.handler
def finish(book):
    book.status = "read"  # the Book that's in page["books"]
```

- **The same goes for a whole value and a field:** `clear(shop)` gets your list, and `call(book.writer)` the writer. Numbers and
  text are plain, a whole number is an `int`, and an `Enum` member is its value.
- **A press is for what was drawn,** also when the list has changed since. A row's number, `buy(i)`, is the one the item has by
  now, and nothing is called for an item that's gone. In a list with a `data-key`, the item is the one with the same key,
  whatever else has changed. Have the key read the item's fields, `item.id` or `slug(item.name)`: one that a function makes of the
  whole item, `slug(item)`, goes by the object itself, or by one that's the same in all.
- **Without a `data-key`, an object is found by which one it is,** so two that are equal stay two, and another in its place
  isn't it. In a list that you make anew each time, all of whose objects are new, it's found by what it shows, and the handler
  gets the new object. An item that's like the one that was pressed can then get its press, so give such a list a
  `data-key`, and one whose items you replace (a frozen dataclass, a named tuple).
- **A function is asked again when what the page can read of an object changes:** its public attributes and properties. So one
  that goes by a private attribute, a method or anything else needs that as an argument too.

## One element

Values are the way to change most of a page. For one element at a time, there's `page.element(id)`:

```python
play = page.element("play")
play.text = "Resume"
play.set_class("ready", True)
play.set_style("width", "64%")
```

It's the element's name, so keep it for as long as you like: it's looked up when it's used, and still works when the element was
taken away and made anew. `page.row("shop", "lamp")` is a row of a list by its key, wherever the row is now. The list says what its
key is: `{{for item in shop key item.name}}<li>` in `<ul id="shop">`.

| | |
|---|---|
| `text`, `value`, `checked` | What it says or holds, to read and to set. A field with `value="{{name}}"` follows `page["name"]`: set that |
| `attribute(name)`, `set_attribute(name, value)` | `None` takes it away |
| `has_class(name)`, `set_class(name, on)`, `set_style(property, value)` | How it looks |
| `append_html(html)`, `remove()` | What's in it |
| `focus()`, `is_focused`, `scroll_into_view()`, `click()`, `rect` | What a person does with it, and where it is |
| `exists` | Whether the page has it now. Without it, all the others raise `ruin.NoElement`, a `LookupError` |

## A window

`page.run(title, size)` opens a window and returns once it's closed. The window sleeps while nothing happens, so an app
that waits uses no power.

- **`page.after(seconds, function, *args)`** calls a function later, on the page's thread.
- **`page.close()`** closes the window.

Do slow work on another thread, as a page can only be used on the one that made it. `after` is the exception, so that's how
the work shows what it found:

```python
def load():
    items = fetch_the_shop()  # slow
    page.after(0, show, items)

def show(items):
    page["shop"] = items

threading.Thread(target=load).start()
```

A program opens one window in its life. On macOS its main thread has to open it.

## Without a window

For an image, a test, or a window that another library has, bring the page up to date and draw it yourself:

```python
page.update(800, 600, scale=2)  # in pixels, and how many of them a CSS pixel is
page.draw().save("shop.png")
```

`draw()` is an `Image`: its `width`, `height` and `pixels` (RGBA `bytes`), `png()` and `save(path)`. In a notebook it shows
itself.

| Once a frame | |
|---|---|
| `page.mouse_moved(x, y)`, `mouse_button(x, y, down, button)`, `mouse_left()`, `wheel(dx, dy)` | The mouse, in the target's pixels |
| `page.key(key, down)`, `page.type(text)` | The keyboard, with a browser's names for keys: `"Enter"`, `"ArrowLeft"` |
| `page.pad_button(index, down)`, `page.pad_axis(index, value)` | A gamepad |
| `page.swipe(x, y)`, `page.swipe_end()` | A finger on a remote's or a gamepad's touch surface |
| `page.update(width, height, scale, time)` | Calls the handlers, shows the values and lays the page out. Returns whether it looks different |
| `page.is_animating` | Whether it changes by itself as time goes on |
| `page.next_frame_at` | When it next does, in seconds on its clock, or `None`: sleep until then, or until there's input |

The input calls return whether the page took it.

A test can use the page as a person does:

```python
page.click("buy")  # the element's id
page.update(400, 300)
assert page.text("gold") == "You have 13 g"
```

`page.press("Enter")` presses a key and lets it go, and `page.rect(id)` says where an element is. [`page.element(id)`](#one-element)
does more with one.

## When something is wrong

- What your function or handler raises comes out of `page.run` or `page.update`, with its own traceback.
- What Ruin can't do is a `ruin.Error` that says why, such as a name in the markup that you never gave.
- A mistake in the page's HTML or CSS is a `ruin.PageWarning`, with the line and the fix. To make it stop your tests:
  `warnings.simplefilter("error", ruin.PageWarning)`.

## How it's made

It doesn't use the C API, as [Lua](lua.md) and [C#](csharp.md) do. The crate
[`ruin-app`](../crates/ruin-app) has a small API for apps, written once in Rust, and
[UniFFI](https://mozilla.github.io/uniffi-rs/) writes the Python that calls it. [`ruin/__init__.py`](../crates/ruin-app/bindings/python/ruin/__init__.py)
puts Python's own ways on top. UniFFI does Swift, Kotlin and Ruby from the same crate: nobody has written that last layer
for them yet.

It's made for apps and tools. Each value that changes is copied, which is nothing for an app and too slow for a game that
changes thousands of them every frame. For that, use [the C API](other-languages.md).
