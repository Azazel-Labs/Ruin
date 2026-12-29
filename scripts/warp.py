"""Gets the WARP that Ruin's GPU tests, samples and playground draw with on Windows, where WARP is Direct3D's CPU standing
in for a GPU. The one in Windows crashes on Ruin's shaders; this one, Microsoft's own from NuGet, draws them.

    python scripts/warp.py           # puts d3d10warp.dll where .cargo/config.toml says it is (RUIN_WARP)
    python scripts/warp.py <folder>  # puts it in a folder WARP there, as beside a program

It's Microsoft's, under its license (LICENSE.txt in the package), and not part of Ruin: don't commit it. After raising the
version, change the checksums with it."""
import hashlib, io, os, pathlib, platform, sys, zipfile

from fetch import fetch

VERSION = "1.0.23"
PACKAGE = "700769c2beeea43561f0a0e4337532fbd712be37db8a005ab72f17823f34f3f5"
DLL = {
    "x64": "8b8b327d7c8afad4b0af38a0720b218194947e861d3bf2853bfb79c45d40377d",
    "arm64": "8d4f91436dd55b3e2402aa0a9b67144b61dae445e38721b7a70022a0263a3132",
}
NAME = "d3d10warp.dll"


def checked(what, data, sum):
    got = hashlib.sha256(data).hexdigest()
    if got != sum:
        sys.exit(f"{what} has the checksum {got}, not {sum}: not using it")
    return data


def dll(arch):
    url = f"https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.warp/{VERSION}/microsoft.direct3d.warp.{VERSION}.nupkg"
    package = checked(url, fetch(url, "ruin-warp", timeout=120), PACKAGE)
    with zipfile.ZipFile(io.BytesIO(package)) as z:
        return checked(NAME, z.read(f"build/native/bin/{arch}/{NAME}"), DLL[arch])


def main(args):
    if sys.platform != "win32":
        sys.exit("WARP is part of Windows: there's nothing to get here")
    arch = {"AMD64": "x64", "ARM64": "arm64"}.get(platform.machine())
    if arch is None:
        sys.exit(f"no WARP here for {platform.machine()}")
    root = pathlib.Path(__file__).resolve().parent.parent
    to = (pathlib.Path(args[0]) / "WARP" if args else root / "target" / "warp") / NAME
    if to.is_file() and hashlib.sha256(to.read_bytes()).hexdigest() == DLL[arch]:
        print(f"{to} is WARP {VERSION} already")
        return
    data = dll(arch)
    to.parent.mkdir(parents=True, exist_ok=True)
    # Whole or not at all, for a program that starts meanwhile.
    part = to.with_suffix(".part")
    part.write_bytes(data)
    os.replace(part, to)
    print(f"{to}: WARP {VERSION}, {len(data):,} bytes")


if __name__ == "__main__":
    main(sys.argv[1:])
