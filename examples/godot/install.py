#!/usr/bin/env python3
"""Puts the Ruin of this checkout in a Godot project: `python examples/godot/install.py path/to/your/project`.

It does what the setup script of the bundle people download does (plugins/setup), but builds the extension here: release,
or with `--debug` a debug build, which has the inspector (Ctrl+Shift+W), as `--inspector` gives a release one. Run it again to
update, with Godot closed.
"""

import subprocess
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
setup = here.parents[1] / "plugins" / "setup" / "Cargo.toml"
command = ["cargo", "run", "--quiet", "--manifest-path", setup, "--", "--plugin", "godot", "--from", here, *sys.argv[1:]]
sys.exit(subprocess.run(command).returncode)
