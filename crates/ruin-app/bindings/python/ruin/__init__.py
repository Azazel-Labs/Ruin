"""Ruin: windows and images made of HTML and CSS, with their values and functions in Python.

    import ruin

    page = ruin.Page("<p>{{count}}</p><button on:activated='{{more()}}'>More</button>")
    page["count"] = 0

    @page.handler
    def more():
        page["count"] += 1

    page.run("Counter")

A page's values are ordinary ones: numbers, text, lists, dicts, dataclasses and objects of your own. Change them in place
(`page["shop"].pop()`) and the page follows. See docs/python.md.
"""

from __future__ import annotations

import atexit
import enum
import heapq
import inspect
import itertools
import os
import signal
import struct
import threading
import time
import warnings
import weakref
import zlib
from collections.abc import Callable, Iterator, Mapping, Set
from dataclasses import dataclass
from numbers import Real
from typing import Any, TypeVar, overload

try:
    from . import ruin_app as _native
except ImportError as e:
    raise ImportError(
        "Ruin's library isn't beside its Python package: run crates/ruin-app/bindings/python/build.py"
    ) from e

# A page that's there to the end goes after Python itself, when there's nothing left to give its functions back to.
atexit.register(_native.ending)

__all__ = ["Element", "Error", "Image", "NoElement", "Page", "PageWarning", "Rect", "open", "version"]

_Value = _native.Value
_F = TypeVar("_F", bound=Callable[..., Any])


class Error(Exception):
    """Something a page can't do: its message says what, and why."""


class NoElement(Error, LookupError):
    """The page has no element with that id, or no row with that key."""


class PageWarning(UserWarning):
    """What's wrong with a page's HTML, CSS or bindings, when the rest of it still works."""


@dataclass(frozen=True)
class Rect:
    """Where an element is, in the target's pixels."""

    x: float
    y: float
    width: float
    height: float


@dataclass(frozen=True)
class Image:
    """A drawn page: four bytes a pixel (red, green, blue and alpha), rows from the top."""

    width: int
    height: int
    pixels: bytes

    def png(self) -> bytes:
        """The image as a PNG file."""

        def chunk(kind: bytes, data: bytes) -> bytes:
            return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

        row = self.width * 4
        rows = b"".join(b"\0" + self.pixels[i : i + row] for i in range(0, len(self.pixels), row))
        header = struct.pack(">IIBBBBB", self.width, self.height, 8, 6, 0, 0, 0)
        return (
            b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", header)
            + chunk(b"IDAT", zlib.compress(rows))
            + chunk(b"IEND", b"")
        )

    def save(self, path: str | os.PathLike[str]) -> None:
        """Writes the image to a PNG file."""
        with _open(path, "wb") as file:
            file.write(self.png())

    def _repr_png_(self) -> bytes:
        return self.png()

    def __repr__(self) -> str:
        return f"<ruin.Image {self.width}x{self.height}>"


def version() -> str:
    """Ruin's version."""
    return _native.version()


def _ask(method: Callable[..., Any], *args: Any, **kwargs: Any) -> Any:
    """Calls Ruin, with its errors as Python's own."""
    try:
        return method(*args, **kwargs)
    except _native.PageError.NoElement as e:
        raise NoElement(f"the page has no element with the id {e.id!r}") from None
    except _native.PageError.NoRow as e:
        raise NoElement(f"the list {e.list!r} has no row with the key {e.key!r}") from None
    except _native.PageError as e:
        raise Error(e.reason) from None


def _to_page(value: Any) -> _Value:
    """A Python value as markup sees it."""
    if value is None:
        return _Value.NOTHING()
    if isinstance(value, enum.Enum):
        return _to_page(value.value)
    if isinstance(value, bool):
        return _Value.BOOL(value)
    if isinstance(value, str):
        return _Value.TEXT(value)
    if isinstance(value, Real):
        return _Value.NUMBER(float(value))
    if isinstance(value, Mapping):
        shown = _Value.RECORD({str(k): _to_page(v) for k, v in value.items()})
    elif isinstance(value, tuple) and hasattr(value, "_fields"):
        shown = _Value.RECORD({name: _to_page(getattr(value, name)) for name in value._fields})
    elif hasattr(value, "__iter__") and not isinstance(value, (bytes, bytearray, Set)):
        shown = _Value.LIST([_to_page(v) for v in value])
        if isinstance(value, Iterator):
            return shown  # It's used up now, so nobody can be given it.
    elif names := _names(value):
        shown = _Value.RECORD({name: _to_page(getattr(value, name)) for name in names})
    else:
        raise TypeError(f"a page can't show a {type(value).__name__}")
    shown.own = value
    return shown


