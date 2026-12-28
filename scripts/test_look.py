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

    def test_the_workflow_goes_by_it(self):
        jobs = re.split(r"(?m)^  ([\w-]+):\n", read(".github", "workflows", "ci.yml").split("\njobs:\n")[1])[1:]
        jobs = dict(zip(jobs[::2], jobs[1::2]))
        quick = {name for name, text in jobs.items() if "endsWith(github.ref, '/hopper')) ||" not in text} - {"look", "words", "gauntlet"}
        self.assertEqual(quick, look.QUICK)
        for name in quick:
            self.assertRegex(jobs[name], r"(?m)^    needs: .*\blook\b", name)
            self.assertIn(f"!contains(needs.look.outputs.spared, ' {name} ')", jobs[name])

    def test_what_goes_to_our_pc(self):
        """Only quick jobs, by what `look` says, with no secret and no permission of their own (AGENTS.md)."""
        for file in os.listdir(os.path.join(look.ROOT, ".github", "workflows")):
            if file == "pc.yml":  # Its one job does nothing.
                continue
            top, _, jobs = read(".github", "workflows", file).partition("\njobs:\n")
            jobs = re.split(r"(?m)^  ([\w-]+):\n", jobs)[1:]
            for name, text in zip(jobs[::2], jobs[1::2]):
                runs_on = " ".join(re.findall(r"(?m)^    runs-on: (.*)$", text))
                if not re.search(r"RUIN_BUILDER|ruin-builder|self-hosted|outputs\.pc", runs_on):
                    continue
                self.assertEqual((file, runs_on), ("ci.yml", "${{ github.run_attempt == 1 && needs.look.outputs.pc || 'ubuntu-latest' }}"), name)
                self.assertIn(name, look.QUICK)
                self.assertNotRegex(text, r"secrets\.|github\.token|GITHUB_TOKEN|(?m:^    permissions:)", name)
                self.assertRegex(top, r"\npermissions:\n  contents: read\n\n")

    def test_what_a_quick_job_reads_is_said(self):
        """A test of a quick job that begins to read a document needs a line in READ_BY."""
        for path, documents in [("crates/ruin/tests/gpu/smoke.rs", {"README.md"}), ("crates/ruin/examples/bind/shop.rs", {"docs/binding.md"})]:
            found = set(re.findall(r'"(?:\.\./)*((?:docs/)?[\w-]+\.md)"', read(path)))
            self.assertEqual(found, documents, path)


if __name__ == "__main__":
    unittest.main()
