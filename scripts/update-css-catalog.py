"""Pin the complete Webref CSS inventory; no npm install or runtime dependency.

Run from any directory. --archive accepts the pinned tarball for offline regeneration.
The hash pins the data independently of the package registry. Keep every upstream
entry, including duplicate names with different contexts, descriptors and grammar types.
"""
import argparse
import hashlib
import io
import json
from pathlib import Path
import tarfile
import urllib.request

VERSION = "8.8.3"
SHA1 = "7476f5a9d8ffe56b4a5e07bdb31f65c9d9f99341"
URL = f"https://registry.npmjs.org/@webref/css/-/css-{VERSION}.tgz"
ROOT = Path(__file__).resolve().parents[1]


def catalog(archive):
    if hashlib.sha1(archive).hexdigest() != SHA1:
        raise ValueError("Webref archive does not match the pinned checksum")
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        data = json.load(tar.extractfile("package/css.json"))
    rows = []

    def add(kind, entry, context=""):
        definitions = [entry, *entry.get("extended", [])]
        row = {"kind": kind, "name": entry["name"], "context": context,
               "definitions": [{k: d[k] for k in ("href", "syntax", "value", "for") if k in d}
                               for d in definitions]}
        if "legacyAliasOf" in entry:
            row["aliasOf"] = entry["legacyAliasOf"]
        rows.append(row)

    kinds = {"properties": "property", "selectors": "selector", "atrules": "at-rule",
             "functions": "function", "types": "grammar"}
    for group, entries in data.items():
        for entry in entries:
            add(kinds[group], entry)
            if group == "atrules":
                for definition in [entry, *entry.get("extended", [])]:
                    for descriptor in definition.get("descriptors", []):
                        add("descriptor", descriptor, entry["name"])
    return {"source": "W3C Webref CSS", "version": VERSION, "url": URL, "sha1": SHA1,
            "upstreamCounts": {k: len(v) for k, v in data.items()}, "features": rows}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--check", action="store_true", help="Fail if the checked-in inventory differs")
    args = parser.parse_args()
    archive = args.archive.read_bytes() if args.archive else urllib.request.urlopen(URL).read()
    content = (json.dumps(catalog(archive), ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    path = ROOT / "conform/compatibility/catalog.json"
    if args.check:
        if path.read_bytes() != content:
            raise SystemExit("CSS catalog is stale; run scripts/update-css-catalog.py")
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    print(f"Webref {VERSION}: complete inventory verified ({len(content):,} bytes)")


if __name__ == "__main__":
    main()
