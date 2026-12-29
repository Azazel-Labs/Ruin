"""Takes a page's words through Unreal's own localization, and says whether each step has them.

    python localization_test.py "C:/Program Files/Epic Games/UE_5.8"

Unreal's GatherText commandlet gathers Pages/translated.html with the game's C++, reads translations to German and Arabic
from PO files, as a translator would send them, and compiles them. Then the sample game starts with those and changes the
player's language as the page is open. Build the sample's editor first. It needs no graphics card, and what it writes is in
Saved/RuinLocalization, which git ignores.
"""

import json
import pathlib
import shutil
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
PROJECT = HERE / "RuinUnreal.uproject"
WORK = HERE / "Saved" / "RuinLocalization"
PAGE = "Pages/translated.html"

# By namespace and key: what the page or Ruin says, and what a translator made of it.
SAID = {
    ("Ruin", "ship"): ("The ship", {"de": "Das Schiff"}),
    ("Ruin", "repair"): ('Repair "all" of it', {"de": '"Alles" reparieren', "ar": "أصلح"}),
    ("Ruin", "hull"): ("Hull: {max_health}", {"de": "{max_health} am Rumpf"}),
    ("Ruin", "crew"): (
        '{count}|plural(one="{count} hand",other="{count} hands")',
        {"de": "{count} {count}|plural(one=Mensch,other=Leute)"},
    ),
    ("Ruin", "leave.aria-label"): ("Leave", {"de": "Verlassen"}),
    ("RuinWords", "button"): ("button", {"de": "Schaltfläche"}),
}

GATHER = """[CommonSettings]
SourcePath=Saved/RuinLocalization
DestinationPath=Saved/RuinLocalization
ManifestName=RuinLocalization.manifest
ArchiveName=RuinLocalization.archive
PortableObjectName=RuinLocalization.po
ResourceName=RuinLocalization.locres
NativeCulture=en
CulturesToGenerate=en
CulturesToGenerate=de
CulturesToGenerate=ar

[GatherTextStep0]
CommandletClass=GatherTextFromSource
SearchDirectoryPaths=Source/*
ExcludePathFilters=Intermediate/*
FileNameFilters=*.cpp
FileNameFilters=*.h

[GatherTextStep1]
CommandletClass=GenerateGatherManifest

[GatherTextStep2]
CommandletClass=GenerateGatherArchive

[GatherTextStep3]
CommandletClass=InternationalizationExport
bImportLoc=true

[GatherTextStep4]
CommandletClass=GenerateTextLocalizationResource
"""


def quoted(text):
    return json.dumps(text, ensure_ascii=False)


def run(editor, name, *args):
    """Runs the editor, for 15 minutes at most, and returns its exit status, what it wrote and the file that has that."""
    command = [str(editor), str(PROJECT), *args, "-unattended", "-nosplash", "-nosound", "-nullrhi", "-stdout", "-FullStdOutLogOutput"]
    ran = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=900)
    log = WORK / f"{name}.log"
    log.write_text(ran.stdout + ran.stderr, encoding="utf-8")
    return ran.returncode, ran.stdout, log


def gathered(space, where=""):
    """Every text of a manifest's: its namespace and key, with the words and the places they're from."""
    where = ".".join(filter(None, [where, space.get("Namespace", "")]))
    found = {}
    for child in space.get("Children", []):
        for key in child["Keys"]:
            found.setdefault((where, key["Key"]), []).append((child["Source"]["Text"], key["Path"].replace("\\", "/")))
    for inside in space.get("Subnamespaces", []):
        found.update(gathered(inside, where))
    return found


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    names = {"win32": "Win64/UnrealEditor-Cmd.exe", "darwin": "Mac/UnrealEditor-Cmd"}
    editor = pathlib.Path(sys.argv[1]) / "Engine/Binaries" / names.get(sys.platform, "Linux/UnrealEditor-Cmd")
    if not editor.exists():
        sys.exit(f"There's no {editor}")
    shutil.rmtree(WORK, ignore_errors=True)
    WORK.mkdir(parents=True)
    (WORK / "gather.ini").write_text(GATHER, encoding="utf-8")
    for language in ("de", "ar"):
        lines = ['msgid ""', 'msgstr ""', f'"Language: {language}\\n"', '"Content-Type: text/plain; charset=UTF-8\\n"', ""]
        for (space, key), (source, translations) in SAID.items():
            if language in translations:
                lines += [f"msgctxt {quoted(f'{space},{key}')}", f"msgid {quoted(source)}", f"msgstr {quoted(translations[language])}", ""]
        (WORK / language).mkdir()
        (WORK / language / "RuinLocalization.po").write_text("\n".join(lines), encoding="utf-8")

    config = f"-config={(WORK / 'gather.ini').as_posix()}"
    # The first editor of a project writes a security token for Android's file server to its settings, which git has.
    settings = HERE / "Config" / "DefaultEngine.ini"
    before = settings.read_bytes()
    try:
        # The prepass reads all of the engine's source, for macros that this has none of.
        code, _, log = run(editor, "gather", "-run=GatherText", config, "-SkipNestedMacroPrepass")
    finally:
        if settings.read_bytes() != before:
            settings.write_bytes(before)
    manifest = WORK / "RuinLocalization.manifest"
    if not manifest.exists():
        sys.exit(f"RUIN LOCALIZATION: FAIL: nothing was gathered (exit {code}): see {log}")
    has = gathered(json.loads(manifest.read_text(encoding="utf-16")))
    lines = (HERE / PAGE).read_text(encoding="utf-8").splitlines()
    wrong = []
    for (space, key), (source, _) in SAID.items():
        place = "Intermediate/Ruin/Localization/RuinWords.h"
        if space == "Ruin":
            at = next(n for n, line in enumerate(lines, 1) if f"'{key.split('.')[0]}'" in line or f'data-t="{key}"' in line)
            place = f"Intermediate/Ruin/Localization/{PAGE}.h({at})"
        found = has.get((space, key), [])
        if not any(text == source and place in path for text, path in found):
            wrong.append(f"{space},{key}: wanted {source!r} from {place}, and the manifest has {found}")
    if wrong or code:
        sys.exit(f"RUIN LOCALIZATION: FAIL (exit {code}): see {log}\n" + "\n".join(wrong))

    paths = "-ini:Game:[Internationalization]:LocalizationPaths=%GAMEDIR%Saved/RuinLocalization"
    code, out, log = run(editor, "play", "-game", "-RuinTranslation", paths)
    said = [line for line in out.splitlines() if "RUIN TRANSLATION:" in line]
    if code or not any("RUIN TRANSLATION: PASS" in line for line in said):
        sys.exit(f"RUIN LOCALIZATION: FAIL (exit {code}): see {log}\n" + "\n".join(said))
    print("RUIN LOCALIZATION: PASS")


if __name__ == "__main__":
    main()
