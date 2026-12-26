# Ruin in Python

[shop.py](shop.py) is [the shop](../binding/shop.html) in a window, with its items in a list of dataclasses. Click Buy, or
press Tab and Enter. [docs/python.md](../../docs/python.md) explains the code.

From the repository's root, with Python 3.10 or newer:

```sh
python crates/ruin-app/bindings/python/build.py
pip install crates/ruin-app/bindings/python
python examples/python/shop.py
```

CI runs it on Linux.