def _names(value: Any) -> list[str]:
    """What markup can read of an object: its public attributes and properties."""
    names = dict.fromkeys(getattr(value, "__dict__", ()))
    for kind in type(value).__mro__:
        slots = kind.__dict__.get("__slots__", ())
        names.update(dict.fromkeys((slots,) if isinstance(slots, str) else slots))
        names.update(dict.fromkeys(n for n, v in kind.__dict__.items() if isinstance(v, property)))
    return [n for n in names if not n.startswith("_") and hasattr(value, n)]


def _from_page(value: _Value) -> Any:
    """A value of the page's as Python's own: the object it was made of, when it's known. Whole numbers are ints, so that
    they can index a list."""
    if hasattr(value, "own"):
        return value.own
    if value.is_number():
        number = value.value
        return int(number) if number.is_integer() else number
    if value.is_nothing():
        return None
    if value.is_list():
        return [_from_page(v) for v in value.items]
    if value.is_record():
        return {k: _from_page(v) for k, v in value.fields.items()}
    return value.value


def _is_plain(value: _Value) -> bool:
    return not (value.is_record() or value.is_list())


def _field(value: _Value, path: str | None) -> _Value:
    """The field `maker`, or `maker.name`, of a record, or `2.name` of a list. Without a path it's the value itself."""
    if not path:
        return value
    if value.is_list():
        row, _, rest = path.partition(".")
        here = value.items[int(row)] if row.isdigit() and int(row) < len(value.items) else _Value.NOTHING()
        return _field(here, rest)
    fields = value.fields if value.is_record() else {}
    if path in fields:
        return fields[path]
    first, dot, rest = path.partition(".")
    return _field(fields[first], rest) if dot and first in fields else _Value.NOTHING()


def _draw(value: _Value, path: str, new: _Value) -> None:
    """Sets what `_field` finds."""
    first, dot, rest = path.partition(".")
    if value.is_list():
        if dot:
            _draw(value.items[int(first)], rest, new)
        else:
            value.items[int(first)] = new
    elif value.is_record():
        if dot and path not in value.fields:
            _draw(value.fields[first], rest, new)
        else:
            value.fields[path] = new


def _row_now(drawn: list[_Value], now: list[_Value], row: int, key: list[str]) -> int | None:
    """Where what was drawn as this row is in the list now, or None when it's gone. `key` has the fields that the list's
    `key` reads, which alone say which item is which. Without one, or with one that a function makes of the whole item
    (an empty field), an object is itself, whatever changed in it. A plain value, or an object of a list that was made anew,
    is found by what it shows."""
    own = getattr(drawn[row], "own", None)
    if own is not None and (not key or "" in key):
        # The nearest, when it's there twice.
        here = [i for i, item in enumerate(now) if getattr(item, "own", None) is own]
        if here:
            return min(here, key=lambda i: abs(i - row))
        others = {id(item.own) for item in drawn if hasattr(item, "own")}
        if any(id(item.own) in others for item in now if hasattr(item, "own")):
            return None  # The list still has its own objects, so one that looks like it is another.
    return _native.find_row(drawn, now, row, key)


def _path_now(drawn: _Value, now: _Value, path: str, keys: list[list[str]]) -> str | None:
    """Where what was drawn at the path `1.bag.2.count` is now: each list on the way may have changed. None when an item on it
    is gone. `keys` has each list's own, as `_row_now` takes it."""
    found, left = [], iter(keys)
    for step in path.split("."):
        at = step
        if drawn.is_list() and step.isdigit():
            row = _row_now(drawn.items, now.items if now.is_list() else [], int(step), next(left, []))
            if row is None:
                return None
            at = str(row)
        drawn, now = _field(drawn, step), _field(now, at)
        found.append(at)
    return ".".join(found)


