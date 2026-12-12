"""Export committed Sprig/Glyphux sources with portable, checked dependency overrides.

No build, timing run, network access or repository mutation. Python 3.11+ and Git.
"""

import argparse
import copy
import gzip
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import tarfile
import tempfile
import tomllib


OVERRIDES = {"Cargo.toml", "Cargo.lock", "bench/Cargo.lock"}


def git(repo, *args):
    return subprocess.run(
        ["git", "-C", str(repo), *args], check=True, capture_output=True
    ).stdout


def source(repo, allowed=()):
    top = Path(git(repo, "rev-parse", "--show-toplevel").decode().strip()).resolve()
    if repo != top:
        raise ValueError("Select the repository root, not a subdirectory")
    commit = git(repo, "rev-parse", "HEAD").decode().strip()
    dirty = set(git(repo, "diff", "--name-only", "-z", "HEAD").decode().split("\0")) - {""}
    unexpected = dirty - set(allowed)
    if unexpected:
        raise ValueError(f"Commit source changes before exporting: {sorted(unexpected)}")
    if any(entry.startswith(b"160000 ") for entry in git(repo, "ls-tree", "-r", "-z", commit).split(b"\0")):
        raise ValueError("Submodule sources need a separate pinned export")
    return commit


def portable_overrides(sprig, sprig_commit, glyphux, glyphux_commit):
    original = git(sprig, "show", f"{sprig_commit}:Cargo.toml").decode()
    expected = tomllib.loads(original)
    glyphux_manifest = tomllib.loads(git(glyphux, "show", f"{glyphux_commit}:Cargo.toml").decode())
    version = glyphux_manifest["workspace"]["package"]["version"]
    dependency = expected["workspace"]["dependencies"]["glyphux-gpu"]
    dependency["version"] = version
    dependency["path"] = "../glyphux/crates/glyphux-gpu"
    actual = tomllib.loads((sprig / "Cargo.toml").read_text(encoding="utf-8"))
    local = actual["workspace"]["dependencies"]["glyphux-gpu"]
    if (sprig / local.get("path", "")).resolve() != (glyphux / "crates/glyphux-gpu").resolve():
        raise ValueError("Local glyphux-gpu dependency must point to the selected Glyphux source")
    local["path"] = dependency["path"]
    if actual != expected:
        raise ValueError("Cargo.toml contains changes beyond the selected Glyphux version/path")

    # Preserve the manifest's comments and formatting. Parse again to check the edit.
    def replace(match):
        line, count = re.subn(r'version\s*=\s*"[^"]+"', f'version = "{version}"', match[0])
        if count != 1:
            raise ValueError("Expected one inline glyphux-gpu version")
        return line.replace("{", '{ path = "../glyphux/crates/glyphux-gpu",', 1)

    portable, count = re.subn(r"(?m)^glyphux-gpu\s*=\s*\{[^\n]+\}", replace, original)
    if count != 1 or tomllib.loads(portable) != expected:
        raise ValueError("Cannot rewrite glyphux-gpu dependency unambiguously")
    overrides = {"Cargo.toml": portable.encode()}
    for name in ("Cargo.lock", "bench/Cargo.lock"):
        locked = tomllib.loads(git(sprig, "show", f"{sprig_commit}:{name}").decode())
        expected_lock = copy.deepcopy(locked)
        changed = set()
        for package in expected_lock["package"]:
            if package["name"] in {"glyphux", "glyphux-gpu"}:
                changed.add(package["name"])
                package["version"] = version
                package.pop("source", None)
                package.pop("checksum", None)
        data = (sprig / name).read_bytes().replace(b"\r\n", b"\n")
        if changed != {"glyphux", "glyphux-gpu"} or tomllib.loads(data.decode()) != expected_lock:
            raise ValueError(f"{name} must differ only in the selected Glyphux packages' version/source")
        overrides[name] = data
    return overrides


def safe_name(name):
    path = PurePosixPath(name)
    if not path.parts or path.is_absolute() or ".." in path.parts or "\\" in name or ":" in name:
        raise ValueError(f"Non-portable archive path: {name}")
    return path


