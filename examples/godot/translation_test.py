#!/usr/bin/env python3
"""Has Godot's editor list a page's words for translators, and checks what's in the POT file: `python translation_test.py
path/to/godot`, after `cargo build`. It needs no window, and leaves nothing behind.

It makes a project with one page, and an add-on that does what a person does in Project Settings, Localization, Template
Generation. That the page then shows the words is project/api_selftest.gd's to check.
"""

import subprocess
import sys
import tempfile
from pathlib import Path

here = Path(__file__).resolve().parent

PROJECT = """config_version=5
[application]
config/name="Words"
[editor_plugins]
enabled=PackedStringArray("res://addons/ask/plugin.cfg")
[internationalization]
locale/translations_pot_files=PackedStringArray("res://page.html")
"""

PLUGIN = """[plugin]
name="Ask"
description="Generates a POT file as the editor opens"
author="Ruin"
version="1"
script="ask.gd"
"""

# The editor has no call for it, so this picks a file in its dialog.
ASK = """@tool
extends EditorPlugin

func _enter_tree() -> void:
	ask.call_deferred()

func ask() -> void:
	for i in 30:
		await get_tree().process_frame
	for editor in get_tree().root.find_children("*", "LocalizationEditor", true, false):
		for dialog in editor.find_children("*", "FileDialog", true, false):
			if dialog.file_mode == FileDialog.FILE_MODE_SAVE_FILE:
				dialog.file_selected.emit("res://words.pot")
	get_tree().quit()
"""

PAGE = """<html lang="en">
<h1 data-t="title">Settings</h1>
<p>{{t('coins', '{count} coin', plural: '{count} coins', count: gold)}}</p>
<input placeholder="Search" data-attr-placeholder="t_attr('search', 'placeholder')">
</html>
"""

WANTED = [
    'msgctxt "title"\nmsgid "Settings"\nmsgstr ""',
    'msgctxt "coins"\nmsgid "{count} coin"\nmsgid_plural "{count} coins"\nmsgstr[0] ""',
    'msgctxt "search.placeholder"\nmsgid "Search"\nmsgstr ""',
    'msgctxt "Ruin"\nmsgid "Select all"\nmsgstr ""',
]


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    extension = (here / "project" / "ruin.gdextension").read_text(encoding="utf-8")
    files = {
        "project.godot": PROJECT,
        "page.html": PAGE,
        "addons/ask/plugin.cfg": PLUGIN,
        "addons/ask/ask.gd": ASK,
        "ruin.gdextension": extension.replace("res://../target", f"{here.as_posix()}/target"),
        # Told of it before the first import: README.md says why.
        ".godot/extension_list.cfg": "res://ruin.gdextension",
    }
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        project = Path(folder)
        for name, text in files.items():
            path = project / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8", newline="\n")
        command = [sys.argv[1], "--headless", "--editor", "--path", str(project)]
        ran = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=240)
        pot = project / "words.pot"
        words = pot.read_text(encoding="utf-8") if pot.exists() else ""
    missing = [w for w in WANTED if w not in words]
    if missing:
        print(ran.stdout + ran.stderr + words)
        sys.exit("RUIN TRANSLATION TEST FAILED: the POT file has no\n\n" + "\n\n".join(missing))
    print("RUIN TRANSLATION TEST PASSED")


if __name__ == "__main__":
    main()
