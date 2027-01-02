#!/usr/bin/env python3
"""Makes the bundles people put Ruin into their engine with: for each engine, the plugin's source and a setup script.

    python scripts/plugins.py                   # all of them, as ruin-<engine>-<version>.zip in target/plugins
    python scripts/plugins.py godot --out F     # one, in the folder F
    python scripts/plugins.py --crates crates   # to try before a release: with this checkout's Ruin, by its path

A bundle has no Ruin in it, but for ruin-emoji, whose 5 MB font crates.io doesn't have: the plugin asks crates.io for the version the bundle is of, which must be there already
(but for --crates, which takes a folder of crates in place of it: this checkout's, or what `publish.py --unpack` wrote).
Its setup.bat and setup.sh find Cargo or install it, and run plugins/setup, which builds what the engine loads and copies
the plugin into a game. Each release's bundles are attached to it on GitHub (.github/workflows/release.yml).

The plugins are the ones in examples/, less what's only for them there: their tests, demos and films. Each bundle is also
left unpacked beside its zip.
"""
import argparse, json, os, re, shutil, subprocess, sys, zipfile

import publish

ROOT = publish.ROOT
sys.path.insert(0, os.path.join(ROOT, "examples", "unity"))
sys.dont_write_bytecode = True
import sync

UNREAL = "examples/unreal/Plugins/RuinUnreal"
UNITY = "examples/unity/Packages/com.azazel-labs.ruin"
# What a package says of itself alone: that it's a workspace, its profiles and what its tests need.
OWN = re.compile(r"(?ms)^(?:#[^\n]*\n)*\[(?:workspace\]|profile\.|dev-dependencies).*?(?=^(?:#[^\n]*\n)*\[|\Z)")


def read(path):
    with open(path, encoding="utf-8", newline="") as f:
        return f.read()


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(text)


def one(pattern, new, text):
    """`text` with the one place that `pattern` matches made `new`."""
    text, n = re.subn(pattern, new, text, flags=re.M)
    if n != 1:
        sys.exit(f"{pattern} is in {n} places, not one")
    return text


def patch(crates):
    """The lines of TOML that have Cargo take `crates`, {name: path}, in place of crates.io's."""
    return "[patch.crates-io]\n" + "".join(f"{name} = {{ path = {json.dumps(path)} }}\n" for name, path in crates.items())


