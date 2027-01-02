#!/usr/bin/env python3
"""Puts Ruin into a new game of each engine as the plugins' readmes say, from the bundles a release hands out.

    python3 scripts/careful/plugins.py [--published] [--without-rust] [PLUGIN ...]

It makes the bundles (scripts/plugins.py) and works from their zips, in ruin-plugins in the system's temporary folder
($RUNNER_TEMP on CI): each one's setup script runs on a game with nothing in it but what tells the engine's games apart.
Then what the engine needs must be there, and what Cargo builds in the game must build. The engines themselves aren't
here: Godot is used when $GODOT says where it is, and the others' own checks are their samples'. Ruin's crates are packed
from this checkout; with --published they come from crates.io instead, for after a release. --without-rust is for CI: the
first setup then runs as on a computer without Rust, and has to install it.
"""
import argparse, glob, os, shutil, subprocess, sys, tempfile, zipfile

import common
import plugins
import publish

WORK = os.path.join(os.environ.get("RUNNER_TEMP") or tempfile.gettempdir(), "ruin-plugins")
LIBRARY = {"win32": "{}.dll", "darwin": "lib{}.dylib"}.get(sys.platform, "lib{}.so")

# What a game of each engine is known by, {file: text}.
GAMES = {
    "unreal": {"Game.uproject": '{"FileVersion": 3}', "Source/Game.Target.cs": ""},
    "unity": {"ProjectSettings/ProjectVersion.txt": "m_EditorVersion: 6000.7.1f1\n", "Assets/.keep": ""},
    "godot": {
        "project.godot": 'config_version=5\n\n[application]\nconfig/name="Game"\nrun/main_scene="res://main.tscn"\n',
        "main.tscn": '[gd_scene load_steps=2 format=3]\n\n[ext_resource type="Script" path="res://main.gd" id="1"]\n\n'
                     '[node name="Main" type="Node"]\nscript = ExtResource("1")\n',
        "main.gd": 'extends Node\n\nfunc _ready():\n\tprint("RUIN IS HERE" if ClassDB.class_exists("RuinView") else "NO RUIN")\n'
                   "\tget_tree().quit()\n",
    },
    "bevy": {
        "Cargo.toml": '[package]\nname = "game"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nbevy = "0.20.1"\n',
        "src/main.rs": "use bevy::prelude::*;\n\nfn main() {\n    App::new().add_plugins((DefaultPlugins, bevy_ruin::RuinPlugin::default())).run();\n}\n",
    },
    "macroquad": {
        "Cargo.toml": '[package]\nname = "game"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nmacroquad = "0.4.16"\n',
        "src/main.rs": "fn main() {\n    let _ = macroquad_ruin::RuinPage::from_html(\"menu.html\", \"<p>Play</p>\");\n}\n",
    },
    "lumina": {"LuminaBuild.bat": "", "Engine/.keep": ""},
}


def run(*args, cwd=WORK, **more):
    print("+", " ".join(args), flush=True)
    return subprocess.run(args, cwd=cwd, **more)


def unpack(file):
    """The bundle in the zip `file`, unpacked as someone would."""
    if os.name == "nt":
        zipfile.ZipFile(file).extractall(WORK)
    else:
        # It keeps what's executable.
        run("unzip", "-q", file, check=True)
    return os.path.join(WORK, os.path.basename(file)[:-len(".zip")])


def missing(game, *files):
    """What's wrong when one of `files`, which may have a * in them, isn't in the folder `game`."""
    gone = [f for f in files if not glob.glob(os.path.join(glob.escape(game), f))]
    return f"leaves no {', '.join(gone)}" if gone else None


def without_rust():
    """An environment as on a computer without Rust, where what's installed goes to a folder of its own."""
    env = {k: v for k, v in os.environ.items() if not k.startswith(("CARGO", "RUST"))}
    exe = "cargo.exe" if os.name == "nt" else "cargo"
    folders = os.environ["PATH"].split(os.pathsep)
    env["PATH"] = os.pathsep.join(f for f in folders if not os.path.exists(os.path.join(f, exe)))
    return env | {"CARGO_HOME": os.path.join(WORK, "cargo"), "RUSTUP_HOME": os.path.join(WORK, "rustup")}