def _place(origin: _native.Origin) -> tuple[str, str, list[list[str]]]:
    """Where something of the page's is: the name, the path in it, and the key of each list on the way."""
    if origin.is_value():
        return origin.name, origin.field or "", []
    if origin.is_inner():
        return origin.name, origin.path, origin.keys
    field = f".{origin.field}" if origin.is_item() and origin.field else ""
    return origin.list, f"{origin.row}{field}", [origin.key]


def _put(of: Any, path: str, value: Any) -> None:
    """Sets the field `maker`, or `maker.name`, of an object of the app's, a dict or a list. It raises what Python does for one
    that can't be set."""
    first, dot, rest = path.partition(".")
    if isinstance(of, Mapping):
        keys = {str(key): key for key in of}
        if path in keys or not dot:
            key = keys.get(path, path)
            of[key] = _like(of.get(key), value)  # type: ignore[index]
        else:
            _put(of[keys[first]], rest, value)
    elif first.isdigit():
        row = int(first)
        if dot:
            _put(of[row], rest, value)
        else:
            of[row] = _like(of[row], value)
    elif dot:
        _put(getattr(of, first), rest, value)
    else:
        setattr(of, first, _like(getattr(of, first), value))


def _like(was: Any, new: Any) -> Any:
    """What the user made of a value, as the type it had: a float stays one when it's whole, and an enum's value is its
    member."""
    if type(was) is float and type(new) is int:
        return float(new)
    if isinstance(was, enum.Enum):
        try:
            return type(was)(new)
        except ValueError:
            return new
    return new


class _Gone(Exception):
    """What was pressed isn't in its list any more."""


def _arity(function: Callable[..., Any]) -> int | None:
    """How many arguments a function takes, or None when it isn't always as many."""
    try:
        parameters = inspect.signature(function).parameters.values()
    except (TypeError, ValueError):
        return None
    by_place = [p for p in parameters if p.kind in (p.POSITIONAL_ONLY, p.POSITIONAL_OR_KEYWORD)]
    if any(p.kind is p.VAR_POSITIONAL for p in parameters) or any(p.default is not p.empty for p in by_place):
        return None
    return len(by_place)


class _Function(_native.Function):
    """A function that the page's markup calls as it's shown. What it raises is kept for the page to raise."""

    def __init__(self, function: Callable[..., Any], page: Page) -> None:
        self._function = function
        # Ruin's page has this, and Python can't see that far: kept from here, the page would never go.
        self._page = weakref.ref(page)

    def call(self, arguments: list[_native.Argument]) -> _Value:
        page = self._page()
        assert page is not None, "only a page calls its functions"
        try:
            return _to_page(self._function(*map(page._shown, arguments)))
        except Exception as e:
            page._raised.append(e)
            raise _native.PageError.App(str(e)) from e


class _Frame(_native.Frame):
    """What the window calls before it's brought up to date. An exception closes it, and `Page.run` raises it."""

    def __init__(self, page: Page) -> None:
        self._page = page
        self.raised: BaseException | None = None

    def frame(self) -> bool:
        try:
            self._page._step()
        except BaseException as e:
            self.raised = e
            return False
        return not self._page._closing


