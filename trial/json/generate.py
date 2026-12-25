"""Writes a language's declarations of Ruin's C API from its description, ruin.abi.json: Python's (ctypes) and
LuaJIT's (ffi.cdef)."""
import json, sys

api = json.load(open(sys.argv[1], encoding="utf-8"))
modules = [m for m in api["modules"] if "feature" not in m]
items = {i["name"]: i for m in modules for i in m["items"]}

CTYPES = {"u8": "c_uint8", "u16": "c_uint16", "u32": "c_uint32", "u64": "c_uint64", "usize": "c_size_t",
          "i8": "c_int8", "i16": "c_int16", "i32": "c_int32", "i64": "c_int64", "bool": "c_bool",
          "f32": "c_float", "f64": "c_double"}
C = {"u8": "uint8_t", "u16": "uint16_t", "u32": "uint32_t", "u64": "uint64_t", "usize": "size_t", "i8": "int8_t",
     "i16": "int16_t", "i32": "int32_t", "i64": "int64_t", "bool": "bool", "f32": "float", "f64": "double",
     "char": "char", "void": "void"}


def names(t):
    return [t] if isinstance(t, str) else names(t.get("pointer", t.get("array")))


def ordered():
    """Structs and callbacks, each after what it holds."""
    done, out = set(), []

    def add(name):
        i = items.get(name)
        if not i or name in done or i["kind"] not in ("struct", "callback"):
            return
        done.add(name)
        for p in i.get("fields", i.get("params", [])) + ([i["returns"]] if i.get("returns") else []):
            for n in names(p["type"]):
                add(n)
        out.append(i)

    for name in items:
        add(name)
    return out


def ctype(t, field=False):
    if isinstance(t, dict) and "array" in t:
        return f"{ctype(t['array'])} * {t['length']}"
    if isinstance(t, dict):
        to = t["pointer"]
        if to == "void" or (to == "char" and field):
            return "c_void_p"
        return "c_char_p" if to == "char" else f"POINTER({ctype(to)})"
    if t in CTYPES:
        return CTYPES[t]
    return CTYPES[items[t]["type"]] if items[t]["kind"] in ("enum", "alias") else t


def python():
    out = ['"""Ruin\'s C API, as ctypes. Written by generate.py from ruin.abi.json."""', "from ctypes import *\n"]
    out += [f"class {n}(Structure):\n    pass\n" for n, i in items.items() if i["kind"] == "handle"]
    for i in ordered():
        doc = i["docs"].split("\n\n")[0].replace("\\", "\\\\").replace('"""', "'''")
        if i["kind"] == "struct":
            fields = "".join(f'\n        ("{f["name"]}", {ctype(f["type"], True)}),' for f in i["fields"])
            out.append(f'class {i["name"]}(Structure):\n    """{doc} """\n    _fields_ = [{fields}\n    ]\n')
        else:
            returns = ctype(i["returns"]["type"]) if i.get("returns") else "None"
            args = [returns] + [ctype(p["type"], True) for p in i["params"]]
            out.append(f'{i["name"]} = CFUNCTYPE({", ".join(args)})')
    for i in items.values():
        if i["kind"] == "constant":
            out.append(f'{i["name"]} = {CTYPES.get(ctype(i["type"]), ctype(i["type"]))}(-1).value'
                       if i["value"] == "max" else f'{i["name"]} = {i["value"]}')
    out.append("\n\ndef load(path):\n    lib = CDLL(path)")
    for i in items.values():
        if i["kind"] == "function":
            args = ", ".join(ctype(p["type"]) for p in i["params"])
            returns = ctype(i["returns"]["type"]) if i.get("returns") else "None"
            out.append(f'    lib.{i["name"]}.argtypes = [{args}]\n    lib.{i["name"]}.restype = {returns}')
    return "\n".join(out + ["    return lib", ""])


def c(t, name=""):
    if isinstance(t, dict) and "array" in t:
        return f"{c(t['array'], name)}[{t['length']}]"
    if isinstance(t, dict):
        return f"{'const ' if t.get('const') else ''}{c(t['pointer'])} *{name}"
    return f"{C.get(t, t)} {name}".strip()


def lua():
    out = ["-- Ruin's C API for LuaJIT. Written by generate.py from ruin.abi.json.", "local ffi = require 'ffi'",
           "ffi.cdef [[", "typedef char ruin_unused;"]
    out += [f"typedef struct {n} {n};" for n, i in items.items() if i["kind"] in ("handle", "struct")]
    out += [f"typedef {C[i['type']]} {n};" for n, i in items.items() if i["kind"] in ("enum", "alias") and i.get("in_c", True)]
    for i in ordered():
        if i["kind"] == "struct":
            out.append(f"struct {i['name']} {{ {' '.join(c(f['type'], f['name']) + ';' for f in i['fields'])} }};")
        else:
            params = ", ".join(c(p["type"], p["name"]) for p in i["params"])
            out.append(f"typedef {c(i['returns']['type']) if i.get('returns') else 'void'} (*{i['name']})({params});")
    for i in items.values():
        if i["kind"] == "function":
            params = ", ".join(c(p["type"], p["name"]) for p in i["params"]) or "void"
            out.append(f"{c(i['returns']['type']) if i.get('returns') else 'void'} {i['name']}({params});")
    out += ["]]", "return {"]
    for i in items.values():
        if i["kind"] == "constant":
            value = f"ffi.cast('{C[items[i['type']]['type'] if i['type'] in items else i['type']]}', -1)" if i["value"] == "max" else i["value"]
            out.append(f"    {i['name']} = {value},")
    return "\n".join(out + ["}", ""])


open(sys.argv[2], "w", encoding="utf-8", newline="\n").write(python() if sys.argv[2].endswith(".py") else lua())
