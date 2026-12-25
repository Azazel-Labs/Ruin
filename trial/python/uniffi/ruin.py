"""Ruin for Python, over what UniFFI writes."""
import ruin_app
from ruin_app import PageError as Error, Value

_WRAP = {bool: Value.BOOL, int: Value.NUMBER, float: Value.NUMBER, str: Value.TEXT}


class _Handler(ruin_app.Handler):
    def __init__(self, function):
        self.function = function

    def call(self, args):
        self.function(*(a.value for a in args))


class Page(ruin_app.Page):
    def __setitem__(self, name, value):
        self.set(name, _WRAP[type(value)](value))

    def __getitem__(self, name):
        value = self.get(name)
        if value is None:
            raise KeyError(name)
        return value.value

    def handler(self, function):
        self.on(function.__name__, _Handler(function))
        return function
