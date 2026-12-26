"""Pin which CSS features ship in browsers (Baseline), from web-features; no npm install.

Each Webref catalog entry (see update-css-catalog.py) that a browser-compat-data key names gets that key's
Baseline status: "high" (in every major browser for 30 months), "low" (newly in every one) or false (not yet
in all of them), with the first version of each browser that has it. Run from any directory. --archive accepts
the pinned tarball for offline regeneration; the hash pins the data independently of the package registry.
"""
import argparse
import hashlib
import io
import json
from pathlib import Path
import tarfile
import urllib.request

VERSION = "3.50.0"
SHA1 = "bf5a8c9dcee826ba81342b59bebf251fbc77a213"
URL = f"https://registry.npmjs.org/web-features/-/web-features-{VERSION}.tgz"
ROOT = Path(__file__).resolve().parents[1]
BROWSERS = ("chrome", "edge", "firefox", "safari")
# Selector keys whose names aren't the selector's own.
SELECTORS = {"nesting": ["&"], "child": [">"], "descendant": [" "], "next-sibling": ["+"],
             "subsequent-sibling": ["~"], "universal": ["*"], "column": ["||"], "namespace": ["|"]}


def candidates(key, catalog):
    """The catalog rows a compat key names, as (kind, name, context)."""
    parts = key.split(".")
    if len(parts) < 3 or parts[0] != "css":
        return []
    family, name = parts[1], parts[2]
    if family == "properties" and len(parts) == 3:
        return [("property", name, "")]
    if family == "selectors" and len(parts) == 3:
        names = SELECTORS.get(name, [f":{name}", f":{name}()", f"::{name}", f"::{name}()"])
        return [("selector", n, "") for n in names]
    if family == "at-rules":
        if len(parts) == 3:
            return [("at-rule", f"@{name}", "")]
        if len(parts) == 4:
            return [("descriptor", parts[3], f"@{name}")]
        return []
    if family == "types":
        last = parts[-1]
        return [("function", f"{last}()", ""), ("grammar", last, "")]
    return []


def baseline(archive):
    if hashlib.sha1(archive).hexdigest() != SHA1:
        raise ValueError("web-features archive does not match the pinned checksum")
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        data = json.load(tar.extractfile("package/data.json"))
        license_text = tar.extractfile("package/LICENSE.txt").read()
    catalog = json.loads((ROOT / "conform/compatibility/catalog.json").read_text(encoding="utf-8"))
    rows = {(f["kind"], f["name"], f.get("context", "")) for f in catalog["features"]}
    entries = {}
    for fid, feature in sorted(data["features"].items()):
        if feature.get("kind") != "feature":
            continue
        status = feature.get("status", {})
        by_key = status.get("by_compat_key", {})
        for key in feature.get("compat_features", []):
            s = by_key.get(key, status)
            for row in candidates(key, catalog):
                # A function and a grammar type can share a name: the function wins when it's in the catalog.
                if row not in rows or (row[0] == "grammar" and ("function", f"{row[1]}()", "") in rows):
                    continue
                if row in entries:
                    continue
                entries[row] = {
                    "kind": row[0], "name": row[1], "context": row[2], "feature": fid, "title": feature["name"],
                    "baseline": s.get("baseline", False),
                    "low": s.get("baseline_low_date", ""), "high": s.get("baseline_high_date", ""),
                    "support": {b: s.get("support", {}).get(b, "") for b in BROWSERS},
                }
    result = {"source": "web-features", "version": VERSION, "url": URL, "sha1": SHA1,
              "entries": sorted(entries.values(), key=lambda e: (e["kind"], e["name"], e["context"]))}
    return result, license_text


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path)
    parser.add_argument("--check", action="store_true", help="Fail if the checked-in Baseline data differs")
    args = parser.parse_args()
    archive = args.archive.read_bytes() if args.archive else urllib.request.urlopen(URL).read()
    result, license_text = baseline(archive)
    content = (json.dumps(result, ensure_ascii=False, separators=(",", ":")) + "\n").encode()
    path = ROOT / "conform/compatibility/baseline.json"
    if args.check:
        if path.read_bytes() != content:
            raise SystemExit("Baseline data is stale; run scripts/update-css-baseline.py")
    else:
        path.write_bytes(content)
        (ROOT / "conform/compatibility/LICENSE.web-features").write_bytes(license_text)
    counts = {}
    for e in result["entries"]:
        counts[str(e["baseline"])] = counts.get(str(e["baseline"]), 0) + 1
    print(f"web-features {VERSION}: {len(result['entries'])} catalog entries with a Baseline status {counts}")


if __name__ == "__main__":
    main()