class Element:
    """An element of a page, by its name: `page.element("play")`, or `page.row("shop", "lamp")` for a row of a list.

    Keep it for as long as you like. It's looked up each time it's used, so it still works when the element was taken away and
    made anew. While the page has none, `exists` is false, and all else raises `NoElement`.
    """

    __slots__ = ("_element", "_name", "_page")

    def __init__(self, page: Page, element: _native.Element, name: str) -> None:
        # The page is kept too, as an element is of no use without it.
        self._page = page
        self._element = element
        self._name = name

    @property
    def exists(self) -> bool:
        """Whether the page has it now."""
        return _ask(self._element.exists)

    @property
    def text(self) -> str:
        """All the text in it. Setting it replaces all that was in it."""
        return _ask(self._element.text)

    @text.setter
    def text(self, text: str) -> None:
        _ask(self._element.set_text, text)

    def append_html(self, html: str) -> None:
        """Puts markup in it, after what's there."""
        _ask(self._element.append_html, html)

    def remove(self) -> None:
        """Takes it out of the page, with what's in it."""
        _ask(self._element.remove)

    def attribute(self, name: str) -> str | None:
        """An attribute, or `None` when it has none of that name."""
        return _ask(self._element.attribute, name)

    def set_attribute(self, name: str, value: str | None) -> bool:
        """Sets an attribute, or takes it away with `None`. Returns whether that changed anything."""
        return _ask(self._element.set_attribute, name, value)

    def has_class(self, name: str) -> bool:
        """Whether it has a class."""
        return _ask(self._element.has_class, name)

    def set_class(self, name: str, on: bool) -> bool:
        """Gives it a class, or takes that away. Returns whether that changed anything."""
        return _ask(self._element.set_class, name, on)

    def set_style(self, property: str, value: str | None) -> bool:
        """Sets a CSS property of its own, `"width"` to `"64%"`, or takes it away with `None`. Returns whether that changed
        anything."""
        return _ask(self._element.set_style, property, value)

    @property
    def value(self) -> str | None:
        """What a text field, slider or select holds, and `None` for anything else.

        One with `value="{{name}}"` follows `page["name"]`: set that instead.
        """
        return _ask(self._element.value)

    @value.setter
    def value(self, value: str) -> None:
        _ask(self._element.set_value, value)

    @property
    def checked(self) -> bool | None:
        """Whether a checkbox or radio button is checked, and `None` for anything else."""
        return _ask(self._element.checked)

    @checked.setter
    def checked(self, on: bool) -> None:
        _ask(self._element.set_checked, on)

    @property
    def is_focused(self) -> bool:
        """Whether the focus is on it."""
        return _ask(self._element.is_focused)

    def focus(self) -> None:
        """Puts the focus on it."""
        _ask(self._element.focus)

    def scroll_into_view(self) -> None:
        """Scrolls what it's in so that it shows."""
        _ask(self._element.scroll_into_view)

    @property
    def rect(self) -> Rect:
        """Where it was when the page was last updated, in the target's pixels."""
        r = _ask(self._element.rect)
        return Rect(r.x, r.y, r.width, r.height)

    def click(self) -> bool:
        """Clicks the middle of it, and returns whether the page took that. `Page.update` calls what it asks for."""
        return _ask(self._element.click)

    def __repr__(self) -> str:
        return f"<ruin.Element {self._name}>"