def add_file(archive, name, data, mode):
    entry = tarfile.TarInfo(name)
    entry.size = len(data)
    entry.mode = mode
    archive.addfile(entry, io.BytesIO(data))


def export(sprig, glyphux, output):
    sprig, glyphux = sprig.resolve(), glyphux.resolve()
    sprig_commit = source(sprig, OVERRIDES)
    glyphux_commit = source(glyphux)
    overrides = portable_overrides(sprig, sprig_commit, glyphux, glyphux_commit)
    manifest = {
        "format": 1,
        "sources": {"sprig": sprig_commit, "glyphux": glyphux_commit},
        "overrides": sorted(f"sprig/{name}" for name in overrides),
        "files": {},
    }
    # Exclusive creation: an existing artifact is never overwritten.
    with output.open("xb") as destination:
        try:
            with gzip.GzipFile(filename="", fileobj=destination, mode="wb", mtime=0) as compressed:
                with tarfile.open(fileobj=compressed, mode="w|") as archive:
                    for prefix, repo, commit in (
                        ("sprig", sprig, sprig_commit), ("glyphux", glyphux, glyphux_commit)
                    ):
                        with tempfile.TemporaryFile() as snapshot:
                            subprocess.run(
                                ["git", "-C", str(repo), "archive", "--format=tar", commit],
                                stdout=snapshot, check=True,
                            )
                            snapshot.seek(0)
                            with tarfile.open(fileobj=snapshot, mode="r|") as original:
                                for entry in original:
                                    safe_name(entry.name)
                                    if entry.isdir():
                                        continue
                                    if not entry.isfile():
                                        raise ValueError(f"Unsupported source entry: {prefix}/{entry.name}")
                                    data = original.extractfile(entry).read()
                                    if prefix == "sprig" and entry.name in overrides:
                                        data = overrides[entry.name]
                                    name = f"{prefix}/{entry.name}"
                                    mode = 0o755 if entry.mode & 0o111 else 0o644
                                    add_file(archive, name, data, mode)
                                    manifest["files"][name] = {
                                        "sha256": hashlib.sha256(data).hexdigest(), "mode": mode,
                                    }
                    add_file(archive, "sources.json", (json.dumps(manifest, indent=2, sort_keys=True) + "\n").encode(), 0o644)
        except BaseException:
            destination.close()
            output.unlink()
            raise
    with output.open("rb") as artifact:
        digest = hashlib.file_digest(artifact, "sha256").hexdigest()
    return manifest, digest


def verify(root):
    root = root.resolve()
    manifest = json.loads((root / "sources.json").read_text(encoding="utf-8"))
    if manifest["format"] != 1:
        raise ValueError("Unsupported source manifest format")
    for name, expected in manifest["files"].items():
        relative = safe_name(name)
        path = root.joinpath(*relative.parts)
        if not path.resolve().is_relative_to(root) or path.is_symlink():
            raise ValueError(f"Source escapes bundle or is a symlink: {name}")
        with path.open("rb") as source_file:
            digest = hashlib.file_digest(source_file, "sha256").hexdigest()
        if digest != expected["sha256"]:
            raise ValueError(f"Source checksum mismatch: {name}")
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    create = sub.add_parser("create", help="export both committed trees and checked local lockfiles")
    create.add_argument("--sprig", type=Path, default=Path(__file__).resolve().parent.parent)
    create.add_argument("--glyphux", type=Path, required=True)
    create.add_argument("--out", type=Path, required=True)
    check = sub.add_parser("verify", help="verify all source checksums in an extracted bundle")
    check.add_argument("directory", type=Path)
    args = parser.parse_args()
    try:
        if args.command == "create":
            manifest, digest = export(args.sprig, args.glyphux, args.out)
            print(f"{digest}  {args.out.name}")
        else:
            manifest = verify(args.directory)
            print(f"Verified {len(manifest['files'])} source files")
        print(json.dumps(manifest["sources"], sort_keys=True))
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