class Bundle:
    def __init__(self, name, args):
        self.name, self.version = name, args.version
        self.crates = args.crates
        self.folder = os.path.join(args.out, f"ruin-{name}-{args.version}")
        # The oldest Rust that builds it: what the crates it's made of ask for.
        self.rust = "0"
        shutil.rmtree(self.folder, ignore_errors=True)

    def path(self, *parts):
        return os.path.join(self.folder, *parts)

    def copy(self, source, to, only=""):
        """Copies what git has of the folder `source` in the repository, or what of it matches `only`, into the bundle's
        folder `to`."""
        files = subprocess.run(["git", "ls-files", "-z", source], cwd=ROOT, check=True, capture_output=True, text=True,
                               encoding="utf-8").stdout.split("\0")[:-1]
        there = 0
        for file in files:
            inside = file[len(source) + 1:] or os.path.basename(file)
            if os.path.basename(file) == ".gitignore" or not re.match(only, inside):
                continue
            there += 1
            out = self.path(to, inside)
            os.makedirs(os.path.dirname(out), exist_ok=True)
            shutil.copyfile(os.path.join(ROOT, file), out)
        if not there:
            sys.exit(f"{source} has nothing for the bundle")

    def edit(self, file, *edits):
        text = read(self.path(file))
        for pattern, new in edits:
            text = one(pattern, new, text)
        write(self.path(file), text)

    def emoji(self, folder):
        """Puts the crate with the emoji font, and the font's license, in `folder`."""
        self.copy("crates/ruin-emoji", os.path.join(folder, "ruin-emoji"))

    def alone(self, file, version, text):
        """Writes `text`, a manifest of one of the repository's crates, to `file` as one that's in no workspace."""
        whole = read(os.path.join(ROOT, "Cargo.toml"))
        package = dict(re.findall(r"(?m)^([\w-]+) = (.*)$", re.search(r"(?ms)^\[workspace\.package\](.*?)^\[", whole)[1]))
        text = re.sub(r"(?m)^([\w-]+)\.workspace = true$",
                      lambda m: f"{m[1]} = {package[m[1]]}" if m[1] in package else m[0], text)
        text = one(r"^ruin\.workspace = true$", f'ruin = {{ version = "{version}", default-features = false }}', text)
        write(file, text.rstrip() + "\n")

    def manifest(self, folder, exact):
        """Makes the Cargo.toml in `folder` one that takes this version of Ruin, exactly it or one that fits it, and has
        the emoji font's crate in that folder."""
        self.emoji(folder)
        version = f'{"=" if exact else ""}{self.version}'
        self.alone(self.path(folder, "ruin-emoji", "Cargo.toml"), version, one(
            r"^\[lints\]\nworkspace = true\n?", "", read(self.path(folder, "ruin-emoji", "Cargo.toml"))))

        file = self.path(folder, "Cargo.toml")
        text = read(file)
        # It's about the repository.
        text = re.sub(r"(?m)^# From crates\.io, but for[^\n]*\n(?:# moves the version\.\n)?", "", text)
        # Godot's build script takes it too.
        text = re.sub(r'(?m)^(ruin = \{ version = ")=?[^"]*', rf"\g<1>{version}", text)
        text = one(r'^(ruin-emoji = \{ path = ")[^"]*', r"\g<1>ruin-emoji", text)
        text = text.replace("crates/ruin-emoji/", "ruin-emoji/")
        write(file, one(r'^version = "0\.0\.0"', f'version = "{self.version}"', text))

    def lock(self, folder):
        """Brings the Cargo.lock in `folder` up to date with its Cargo.toml, changing nothing else in it, and notes the
        Rust it needs."""
        folder = self.path(folder)
        if self.crates:
            write(os.path.join(folder, ".cargo", "config.toml"), patch(self.crates))
        command = ["cargo", "metadata", "--format-version", "1"]
        subprocess.run(command, cwd=folder, check=True, stdout=subprocess.DEVNULL)
        run = subprocess.run([*command, "--locked"], cwd=folder, check=True, stdout=subprocess.PIPE)
        packages = json.loads(run.stdout)["packages"]
        ruin = [p for p in packages if p["name"] == "ruin"]
        if [p["version"] for p in ruin] != [self.version]:
            sys.exit(f"{folder} takes Ruin {[p['version'] for p in ruin]}, not {self.version}")
        for package in packages:
            self.rust = max(self.rust, package["rust_version"] or "0", key=lambda v: [*map(int, v.split("."))])

    def crate(self, name, source):
        """The crate in `source`, for a game's own workspace to have."""
        self.copy(source, name, r"src/|Cargo\.(toml|lock)$")
        self.manifest(name, exact=False)
        file = self.path(name, "Cargo.toml")
        whole = read(file)
        self.lock(name)
        # The game's Cargo.lock is what counts, and the game's profiles.
        os.remove(self.path(name, "Cargo.lock"))
        shutil.rmtree(self.path(name, ".cargo"), ignore_errors=True)
        write(file, OWN.sub("", whole).rstrip() + "\n")

    def library(self):
        """Ruin's C API, in a workspace of its own."""
        self.copy("crates/ruin-capi", "ruin/crates/ruin-capi", r"(src|include|shaders)/|Cargo\.toml$")
        toml = self.path("ruin", "crates", "ruin-capi", "Cargo.toml")
        write(toml, OWN.sub("", read(toml)))
        self.emoji("ruin/crates")
        toml = self.path("ruin", "crates", "ruin-emoji", "Cargo.toml")
        write(toml, one(r"^\[lints\]\nworkspace = true\n?", "", read(toml)).rstrip() + "\n")
        whole = read(os.path.join(ROOT, "Cargo.toml"))
        package = re.search(r"(?ms)^\[workspace\.package\].*?(?=^\[)", whole)[0]
        # Its crates have no homepage, and Cargo would warn of one that none takes.
        package = one(r"^# The playground\.\nhomepage = .*\n", "", package)
        profile = re.search(r"(?ms)^\[profile\.release\].*?(?=^#|^\[)", whole)[0]
        write(self.path("ruin", "Cargo.toml"),
              '[workspace]\nresolver = "3"\nmembers = ["crates/*"]\n\n' + package.rstrip() +
              f'\n\n[workspace.dependencies]\nruin = {{ version = "={self.version}", default-features = false }}\n\n' +
              profile.rstrip() + "\n")
        shutil.copyfile(os.path.join(ROOT, "Cargo.lock"), self.path("ruin", "Cargo.lock"))
        self.lock("ruin")

    def finish(self):
        """What every bundle has, and its zip."""
        self.copy("plugins/setup", "setup")
        for file in ("plugins/setup.bat", "plugins/setup.sh", "LICENSE", "Notices.md"):
            shutil.copyfile(os.path.join(ROOT, file), self.path(os.path.basename(file)))
        text = read(os.path.join(ROOT, "plugins", self.name + ".md")).rstrip() + "\n\n"
        text += read(os.path.join(ROOT, "plugins", "every.md"))
        # What the setup starts a new game off with.
        starter = os.path.join(ROOT, "plugins", "first-page", self.name)
        example = os.path.join(ROOT, "examples", self.name, "examples", "first_page.rs")
        if os.path.isdir(starter):
            shutil.copytree(starter, self.path("first-page"))
        elif os.path.exists(example):
            os.makedirs(self.path("first-page"))
            shutil.copyfile(example, self.path("first-page", "first_page.rs"))
        elif self.name == "unreal":
            # The page alone: what shows it is a Blueprint, which the readme says how to make.
            os.makedirs(self.path("first-page"))
        if os.path.isdir(self.path("first-page")):
            shutil.copyfile(os.path.join(ROOT, "plugins", "first-page", "page.html"), self.path("first-page", "page.html"))
        for name, value in {"version": self.version, "rust": self.rust}.items():
            text = text.replace("{{" + name + "}}", value)
        write(self.path("README.md"), text)
        write(self.path("plugin.txt"), f"{self.name} {self.version} {self.rust}\n")

        file = self.folder + ".zip"
        with zipfile.ZipFile(file, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as out:
            for at, folders, names in os.walk(self.folder):
                folders[:] = sorted(f for f in folders if f != "target")
                for name in sorted(names):
                    path = os.path.join(at, name)
                    info = zipfile.ZipInfo(os.path.relpath(path, os.path.dirname(self.folder)).replace(os.sep, "/"))
                    # As on Unix, where setup.sh is to be run; the same bytes each time the bundle is made.
                    info.create_system = 3
                    info.external_attr = (0o100755 if name.endswith(".sh") else 0o100644) << 16
                    info.compress_type = zipfile.ZIP_DEFLATED
                    with open(path, "rb") as f:
                        out.writestr(info, f.read())
        print(f"{file}: {os.path.getsize(file) / 1e3:.0f} KB, for Rust {self.rust}")


def unreal(bundle):
    bundle.copy(UNREAL, "RuinUnreal", r"(?!Scripts/)")
    major, minor, patch = map(int, bundle.version.split("-")[0].split("."))
    bundle.edit("RuinUnreal/RuinUnreal.uplugin",
                (r'"Version": \d+', f'"Version": {major * 1_000_000 + minor * 1_000 + patch}'),
                (r'"VersionName": "[^"]*"', f'"VersionName": "{bundle.version}"'))
    # The shaders' math, which RuinRender.Build.cs copies there in Ruin's repository.
    rules = read(os.path.join(ROOT, UNREAL, "Source/RuinRender/RuinRender.Build.cs"))
    shaders = re.findall(r'\bCopyShaderMath\("(\w+)", "(\w+)"\);', rules)
    if not shaders:
        sys.exit("RuinRender.Build.cs copies no shaders")
    for source, name in shaders:
        shutil.copyfile(os.path.join(ROOT, f"crates/ruin-capi/shaders/ruin_{source}.hlsl"),
                        bundle.path(f"RuinUnreal/Shaders/Private/Ruin{name}Math.ush"))
    # What's written there as it's built. The rest is for a game's own repository to have.
    ignored = read(os.path.join(ROOT, UNREAL, ".gitignore"))
    write(bundle.path("RuinUnreal/.gitignore"),
          "".join(l + "\n" for l in ignored.splitlines() if l.startswith("/") and not l.endswith(".ush")))
    # The C API that its C++ binds pages with. It's not on crates.io either.
    bundle.copy("crates/ruin-capi", "RuinUnreal/Rust/ruin-capi", r"(src|include|shaders)/|Cargo\.toml$")
    api = bundle.path("RuinUnreal/Rust/ruin-capi/Cargo.toml")
    bundle.alone(api, f"={bundle.version}", OWN.sub("", read(api)))
    bundle.edit("RuinUnreal/Rust/Cargo.toml", (r'^(ruin-capi = \{ path = ")[^"]*', r"\g<1>ruin-capi"))
    bundle.manifest("RuinUnreal/Rust", exact=True)
    bundle.lock("RuinUnreal/Rust")


def unity(bundle):
    package = "com.azazel-labs.ruin"
    bundle.copy(UNITY, package)
    bundle.edit(package + "/package.json", (r'"version": "[^"]*"', f'"version": "{bundle.version}"'))
    for folder, (source, names) in sync.MADE.items():
        os.makedirs(bundle.path(package, "Runtime", folder))
        for name in names:
            shutil.copyfile(os.path.join(ROOT, "crates/ruin-capi", source, name),
                            bundle.path(package, "Runtime", folder, name))
    bundle.library()


def godot(bundle):
    bundle.copy("examples/godot", "ruin-godot",
                r"src/|build\.rs|Cargo\.|project/ruin\.gdextension$|project/addons/ruin/[^/]*\.cs$")
    bundle.manifest("ruin-godot", exact=True)
    bundle.lock("ruin-godot")


def lumina(bundle):
    bundle.copy("examples/lumina", "RuinDemo", r"Source/|[^/]*\.(cs|patch)$")
    bundle.library()


PLUGINS = {
    "unreal": unreal,
    "unity": unity,
    "godot": godot,
    "bevy": lambda bundle: bundle.crate("bevy_ruin", "examples/bevy"),
    "macroquad": lambda bundle: bundle.crate("macroquad_ruin", "examples/macroquad"),
    "lumina": lumina,
}


def crates_in(folder):
    """Ruin's crates in the folders in `folder`, {name: path}."""
    out = {}
    for name in os.listdir(folder):
        file = os.path.join(folder, name, "Cargo.toml")
        if name in publish.CRATES and os.path.exists(file):
            out[name] = os.path.dirname(os.path.abspath(file)).replace(os.sep, "/")
    if missing := set(publish.CRATES) - set(out):
        sys.exit(f"{folder} has no {', '.join(sorted(missing))}")
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("plugin", nargs="*", help=f"which: {', '.join(PLUGINS)} (default: all)")
    ap.add_argument("--out", default=os.path.join(ROOT, "target", "plugins"), help="where to put them")
    ap.add_argument("--crates", type=crates_in, metavar="FOLDER", help="Ruin's crates, in place of crates.io's")
    args = ap.parse_args()
    if unknown := set(args.plugin) - set(PLUGINS):
        sys.exit(f"there's no plugin called {', '.join(unknown)}")
    args.out = os.path.abspath(args.out)
    args.version = publish.version()
    for name in args.plugin or PLUGINS:
        bundle = Bundle(name, args)
        PLUGINS[name](bundle)
        bundle.finish()


if __name__ == "__main__":
    main()
