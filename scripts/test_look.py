"""Tests of look.py: which jobs a change can't break."""
import os, re, unittest

import look


def read(*path):
    with open(os.path.join(look.ROOT, *path), encoding="utf-8") as f:
        return f.read()


class Look(unittest.TestCase):
    def test_documents_alone_spare_what_doesnt_read_them(self):
        everything = look.QUICK
        for changed, needed in [
            (["M\tdocs/guide.md", "A\tchanges/a-field.fix.md", "D\tchanges/README.md"], everything),
            (["M\tdocs/guide.md", "A\tchanges/a-field.fix.md", "M\tdocs/i18n/README.zh-Hant.md"], set()),
            (["M\tREADME.md", "M\tdocs/guide.md"], {"smoke"}),
            (["M\tREADME.md", "M\tchanges/a-field.breaking.md"], {"smoke", "breaking"}),
            (["M\tdocs/design.md"], everything),
            # One file of code, or one that nobody thought of.
            (["M\tdocs/guide.md", "M\tcrates/ruin/src/lib.rs"], everything),
            (["M\tcrates/ruin/README.md"], everything),
            (["M\tdocs/pipeline.svg"], everything),
            (["T\tREADME.md"], everything),
            ([], everything),
        ]:
            self.assertEqual(look.spared(changed), everything - needed, changed)

    def test_a_releases_illustrated_notes_are_words(self):
        self.assertEqual(look.spared(["A\tnotes/0.221/index.html", "M\tnotes/0.99-0.149/index.html"]), look.QUICK)

    def test_the_workflow_goes_by_it(self):
        jobs = re.split(r"(?m)^  ([\w-]+):\n", read(".github", "workflows", "ci.yml").split("\njobs:\n")[1])[1:]
        jobs = dict(zip(jobs[::2], jobs[1::2]))
        quick = {name for name, text in jobs.items() if "endsWith(github.ref, '/hopper')) ||" not in text} - {"look", "pc", "words", "gauntlet"}
        self.assertEqual(quick, look.QUICK)
        for name in quick:
            self.assertRegex(jobs[name], r"(?m)^    needs: .*\blook\b", name)
            self.assertIn(f"!contains(needs.look.outputs.spared, ' {name} ')", jobs[name])

    def test_what_goes_to_our_pc(self):
        """Only quick jobs of the hopper, by what `look` says, with no secret and no permission of their own (AGENTS.md)."""
        ours = "${{ github.run_attempt == 1 && needs.look.outputs.pc || 'ubuntu-latest' }}"
        github = r"(ubuntu|windows|macos)-(latest|\d[\w.-]*)"
        folder = os.path.join(look.ROOT, ".github", "workflows")
        for file in os.listdir(folder):
            top, _, jobs = read(".github", "workflows", file).partition("\njobs:\n")
            jobs = re.split(r"(?m)^  ([\w-]+):[ \t]*\n", "\n" + jobs)[1:]
            for name, text in zip(jobs[::2], jobs[1::2]):
                where = f"{file}: {name}"
                asked = re.findall(r"(?m)^    [\"']?runs-on[\"']?[ \t]*:(.*)$", text)
                if not asked:
                    self.assertRegex(text, r"(?m)^    uses: \./\.github/workflows/[\w-]+\.yml$", where)
                    continue
                self.assertEqual(len(asked), 1, where)
                machine = asked[0].split(" #")[0].strip()
                if machine == ours:
                    self.assertEqual(file, "ci.yml", where)
                    self.assertIn(name, look.QUICK)
                    self.assertNotRegex(text, r"secrets\b|github\.token|GITHUB_TOKEN|toJSON\(github|(?m:^    (permissions|environment|container|services):)", where)
                    self.assertRegex(top, r"\npermissions:\n  contents: read\n\n")
                elif machine == "${{ vars.RUIN_BUILDER }}":
                    self.assertEqual(where, "pc.yml: there")
                    self.assertRegex(top, r"\non:\n  push:\n    branches: \[hopper\]\n\npermissions: \{\}\n")
                    self.assertRegex(text, r"\n    steps:\n      - run: 'true'\n*$")
                elif machine == "${{ matrix.os }}":
                    # The bench's come from a script, which may name a machine to measure on, and never has a hopper's push.
                    if "fromJSON" in text:
                        self.assertIn(where, ("bench.yml: measure", "bench.yml: compare"))
                        continue
                    given = [m for found in re.findall(r"\bos: *(\[[^\]]*\]|[^,}\s]+)", text) for m in found.strip("[]").split(",")]
                    self.assertTrue(given, where)
                    for machine in given:
                        self.assertRegex(machine.strip(), rf"^{github}$", where)
                else:
                    self.assertRegex(machine, rf"^{github}$", where)

    def test_when_our_pc_is_asked(self):
        """Never for a pull request, a release, a search for what broke, or what's run again."""
        text = read(".github", "workflows", "ci.yml")
        self.assertEqual(text.count("vars.RUIN_BUILDER"), 2, "in `look`, whose condition is this")
        self.assertIn("""      - id: pc
        if: >-
          vars.RUIN_BUILDER && github.ref == 'refs/heads/hopper' && contains('push workflow_dispatch', github.event_name) &&
          github.run_attempt == 1 && !inputs.commit
""", text)
        self.assertEqual(text.count("pc: ${{ steps.pc.outputs.pc }}"), 1)

    def test_what_a_quick_job_reads_is_said(self):
        """A test of a quick job that begins to read a document needs a line in READ_BY."""
        for path, documents in [("crates/ruin/tests/gpu/smoke.rs", {"README.md"}), ("crates/ruin/examples/bind/shop.rs", {"docs/binding.md"})]:
            found = set(re.findall(r'"(?:\.\./)*((?:docs/)?[\w-]+\.md)"', read(path)))
            self.assertEqual(found, documents, path)


if __name__ == "__main__":
    unittest.main()
