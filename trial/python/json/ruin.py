"""Ruin for Python, over the C API's own declarations."""
import os
import weakref
from collections import namedtuple
from ctypes import byref, c_char_p, c_void_p, cast, string_at

import _native as n

lib = n.load(os.environ["RUIN_CAPI_LIB"])
Image = namedtuple("Image", "width height pixels")


class Error(Exception):
    pass


def _check(status):
    if status:
        raise Error(_str(lib.ruin_last_error()))


def _str(s):
    return string_at(s.ptr, s.len).decode() if s.len else ""


def _ruin_str(text):
    data = text.encode()
    return n.RuinStr(cast(c_char_p(data), c_void_p), len(data)), data


def _value(v):
    if isinstance(v, bool):
        return n.RuinModelValue(n.RUIN_VALUE_BOOL, v), None
    if isinstance(v, str):
        text, keep = _ruin_str(v)
        return n.RuinModelValue(n.RUIN_VALUE_STRING, False, 0, text), keep
    return n.RuinModelValue(n.RUIN_VALUE_NUMBER, False, v), None


def _read(v):
    return {n.RUIN_VALUE_BOOL: lambda: v.boolean, n.RUIN_VALUE_NUMBER: lambda: v.number}.get(
        v.kind, lambda: _str(v.text))()


def _free(doc, model):
    lib.ruin_model_free(model)
    lib.ruin_document_free(doc)


class Page:
    """A page: HTML and CSS, the values it shows, and what it calls."""

    def __init__(self, html):
        html = html.encode()
        self._doc = lib.ruin_document_from_html(html, len(html))
        if not self._doc:
            raise Error(_str(lib.ruin_last_error()))
        self._model = lib.ruin_model_new(self._doc)
        self._names, self._handlers, self._bound = {}, {}, False
        weakref.finalize(self, _free, self._doc, self._model)

    def _name(self, name):
        if name not in self._names:
            self._names[name] = _ruin_str(name)
        return self._names[name][0]

    def __setitem__(self, name, value):
        value, _keep = _value(value)
        _check(lib.ruin_model_set(self._model, self._name(name), value))

    def __getitem__(self, name):
        out = n.RuinModelValue()
        if lib.ruin_model_get(self._model, self._name(name), byref(out)):
            raise KeyError(name)
        return _read(out)

    def handler(self, function):
        """Calls `function` for `name(...)` in the page's `data-on-*` attributes."""
        name = function.__name__
        _check(lib.ruin_model_handler(self._model, self._name(name), function.__code__.co_argcount))
        self._handlers[name] = function
        return function

    def update(self, width, height):
        """Brings the page up to date in a window this big."""
        if not self._bound:
            self._bound = True
            _check(lib.ruin_model_bind(self._model, self._doc, 0))
        _check(lib.ruin_model_flush(self._model, self._doc))
        if lib.ruin_document_update(self._doc, int(width), int(height), 1.0) == n.RUIN_DAMAGE_ERROR:
            raise Error(_str(lib.ruin_last_error()))

    def click(self, id):
        """Clicks the element whose id is `id`, and calls the handlers it names."""
        id = id.encode()
        node, r = lib.ruin_document_element(self._doc, id, len(id)), n.RuinRect()
        _check(lib.ruin_document_element_rect(self._doc, node, byref(r)))
        x, y = r.x + r.width / 2, r.y + r.height / 2
        lib.ruin_document_pointer_move(self._doc, x, y)
        lib.ruin_document_pointer_down(self._doc, x, y, n.RUIN_BUTTON_PRIMARY)
        lib.ruin_document_pointer_up(self._doc, x, y, n.RUIN_BUTTON_PRIMARY)
        _check(lib.ruin_model_take_events(self._model, self._doc))
        call = n.RuinCall()
        while lib.ruin_model_next_call(self._model, byref(call)):
            args = [_read(call.args[i]) for i in range(call.arg_count)]
            self._handlers[_str(call.name)](*args)

    def draw(self):
        """Draws the page as it was last updated."""
        image = n.RuinImage()
        _check(lib.ruin_document_render_cpu(self._doc, byref(image)))
        drawn = Image(image.width, image.height, string_at(image.pixels, image.len))
        lib.ruin_image_free(byref(image))
        return drawn

    def event_count(self):
        return lib.ruin_document_event_count(self._doc)
