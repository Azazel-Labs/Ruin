#!/usr/bin/env python3
"""Does what the README tells someone new to do, with the crates as crates.io will hand them out.

    python3 scripts/careful/first_use.py [--published VERSION]

It installs the `ruin` command with the README's own line, opens the README's own page with it, and makes a new app from the
README's `cargo add` line and its line of Rust, which must open the page in a window too. The crates are packed from
this checkout (scripts/publish.py --unpack); with --published they come from crates.io instead, for after a release. On
Linux, run it under xvfb-run. It works in ruin-first-use in the system's temporary folder ($RUNNER_TEMP on CI), outside the
checkout as an app would be, and leaves the command it installed in bin/ there.
"""
import argparse, os, re, shutil, subprocess, sys, tempfile, time, urllib.request

import common
import publish

WORK = os.path.join(os.environ.get("RUNNER_TEMP") or tempfile.gettempdir(), "ruin-first-use")
BUILD = os.path.join(common.ROOT, "target", "first-use")
EXE = ".exe" if os.name == "nt" else ""


def run(*args, cwd=WORK, quiet=False):
    print("+", " ".join(args), flush=True)
    done = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE if quiet else None, stderr=subprocess.STDOUT if quiet else None, encoding="utf-8", errors="replace")
    return done.returncode, done.stdout or ""


def stays_open(command, cwd, seconds=12):
    """What went wrong with a window that must stay open, or None."""
    print("+", " ".join(command), flush=True)
    with open(os.path.join(WORK, "window.txt"), "w+", encoding="utf-8", errors="replace") as log:
        process = subprocess.Popen(command, cwd=cwd, stdout=log, stderr=log)
        try:
            code = process.wait(seconds)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
            return None
        log.seek(0)
        return f"ended by itself with {code}: {log.read().strip()[-400:]}"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--published", metavar="VERSION")
    args = ap.parse_args()
    version = args.published or publish.version()
    report = common.Report(f"First use of {version}, as the README says")
    readme = open(os.path.join(common.ROOT, "README.md"), encoding="utf-8").read()
    install = re.search(r"^cargo install ruin( .*)?$", readme, re.M)
    add = re.search(r"^cargo add ruin(?: --features (\S+))?$", readme, re.M)
    page = re.search(r"^```html\n(.*?)^```", readme, re.M | re.S)
    line = re.search(r"^```rust\n(ruin::window::run\(.*?)^```", readme, re.M | re.S)
    if not (install and add and page and line):
        sys.exit("The README has no longer the lines this follows (cargo install ruin, cargo add ruin, a page, ruin::window::run): follow what it says now")

    shutil.rmtree(WORK, ignore_errors=True)
    os.makedirs(WORK)
    with open(os.path.join(WORK, "menu.html"), "w", encoding="utf-8", newline="") as f:
        f.write(page[1])
    options = (install[1] or "").split()
    patch = ""
    # Its target folder would otherwise be a new one each time, in the system's temporary files.
    to = ["--root", WORK, "--target-dir", BUILD]
    if args.published:
        code, _ = run("cargo", "install", "ruin", "--version", version, *options, *to)
    else:
        crates = os.path.join(WORK, "crates")
        if run(sys.executable, os.path.join(common.ROOT, "scripts", "publish.py"), "--unpack", crates)[0]:
            sys.exit(1)
        paths = {pkg: os.path.join(crates, pkg).replace("\\", "/") for pkg in publish.CRATES}
        patch = "\n[patch.crates-io]\n" + "".join(f'{pkg} = {{ path = "{path}" }}\n' for pkg, path in paths.items())
        config = [a for pkg, path in paths.items() if pkg != "ruin" for a in ("--config", f'patch.crates-io.{pkg}.path="{path}"')]
        code, _ = run("cargo", "install", "--path", paths["ruin"], *options, *to, *config)
    if code:
        report.problem(f"`{install[0]}` fails")
        report.end()
    ruin = os.path.join(WORK, "bin", "ruin" + EXE)
    report.say(f"- `{install[0]}` works")

    code, said = run(ruin, "--version", quiet=True)
    if version not in said:
        report.problem(f"`ruin --version` says {said.strip()}, not {version}")
    code, said = run(ruin, "check", "menu.html", quiet=True)
    if code or "0 errors, 0 warnings" not in said:
        report.problem(f"`ruin check` finds fault with the README's own page: {said.strip()[-400:]}")
    code, said = run(ruin, "render", "menu.html", "-o", "menu.png", quiet=True)
    if code:
        report.problem(f"`ruin render` can't draw the README's page: {said.strip()[-400:]}")
    if wrong := stays_open([ruin, "view", "menu.html"], WORK):
        report.problem(f"`ruin view menu.html` {wrong}")
    else:
        report.say("- `ruin check` and `ruin view` work on the README's page")
    server = subprocess.Popen([ruin, "playground", "--no-open", "--port", "8765"], cwd=WORK)
    try:
        # Someone waits for it: 30 seconds at most.
        for tries in range(20):
            time.sleep(0.5)
            try:
                with urllib.request.urlopen("http://127.0.0.1:8765/", timeout=1) as r:
                    assert r.status == 200
                report.say("- `ruin playground` serves its page")
                break
            except OSError as e:
                if tries == 19:
                    report.problem(f"`ruin playground` doesn't answer: {e}")
    finally:
        server.kill()

    app = os.path.join(WORK, "app")
    run("cargo", "new", "--quiet", "--vcs", "none", "app")
    with open(os.path.join(app, "Cargo.toml"), "a", encoding="utf-8") as f:
        features = ", ".join(f'"{x}"' for x in (add[1] or "").split(",") if x)
        f.write(f'ruin = {{ version = "={version}", features = [{features}] }}\n{patch}')
    with open(os.path.join(app, "src", "main.rs"), "w", encoding="utf-8") as f:
        f.write("fn main() -> Result<(), Box<dyn std::error::Error>> {\n    " + line[1].strip() + "\n    Ok(())\n}\n")
    shutil.copy(os.path.join(WORK, "menu.html"), app)
    code, _ = run("cargo", "build", "--target-dir", BUILD, cwd=app)
    if code:
        report.problem(f"A new app with `{add[0]}` and the README's line of Rust doesn't build")
    elif wrong := stays_open([os.path.join(BUILD, "debug", "app" + EXE)], app):
        report.problem(f"A new app with the README's line of Rust {wrong}")
    else:
        report.say(f"- A new app with `{add[0]}` and the README's line of Rust opens the page")
    report.end()


if __name__ == "__main__":
    main()