def wrong(name, game):
    """What doesn't work in `game` once the plugin `name` is in it, or None."""
    if name == "unreal":
        plugin = os.path.join(game, "Plugins", "RuinUnreal")
        if out := missing(plugin, "RuinUnreal.uplugin", "Shaders/Private/RuinPaintMath.ush", "Source/RuinUnreal",
                          "Rust/ruin-emoji/OFL.txt") or missing(game, "Pages/first_page.html"):
            return out
        # Unreal's own build does the rest.
        return run("cargo", "check", "--locked", "--quiet", cwd=os.path.join(plugin, "Rust")).returncode and "doesn't compile"
    if name == "unity":
        return missing(game, "Assets/FirstPage/FirstPage.unity", "Assets/FirstPage/FirstPage.cs", "Assets/FirstPage/first_page.html",
                       "Packages/com.azazel-labs.ruin/package.json",
                       "Packages/com.azazel-labs.ruin/Runtime/Bindings/Ruin.g.cs",
                       "Packages/com.azazel-labs.ruin/Runtime/Bindings/Element.cs",
                       "Packages/com.azazel-labs.ruin/Runtime/Plugins/NotoColorEmoji-OFL.txt",
                       "Packages/com.azazel-labs.ruin/Runtime/Plugins/" + LIBRARY.format("ruin_capi"))
    if name == "lumina":
        demo = "Engine/Applications/RuinDemo/"
        return missing(game, demo + "RuinDemo.Build.cs", demo + "NotoColorEmoji-OFL.txt",
                       demo + "FirstPage/FirstPage.h", demo + "FirstPage/first_page.html",
                       demo + "Ruin/crates/ruin-capi/include/ruin.h",
                       demo + "Ruin/target/release/" + LIBRARY.format("ruin_capi"))
    if name == "godot":
        if out := missing(game, "addons/ruin/ruin.gdextension", "addons/ruin/bin/*ruin_godot*", "addons/ruin/RuinPage.cs",
                          "addons/ruin/NotoColorEmoji-OFL.txt", "first_page/first_page.tscn", "first_page/first_page.gd",
                          "first_page/first_page.html"):
            return out
        if godot := os.environ.get("GODOT"):
            run(godot, "--headless", "--path", game, "--import", timeout=300)
            said = run(godot, "--headless", "--path", game, timeout=300, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                       encoding="utf-8", errors="replace").stdout
            if "RUIN IS HERE" not in said:
                return f"isn't found by Godot: {said.strip()[-800:]}"
        return None
    # With the page it starts a game off with, an example there.
    if out := missing(game, "examples/first_page.rs", "assets/first_page.html"):
        return out
    return run("cargo", "check", "--quiet", "--bins", "--examples", cwd=game).returncode and "doesn't compile in a new game"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--published", action="store_true", help="with Ruin from crates.io, not from this checkout")
    ap.add_argument("--without-rust", action="store_true", help="have the first setup install Rust, which changes your PATH")
    ap.add_argument("plugin", nargs="*", default=None, help="which (default: all)")
    args = ap.parse_args()
    version = publish.version()
    report = common.Report(f"Ruin {version} put into a game of each engine")
    shutil.rmtree(WORK, ignore_errors=True)
    os.makedirs(WORK)
    scripts = os.path.join(common.ROOT, "scripts")
    names = args.plugin or list(plugins.PLUGINS)
    command = [sys.executable, "-B", os.path.join(scripts, "plugins.py"), *names, "--out", os.path.join(WORK, "zips")]
    patch = ""
    if not args.published:
        crates = os.path.join(WORK, "crates")
        run(sys.executable, "-B", os.path.join(scripts, "publish.py"), "--unpack", crates, check=True)
        command += ["--crates", crates]
        patch = plugins.patch(plugins.crates_in(crates))
    run(*command, check=True)

    env = without_rust() if args.without_rust else None
    for name in names:
        bundle = unpack(os.path.join(WORK, "zips", f"ruin-{name}-{version}.zip"))
        # A path with a space in it, as many have.
        game = os.path.join(WORK, f"My {name} game")
        for file, text in GAMES[name].items():
            plugins.write(os.path.join(game, file), text + (patch and "\n" + patch if file == "Cargo.toml" else ""))
        setup = os.path.join(bundle, "setup.bat" if os.name == "nt" else "setup.sh")
        # Twice, as someone who updates it does.
        for time in ("setup", "setup, run again,"):
            failed = run(setup, "--yes", game, env=env).returncode
            if env and not failed:
                report.say("- Setup installs Rust where there's none")
            env = None
            if failed:
                report.problem(f"{name}: its {time} fails")
                break
        else:
            if out := wrong(name, game):
                report.problem(f"{name}: the plugin {out}")
            else:
                report.say(f"- {name}: its setup works, and so does what it leaves")
        # A build of each would fill a runner's disk.
        for target in glob.glob(os.path.join(glob.escape(bundle), "**", "target"), recursive=True):
            shutil.rmtree(target, ignore_errors=True)
    report.end()


if __name__ == "__main__":
    main()
