"""The public fields of a crate, with their types, from rustdoc's JSON: cargo-semver-checks doesn't see when one gets another
type, so breaking.py compares them itself.

Types are compared by how they're written, with aliases spelled out and paths cut to their last name, so that moving a type
between private modules changes nothing. A type that is another one of the same name isn't noticed.
"""
import json


def hidden(item):
    """Whether it's `#[doc(hidden)]`, which nobody is meant to use."""
    return any("doc" in str(a) and "hidden" in str(a).lower() for a in item.get("attrs", []))


class Crate:
    """What rustdoc wrote about one crate."""

    def __init__(self, doc):
        self.index = {str(id): item for id, item in doc["index"].items()}
        self.paths = {str(id): path for id, path in doc["paths"].items()}
        self.root = str(doc["root"])

    def fields(self):
        """Each public field's type, under its path: `css::Styles::natural_sizes`. Tuples' are numbered."""
        out = {}

        def visit(id, at, inside, name=None):
            item = self.index.get(str(id))
            # Another crate's is checked there. A module can have itself in it again, by a `use`.
            if not item or hidden(item) or id in inside:
                return
            inside = (*inside, id)
            (kind, inner), = item["inner"].items() if isinstance(item["inner"], dict) else [(item["inner"], None)]
            path = (*at, name or item["name"])
            if kind == "use":
                target = self.index.get(str(inner["id"]))
                if target and item["visibility"] == "public":
                    if not inner["is_glob"]:
                        visit(inner["id"], at, inside, inner["name"])
                    else:
                        for child in target["inner"].get("module", {}).get("items", []):
                            visit(child, at, inside)
            elif kind == "variant":
                self.held(inner["kind"], path, out, anyone=True)
            elif item["visibility"] != "public":
                return
            elif kind == "module":
                for child in inner["items"]:
                    visit(child, path, inside)
            elif kind == "enum":
                for variant in inner["variants"]:
                    visit(variant, path, inside)
            elif kind == "struct":
                self.held(inner["kind"], path, out)
            elif kind == "union":
                self.held({"plain": inner}, path, out)

        for child in self.index[self.root]["inner"]["module"]["items"]:
            visit(child, (self.index[self.root]["name"],), (self.index[self.root]["id"],))
        return out

    def held(self, kind, path, out, anyone=False):
        """Puts the fields of a struct, union or variant in `out`; a variant's are for `anyone`."""
        if not isinstance(kind, dict):
            return
        (_, held), = kind.items()
        for n, id in enumerate(held if isinstance(held, list) else held["fields"]):
            item = self.index.get(str(id))
            if item and not hidden(item) and (anyone or item["visibility"] == "public"):
                out["::".join((*path, item["name"] or str(n)))] = self.spell(item["inner"]["struct_field"])

    def spell(self, type, given=None):
        """`type` as Rust has it, with the types `given` for an alias' parameters in their places."""
        def spell(t):
            return self.spell(t, given)

        if type is None:
            return "()"
        if not isinstance(type, dict):
            return str(type)
        (kind, t), = type.items()
        if kind == "primitive":
            return t
        if kind == "generic":
            return (given or {}).get(t, t)
        if kind == "resolved_path":
            return self.path(t, given)
        if kind == "tuple":
            return f"({', '.join(map(spell, t))}{',' if len(t) == 1 else ''})"
        if kind == "slice":
            return f"[{spell(t)}]"
        if kind == "array":
            return f"[{spell(t['type'])}; {t['len']}]"
        if kind == "borrowed_ref":
            return f"&{t['lifetime'] + ' ' if t['lifetime'] else ''}{'mut ' if t['is_mutable'] else ''}{spell(t['type'])}"
        if kind == "raw_pointer":
            return f"*{'mut' if t['is_mutable'] else 'const'} {spell(t['type'])}"
        if kind == "dyn_trait":
            traits = [self.path(one["trait"], given) for one in t["traits"]] + ([t["lifetime"]] if t["lifetime"] else [])
            return f"dyn {' + '.join(traits)}"
        if kind == "function_pointer":
            head, sig = t["header"], t["sig"]
            abi = "" if head["abi"] == "Rust" else f"extern {json.dumps(head['abi'], sort_keys=True)} "
            takes = ", ".join(spell(one) for _, one in sig["inputs"])
            return f"{'unsafe ' if head['is_unsafe'] else ''}{abi}fn({takes}) -> {spell(sig['output'])}"
        if kind == "qualified_path":
            of = f" as {self.path(t['trait'], given)}" if t["trait"] and t["trait"]["path"] else ""
            return f"<{spell(t['self_type'])}{of}>::{t['name']}{self.args(t['args'], given)}"
        return json.dumps(type, sort_keys=True)

    def path(self, t, given):
        """A named type or trait, and what's in its brackets."""
        alias = self.index.get(str(t["id"]), {}).get("inner")
        if isinstance(alias, dict) and "type_alias" in alias:
            alias = alias["type_alias"]
            args = [self.arg(a, given) for a in ((t["args"] or {}).get("angle_bracketed") or {}).get("args", [])]
            names = [p["name"] for p in alias["generics"]["params"]]
            return self.spell(alias["type"], dict(zip(names, args)))
        name = self.paths[str(t["id"])]["path"][-1] if str(t["id"]) in self.paths else t["path"].split("::")[-1]
        return name + self.args(t["args"], given)

    def args(self, args, given):
        if not args or not isinstance(args, dict):
            return ""
        (kind, t), = args.items()
        if kind == "parenthesized":
            return f"({', '.join(self.spell(one, given) for one in t['inputs'])}) -> {self.spell(t['output'], given)}"
        if kind != "angle_bracketed":
            return json.dumps(args, sort_keys=True)
        inside = [self.arg(a, given) for a in t["args"]]
        for one in t["constraints"]:
            is_ = one["binding"].get("equality", {}).get("type")
            inside.append(f"{one['name']} = {self.spell(is_, given)}" if is_ else json.dumps(one, sort_keys=True))
        return f"<{', '.join(inside)}>" if inside else ""

    def arg(self, arg, given):
        if not isinstance(arg, dict):
            return str(arg)
        (kind, t), = arg.items()
        return self.spell(t, given) if kind == "type" else (given or {}).get(t, t) if kind == "lifetime" else str(t["expr"])


def retyped(old, new):
    """The public fields that have another type in `new` than in `old`, both rustdoc's JSON: (where, old type, new type)."""
    before, after = Crate(old).fields(), Crate(new).fields()
    # One that's re-exported is there under each of its paths.
    out = {}
    for path, was in before.items():
        if after.get(path, was) != was:
            out.setdefault((tuple(path.split("::")[-2:]), was, after[path]), path)
    return [(path, was, now) for (_, was, now), path in out.items()]
