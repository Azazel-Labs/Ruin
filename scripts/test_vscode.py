"""Tests of plugins/vscode, the extension for .rnx files: that all its files fit together. What it does in an editor is tried
by plugins/vscode/test/run.mjs, which needs VS Code."""
import json, re, sys, tempfile, unittest, zipfile
from pathlib import Path
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parent.parent
HERE = ROOT / "plugins" / "vscode"
sys.path.insert(0, str(HERE))
import pack


def inside(value):
    """Every object in `value`, at any depth."""
    if isinstance(value, dict):
        yield value
    for v in value.values() if isinstance(value, dict) else value if isinstance(value, list) else []:
        yield from inside(v)


class Extension(unittest.TestCase):
    def setUp(self):
        self.package = json.loads((HERE / "package.json").read_text(encoding="utf-8"))
        self.gives = self.package["contributes"]

    def test_every_file_it_names_is_there_and_reads(self):
        named = [x[key] for x in inside(self.gives) for key in ("path", "configuration") if str(x.get(key)).startswith("./")]
        self.assertGreater(len(named), 4)
        for name in named:
            with self.subTest(name):
                json.loads((HERE / name).read_text(encoding="utf-8"))
        self.assertTrue((HERE / self.package["main"]).is_file())

    def test_the_grammar_has_every_part_it_includes(self):
        grammar = json.loads((HERE / "syntaxes/rnx.tmLanguage.json").read_text(encoding="utf-8"))
        included = {x["include"][1:] for x in inside(grammar) if x.get("include", "").startswith("#")}
        self.assertEqual(included, set(grammar["repository"]))

    def test_the_patterns_in_the_configurations_are_right(self):
        for name in ("language-configuration.json", "tags-language-configuration.json"):
            for x in inside(json.loads((HERE / name).read_text(encoding="utf-8"))):
                for key in ("beforeText", "afterText", "wordPattern", "increaseIndentPattern", "decreaseIndentPattern"):
                    if key in x:
                        with self.subTest(x[key]):
                            re.compile(x[key])

    def test_the_code_has_each_command_and_setting(self):
        code = (HERE / "extension.js").read_text(encoding="utf-8")
        for command in self.gives["commands"]:
            self.assertIn(f'"{command["command"]}"', code)
        for name in self.gives["configuration"]["properties"]:
            self.assertIn(f'"{name.split(".")[1]}"', code)

    def test_the_bundle_has_what_vs_code_reads(self):
        with tempfile.TemporaryDirectory() as folder:
            out = Path(folder) / "ruin.vsix"
            pack.pack(out)
            with zipfile.ZipFile(out) as bundle:
                names = bundle.namelist()
                manifest = ElementTree.fromstring(bundle.read("extension.vsixmanifest"))
                version = json.loads(bundle.read("extension/package.json"))["version"]
        for asset in manifest.iter("{*}Asset"):
            self.assertIn(asset.get("Path"), names)
        self.assertEqual(manifest.find(".//{*}Identity").get("Version"), version)
        self.assertIn(f'version = "{version}"', (ROOT / "Cargo.toml").read_text(encoding="utf-8"))
        self.assertIn("extension/syntaxes/rnx.tmLanguage.json", names)
        self.assertFalse([n for n in names if "test" in n or n.endswith(".py")])
        kinds = {t.get("Extension") for t in ElementTree.fromstring(pack.files()["[Content_Types].xml"])}
        self.assertFalse({Path(n).suffix for n in names if n != "[Content_Types].xml"} - kinds)


if __name__ == "__main__":
    unittest.main()
