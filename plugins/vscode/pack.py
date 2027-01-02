#!/usr/bin/env python3
"""Makes the file that VS Code installs this extension from, at target/plugins/ruin-vscode.vsix:

    python plugins/vscode/pack.py [--out FILE]
    code --install-extension target/plugins/ruin-vscode.vsix

It has Ruin's own version."""
import argparse, json, re, zipfile
from pathlib import Path
from xml.sax.saxutils import escape, quoteattr

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
LEFT_OUT = {"test", "pack.py", "__pycache__"}

MANIFEST = """<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
  <Metadata>
    <Identity Language="en-US" Id={id} Version={version} Publisher={publisher}/>
    <DisplayName>{name}</DisplayName>
    <Description xml:space="preserve">{description}</Description>
    <Tags>{tags}</Tags>
    <Categories>{categories}</Categories>
    <License>extension/LICENSE.txt</License>
    <Properties>
      <Property Id="Microsoft.VisualStudio.Code.Engine" Value={engine}/>
    </Properties>
  </Metadata>
  <Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
  <Dependencies/>
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.License" Path="extension/LICENSE.txt" Addressable="true"/>
  </Assets>
</PackageManifest>
"""
TYPES = """<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">{}</Types>
"""
KINDS = {"json": "application/json", "js": "application/javascript", "md": "text/markdown", "txt": "text/plain", "vsixmanifest": "text/xml"}


def files():
    """What's in it, by its name there."""
    found = {}
    for path in sorted(HERE.rglob("*")):
        name = path.relative_to(HERE)
        if path.is_file() and name.parts[0] not in LEFT_OUT:
            found["extension/" + name.as_posix()] = path.read_bytes()
    found["extension/LICENSE.txt"] = (ROOT / "LICENSE").read_bytes()
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"), re.M)[1]
    package = json.loads(found["extension/package.json"])
    package["version"] = version
    found["extension/package.json"] = json.dumps(package, indent=2, ensure_ascii=False).encode()
    found["extension.vsixmanifest"] = MANIFEST.format(
        id=quoteattr(package["name"]),
        version=quoteattr(version),
        publisher=quoteattr(package["publisher"]),
        name=escape(package["displayName"]),
        description=escape(package["description"]),
        tags=escape(",".join(package["keywords"])),
        categories=escape(",".join(package["categories"])),
        engine=quoteattr(package["engines"]["vscode"]),
    ).encode()
    kinds = (f'<Default Extension=".{kind}" ContentType="{says}"/>' for kind, says in KINDS.items())
    found["[Content_Types].xml"] = TYPES.format("".join(kinds)).encode()
    return found


def pack(out):
    out.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as bundle:
        for name, data in files().items():
            # With no date of its own, the same files make the same bundle.
            bundle.writestr(zipfile.ZipInfo(name), data, zipfile.ZIP_DEFLATED)


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", type=Path, default=ROOT / "target" / "plugins" / "ruin-vscode.vsix")
    out = ap.parse_args().out
    pack(out)
    print(out)
