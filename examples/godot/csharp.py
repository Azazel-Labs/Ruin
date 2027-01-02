#!/usr/bin/env python3
"""Writes RuinPage.g.cs, the C# side of the extension's API, from the Rust that declares it.

`python examples/godot/csharp.py` writes it, and `--check` fails when it isn't what the Rust says, for CI. Run it
after changing a property, a signal or a method of RuinView. csharp-selftest.tscn checks the C# against what Godot
says the extension registered.

What it takes, with their doc comments: RuinView's `#[export]` fields, its `#[signal]`s and its `#[func] pub fn`s.
A type it doesn't know is an error, not a guess.
"""

import re
import sys
from pathlib import Path
from typing import NamedTuple

here = Path(__file__).resolve().parent
sources = [here / "src" / name for name in ("view.rs", "elements.rs", "scenes.rs", "data.rs")]
output = here / "project" / "addons" / "ruin" / "RuinPage.g.cs"

# Rust type: C# type, and what turns a Variant into it.
TYPES = {
    "GString": ("string", ".AsString()"),
    "bool": ("bool", ".AsBool()"),
    "f32": ("float", ".AsSingle()"),
    "i32": ("int", ".AsInt32()"),
    "Variant": ("Variant", ""),
    "Callable": ("Callable", ".AsCallable()"),
    "Vector2": ("Vector2", ".AsVector2()"),
    "Vector3": ("Vector3", ".AsVector3()"),
    "Rect2": ("Rect2", ".AsRect2()"),
    "VarDictionary": ("Godot.Collections.Dictionary", ".AsGodotDictionary()"),
    "Array<VarDictionary>": (
        "Godot.Collections.Array<Godot.Collections.Dictionary>",
        ".AsGodotArray<Godot.Collections.Dictionary>()",
    ),
    "Transform3D": ("Transform3D", ".AsTransform3D()"),
    "PackedStringArray": ("string[]", ".AsStringArray()"),
    "Option<Gd<Texture2D>>": ("Texture2D?", ".As<Texture2D>()"),
    "Option<Gd<SubViewport>>": ("SubViewport?", ".As<SubViewport>()"),
}

# Rust's name for an int that's one of a few constants of RuinView's: the C# enum of them, in RuinPage.cs.
ENUMS = {"Alpha": "RuinAlpha", "Taking": "RuinTakes"}

KEYWORDS = {"base", "class", "event", "new", "object", "out", "params", "ref", "string", "this"}


class Param(NamedTuple):
    name: str
    type: str
    default: str | None


class Item(NamedTuple):
    kind: str
    name: str
    docs: list[str]
    type: str | None
    params: list[Param]
    hint: str | None


def fail(message):
    sys.exit(f"csharp.py: {message}")


def cs_type(rust, where):
    if rust in ENUMS:
        return ENUMS[rust], ".AsInt32()"
    if rust not in TYPES:
        fail(f"{where} has type {rust}, which csharp.py has no C# type for: add it to TYPES")
    return TYPES[rust]


def split_params(text):
    """Splits at the commas outside brackets and strings."""
    parts, depth, quoted, start = [], 0, False, 0
    for i, c in enumerate(text):
        if c == '"':
            quoted = not quoted
        elif not quoted and c in "([<":
            depth += 1
        elif not quoted and c in ")]>":
            depth -= 1
        elif not quoted and c == "," and depth == 0:
            parts.append(text[start:i])
            start = i + 1
    return [p.strip() for p in [*parts, text[start:]] if p.strip()]


def params_of(text):
    out = []
    for part in split_params(text):
        if part.lstrip("&").removeprefix("mut ").strip() == "self":
            continue
        m = re.fullmatch(r"(?:#\[opt\(default = (.+?)\)\]\s*)?(?:mut )?(\w+): (.+)", part, re.S)
        if not m:
            fail(f"can't read the parameter {part}")
        if m[2] in KEYWORDS:
            fail(f"parameter {m[2]} has the name of a C# keyword: call it something else")
        out.append(Param(m[2], m[3], m[1]))
    return out


def read(path):
    """The API items of a Rust file, in order: each is its doc comment, its attributes and its first line."""
    lines = path.read_text(encoding="utf-8").splitlines()
    items, docs, attributes = [], [], []
    for i, line in enumerate(lines):
        line = line.strip()
        if line.startswith("///"):
            docs.append(line[3:].strip())
        elif line.startswith("#["):
            attributes.append(line)
        else:
            if any(a.startswith("#[export") for a in attributes):
                m = re.fullmatch(r"(?:pub\(crate\) )?(\w+): (.+),", line) or fail(f"can't read the field {line}")
                hint = next((h[1] for a in attributes if (h := re.search(r'file = "([^"]*)"', a))), None)
                items.append(Item("property", m[1], docs, m[2], [], hint))
            elif any(a.startswith(("#[func", "#[signal")) for a in attributes):
                signal = any(a.startswith("#[signal") for a in attributes)
                text = " ".join(l.strip() for l in lines[i : i + 12])
                m = re.match(r"(pub )?(?:pub\(crate\) )?fn (\w+)\((.*?)\)(?: -> ([^{;]+?))?\s*[{;]", text)
                m = m or fail(f"can't read the function {line}")
                if signal or m[1]:
                    kind = "signal" if signal else "method"
                    items.append(Item(kind, m[2], docs, m[4], params_of(m[3]), None))
            docs, attributes = [], []
    return items


