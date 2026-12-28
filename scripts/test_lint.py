import json
import unittest

import lint


def line(rule, name, file="crates/ruin/src/a.rs", at=4):
    return json.dumps(
        {"ruleId": rule, "file": file, "message": f"{name}!", "range": {"start": {"line": at}}, "metaVariables": {"single": {"NAME": {"text": name}}}}
    )


class Lint(unittest.TestCase):
    def test_a_new_breach_fails_with_its_place(self):
        found = lint.breaches([line("bools", "focus_next")])
        self.assertEqual(lint.problems(found, {}), ["crates/ruin/src/a.rs:5: focus_next!"])

    def test_a_listed_breach_passes(self):
        found = lint.breaches([line("bools", "focus_next", "crates\\ruin\\src\\a.rs")])
        self.assertEqual(lint.problems(found, lint.listed("# why\nbools crates/ruin/src/a.rs focus_next\n")), [])

    def test_a_second_breach_of_the_same_name_fails(self):
        found = lint.breaches([line("bools", "new"), line("bools", "new", at=9)])
        self.assertEqual(len(lint.problems(found, lint.listed("bools crates/ruin/src/a.rs new"))), 2)

    def test_a_listed_function_that_keeps_the_rule_must_leave_the_list(self):
        [problem] = lint.problems({}, lint.listed("bools crates/ruin/src/a.rs new"))
        self.assertIn("--update", problem)

    def test_a_comment_that_breaks_a_rule_fails(self):
        one = json.loads(line("shortcut", "x")) | {"metaVariables": {"single": {}}}
        self.assertEqual(lint.problems(lint.breaches([json.dumps(one)]), {}), ["crates/ruin/src/a.rs:5: x!"])


if __name__ == "__main__":
    unittest.main()