class Page:
    """A page of HTML and CSS, with values and functions of yours.

    Give it the values its markup reads (`page["gold"] = 25`), then name what the markup calls with `@page.function` and
    `@page.handler`, and open it in a window with `page.run()`. All of it happens on the thread that made the page, but
    for `page.after`.
    """

    def __init__(self, html: str) -> None:
        self._start(_ask(_native.Page.from_html, html))

    @classmethod
    def open(cls, path: str | os.PathLike[str]) -> Page:
        """Opens an HTML file, with the style sheets and pictures it links."""
        page = cls.__new__(cls)
        page._start(_ask(_native.Page.open, os.fspath(path)))
        return page

    def _start(self, page: _native.Page) -> None:
        self._page = page
        self._values: dict[str, Any] = {}
        # What Ruin has of them, and what it had when the page was last brought up to date, which is what a press is for.
        self._sent: dict[str, _Value] = {}
        self._drawn = self._sent
        self._handlers: dict[str, Callable[..., Any]] = {}
        self._raised: list[Exception] = []
        self._unkept: list[str] = []
        self._timers: list[tuple[float, int, Callable[..., Any], tuple[Any, ...]]] = []
        self._timers_lock = threading.Lock()
        self._order = itertools.count()
        self._closing = False
        self._checked = False

    # Its values

    def __getitem__(self, name: str) -> Any:
        """The value `name`: the one you gave, or what the user made it."""
        return self._values[name]

    def __setitem__(self, name: str, value: Any) -> None:
        """Names a value for the markup, `{name}`, or gives it another."""
        sent = _to_page(value)
        _ask(self._page.set, name, sent)
        self._values[name] = value
        self._sent[name] = sent

    def __contains__(self, name: object) -> bool:
        return name in self._values

    # What it calls

    @overload
    def function(self, function: _F, /) -> _F: ...
    @overload
    def function(self, name: str, /) -> Callable[[_F], _F]: ...
    def function(self, function: Any, /) -> Any:
        """Names a function for what the markup shows, `{money(gold)}`: `@page.function`, or `@page.function("name")`.

        It's called again when an argument changes, so pass it all it goes by. It can't change the page.
        """
        if isinstance(function, str):
            return lambda f: self._name_function(function, f)
        return self._name_function(function.__name__, function)

    def _name_function(self, name: str, function: _F) -> _F:
        _ask(self._page.set_function, name, _arity(function), _Function(function, self))
        return function

    @overload
    def handler(self, function: _F, /) -> _F: ...
    @overload
    def handler(self, name: str, /) -> Callable[[_F], _F]: ...
    def handler(self, function: Any, /) -> Any:
        """Names a function for what the user does, `on:activated="{{buy(i)}}"`: `@page.handler`, or
        `@page.handler("name")`. It may change anything."""
        if isinstance(function, str):
            return lambda f: self._name_handler(function, f)
        return self._name_handler(function.__name__, function)

    def _name_handler(self, name: str, function: _F) -> _F:
        _ask(self._page.set_handler, name, _arity(function))
        self._handlers[name] = function
        return function

    def after(self, seconds: float, function: Callable[..., Any], *args: Any) -> None:
        """Calls `function(*args)` on the page's thread in this many seconds.

        Any thread may ask, so one that has worked something out shows it with `page.after(0, show, result)`.
        """
        with self._timers_lock:
            heapq.heappush(self._timers, (time.monotonic() + seconds, next(self._order), function, args))
        self._page.wake(max(seconds, 0.0))

    def _step(self) -> None:
        """Takes what the user did, calls what that and the time ask for, and gives the page what changed."""
        now = time.monotonic()
        while True:
            taken = _ask(self._page.take)
            # What's changed in a part stays your own object.
            parts = {_place(edit.origin)[0] for edit in taken.edits}
            for name, value in taken.changed.items():
                self._sent[name] = value
                if name not in parts:
                    self._values[name] = _like(self._values[name], _from_page(value))
            for edit in taken.edits:
                self._edit(edit)
            for call in taken.calls:
                try:
                    given = [self._pressed(argument) for argument in call.arguments]
                except _Gone:
                    continue
                self._handlers[call.name](*given)
            if (due := self._due(now)) is not None:
                function, args = due
                function(*args)
            elif not taken.calls:
                break
        for name, value in self._values.items():
            seen = _to_page(value)
            if seen != self._sent[name]:
                _ask(self._page.set, name, seen)
            # Also when it looks the same: it may be made of other objects.
            self._sent[name] = seen
        self._drawn = dict(self._sent)
        _ask(self._page.flush)
        self._check()

    def _edit(self, edit: _native.Edit) -> None:
        """Sets what the user changed in an item or a field, in your own object. The program may have changed a list since it
        was drawn: it's the item that was drawn, wherever it is by now."""
        name, path, keys = _place(edit.origin)
        drawn = self._drawn[name]
        try:
            # A place that the page names itself, `items[0]`, is what's there.
            here = _path_now(drawn, _to_page(self._values[name]), path, keys) if keys else path
            if here is None:
                return
            _put(self._values[name], here, _from_page(edit.value))
        except (AttributeError, LookupError, TypeError) as e:
            fields = "".join(f".{step}" for step in path.split(".") if not step.isdigit())
            self._unkept.append(f"what's typed in `{name}{fields}` can't be kept: {e}")
            return
        # What's pressed after it, and the next letter, are of the item as it looks now.
        _draw(drawn, path, edit.value)

    def _shown(self, argument: _native.Argument) -> Any:
        """What a function is given for an argument: your own object, where it's one."""
        value, origin = argument.value, argument.origin
        if origin is None or _is_plain(value):
            return _from_page(value)
        name, path, _ = _place(origin)
        return _from_page(_field(self._sent[name], path))

    def _pressed(self, argument: _native.Argument) -> Any:
        """What a handler is given for an argument. The program may have changed a list since it was drawn, and what was
        pressed is what was drawn."""
        value, origin = argument.value, argument.origin
        if origin is None or origin.is_value() and _is_plain(value):
            return _from_page(value)
        name, path, keys = _place(origin)
        row = origin.is_row() or origin.is_inner() and origin.number
        if keys and not row and _is_plain(value := _field(self._drawn[name], path)):
            return _from_page(value)
        now = _to_page(self._values[name])
        here = _path_now(self._drawn[name], now, path, keys) if keys else path
        if here is None:
            raise _Gone
        return int(here.rpartition(".")[2]) if row else _from_page(_field(now, here))

    def _due(self, now: float) -> tuple[Callable[..., Any], tuple[Any, ...]] | None:
        """The next function whose time has come. When none has, the window is woken for the one after."""
        with self._timers_lock:
            if not self._timers:
                return None
            at = self._timers[0][0]
            if at <= now:
                return heapq.heappop(self._timers)[2:]
        self._page.wake(max(at - time.monotonic(), 0.0))
        return None

    def _check(self) -> None:
        """Raises what the page's functions raised, and warns of what else went wrong."""
        wrong = _ask(self._page.problems)
        if self._raised:
            raised = self._raised[0]
            self._raised.clear()
            raise raised
        wrong = "\n".join([*self._unkept, *filter(None, [wrong])])
        self._unkept.clear()
        if wrong:
            warnings.warn(wrong, PageWarning, stacklevel=4)

    # A window

    def run(self, title: str = "Ruin", size: tuple[float, float] = (480, 640)) -> None:
        """Opens the page in a window this many CSS pixels big, and returns once it's closed.

        The window sleeps while nothing happens. What a handler raises closes it, and is raised here. A program opens one
        window in its life, and on macOS its main thread has to.
        """
        self._closing = False
        self.update(*map(round, size))
        frame = _Frame(self)
        # The window waits in Ruin, where Python can't hear Ctrl+C: it ends the program meanwhile.
        ours = threading.current_thread() is threading.main_thread()
        ours = ours and signal.getsignal(signal.SIGINT) is signal.default_int_handler
        if ours:
            signal.signal(signal.SIGINT, signal.SIG_DFL)
        try:
            _ask(self._page.run, title, *map(float, size), frame)
        finally:
            if ours:
                signal.signal(signal.SIGINT, signal.default_int_handler)
            if frame.raised is not None:
                raise frame.raised

    def close(self) -> None:
        """Closes the page's window, from a handler or `after`."""
        self._closing = True

    # Without a window: for tests, images and windows of another library

    def update(self, width: int, height: int, scale: float = 1.0, time: float | None = None) -> bool:
        """Brings the page up to date for a target this many pixels big, after its input, and calls what that asks for.

        `scale` is how many pixels a CSS pixel is, and `time` the page's clock in seconds, for its animations. Returns
        whether the page looks different, and needs drawing again.
        """
        self._step()
        if time is not None:
            _ask(self._page.set_time, float(time))
        changed = _ask(self._page.update, width, height, float(scale))
        self._check()
        if not self._checked:
            self._checked = True
            if wrong := _ask(self._page.diagnostics):
                warnings.warn(wrong, PageWarning, stacklevel=2)
        return changed

    def draw(self) -> Image:
        """Draws the page as it was last updated."""
        image = _ask(self._page.draw)
        return Image(image.width, image.height, image.pixels)

    @property
    def is_animating(self) -> bool:
        """Whether an animation, a transition or an animated picture plays, so that the page needs another update as time
        goes on."""
        return _ask(self._page.is_animating)

    @property
    def next_frame_at(self) -> float | None:
        """When the page next changes by itself, in seconds on its own clock: the current time while something moves with
        every frame, the time of its next frame when only animated pictures play, and `None` when nothing does."""
        return _ask(self._page.next_frame_at)

    def text(self, id: str) -> str:
        """The text inside the element whose `id` is `id`."""
        return _ask(self._page.text, id)

    def rect(self, id: str) -> Rect:
        """Where the element whose `id` is `id` is."""
        r = _ask(self._page.rect, id)
        return Rect(r.x, r.y, r.width, r.height)

    def element(self, id: str) -> Element:
        """The element whose `id` is `id`, to read, change and keep. It needn't be there yet."""
        return Element(self, _ask(self._page.element, id), repr(id))

    def row(self, list: str, key: str | float) -> Element:
        """The row with this key in the list whose `id` is `list`, wherever it is now.

        The key is what the list's `key` says: `{{for item in shop key item.name}}<li>` in `<ul id="shop">`.
        """
        shown = str(int(key)) if isinstance(key, float) and key.is_integer() else str(key)
        return Element(self, _ask(self._page.row, list, shown), f"{shown!r} of {list!r}")

    # Its input. Each returns whether the page took it, and `update` calls what it asks for.

    def click(self, id: str) -> bool:
        """Clicks the middle of an element."""
        return _ask(self._page.click, id)

    def type(self, text: str) -> bool:
        """Types into the field that has the focus."""
        return _ask(self._page.type_text, text)

    def press(self, key: str, *, shift: bool = False, ctrl: bool = False, alt: bool = False, meta: bool = False) -> bool:
        """Presses a key and lets it go. A browser's names: `"a"`, `"Enter"`, `"ArrowLeft"`."""
        taken = self.key(key, True, shift=shift, ctrl=ctrl, alt=alt, meta=meta)
        self.key(key, False, shift=shift, ctrl=ctrl, alt=alt, meta=meta)
        return taken

    def key(
        self,
        key: str,
        down: bool,
        *,
        code: str = "",
        repeating: bool = False,
        shift: bool = False,
        ctrl: bool = False,
        alt: bool = False,
        meta: bool = False,
    ) -> bool:
        """A key went down or up. `code` is where it is on the keyboard (`"KeyA"`). `type` what it types after it."""
        return _ask(self._page.key, key, down, code, repeating, shift, ctrl, alt, meta)

    def mouse_moved(self, x: float, y: float) -> bool:
        """The mouse is at this point of the target."""
        return _ask(self._page.mouse_moved, float(x), float(y))

    def mouse_left(self) -> bool:
        """The mouse left the window."""
        return _ask(self._page.mouse_left)

    def mouse_button(self, x: float, y: float, down: bool, button: str = "left") -> bool:
        """The `"left"`, `"right"` or `"middle"` mouse button went down or up."""
        return _ask(self._page.mouse_button, float(x), float(y), _native.MouseButton[button.upper()], down)

    def wheel(self, dx: float, dy: float) -> bool:
        """The wheel turned this many notches: a positive `dy` scrolls down."""
        return _ask(self._page.wheel, float(dx), float(dy))

    def pad_button(self, index: int, down: bool) -> bool:
        """A gamepad's button went down or up, by its number on the standard layout: 0 is the bottom face button."""
        return _ask(self._page.pad_button, index, down)

    def pad_axis(self, index: int, value: float) -> bool:
        """A gamepad's stick moved, from -1 to 1: axes 0 and 1 are the left stick's."""
        return _ask(self._page.pad_axis, index, float(value))

    def swipe(self, x: float, y: float) -> bool:
        """A finger is at this place on a touch surface that isn't the screen, such as a TV remote's: from its middle, right
        and down positive, 1 at half its shorter side. Tell each move, and then `swipe_end`."""
        return _ask(self._page.swipe, float(x), float(y))

    def swipe_end(self) -> bool:
        """The finger is off the touch surface: a flick goes on by itself."""
        return _ask(self._page.swipe_end)


_open = open


def open(path: str | os.PathLike[str]) -> Page:
    """Opens an HTML file, with the style sheets and pictures it links."""
    return Page.open(path)
