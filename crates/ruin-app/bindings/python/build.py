#!/usr/bin/env python3
"""Build Ruin's Python package: its library, and the Python that calls it, both put in ruin/.

    python crates/ruin-app/bindings/python/build.py           # optimized, as an app wants it
    python crates/ruin-app/bindings/python/build.py --debug   # quicker to build

Then `pip install crates/ruin-app/bindings/python`, or put that folder on PYTHONPATH.
"""
import argparse
import os
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(HERE))))
PACKAGE = os.path.join(HERE, "ruin")
LIBRARY = {"win32": "ruin_app.dll", "darwin": "libruin_app.dylib"}.get(sys.platform, "libruin_app.so")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--debug", action="store_true", help="build without optimizing")
    args = parser.parse_args()
    target = os.path.join(ROOT, os.environ.get("CARGO_TARGET_DIR", "target"), "debug" if args.debug else "release")
    release = [] if args.debug else ["--release"]
    cargo = ["cargo", "build", "--locked", "-p", "ruin-app"]
    subprocess.run([*cargo, "--lib", *release], cwd=ROOT, check=True)
    library = os.path.join(target, LIBRARY)
    subprocess.run(
        ["cargo", "run", "--locked", "-p", "ruin-app", "--features", "bindgen", "--bin", "ruin-app-bindgen", "--",
         "generate", library, "--language", "python", "--out-dir", PACKAGE, "--no-format"],
        cwd=ROOT, check=True)
    shutil.copy2(library, PACKAGE)
    print(f"Ruin's Python package is ready: {PACKAGE}")


if __name__ == "__main__":
    main()