def pascal(name):
    return "".join(word[:1].upper() + word[1:] for word in name.split("_"))


def camel(name):
    name = pascal(name)
    return name[:1].lower() + name[1:]


def summary(item, items, indent):
    if not item.docs:
        fail(f"{item.name} has no doc comment: C# shows it in the editor")
    names = {i.name: i for i in items}
    parameters = {p.name for p in item.params}

    def code(m):
        word = m[1]
        if word in parameters:
            return f'<paramref name="{camel(word)}"/>'
        if word.startswith("TAKES_"):
            return f'<see cref="RuinTakes.{pascal(word.removeprefix("TAKES_").lower())}"/>'
        if word in names:
            return f'<see cref="{pascal(word)}"/>'
        return f"<c>{word}</c>"

    text = "\n".join(item.docs).replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    text = re.sub(r"`([^`]+)`", code, text)
    body = [f"{indent}/// {line}".rstrip() for line in text.split("\n")]
    return [f"{indent}/// <summary>", *body, f"{indent}/// </summary>"]


def default_of(param, where):
    """A parameter's default, as C# writes it after its name."""
    if not param.default:
        return ""
    if param.type in ENUMS:
        return f" = {ENUMS[param.type]}.{pascal(param.default.removeprefix('RuinView::').lower())}"
    return f" = {param.default}{'f' if cs_type(param.type, where)[0] == 'float' else ''}"


def argument(param):
    """A parameter, as it's given to Godot."""
    name = camel(param.name)
    if param.type in ENUMS:
        return f"(int){name}"
    # Godot's conversion to a Variant takes a null, and says it doesn't.
    return name + "!" * cs_type(param.type, param.name)[0].endswith("?")


def generate():
    items = [item for path in sources for item in read(path)]
    properties = [i for i in items if i.kind == "property"]
    signals = [i for i in items if i.kind == "signal"]
    methods = [i for i in items if i.kind == "method"]
    if not (properties and signals and methods):
        fail("found no properties, signals or methods in the Rust")
    defaults = dict(re.findall(r"^            (\w+): (true|false|[\d.]+|GString::new\(\)|None|RuinView::\w+),$", sources[0].read_text(encoding="utf-8"), re.M))

    out = [
        "// Generated by examples/godot/csharp.py from RuinView's Rust: run it instead of editing this.",
        "",
        "#nullable enable",
        "",
        "using Godot;",
        "",
        "namespace Ruin;",
        "",
        "public partial class RuinPage",
        "{",
    ]
    for p in properties:
        cs, _ = cs_type(p.type, p.name)
        field = f"_{camel(p.name)}"
        default = defaults.get(p.name) or fail(f"RuinView's init gives {p.name} no default csharp.py can read")
        if p.type in ENUMS:
            default = f"{cs}.{pascal(default.split('_')[-1].lower())}"
        default = {"GString::new()": '""', "None": "null"}.get(default, default + ("f" if cs == "float" else ""))
        export = f'[Export(PropertyHint.File, "{p.hint}")]' if p.hint else "[Export]"
        out += [f"    private {cs} {field}{'' if default == 'null' else f' = {default}'};", ""]
        out += summary(p, items, "    ")
        out += [
            f"    {export}",
            f"    public {cs} {pascal(p.name)}",
            "    {",
            f"        get => {field};",
            "        set",
            "        {",
            f"            {field} = value;",
            f"            _view?.Set(Native.{pascal(p.name)}, {'(int)' if p.type in ENUMS else ''}{field}{'!' if cs.endswith('?') else ''});",
            "        }",
            "    }",
            "",
        ]
    for s in signals:
        out += summary(s, items, "    ")
        params = ", ".join(f"{cs_type(p.type, s.name)[0]} {camel(p.name)}" for p in s.params)
        out += ["    [Signal]", f"    public delegate void {pascal(s.name)}EventHandler({params});", ""]
    for m in methods:
        out += summary(m, items, "    ")
        cs, convert = cs_type(m.type, m.name) if m.type else ("void", "")
        params = ", ".join(
            f"{cs_type(p.type, m.name)[0]} {camel(p.name)}" + default_of(p, m.name) for p in m.params
        )
        args = "".join(f", {argument(p)}" for p in m.params)
        out += [
            f"    public {cs} {pascal(m.name)}({params}) =>",
            f"        CallView(Native.{pascal(m.name)}{args}){convert};",
            "",
        ]
    out += [
        "    /// <summary>Takes the properties from the extension's node, when that's what this is a script on.</summary>",
        "    private void TakeProperties()",
        "    {",
    ]
    for p in properties:
        cast = f"({ENUMS[p.type]})" if p.type in ENUMS else ""
        out.append(f"        _{camel(p.name)} = {cast}_view!.Get(Native.{pascal(p.name)}){cs_type(p.type, p.name)[1]};")
    out += ["    }", "", "    /// <summary>The names the extension has for its API.</summary>", "    private static class Native", "    {"]
    for item in [*properties, *methods]:
        out.append(f'        public static readonly StringName {pascal(item.name)} = "{item.name}";')
    out += ["    }", "}", ""]
    return "\n".join(out)


text = generate()
if "--check" in sys.argv[1:]:
    if not output.exists() or output.read_text(encoding="utf-8") != text:
        fail(f"{output.name} isn't what RuinView's Rust says: run python examples/godot/csharp.py")
    print(f"{output.name} is up to date")
else:
    output.write_text(text, encoding="utf-8", newline="\n")
    print(f"wrote {output}")
